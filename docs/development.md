# Development

## Toolchain

Pinned in `rust-toolchain.toml` (`nightly-2025-11-01`, `thumbv8m.main-none-eabihf` target).
`Cargo.lock` is committed: a fresh resolve pulls a `fixed` release too new for this nightly
and the firmware stops compiling, so keep the lockfile.

## Commands

```bash
cargo build            # firmware (target set in .cargo/config.toml)
cargo run              # flash + RTT logs via probe-rs and a debug probe
cargo test-host        # host-side unit tests (x86_64)
```

## Testing

`src/` (everything except `main.rs`) is peripheral-free and runs under plain `std` via
`cargo test-host`: CRSF parsing, channel mapping, HID report layout and the link watchdog.

Hardware-only behaviour is checked manually. Test plan:

- [ ] `cargo test-host` passes
- [ ] `cargo build --release` succeeds
- [ ] Flash; RTT shows `elrs-usb-bridge start`
- [ ] PC enumerates "ELRS USB Joystick" (Windows `joy.cpl`, Linux `evtest`/`jstest`)
- [ ] With the radio on, RTT logs `link up` and the LED lights
- [ ] Moving each stick/switch moves the matching axis/button, centre reads 0
- [ ] Turning the radio off logs `link lost` within ~250 ms and axes return to centre
- [ ] Turning the radio back on restores control without replugging
- [ ] A sim recognises the device and can be calibrated

## Dev container

Same as helicopter-collective: `.devcontainer/` with probe-rs; the host needs
`.devcontainer/69-probe-rs.rules` installed under `/etc/udev/rules.d/` with that exact filename.
