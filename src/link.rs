//! Link-loss detection: ELRS stops sending RC frames when the radio link
//! drops (or the receiver is unplugged), so silence is our failsafe signal.

/// Tracks when the last valid RC frame arrived.
pub struct Watchdog {
    timeout_ms: u64,
    last_frame_ms: Option<u64>,
}

impl Watchdog {
    pub const fn new(timeout_ms: u64) -> Self {
        Self {
            timeout_ms,
            last_frame_ms: None,
        }
    }

    /// Record a valid RC frame received at `now_ms`.
    pub fn feed(&mut self, now_ms: u64) {
        self.last_frame_ms = Some(now_ms);
    }

    /// True if an RC frame has been seen within the timeout.
    pub fn is_alive(&self, now_ms: u64) -> bool {
        match self.last_frame_ms {
            Some(t) => now_ms.saturating_sub(t) < self.timeout_ms,
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Before the first frame we must not claim a link: the PC would see
    // stale/zeroed sticks as live input.
    #[test]
    fn not_alive_before_first_frame() {
        assert!(!Watchdog::new(100).is_alive(0));
    }

    // Boundary check: exactly at the timeout the link counts as lost, so a
    // dead receiver is noticed within the configured window.
    #[test]
    fn expires_at_timeout_and_recovers_on_next_frame() {
        let mut w = Watchdog::new(100);
        w.feed(1000);
        assert!(w.is_alive(1099));
        assert!(!w.is_alive(1100));
        w.feed(1200);
        assert!(w.is_alive(1250));
    }
}
