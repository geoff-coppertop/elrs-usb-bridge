# Carrier PCB design notes

Draft for a small carrier board: a Pico 2 on headers, the RP2 receiver, and the power switch
for bootloader entry. This is a text design (netlist, parts, constraints), not KiCad files:
no KiCad was available when this was written, so nothing here has been through ERC/DRC or
a footprint check. Review it in KiCad before ordering.

## Netlist

| Net | Connections |
|---|---|
| VBUS | Pico 2 VBUS (pin 40), Q1 source, R1 |
| GND | Pico 2 GND (pin 38), RP2 pad 4 (G), C1 −, J1 pin 4 |
| GP0 | Pico 2 GP0 (pin 1), R2 |
| RP2_RX | R2, RP2 pad 1 (RX) / J1 pin 1 |
| GP1 | Pico 2 GP1 (pin 2), RP2 pad 2 (TX) / J1 pin 2 |
| GP2 | Pico 2 GP2 (pin 4), R3 |
| RP2_BOOT | R3, RP2 BOOT pad / J1 pin 5 |
| GP3 | Pico 2 GP3 (pin 5), Q1 gate, R1 (other end to VBUS) |
| RP2_5V | Q1 drain, RP2 pad 3 (5V) / J1 pin 3, C1 + |

## Parts

| Ref | Part | Purpose |
|---|---|---|
| U1 | Raspberry Pi Pico 2 on 2×20 headers (or castellated pads) | MCU, USB, flash |
| Q1 | P-channel logic-level MOSFET, e.g. AO3401 (SOT-23) | Switches the receiver's 5 V. Source to VBUS, drain to RP2_5V. |
| R1 | 10 kΩ | Gate pull-up to VBUS: Q1 is off unless GP3 is driven low |
| R2 | 1 kΩ | Series resistor on GP0 → RP2 RX (see below) |
| R3 | 1 kΩ | Series resistor on GP2 → BOOT |
| C1 | 100 µF, ≥10 V | Supply bulk capacitor near the receiver |
| J1 | 5-pin 2.54 mm header (RX, TX, 5V, G, BOOT) | Attach the RP2 by short wires |

## Design points

- **Don't backfeed the receiver.** When Q1 is off, a driven high on GP0 can leak through the
  ESP8285's input protection and partially power it, upsetting the boot strap. R2 limits that
  current. Firmware should also stop driving UART0 TX (set GP0 hi-Z) while the receiver is
  powered down for flashing. This isn't implemented yet.
- **Q1 orientation matters.** With the source on VBUS, the body diode is reverse-biased
  whenever the board is powered, so Q1 really switches the rail off.
- **C1 inrush:** the capacitor charges through Q1 at every power-on. That's fine at this size,
  but don't enlarge it much without a gate slew-rate resistor.
- **Keep the RP2 antenna clear.** Place J1 at a board edge, with no copper or wiring near
  the ceramic antenna end, and away from the Pico's USB connector.
- **Mounting the RP2:** the manual shows four castellated edge pads plus a top-side BOOT pad
  on a 13 × 11 mm board, but the pad pitch is only estimated (looks like 2.54 mm). Use the
  header and wires until you've measured the real board with calipers.
- GP20/GP21 and the other Pico pins are left unconnected.
