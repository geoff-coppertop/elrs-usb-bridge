# elrs-usb-bridge

RP2350 firmware that bridges an ExpressLRS receiver (RadioMaster RP2) to a USB HID
joystick, so your ELRS radio works as a controller in ground and air simulators.

```
ELRS radio ~~2.4 GHz~~> RadioMaster RP2 ──CRSF UART──> RP2350 ──USB HID──> PC sim
```

- Channels 1–8 → 8 signed 16-bit joystick axes (X, Y, Z, Rx, Ry, Rz, Slider, Dial)
- Channels 9–16 → 8 buttons (pressed above mid-high, so a 3-position switch's centre is "off")
- Link loss (no RC frame for 250 ms) → sticks centred and buttons released
- Onboard LED (GPIO25) lit while the link is up
- GPIO2/GPIO3 reserved to put the receiver in its bootloader for future USB flashing (see [hardware](docs/hardware.md))

Derived from [helicopter-collective](https://github.com/geoff-coppertop/helicopter-collective).

## Documentation

- [Hardware, wiring & memory layout](docs/hardware.md)
- [Development — build, debug, test](docs/development.md)
- [Architecture](docs/architecture.md)
- [Carrier PCB design notes](docs/pcb.md)

## Quick start

```bash
cargo test-host   # host-side unit tests
cargo run         # build, flash via probe-rs (SWD debug probe) and stream defmt logs
```

The dev container and udev setup are the same as in helicopter-collective: install
`.devcontainer/69-probe-rs.rules` on the host (keep the filename) so the debug probe is usable.

## Status

Compiles for `thumbv8m.main-none-eabihf` and passes host tests. **Not yet verified on
hardware** — see the test plan in the docs.
