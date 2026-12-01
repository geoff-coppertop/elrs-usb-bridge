# CLAUDE.md

## Project Overview

`elrs-usb-bridge` is embedded Rust firmware for the Raspberry Pi RP2350. It reads CRSF
frames from an ExpressLRS receiver (RadioMaster RP2) over UART and presents the channels
to a PC as a generic USB HID joystick, so ELRS radios can fly or drive in simulators.

See the [README](README.md) and [docs/](docs/):

- [Hardware, wiring & memory layout](docs/hardware.md)
- [Development — build, debug, test](docs/development.md)
- [Architecture — structure, data flow](docs/architecture.md)

## Constraints for AI Assistants

- **No host execution for the firmware binary:** `src/main.rs` needs real RP2350 hardware. Peripheral-free logic in `src/` (CRSF parsing, channel mapping, HID report, link watchdog) is host-testable via `cargo test-host`.
- **No std on the ARM target:** use `defmt` for logging; no `println!`.
- **No heap:** no `Vec`/`String`/`Box`; use fixed arrays or `heapless`.
- **Nightly required:** uses `impl_trait_in_assoc_type`; don't downgrade to stable.
- **Peripheral ownership:** one owner per peripheral; share only via sync primitives.
- **Prefer async delays:** `Timer::after().await` over blocking delays.
- **Keep logic out of `main.rs`:** put anything that doesn't touch a peripheral in `src/` so it can be unit-tested.

# Working conventions for this repo

## Git

- Before rebasing, always `git fetch origin` first.
- On an unmerged branch, never leave a commit whose purpose is to fix a defect introduced earlier in the same branch; fold the fix into the commit that introduced it (`git reset --soft` / cherry-pick reconstruction, not `rebase -i`).
- After a PR merges, restart the branch from the latest default branch.
- Split commits by logical subtopic; don't split one indivisible change.

## Pull requests

- Keep the PR description in sync with the branch's commits.
- Always include a test plan as literal markdown checkboxes (`- [ ] ...`) covering automated checks and manual hardware verification; update it as functionality is added.

## Tests

- Add tests in the same commit as the code they exercise.
- Only test logic this project owns, not third-party crate behaviour.
- Every test needs a justification: what real failure does it catch?
- Host tests run via `cargo test-host` (aliased in `.cargo/config.toml`).
