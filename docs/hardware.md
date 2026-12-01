# Hardware

## Target

| Component | Detail |
|---|---|
| MCU | Raspberry Pi RP2350 (Pico 2 style board), `rp235xa` |
| Build target | `thumbv8m.main-none-eabihf` |
| Receiver | RadioMaster RP2 ELRS 2.4 GHz receiver, CRSF output |
| UART | UART0, TX = GPIO0, RX = GPIO1, 420 000 baud 8N1 |
| LED | Onboard LED on GPIO25 (lit while the radio link is up) |
| USB | Full-speed HID joystick, VID:PID `1209:0001` (pid.codes shared test PID) |
| Debugging | SWD via Raspberry Pi Debug Probe, probe-rs with RTT |

## Wiring

> **Verify the RP2's pad labels and supply voltage against RadioMaster's documentation
> or the PCB silkscreen before powering it.** They are not confirmed from this repo.

| RP2 pad | RP2350 board | Notes |
|---|---|---|
| 5V | VBUS (Pico 2 pin 40) | USB 5 V. Don't use 3V3 unless the receiver's spec allows it. |
| GND | GND (Pico 2 pin 38) | Common ground is required. |
| TX | GPIO1 / UART0 RX (pin 2) | Receiver TX goes to MCU RX. This carries the RC data. |
| RX | GPIO0 / UART0 TX (pin 1) | Optional; unused by the current firmware. |

```
   RadioMaster RP2                 Pico 2 (RP2350)
  ┌──────────────┐               ┌────────────────────┐
  │          5V ─┼───────────────┼─ VBUS   (pin 40)   │
  │         GND ─┼───────────────┼─ GND    (pin 38)   │
  │          TX ─┼───────────────┼─ GP1    (pin 2)    │   UART0 RX
  │          RX ─┼───────────────┼─ GP0    (pin 1)    │   UART0 TX
  └──────────────┘               │                    │
                                 │       micro-USB ───┼──> PC (power + HID)
                                 │  SWD ──────────────┼──> Debug Probe (dev only)
                                 └────────────────────┘
```

Notes:
- Logic is 3.3 V on both sides; no level shifter needed.
- A ~100 µF capacitor across 5V/GND near the receiver helps if you see resets.
- Keep the receiver's antenna away from the USB cable and the board.
- GPIO20/21 are left free (the helicopter-collective firmware uses them for I2C).
- First-time setup: the receiver must already be bound to your transmitter (standard ELRS
  binding phrase or bind button). The bridge doesn't change receiver settings.
- Set the receiver's output protocol to CRSF (the default for most ELRS UART receivers).

## Channel mapping

| CRSF channel | HID output |
|---|---|
| 1–8 | Axes: X, Y, Z, Rx, Ry, Rz, Slider, Dial (-32767..32767, centre = 0) |
| 9–16 | Buttons 1–8 (pressed above ≈1401 raw, ≈1750 µs) |

Raw CRSF range is 172..1811 (≈988..2012 µs), 992 at centre. On a typical AETR
radio setup channel 1 is aileron, 2 elevator, 3 throttle, 4 rudder, 5+ aux.
Adjust channel order in the radio's mixer rather than the firmware.

## Memory Layout

Defined in `memory.x`:

| Region | Start | Size |
|---|---|---|
| FLASH | `0x10000000` | 2048K |
| RAM | `0x20000000` | 512K |
| SRAM4 | `0x20080000` | 4K |
| SRAM5 | `0x20081000` | 4K |
