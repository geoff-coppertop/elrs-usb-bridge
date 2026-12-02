#!/usr/bin/env python3
"""Generate the carrier board's KiCad 8 schematic and PCB placement.

The netlist below is the single source of truth (see docs/pcb.md). Running this
script rewrites `elrs-carrier.kicad_sch`, `elrs-carrier.kicad_pcb` and
`elrs-carrier.kicad_pro` in this directory.

The symbols and footprints are simplified, self-contained copies written for this
board, not the official KiCad library parts. KiCad has not been run on the output:
open it in KiCad, run ERC/DRC and check every footprint against the real parts
(especially the Pico 2 and the 100 uF capacitor) before ordering anything.
"""

import json
import pathlib
import uuid

OUT = pathlib.Path(__file__).resolve().parent
NAME = "elrs-carrier"
NS = uuid.UUID("5f0f7a52-6d0e-4f55-9d84-0c1f7f2b9a11")


def uid(key: str) -> str:
    return str(uuid.uuid5(NS, key))


# ── Netlist (single source of truth) ──────────────────────────────────────────

NETS = ["VBUS", "GND", "GP0", "GP1", "GP2", "GP3", "RP2_RX", "RP2_BOOT", "RP2_5V"]

# ref -> {pin_number: net}
PIN_NETS = {
    "U1": {"1": "GP0", "2": "GP1", "3": "GND", "4": "GP2", "5": "GP3", "38": "GND", "40": "VBUS"},
    "R1": {"1": "VBUS", "2": "GP3"},
    "R2": {"1": "GP0", "2": "RP2_RX"},
    "R3": {"1": "GP2", "2": "RP2_BOOT"},
    "Q1": {"1": "GP3", "2": "VBUS", "3": "RP2_5V"},
    "C1": {"1": "RP2_5V", "2": "GND"},
    "J1": {"1": "RP2_RX", "2": "GP1", "3": "RP2_5V", "4": "GND", "5": "RP2_BOOT"},
}

# ref -> (lib symbol, value, footprint)
PARTS = {
    "U1": ("ELRS:Pico2_Subset", "Raspberry Pi Pico 2", "ELRS:Pico2_THT"),
    "R1": ("Device:R", "10k", "ELRS:R_0603"),
    "R2": ("Device:R", "1k", "ELRS:R_0603"),
    "R3": ("Device:R", "1k", "ELRS:R_0603"),
    "Q1": ("Device:Q_PMOS_GSD", "AO3401A", "ELRS:SOT-23"),
    "C1": ("Device:CP", "100u 10V", "ELRS:CP_Radial_D6.3_P2.5"),
    "J1": ("Connector_Generic:Conn_01x05", "RP2 receiver", "ELRS:PinHeader_1x05_P2.54"),
}

PIN_NAMES = {
    "U1": {"1": "GP0", "2": "GP1", "3": "GND", "4": "GP2", "5": "GP3", "38": "GND", "40": "VBUS"},
    "J1": {"1": "RX", "2": "TX", "3": "5V", "4": "G", "5": "BOOT"},
}

# ── Schematic ─────────────────────────────────────────────────────────────────
# Each symbol pin: number -> (x, y, angle) at the outer end, symbol-local, Y up.
# angle = direction pointing from the outer end towards the symbol body.

SYMBOLS = {
    "ELRS:Pico2_Subset": {
        "pins": {
            "1": ("GP0", -15.24, 7.62, 0, "bidirectional"),
            "2": ("GP1", -15.24, 5.08, 0, "bidirectional"),
            "3": ("GND", -15.24, 2.54, 0, "power_in"),
            "4": ("GP2", -15.24, 0.0, 0, "bidirectional"),
            "5": ("GP3", -15.24, -2.54, 0, "bidirectional"),
            "40": ("VBUS", 15.24, 7.62, 180, "power_out"),
            "38": ("GND", 15.24, 5.08, 180, "power_in"),
        },
        "body": [("rectangle", -10.16, 10.16, 10.16, -5.08)],
        "ref_at": (0, 12.7),
        "val_at": (0, -7.62),
    },
    "Device:R": {
        "pins": {"1": ("~", 0.0, 3.81, 270, "passive"), "2": ("~", 0.0, -3.81, 90, "passive")},
        "body": [("rectangle", -1.016, 2.54, 1.016, -2.54)],
        "ref_at": (2.032, 0),
        "val_at": (-2.032, 0),
    },
    "Device:CP": {
        "pins": {"1": ("+", 0.0, 3.81, 270, "passive"), "2": ("-", 0.0, -3.81, 90, "passive")},
        "body": [("rectangle", -2.032, 0.762, 2.032, -0.762)],
        "ref_at": (3.048, 0),
        "val_at": (-3.048, 0),
    },
    "Device:Q_PMOS_GSD": {
        "pins": {
            "1": ("G", -5.08, 0.0, 0, "input"),
            "2": ("S", 2.54, 5.08, 270, "passive"),
            "3": ("D", 2.54, -5.08, 90, "passive"),
        },
        "body": [("rectangle", -2.54, 2.54, 2.54, -2.54)],
        "ref_at": (5.08, 1.27),
        "val_at": (5.08, -1.27),
    },
    "Connector_Generic:Conn_01x05": {
        "pins": {
            "1": ("Pin_1", -5.08, 5.08, 0, "passive"),
            "2": ("Pin_2", -5.08, 2.54, 0, "passive"),
            "3": ("Pin_3", -5.08, 0.0, 0, "passive"),
            "4": ("Pin_4", -5.08, -2.54, 0, "passive"),
            "5": ("Pin_5", -5.08, -5.08, 0, "passive"),
        },
        "body": [("rectangle", -2.54, 6.35, 1.27, -6.35)],
        "ref_at": (0, 8.89),
        "val_at": (0, -8.89),
    },
}

REF_LETTER = {
    "Device:R": "R",
    "Device:CP": "C",
    "Device:Q_PMOS_GSD": "Q",
    "Connector_Generic:Conn_01x05": "J",
    "ELRS:Pico2_Subset": "U",
}

# ref -> schematic position (mm, multiples of 1.27)
PLACE = {
    "U1": (101.6, 81.28),
    "J1": (50.8, 63.5),
    "R2": (76.2, 50.8),
    "R3": (88.9, 50.8),
    "R1": (139.7, 50.8),
    "Q1": (165.1, 63.5),
    "C1": (190.5, 63.5),
}

# Local-to-schematic outward direction for a pin angle (schematic Y points down).
OUTWARD = {0: (-1, 0), 180: (1, 0), 90: (0, 1), 270: (0, -1)}
LABEL_ANGLE = {0: 180, 180: 0, 90: 270, 270: 90}


def f(v: float) -> str:
    return f"{v:.4f}".rstrip("0").rstrip(".")


def lib_symbol_sexp(lib_id: str) -> str:
    s = SYMBOLS[lib_id]
    short = lib_id.split(":")[1]
    out = [f'    (symbol "{lib_id}" (exclude_from_sim no) (in_bom yes) (on_board yes)']
    fx = "(effects (font (size 1.27 1.27)))"
    letter = REF_LETTER[lib_id]
    out.append(f'      (property "Reference" "{letter}" (at {f(s["ref_at"][0])} {f(s["ref_at"][1])} 0) {fx})')
    out.append(f'      (property "Value" "{short}" (at {f(s["val_at"][0])} {f(s["val_at"][1])} 0) {fx})')
    out.append(f'      (property "Footprint" "" (at 0 0 0) (effects (font (size 1.27 1.27)) hide))')
    out.append(f'      (property "Datasheet" "~" (at 0 0 0) (effects (font (size 1.27 1.27)) hide))')
    out.append(f'      (symbol "{short}_0_1"')
    for kind, x1, y1, x2, y2 in s["body"]:
        out.append(
            f"        (rectangle (start {f(x1)} {f(y1)}) (end {f(x2)} {f(y2)}) "
            f"(stroke (width 0.254) (type default)) (fill (type background)))"
        )
    out.append("      )")
    out.append(f'      (symbol "{short}_1_1"')
    for num, (pname, x, y, ang, ptype) in s["pins"].items():
        out.append(
            f'        (pin {ptype} line (at {f(x)} {f(y)} {ang}) (length 2.54) '
            f'(name "{pname}" {fx}) (number "{num}" {fx}))'
        )
    out.append("      )")
    out.append("    )")
    return "\n".join(out)


def schematic() -> str:
    root = uid("root-sheet")
    lines = [
        "(kicad_sch",
        "  (version 20231120)",
        '  (generator "gen_kicad.py")',
        '  (generator_version "1.0")',
        f'  (uuid "{root}")',
        '  (paper "A3")',
        "  (lib_symbols",
    ]
    for lib_id in sorted({p[0] for p in PARTS.values()}):
        lines.append(lib_symbol_sexp(lib_id))
    lines.append("  )")

    fx = "(effects (font (size 1.27 1.27)))"
    fxh = "(effects (font (size 1.27 1.27)) hide)"

    for ref, (lib_id, value, footprint) in PARTS.items():
        sx, sy = PLACE[ref]
        s = SYMBOLS[lib_id]
        sym_uuid = uid(f"sym-{ref}")
        rx, ry = s["ref_at"]
        vx, vy = s["val_at"]
        lines.append("  (symbol")
        lines.append(f'    (lib_id "{lib_id}") (at {f(sx)} {f(sy)} 0) (unit 1)')
        lines.append("    (exclude_from_sim no) (in_bom yes) (on_board yes) (dnp no)")
        lines.append(f'    (uuid "{sym_uuid}")')
        lines.append(f'    (property "Reference" "{ref}" (at {f(sx + rx)} {f(sy - ry)} 0) {fx})')
        lines.append(f'    (property "Value" "{value}" (at {f(sx + vx)} {f(sy - vy)} 0) {fx})')
        lines.append(f'    (property "Footprint" "{footprint}" (at {f(sx)} {f(sy)} 0) {fxh})')
        lines.append(f'    (property "Datasheet" "~" (at {f(sx)} {f(sy)} 0) {fxh})')
        for num in s["pins"]:
            lines.append(f'    (pin "{num}" (uuid "{uid(f"pin-{ref}-{num}")}"))')
        lines.append("    (instances")
        lines.append(f'      (project "{NAME}"')
        lines.append(f'        (path "/{root}" (reference "{ref}") (unit 1))')
        lines.append("      )")
        lines.append("    )")
        lines.append("  )")

        # A short wire and a net label on every pin that is connected.
        for num, (pname, px, py, ang, ptype) in s["pins"].items():
            net = PIN_NETS[ref].get(num)
            if net is None:
                continue
            ex, ey = sx + px, sy - py
            dx, dy = OUTWARD[ang]
            lx, ly = ex + dx * 5.08, ey + dy * 5.08
            lines.append(
                f"  (wire (pts (xy {f(ex)} {f(ey)}) (xy {f(lx)} {f(ly)})) "
                f'(stroke (width 0) (type default)) (uuid "{uid(f"wire-{ref}-{num}")}"))'
            )
            just = " (justify right)" if LABEL_ANGLE[ang] in (180, 270) else ""
            lines.append(
                f'  (label "{net}" (at {f(lx)} {f(ly)} {LABEL_ANGLE[ang]}) '
                f'(effects (font (size 1.27 1.27)){just}) (uuid "{uid(f"label-{ref}-{num}")}"))'
            )

    note = (
        "Generated by hardware/gen_kicad.py. Q1 off by default (R1 pulls the gate to VBUS); "
        "firmware drives GP3 low to power the receiver. Never drive GP3 or GP2 high."
    )
    lines.append(
        f'  (text "{note}" (exclude_from_sim no) (at 50.8 30.48 0) '
        f'(effects (font (size 1.27 1.27)) (justify left)) (uuid "{uid("note")}"))'
    )
    lines.append("  (sheet_instances")
    lines.append('    (path "/" (page "1"))')
    lines.append("  )")
    lines.append(")")
    return "\n".join(lines) + "\n"


# ── PCB ───────────────────────────────────────────────────────────────────────

NET_ID = {n: i + 1 for i, n in enumerate(NETS)}

# ref -> (x, y, rotation) in board mm
BOARD_PLACE = {
    "U1": (26.0, 36.0, 0),
    "J1": (3.0, 12.0, 0),
    "R2": (9.5, 11.87, 0),
    "R3": (9.5, 22.16, 0),
    "R1": (14.0, 29.0, 90),
    "Q1": (11.0, 32.0, 0),
    "C1": (5.0, 32.0, 0),
}

OUTLINE = [(0, 8), (15, 8), (15, 10.5), (38, 10.5), (38, 64), (0, 64)]


def pad(ref: str, num: str, shape: str, x: float, y: float, rot: float, w: float, h: float,
        drill: float | None = None) -> str:
    net = PIN_NETS.get(ref, {}).get(num)
    net_s = f' (net {NET_ID[net]} "{net}")' if net else ""
    at = f"(at {f(x)} {f(y)}" + (f" {f(rot)})" if rot else ")")
    puid = uid(f"pcbpad-{ref}-{num}")
    if drill is not None:
        return (
            f'      (pad "{num}" thru_hole {shape} {at} (size {f(w)} {f(h)}) (drill {f(drill)}) '
            f'(layers "*.Cu" "*.Mask"){net_s} (uuid "{puid}"))'
        )
    extra = " (roundrect_rratio 0.25)" if shape == "roundrect" else ""
    return (
        f'      (pad "{num}" smd {shape} {at} (size {f(w)} {f(h)}) '
        f'(layers "F.Cu" "F.Paste" "F.Mask"){extra}{net_s} (uuid "{puid}"))'
    )


def footprint(ref: str) -> str:
    lib_id, value, fp = PARTS[ref]
    x, y, rot = BOARD_PLACE[ref]
    at = f"(at {f(x)} {f(y)}" + (f" {f(rot)})" if rot else ")")
    fx = "(effects (font (size 1 1) (thickness 0.15)))"
    pads: list[str] = []
    court = (-1.0, -1.0, 1.0, 1.0)
    silk_rect: tuple[float, float, float, float] | None = None

    if fp == "ELRS:R_0603":
        pads = [
            pad(ref, "1", "roundrect", -0.825, 0, rot, 0.8, 0.95),
            pad(ref, "2", "roundrect", 0.825, 0, rot, 0.8, 0.95),
        ]
        court = (-1.5, -0.8, 1.5, 0.8)
    elif fp == "ELRS:SOT-23":
        pads = [
            pad(ref, "1", "roundrect", -1.0, 0.95, rot, 0.9, 0.8),
            pad(ref, "2", "roundrect", 1.0, 0.95, rot, 0.9, 0.8),
            pad(ref, "3", "roundrect", 0.0, -0.95, rot, 0.9, 0.8),
        ]
        court = (-1.8, -1.6, 1.8, 1.6)
    elif fp == "ELRS:CP_Radial_D6.3_P2.5":
        pads = [
            pad(ref, "1", "rect", -1.25, 0, rot, 1.6, 1.6, 0.8),
            pad(ref, "2", "circle", 1.25, 0, rot, 1.6, 1.6, 0.8),
        ]
        court = (-3.4, -3.4, 3.4, 3.4)
        silk_rect = (-3.15, -3.15, 3.15, 3.15)
    elif fp == "ELRS:PinHeader_1x05_P2.54":
        pads = [
            pad(ref, str(n + 1), "rect" if n == 0 else "circle", 0, n * 2.54, rot, 1.7, 1.7, 1.0)
            for n in range(5)
        ]
        court = (-1.5, -1.5, 1.5, 11.7)
        silk_rect = (-1.3, -1.3, 1.3, 11.46)
    elif fp == "ELRS:Pico2_THT":
        # 2x40 pitch: left column pins 1..20 top to bottom, right column 21..40 bottom to top.
        for n in range(1, 41):
            if n <= 20:
                px, py = -8.89, -24.13 + (n - 1) * 2.54
            else:
                px, py = 8.89, 24.13 - (n - 21) * 2.54
            pads.append(pad(ref, str(n), "rect" if n == 1 else "circle", px, py, rot, 1.7, 1.7, 1.0))
        court = (-10.5, -25.5, 10.5, 25.5)
        silk_rect = (-10.5, -25.5, 10.5, 25.5)

    attr = "smd" if fp in ("ELRS:R_0603", "ELRS:SOT-23") else "through_hole"
    lines = [
        f'  (footprint "{fp}" (layer "F.Cu") (uuid "{uid(f"fp-{ref}")}") {at}',
        f"    (attr {attr})",
        f'    (property "Reference" "{ref}" (at 0 {f(court[1] - 1.0)} {f(rot)}) (layer "F.SilkS") '
        f'(uuid "{uid(f"fpref-{ref}")}") {fx})',
        f'    (property "Value" "{value}" (at 0 {f(court[3] + 1.0)} {f(rot)}) (layer "F.Fab") '
        f'(uuid "{uid(f"fpval-{ref}")}") {fx})',
    ]
    if silk_rect:
        x1, y1, x2, y2 = silk_rect
        lines.append(
            f'    (fp_rect (start {f(x1)} {f(y1)}) (end {f(x2)} {f(y2)}) '
            f'(stroke (width 0.12) (type default)) (fill none) (layer "F.SilkS") '
            f'(uuid "{uid(f"fpsilk-{ref}")}"))'
        )
    x1, y1, x2, y2 = court
    lines.append(
        f'    (fp_rect (start {f(x1)} {f(y1)}) (end {f(x2)} {f(y2)}) '
        f'(stroke (width 0.05) (type default)) (fill none) (layer "F.CrtYd") '
        f'(uuid "{uid(f"fpcourt-{ref}")}"))'
    )
    lines.extend(pads)
    lines.append("  )")
    return "\n".join(lines)


def pcb() -> str:
    layers = [
        (0, "F.Cu", "signal", None), (31, "B.Cu", "signal", None),
        (32, "B.Adhes", "user", "B.Adhesive"), (33, "F.Adhes", "user", "F.Adhesive"),
        (34, "B.Paste", "user", None), (35, "F.Paste", "user", None),
        (36, "B.SilkS", "user", "B.Silkscreen"), (37, "F.SilkS", "user", "F.Silkscreen"),
        (38, "B.Mask", "user", None), (39, "F.Mask", "user", None),
        (40, "Dwgs.User", "user", "User.Drawings"), (41, "Cmts.User", "user", "User.Comments"),
        (42, "Eco1.User", "user", "User.Eco1"), (43, "Eco2.User", "user", "User.Eco2"),
        (44, "Edge.Cuts", "user", None), (45, "Margin", "user", None),
        (46, "B.CrtYd", "user", "B.Courtyard"), (47, "F.CrtYd", "user", "F.Courtyard"),
        (48, "B.Fab", "user", None), (49, "F.Fab", "user", None),
    ]
    lines = [
        "(kicad_pcb",
        "  (version 20240108)",
        '  (generator "gen_kicad.py")',
        '  (generator_version "1.0")',
        "  (general (thickness 1.6) (legacy_teardrops no))",
        '  (paper "A4")',
        "  (layers",
    ]
    for num, name, kind, alias in layers:
        lines.append(f'    ({num} "{name}" {kind}' + (f' "{alias}")' if alias else ")"))
    lines.append("  )")
    lines.append("  (setup (pad_to_mask_clearance 0) (pcbplotparams (layerselection 0x00010fc_ffffffff)))")
    lines.append('  (net 0 "")')
    for name, i in NET_ID.items():
        lines.append(f'  (net {i} "{name}")')
    for ref in PARTS:
        lines.append(footprint(ref))
    n = len(OUTLINE)
    for i in range(n):
        (x1, y1), (x2, y2) = OUTLINE[i], OUTLINE[(i + 1) % n]
        lines.append(
            f"  (gr_line (start {f(x1)} {f(y1)}) (end {f(x2)} {f(y2)}) "
            f'(stroke (width 0.1) (type default)) (layer "Edge.Cuts") (uuid "{uid(f"edge-{i}")}"))'
        )
    lines.append(")")
    return "\n".join(lines) + "\n"


def project() -> str:
    return json.dumps({"meta": {"filename": f"{NAME}.kicad_pro", "version": 1}}, indent=2) + "\n"


def check_netlist() -> None:
    """Every pin used in PIN_NETS must exist on its symbol/footprint, and every net needs 2+ pins."""
    counts: dict[str, int] = {}
    for ref, pins in PIN_NETS.items():
        lib_id = PARTS[ref][0]
        for num, net in pins.items():
            assert num in SYMBOLS[lib_id]["pins"], f"{ref} pin {num} not on {lib_id}"
            assert net in NETS, f"unknown net {net}"
            counts[net] = counts.get(net, 0) + 1
    for net in NETS:
        assert counts.get(net, 0) >= 2, f"net {net} has fewer than two pins"


if __name__ == "__main__":
    check_netlist()
    (OUT / f"{NAME}.kicad_sch").write_text(schematic())
    (OUT / f"{NAME}.kicad_pcb").write_text(pcb())
    (OUT / f"{NAME}.kicad_pro").write_text(project())
    print(f"wrote {NAME}.kicad_sch/.kicad_pcb/.kicad_pro in {OUT}")
