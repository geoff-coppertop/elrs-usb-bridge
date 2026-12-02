# Carrier PCB design notes

Draft for a small carrier board: a Pico 2 on headers, the RP2 receiver, and the power switch
for bootloader entry.

## KiCad files

`hardware/` holds a KiCad 8 schematic, a placed (unrouted) board, and the script that writes
them. The netlist in `hardware/gen_kicad.py` is the source of truth; edit it and run
`python3 hardware/gen_kicad.py` to regenerate the three KiCad files.

**Status: generated, never opened in KiCad.** KiCad wasn't available when these were written,
so nothing has been through ERC/DRC. What was checked, using the
[kicad-happy](https://github.com/aklofas/kicad-happy) analyzers (pure Python):

- Both files parse, and the analyzed schematic netlist matches the table below exactly
  (9 nets, no unconnected pins, no multi-driver nets, no single-pin nets).
- The analyzer recognises Q1 as a P-MOSFET whose gate has a 10 kΩ pull-up to VBUS.
- Findings that remain are expected for this stage: no MPNs or datasheets on any part
  (so nothing is "datasheet-verified"), no ESD protection on the header, and every net
  unrouted.
- It also notes the Pico's USB end sits exactly on the board edge. That is deliberate:
  the board outline has a notch so the USB plug and cable have room.

Not checked, and things you must do in KiCad:

- The symbols and footprints are simplified copies written for this board, not the
  official library parts. Compare the **Pico 2 footprint** (40 THT pads, 2.54 mm pitch, 17.78 mm
  row spacing), the **SOT-23 pinout of your real MOSFET** (the design assumes
  pin 1 = gate, 2 = source, 3 = drain, as on the AO3401A), and the **0805
  capacitor footprint** against the actual parts.
- Run ERC and DRC. Expect an ERC warning about missing power flags on GND.
- Route the board. Placement puts everything on the Pico's left side; **VBUS exists only on
  the right-hand column**, so one VBUS connection must cross the module (route it on B.Cu
  under the Pico).
- Measure the real RP2 and Pico 2 before ordering.

## Netlist

| Net | Connections |
|---|---|
| VBUS | Pico 2 VBUS (pin 40), Q1 source, R1 |
| GND | Pico 2 GND (pin 38), RP2 pad 4 (G), C1 pin 2, J1 pin 4 |
| GP0 | Pico 2 GP0 (pin 1), R2 |
| RP2_RX | R2, RP2 pad 1 (RX) / J1 pin 1 |
| GP1 | Pico 2 GP1 (pin 2), RP2 pad 2 (TX) / J1 pin 2 |
| GP2 | Pico 2 GP2 (pin 4), R3 |
| RP2_BOOT | R3, RP2 BOOT pad / J1 pin 5 |
| GP3 | Pico 2 GP3 (pin 5), Q1 gate, R1 (other end to VBUS) |
| RP2_5V | Q1 drain, RP2 pad 3 (5V) / J1 pin 3, C1 pin 1 |

## Parts

| Ref | Part | Purpose |
|---|---|---|
| U1 | Raspberry Pi Pico 2 on 2×20 headers (or castellated pads) | MCU, USB, flash |
| Q1 | P-channel logic-level MOSFET, e.g. AO3401 (SOT-23) | Switches the receiver's 5 V. Source to VBUS, drain to RP2_5V. |
| R1 | 10 kΩ | Gate pull-up to VBUS: Q1 is off unless GP3 is driven low |
| R2 | 1 kΩ | Series resistor on GP0 → RP2 RX (see below) |
| R3 | 1 kΩ | Series resistor on GP2 → BOOT |
| C1 | 22 µF X5R ceramic, ≥10 V, 0805 | Supply bulk capacitor near the receiver (about 10–15 µF effective at 5 V) |
| J1 | 5-pin 2.54 mm header (RX, TX, 5V, G, BOOT) | Attach the RP2 by short wires |

## Design points

- **Don't backfeed the receiver.** When Q1 is off, a driven high on GP0 can leak through the
  ESP8285's input protection and partially power it, upsetting the boot strap. R2 limits that
  current. Firmware should also stop driving UART0 TX (set GP0 hi-Z) while the receiver is
  powered down for flashing. This isn't implemented yet.
- **Q1 orientation matters.** With the source on VBUS, the body diode is reverse-biased
  whenever the board is powered, so Q1 really switches the rail off.
- **C1 inrush:** the capacitor charges through Q1 at every power-on. That's fine at this size,
  but don't enlarge it much without a gate slew-rate resistor. Ceramics lose capacity under DC
  bias, so keep the voltage rating at 10 V or higher.
- **Keep the RP2 antenna clear.** Place J1 at a board edge, with no copper or wiring near
  the ceramic antenna end, and away from the Pico's USB connector.
- **Mounting the RP2:** the manual shows four castellated edge pads plus a top-side BOOT pad
  on a 13 × 11 mm board, but the pad pitch is only estimated (looks like 2.54 mm). Use the
  header and wires until you've measured the real board with calipers.
- GP20/GP21 and the other Pico pins are left unconnected.
