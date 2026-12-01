//! USB HID joystick report descriptor and report serialisation.

use crate::mapping::{AXIS_COUNT, BUTTON_COUNT, Joystick};

/// Report length in bytes: 8 axes × 2 bytes + 1 byte of buttons.
pub const REPORT_LEN: usize = AXIS_COUNT * 2 + BUTTON_COUNT / 8;

/// HID report descriptor: Generic Desktop / Joystick with
/// 8 × 16-bit signed axes (X, Y, Z, Rx, Ry, Rz, Slider, Dial) and 8 buttons.
/// No report ID, so the report is exactly [`REPORT_LEN`] bytes.
pub const REPORT_DESCRIPTOR: &[u8] = &[
    0x05, 0x01, // Usage Page (Generic Desktop)
    0x09, 0x04, // Usage (Joystick)
    0xA1, 0x01, // Collection (Application)
    0x05, 0x01, //   Usage Page (Generic Desktop)
    0x09, 0x30, //   Usage (X)
    0x09, 0x31, //   Usage (Y)
    0x09, 0x32, //   Usage (Z)
    0x09, 0x33, //   Usage (Rx)
    0x09, 0x34, //   Usage (Ry)
    0x09, 0x35, //   Usage (Rz)
    0x09, 0x36, //   Usage (Slider)
    0x09, 0x37, //   Usage (Dial)
    0x16, 0x01, 0x80, //   Logical Minimum (-32767)
    0x26, 0xFF, 0x7F, //   Logical Maximum (32767)
    0x75, 0x10, //   Report Size (16)
    0x95, 0x08, //   Report Count (8)
    0x81, 0x02, //   Input (Data, Variable, Absolute)
    0x05, 0x09, //   Usage Page (Button)
    0x19, 0x01, //   Usage Minimum (Button 1)
    0x29, 0x08, //   Usage Maximum (Button 8)
    0x15, 0x00, //   Logical Minimum (0)
    0x25, 0x01, //   Logical Maximum (1)
    0x75, 0x01, //   Report Size (1)
    0x95, 0x08, //   Report Count (8)
    0x81, 0x02, //   Input (Data, Variable, Absolute)
    0xC0, // End Collection
];

/// Serialise a joystick state into the report layout described by [`REPORT_DESCRIPTOR`].
pub fn serialize(js: &Joystick) -> [u8; REPORT_LEN] {
    let mut out = [0u8; REPORT_LEN];
    for (i, axis) in js.axes.iter().enumerate() {
        out[i * 2..i * 2 + 2].copy_from_slice(&axis.to_le_bytes());
    }
    out[AXIS_COUNT * 2] = js.buttons;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // The host trusts the descriptor's sizes; if serialize() drifts from them
    // the PC reads axes at the wrong offsets.
    #[test]
    fn report_layout_is_little_endian_axes_then_buttons() {
        let js = Joystick {
            axes: [1, -1, 0x1234, 0, 0, 0, 0, i16::MAX],
            buttons: 0xA5,
        };
        let r = serialize(&js);
        assert_eq!(r.len(), 17);
        assert_eq!(&r[0..2], &[0x01, 0x00]);
        assert_eq!(&r[2..4], &[0xFF, 0xFF]);
        assert_eq!(&r[4..6], &[0x34, 0x12]);
        assert_eq!(&r[14..16], &[0xFF, 0x7F]);
        assert_eq!(r[16], 0xA5);
    }

    // The descriptor declares 8 × 16-bit axes then 8 one-bit buttons; keep the
    // constants and the bytes in agreement.
    #[test]
    fn descriptor_sizes_match_report_len() {
        let d = REPORT_DESCRIPTOR;
        let has = |pat: &[u8]| d.windows(pat.len()).any(|w| w == pat);
        assert!(has(&[0x75, 0x10, 0x95, AXIS_COUNT as u8]));
        assert!(has(&[0x75, 0x01, 0x95, BUTTON_COUNT as u8]));
    }
}
