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

The RP2 has five pads. RadioMaster's photo labels the four wire pads by the *flight
controller* pin each one connects to; the RP2350 plays the flight controller here. Pad order
along the edge, starting from the antenna end:

| Pad (photo label) | Receiver function | RP2350 board | Notes |
|---|---|---|---|
| 1 "FC Tx" | Receiver RX (input) | GPIO0 / UART0 TX (pin 1) | Optional; unused by the current firmware. |
| 2 "FC Rx" | Receiver TX (CRSF out) | GPIO1 / UART0 RX (pin 2) | Carries the RC data. |
| 3 "FC 5V" | 5 V supply | VBUS (pin 40), via the MOSFET switch below | Don't use 3V3 unless the receiver's spec allows it. |
| 4 "FC Gnd" | Ground | GND (pin 38) | Common ground is required. |
| 5 "BOOT" | ESP bootloader strap | GPIO2 (pin 4) | See programming lines below. |

RadioMaster's RP2 user manual labels the same four edge pads, in the order above, as
**RX, TX, 5V, G** (the receiver's own function: pad 1 is the receiver's RX input, pad 2 its
TX output), which matches this table. The manual also shows:

- The four wire pads are castellated (half-holes) along one 11 mm edge of the 13 mm x 11 mm
  board (about 7 mm thick including the ceramic antenna), so the RP2 can be soldered flat
  onto matching pads or wired by hand. The pad pitch looks like 2.54 mm in the drawing, but
  that is an estimate: measure the real board with calipers before making a footprint.
- BOOT is a separate round pad on the top side, beside pad 4. The manual says to short it to
  GND while powering on to enter firmware-upgrade mode, which is exactly what GPIO2 and the
  power switch below do.

If no CRSF data arrives on first power-up, swap the two data wires (harmless at 3.3 V).

```
   RadioMaster RP2                 Pico 2 (RP2350)
  ┌──────────────┐               ┌────────────────────┐
  │ 1 FC Tx ─────┼───────────────┼─ GP0    (pin 1)    │   UART0 TX
  │ 2 FC Rx ─────┼───────────────┼─ GP1    (pin 2)    │   UART0 RX
  │ 3 FC 5V ─────┼── Q1 ─────────┼─ VBUS   (pin 40)   │   (see switch below)
  │ 4 FC Gnd ────┼───────────────┼─ GND    (pin 38)   │
  │ 5 BOOT ──────┼───────────────┼─ GP2    (pin 4)    │
  └──────────────┘               │       micro-USB ───┼──> PC (power + HID)
                                 │  SWD ──────────────┼──> Debug Probe (dev only)
                                 └────────────────────┘
```

Notes:
- Logic is 3.3 V on both sides; no level shifter needed.
- A ~22 µF ceramic capacitor (0805, ≥10 V) across 5V/GND near the receiver helps if you see resets.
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
| BOOT | GPIO2 (pin 4) | pad 5 "BOOT" (ESP GPIO0) | Drive **low** to request bootloader; otherwise leave **hi-Z**. Never drive high. |
| PWR_ON | GPIO3 (pin 5) | pad 3 "FC 5V", via P-MOSFET | Drive **low** = receiver powered; hi-Z = off. Never drive high. |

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
- The RP2 has a BOOT pad (pad 5, next to Gnd), confirmed from RadioMaster's photo. It has
  no reset pad, which is why reset is done by switching the 5 V supply.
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
