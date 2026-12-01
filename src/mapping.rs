//! Conversion from raw CRSF channel values to joystick axes and buttons.

use crate::crsf::CHANNEL_COUNT;

/// Raw CRSF value at minimum stick (≈988 µs).
pub const CRSF_MIN: u16 = 172;
/// Raw CRSF value at centre (≈1500 µs).
pub const CRSF_MID: u16 = 992;
/// Raw CRSF value at maximum stick (≈2012 µs).
pub const CRSF_MAX: u16 = 1811;

/// Number of joystick axes exposed over HID (channels 1–8).
pub const AXIS_COUNT: usize = 8;
/// Number of joystick buttons exposed over HID (channels 9–16).
pub const BUTTON_COUNT: usize = 8;

/// Switch counts as pressed above this value (midway between centre and max),
/// so a 3-position switch's middle position reads "not pressed".
pub const BUTTON_THRESHOLD: u16 = (CRSF_MID + CRSF_MAX) / 2;

/// Scale a raw CRSF value to a signed 16-bit axis, -32767..=32767, with
/// `CRSF_MID` mapping to exactly 0. Out-of-range input is clamped.
pub fn axis(raw: u16) -> i16 {
    let raw = raw.clamp(CRSF_MIN, CRSF_MAX) as i32;
    let mid = CRSF_MID as i32;
    // Scale each half separately: the CRSF range is slightly asymmetric
    // (820 below centre, 819 above), so a single linear map would not hit 0 at mid.
    let scaled = if raw >= mid {
        (raw - mid) * 32767 / (CRSF_MAX as i32 - mid)
    } else {
        (raw - mid) * 32767 / (mid - CRSF_MIN as i32)
    };
    scaled as i16
}

/// Interpret a raw CRSF value as a switch state.
pub fn button(raw: u16) -> bool {
    raw > BUTTON_THRESHOLD
}

/// Joystick state derived from one RC frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Joystick {
    pub axes: [i16; AXIS_COUNT],
    /// Bit `n` is button `n + 1`.
    pub buttons: u8,
}

impl Joystick {
    /// Channels 1–8 become axes, channels 9–16 become buttons.
    pub fn from_channels(ch: &[u16; CHANNEL_COUNT]) -> Self {
        let mut axes = [0i16; AXIS_COUNT];
        for (a, &raw) in axes.iter_mut().zip(&ch[..AXIS_COUNT]) {
            *a = axis(raw);
        }
        let mut buttons = 0u8;
        for (i, &raw) in ch[AXIS_COUNT..].iter().enumerate() {
            if button(raw) {
                buttons |= 1 << i;
            }
        }
        Self { axes, buttons }
    }

    /// Neutral state sent when the link is lost: all axes centred, no buttons.
    pub const fn neutral() -> Self {
        Self {
            axes: [0; AXIS_COUNT],
            buttons: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Sticks must rest at exactly 0, or sims see constant drift at centre.
    #[test]
    fn centre_maps_to_zero_and_ends_to_full_scale() {
        assert_eq!(axis(CRSF_MID), 0);
        assert_eq!(axis(CRSF_MIN), -32767);
        assert_eq!(axis(CRSF_MAX), 32767);
    }

    // Raw values outside the nominal range occur on some radios; wrapping
    // would flip a full-stick input to the opposite extreme.
    #[test]
    fn out_of_range_values_are_clamped() {
        assert_eq!(axis(0), -32767);
        assert_eq!(axis(2047), 32767);
    }

    #[test]
    fn axis_is_monotonic() {
        let mut prev = i16::MIN;
        for raw in CRSF_MIN..=CRSF_MAX {
            let v = axis(raw);
            assert!(v >= prev, "axis({raw}) went backwards");
            prev = v;
        }
    }

    // A 3-position switch in the middle must not register as pressed.
    #[test]
    fn button_threshold_separates_three_position_switch() {
        assert!(!button(CRSF_MIN));
        assert!(!button(CRSF_MID));
        assert!(button(CRSF_MAX));
    }

    // Wrong channel-to-HID ordering would swap controls in the sim.
    #[test]
    fn channels_split_into_axes_and_buttons_in_order() {
        let mut ch = [CRSF_MID; CHANNEL_COUNT];
        ch[0] = CRSF_MAX;
        ch[7] = CRSF_MIN;
        ch[8] = CRSF_MAX;
        ch[15] = CRSF_MAX;
        let js = Joystick::from_channels(&ch);
        assert_eq!(js.axes[0], 32767);
        assert_eq!(js.axes[1], 0);
        assert_eq!(js.axes[7], -32767);
        assert_eq!(js.buttons, 0b1000_0001);
    }
}
