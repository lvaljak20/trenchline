"""The StG 44: the first assault rifle, of pressed steel, with a curved magazine and tall sights."""

from .parts import *

TOP = 2.35
PARTS = {
    "body": stock("wood_red", 8.6, from_z=(8.6, -0.40, 0.56, 0.86), plate_material="blued")
    # Upper and lower receiver, with their pressed ribs
    + plate("blued", [(-1.6, -0.45), (8.6, -0.45), (8.9, 0.0), (8.6, 0.72), (6.0, 1.18), (-1.6, 1.18)], 0.52)
    + [f for s in (-1, 1) for y in (0.05, 0.78) for f in block("blued", (s * 0.52, y, 0.8), (s * 0.56, y + 0.14, 7.6))]
    + plate("blued", [(-1.0, -0.4), (8.4, -0.4), (8.2, -1.30), (2.2, -1.30), (2.0, -2.0), (-0.5, -2.0), (-1.0, -1.2)], 0.44)
    + block("bore", (0.44, 0.24, 0.2), (0.532, 0.66, 2.3))
    + block("bore", (-0.532, 0.36, 2.6), (-0.44, 0.60, 6.4))
    # Handguard, barrel, and the gas tube above it
    + loft("blued", [(-6.9, 0.22, 0.46, 0.70), (-6.7, 0.22, 0.54, 0.84), (-1.6, 0.26, 0.56, 0.88)])
    + dots(-6.2, -2.2, 1.0, 0.6, 0.575, 0.55, 0.10)
    + barrel(-12.0, r0=0.27)
    + tube("blued", 0.25, -9.9, -6.6, y=0.95)
    + tube("steel", 0.14, -10.6, -9.8, y=0.95)
    + mid("blued", 0.34, -0.36, 1.30, -10.0, -8.9)
    + handle("wood_dark", 6.3, -1.2, -4.2, half=0.42, lean=1.25, wide=1.3)
    + guard(3.4, 6.6, -1.25, -2.5)
    + [f for s in (-1, 1) for f in plate("blued", [(-10.0, 1.1), (-8.9, 1.1), (-9.1, TOP + 0.2), (-9.8, TOP + 0.2)], 0.05, x=s * 0.36)]
    + blade(-9.5, top=TOP, base=1.2)
    + irons(-9.5, 0.4, top=TOP, base=1.1, leaf=1.4)[len(blade(-9.5, top=TOP, base=1.1)):],
    "bolt": sweep("steel", [(-0.45, 0.48, 3.0), (-0.95, 0.48, 3.0), (-1.35, 0.50, 2.95)], 0.15) + ball("steel", 0.21, (-1.4, 0.50, 2.95)),
    "magazine": curved("blued", -0.35, 1.75, -1.4, -7.4, 0.34, bend=-1.6, parts=7)
    + ribs("blued", -0.35, 1.75, -2.6, -7.2, 0.34, bend=-1.5)
    + mid("steel", 0.39, -7.54, -7.38, -2.05, 0.25),
}
GEOMETRY = RIFLE | {
    "well": (-1.35, 0.15),
    "sight_line": TOP,
    "muzzle": (0.0, 0.0, -12.0),
    "knob": (-1.4, 0.5, 2.95),
    "grip": (0.12, -2.4, 7.6),
    "fore": (-0.1, -0.95, -4.2),
    "travel": 3.0,
    "lift": 0.0,
    "hip": (0.19, -0.21, -0.45),
    "feed": "magazine",
    "load_at": (-0.2, -5.6, 0.0),
    "load_dir": (0.0, -1.0, -0.35),
    "rack_left": True,
    "rail": (1.16, 3.6),
    "port": (0.52, 0.45, 1.2),
}
DISPLAY = LONG
