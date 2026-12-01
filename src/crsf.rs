//! CRSF (Crossfire) frame parsing for the ELRS receiver's UART output.
//!
//! Wire format (420 000 baud, 8N1, 3.3 V):
//!
//! ```text
//! [sync/addr] [len] [type] [payload ...] [crc8]
//! ```
//!
//! `len` counts `type + payload + crc8`. The CRC is CRC-8 (poly 0xD5) over
//! `type + payload`. We only decode the packed RC channels frame (type 0x16);
//! every other frame type is reported as [`Frame::Other`] and otherwise ignored.

/// Sync byte an ELRS receiver puts at the start of frames sent to the flight controller.
pub const SYNC_BYTE: u8 = 0xC8;
/// Frame type: 16 channels, 11 bits each, packed LSB-first.
pub const TYPE_RC_CHANNELS: u8 = 0x16;
/// Number of channels in an RC channels frame.
pub const CHANNEL_COUNT: usize = 16;
/// Payload size of an RC channels frame (16 × 11 bits).
pub const RC_PAYLOAD_LEN: usize = 22;

/// Largest `len` field value the CRSF spec allows (64-byte frame minus sync and len).
const MAX_LEN: usize = 62;

/// A decoded CRSF frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    /// Raw channel values, nominally 172..=1811 (988..2012 µs), 992 at centre.
    RcChannels([u16; CHANNEL_COUNT]),
    /// A valid frame of a type we don't decode (link statistics, battery, ...).
    Other(u8),
}

/// CRC-8, polynomial 0xD5, initial value 0, as used by CRSF.
pub fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0xD5
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Unpack 16 × 11-bit channels from a 22-byte RC channels payload.
pub fn unpack_channels(payload: &[u8; RC_PAYLOAD_LEN]) -> [u16; CHANNEL_COUNT] {
    let mut out = [0u16; CHANNEL_COUNT];
    let mut acc: u32 = 0;
    let mut bits = 0;
    let mut idx = 0;
    for &byte in payload {
        acc |= (byte as u32) << bits;
        bits += 8;
        while bits >= 11 {
            out[idx] = (acc & 0x7FF) as u16;
            acc >>= 11;
            bits -= 11;
            idx += 1;
        }
    }
    out
}

#[derive(Clone, Copy)]
enum State {
    /// Waiting for the sync byte.
    Sync,
    /// Waiting for the length byte.
    Len,
    /// Collecting `type + payload + crc` bytes.
    Body,
}

/// Byte-at-a-time CRSF frame parser. Resynchronises automatically after
/// garbage or a CRC failure.
pub struct Parser {
    state: State,
    buf: [u8; MAX_LEN],
    expected: usize,
    filled: usize,
    crc_errors: u32,
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser {
    pub const fn new() -> Self {
        Self {
            state: State::Sync,
            buf: [0; MAX_LEN],
            expected: 0,
            filled: 0,
            crc_errors: 0,
        }
    }

    /// Number of frames discarded because of a CRC mismatch.
    pub fn crc_errors(&self) -> u32 {
        self.crc_errors
    }

    /// Feed one received byte. Returns a frame when one completes.
    pub fn push(&mut self, byte: u8) -> Option<Frame> {
        match self.state {
            State::Sync => {
                if byte == SYNC_BYTE {
                    self.state = State::Len;
                }
                None
            }
            State::Len => {
                let len = byte as usize;
                // Need at least type + crc.
                if (2..=MAX_LEN).contains(&len) {
                    self.expected = len;
                    self.filled = 0;
                    self.state = State::Body;
                } else {
                    self.state = State::Sync;
                }
                None
            }
            State::Body => {
                self.buf[self.filled] = byte;
                self.filled += 1;
                if self.filled < self.expected {
                    return None;
                }
                self.state = State::Sync;
                let (body, crc) = self.buf[..self.expected].split_at(self.expected - 1);
                if crc8(body) != crc[0] {
                    self.crc_errors = self.crc_errors.wrapping_add(1);
                    return None;
                }
                let frame_type = body[0];
                if frame_type == TYPE_RC_CHANNELS && body.len() == 1 + RC_PAYLOAD_LEN {
                    let mut payload = [0u8; RC_PAYLOAD_LEN];
                    payload.copy_from_slice(&body[1..]);
                    Some(Frame::RcChannels(unpack_channels(&payload)))
                } else {
                    Some(Frame::Other(frame_type))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pack channels the way a receiver does, so tests exercise a real round trip.
    fn pack(channels: &[u16; CHANNEL_COUNT]) -> [u8; RC_PAYLOAD_LEN] {
        let mut out = [0u8; RC_PAYLOAD_LEN];
        let mut acc: u32 = 0;
        let mut bits = 0;
        let mut idx = 0;
        for &ch in channels {
            acc |= (ch as u32 & 0x7FF) << bits;
            bits += 11;
            while bits >= 8 {
                out[idx] = (acc & 0xFF) as u8;
                acc >>= 8;
                bits -= 8;
                idx += 1;
            }
        }
        out
    }

    fn build_frame(frame_type: u8, payload: &[u8]) -> ([u8; 64], usize) {
        let mut f = [0u8; 64];
        f[0] = SYNC_BYTE;
        f[1] = (payload.len() + 2) as u8;
        f[2] = frame_type;
        f[3..3 + payload.len()].copy_from_slice(payload);
        let crc = crc8(&f[2..3 + payload.len()]);
        f[3 + payload.len()] = crc;
        (f, payload.len() + 4)
    }

    fn feed(parser: &mut Parser, bytes: &[u8]) -> Option<Frame> {
        let mut last = None;
        for &b in bytes {
            if let Some(f) = parser.push(b) {
                last = Some(f);
            }
        }
        last
    }

    fn sample_channels() -> [u16; CHANNEL_COUNT] {
        let mut ch = [992u16; CHANNEL_COUNT];
        ch[0] = 172;
        ch[1] = 1811;
        ch[2] = 0x7FF;
        ch[15] = 1234;
        ch
    }

    // Catches bit-order / off-by-one mistakes in the 11-bit unpacking, which
    // would silently scramble every axis on the PC.
    #[test]
    fn unpack_round_trips_packed_channels() {
        let ch = sample_channels();
        assert_eq!(unpack_channels(&pack(&ch)), ch);
    }

    // Guards against a wrong CRC polynomial/init, which would reject every real
    // frame. Compared against an independent bit-serial implementation.
    #[test]
    fn crc8_matches_bitwise_reference() {
        let reference = |data: &[u8]| {
            let mut crc = 0u8;
            for &b in data {
                for bit in (0..8).rev() {
                    let in_bit = (b >> bit) & 1;
                    let top = (crc >> 7) & 1;
                    crc <<= 1;
                    if (top ^ in_bit) != 0 {
                        crc ^= 0xD5;
                    }
                }
            }
            crc
        };
        for data in [&[0x16][..], &[0x16, 0x00, 0xFF, 0x12], &[0x21, 1, 2, 3, 4, 5]] {
            assert_eq!(crc8(data), reference(data));
        }
        assert_eq!(crc8(&[]), 0);
    }

    #[test]
    fn parses_rc_channels_frame() {
        let ch = sample_channels();
        let (f, n) = build_frame(TYPE_RC_CHANNELS, &pack(&ch));
        let mut p = Parser::new();
        assert_eq!(feed(&mut p, &f[..n]), Some(Frame::RcChannels(ch)));
    }

    // Real links start mid-stream or pick up noise; the parser must not wedge.
    #[test]
    fn resyncs_after_garbage_and_parses_back_to_back_frames() {
        let ch = sample_channels();
        let (f, n) = build_frame(TYPE_RC_CHANNELS, &pack(&ch));
        let mut p = Parser::new();
        assert_eq!(feed(&mut p, &[0x00, 0x13, 0xC8, 0xFF]), None);
        let mut got = 0;
        for _ in 0..3 {
            if feed(&mut p, &f[..n]) == Some(Frame::RcChannels(ch)) {
                got += 1;
            }
        }
        assert_eq!(got, 3);
    }

    // A corrupted frame must never produce stick data.
    #[test]
    fn rejects_bad_crc_and_counts_it() {
        let ch = sample_channels();
        let (mut f, n) = build_frame(TYPE_RC_CHANNELS, &pack(&ch));
        f[10] ^= 0x01;
        let mut p = Parser::new();
        assert_eq!(feed(&mut p, &f[..n]), None);
        assert_eq!(p.crc_errors(), 1);
        // And the next good frame still decodes.
        let (g, m) = build_frame(TYPE_RC_CHANNELS, &pack(&ch));
        assert_eq!(feed(&mut p, &g[..m]), Some(Frame::RcChannels(ch)));
    }

    #[test]
    fn reports_other_frame_types_without_decoding() {
        let (f, n) = build_frame(0x14, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let mut p = Parser::new();
        assert_eq!(feed(&mut p, &f[..n]), Some(Frame::Other(0x14)));
    }

    // A bogus length byte must not overflow the buffer or stall the parser.
    #[test]
    fn invalid_length_does_not_overflow_or_stall() {
        let ch = sample_channels();
        let (f, n) = build_frame(TYPE_RC_CHANNELS, &pack(&ch));
        let mut p = Parser::new();
        assert_eq!(feed(&mut p, &[SYNC_BYTE, 0xFF]), None);
        assert_eq!(feed(&mut p, &[SYNC_BYTE, 0x00]), None);
        assert_eq!(feed(&mut p, &f[..n]), Some(Frame::RcChannels(ch)));
    }

    // An RC frame with the wrong payload size must not be unpacked from short data.
    #[test]
    fn short_rc_frame_is_not_decoded_as_channels() {
        let (f, n) = build_frame(TYPE_RC_CHANNELS, &[1, 2, 3]);
        let mut p = Parser::new();
        assert_eq!(feed(&mut p, &f[..n]), Some(Frame::Other(TYPE_RC_CHANNELS)));
    }
}
