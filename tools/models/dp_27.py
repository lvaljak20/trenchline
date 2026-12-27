"""The Degtyaryov DP-27: the Soviet light machine gun, with a wide flat pan like a record on a player."""

from .parts import *

TOP = 2.75
flat = lambda shape, y, z: moved(turned(shape, "x", 90), (0, y, z))
PAN = flat(lathe("blued", [(-0.90, 0.90), (-0.84, 1.50), (-0.66, 2.80), (-0.56, 2.98), (-0.12, 2.98), (0.0, 2.80)], sides=16), 0.86, 1.6)
SPOKES = [f for i in range(12) for f in moved(turned(sweep("black", [(1.0, 0.89, 0), (1.5, 0.86, 0), (2.8, 0.67, 0)], 0.05), "y", 30 * i), (0, 0.86, 1.6))]
PARTS = {
    "body": stock("wood_light", 7.4, from_z=(7.4, -0.62, 0.62, 0.74), plate_material="blued")
    + lathe("blued", [(-13.4, 0.52), (-13.2, 0.62), (-2.2, 0.66), (-1.8, 0.60)], sides=8)
    + dots(-12.6, -3.0, 1.7, 1.0, 0.655, 0.10, 0.15)
    + barrel(-18.8, back=-12.0, r0=0.29, r1=0.30)
    + lathe("steel", [(-20.4, 0.52), (-20.3, 0.57), (-18.9, 0.34), (-18.5, 0.34)], cap=(False, True), sides=8)
    + [(m, q, -n) for m, q, n in lathe("bore", [(-20.4, 0.50), (-19.4, 0.30)], cap=(False, True), sides=8)]
    + tube("blued", 0.27, -13.8, -1.4, y=-0.95)
    + mid("blued", 0.34, -1.22, -0.3, -13.9, -13.2)
    + loft("blued", [(-2.0, -0.10, 0.54, 0.92), (7.2, -0.12, 0.56, 0.92), (8.0, -0.5, 0.48, 0.56)])
    + mid("blued", 0.62, 0.6, 0.90, -0.2, 3.4)
    + block("bore", (0.48, -0.30, 1.2), (0.572, 0.05, 6.2))
    + trigger(6.6, top=-1.05)
    + bipod(-12.4, -1.1, 8.0, spread=0.8)
    # Tall sights, to see over the pan
    + blade(-12.6, top=TOP, base=0.5, ears=True)
    + plate("blued", [(5.0, 0.7), (7.0, 0.7), (6.6, TOP - 0.45), (5.8, TOP - 0.45)], 0.24)
    + mid("black", 0.42, TOP - 0.50, TOP - 0.22, 6.0, 6.25)
    + [f for s in (-1, 1) for f in block("black", (s * 0.12, TOP - 0.24, 6.0), (s * 0.42, TOP, 6.25))],
    "bolt": sweep("steel", [(0.50, -0.12, 2.6), (1.0, -0.12, 2.6), (1.45, -0.12, 2.6)], 0.15) + ball("steel", 0.22, (1.5, -0.12, 2.6)),
    "magazine": PAN + SPOKES + flat(tube("steel", 0.42, -1.02, -0.85), 0.86, 1.6),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP,
    "muzzle": (0.0, 0.0, -20.4),
    "knob": (1.5, -0.12, 2.6),
    "grip": (0.15, -1.45, 8.7),
    "fore": (-0.1, -1.25, -1.0),
    "travel": 3.2,
    "lift": 0.0,
    "hip": (0.21, -0.23, -0.42),
    "feed": "magazine",
    "load_at": (-2.7, 1.3, 1.6),
    "load_dir": (-0.35, 1.0, 0.0),
    "rail": (1.40, 5.9),
    "port": (0.0, -1.1, 2.4),
    "throws": (4.0, -46.0, 6.0),
    "pan": 1.6,
}
DISPLAY = LONG
