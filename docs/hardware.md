# Hardware

## Target

| Component | Detail |
|---|---|
| MCU | Raspberry Pi RP2350 (Pico 2 style board), `rp235xa` |
| Build target | `thumbv8m.main-none-eabihf` |
| Receiver | RadioMaster RP2 ELRS 2.4 GHz receiver, CRSF output |
| UART | UART0, TX = GPIO0, RX = GPIO1, 420 000 baud 8N1 |
| Receiver BOOT | GPIO2, open-drain style (drive low to assert, otherwise hi-Z) |
| Receiver power switch | GPIO3, drives a P-MOSFET gate (low = receiver on, hi-Z = off) |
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

## Receiver programming lines (reserved for UART flashing)

These two GPIOs let the RP2350 put the receiver's ESP8285 into its serial bootloader so
`esptool` / ELRS Configurator can flash it through USB. They are wired now because they're
hard to add later; the passthrough firmware itself is not written yet.

| Signal | RP2350 | Receiver | Behaviour |
|---|---|---|---|
| BOOT | GPIO2 (pin 4) | BOOT pad (ESP GPIO0) | Drive **low** to request bootloader; otherwise leave **hi-Z**. Never drive high. |
| PWR_ON | GPIO3 (pin 5) | via P-MOSFET on the 5V line | Drive **low** = receiver powered; hi-Z = off. Never drive high. |

Flashing sequence (to be implemented): power off (GPIO3 hi-Z) → assert BOOT low →
power on (GPIO3 low) → wait ≈100 ms → release BOOT → forward USB serial ↔ UART0 → at the
end, power-cycle once more to boot the new firmware.

```
                       VBUS (5V)
                         │
                         ├──────────┐
                         │         10 kΩ
                         │          │
                  S ┌────┴───┐      │
   GP3 (PWR_ON) ────┼─G  Q1  │──────┤  (gate pull-up to VBUS keeps Q1 off by default)
                    │ P-FET  │
                  D └────┬───┘
                         │
                         └──────────> RP2 "5V" pad
   GP2 (BOOT) ─────────────────────> RP2 BOOT pad
   GP1 / GP0 ──────────────────────> RP2 TX / RX   (as above)
   GND ────────────────────────────> RP2 GND
```

Parts and notes:
- Q1: any logic-level P-channel MOSFET rated for the receiver's current (well under 1 A),
  e.g. AO3401 or Si2301. The gate sees 0 V (on) or 5 V via the pull-up (off), so a 3.3 V GPIO
  is enough because it only ever pulls the gate low. Never configure GP3 as a push-pull high
  output: 3.3 V on a 5 V-pulled gate leaves Q1 partly conducting.
- Firmware drives GP3 low at boot (receiver on). Until Q1 is fitted you can wire the
  receiver's 5V pad straight to VBUS and leave GP3 unconnected.
- **Find the RP2's BOOT pad before building this.** Many ELRS receivers have a BOOT button
  or pad near the UART pads; check the PCB and RadioMaster's documentation. If there is
  no accessible pad, flashing must stay on the receiver's WiFi mode and these two GPIOs can
  be left unused.
- BOOT is ESP GPIO0 and is pulled up on the receiver; GP2 only pulls it down, so there is
  no voltage conflict.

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
