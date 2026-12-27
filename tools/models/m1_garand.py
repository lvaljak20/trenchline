"""The M1 Garand: the American rifle that loads itself. Its clip of eight goes in with the rounds and
springs out after the last."""

from .parts import *

CLIP = [f for i in range(8) for f in cartridge(0.18 if i % 2 else -0.18, 0.36 * (i // 2) + 0.18 * (i % 2) + 0.17)]
CLIP += plate("steel", [(4.0, -0.05), (4.95, -0.05), (4.95, 1.75), (4.0, 1.55)], 0.40)
PARTS = {
    "body": stock("wood", -4.6, grip=True, plate_material="blued")
    + handguard("wood", -9.8, -5.0, half=0.66, y=-0.10, h=0.68)
    + handguard("wood", -4.6, 0.6, half=0.68, y=0.10, h=0.60)
    + band(-5.05, y0=-1.0, y1=0.74, half=0.76, length=0.45)
    + loop("blued", (0, -0.95, -4.85), 0.32, 0.26)
    + barrel(-15.4, r0=0.29)
    # The gas cylinder below the muzzle, with its lock and the stacking hook
    + tube("blued", 0.30, -14.3, -9.8, y=-0.72)
    + lathe("steel", [(-14.6, 0.24), (-14.5, 0.32), (-14.1, 0.32)], y=-0.72)
    + [f for z in (-14.0, -10.2) for f in mid("blued", 0.36, -1.0, 0.36, z, z + 0.45)]
    + sweep("blued", [(0, -1.0, -11.6), (0, -1.45, -11.8), (0, -1.5, -12.5)], 0.08)
    + loft("blued", [(0.55, 0.08, 0.70, 0.62), (2.2, 0.08, 0.72, 0.64), (2.3, -0.30, 0.74, 0.40), (6.0, -0.30, 0.74, 0.40), (6.1, 0.10, 0.72, 0.56), (7.6, 0.02, 0.66, 0.60), (8.3, -0.45, 0.50, 0.40)])
    + mid("bore", 0.48, 0.02, 0.12, 2.5, 5.9)
    + blade(-13.8, base=0.3, ears=True)
    + aperture(7.0, 0.5)
    # The knobs that set the rear sight
    + across("blued", 0.26, -0.86, -0.44, 0.92, 6.9)
    + across("blued", 0.26, 0.44, 0.86, 0.92, 6.9)
    + trigger(6.6, top=-1.5),
    "bolt": lathe("steel", [(2.5, 0.34), (2.6, 0.38), (6.0, 0.38)], y=0.22)
    + block("steel", (0.62, -0.05, -0.9), (0.88, 0.34, 3.4))
    + block("steel", (0.30, 0.16, 2.7), (0.88, 0.52, 3.3))
    + sweep("steel", [(0.80, 0.25, 3.2), (1.15, 0.30, 3.25), (1.30, 0.34, 3.05)], 0.14),
    "clip": CLIP,
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -15.4),
    "knob": (1.25, 0.32, 3.15),
    "fore": (-0.1, -1.30, -2.8),
    "travel": 3.0,
    "lift": 0.0,
    "rail": (0.72, 1.2),
    "lug": -1.05,
    "throws": (52.0, 58.0, -18.0),
}
DISPLAY = LONG
