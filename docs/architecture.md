# Architecture

## Project Structure

```
elrs-usb-bridge/
├── src/
│   ├── main.rs      # Firmware: UART0 + USB HID setup and the bridge loop
│   ├── lib.rs       # `#![cfg_attr(not(test), no_std)]` — shared by firmware and host tests
│   ├── crsf.rs      # CRSF CRC-8, byte-stream frame parser, 11-bit channel unpacking
│   ├── mapping.rs   # Raw channel → signed 16-bit axis / button, `Joystick` state
│   ├── hid.rs       # HID report descriptor and report serialisation
│   └── link.rs      # Link-loss watchdog
├── docs/
├── build.rs / memory.x   # Linker script plumbing
├── Cargo.toml            # Embedded deps gated to the `arm` target
└── .cargo/config.toml    # Default target, probe-rs runner, `test-host` alias
```

## Data flow

```
UART0 RX (420 kbaud)
   │ bytes
   ▼
crsf::Parser ──(Frame::RcChannels)──> mapping::Joystick::from_channels
                                          │
                       link::Watchdog <───┤ feed(now)
                                          ▼
                              hid::serialize → HidWriter → USB
```

The main loop waits on either UART bytes or a 50 ms timer. After each wake-up it sends
at most one report: the newest decoded sample if the link is alive, or a neutral report
if the link is down. Sending only the latest sample per read avoids queuing stale stick
positions when the host polls slower than the receiver's packet rate (up to 500 Hz).

## Design decisions

- **Failsafe is neutral, not hold-last:** a lost link centres all axes and releases
  buttons. If you want throttle to drop to minimum instead, change `Joystick::neutral`.
- **Generic HID joystick, not XInput:** works in most sims without drivers on Windows,
  Linux and macOS. Sims that only accept XInput controllers need a different approach.
- **All parsing logic is host-testable** and lives in `src/`; `main.rs` is wiring only.
