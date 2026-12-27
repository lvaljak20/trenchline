"""The Tokarev SVT-40: the Soviet rifle that loads itself, with a vented metal handguard and a brake
on its muzzle."""

from .parts import *

PARTS = {
    "body": stock("wood_light", -5.4, grip=True, slim=0.94, plate_material="blued")
    + handguard("wood_light", -5.2, 0.4, half=0.60, y=0.24, h=0.58)
    # The metal sleeve ahead of the wood, with its slots
    + loft("blued", [(-9.8, 0.05, 0.50, 0.58), (-9.6, 0.05, 0.56, 0.66), (-5.5, 0.05, 0.60, 0.72)])
    + dots(-9.3, -5.8, 0.85, 0.5, 0.60, 0.32, 0.12)
    + dots(-9.3, -5.8, 0.85, 0.5, 0.60, -0.28, 0.12)
    + band(-5.6, y0=-1.1, y1=0.84, half=0.74, length=0.45)
    + loop("blued", (-0.0, -1.05, -5.4), 0.32, 0.26)
    + barrel(-16.6, r0=0.28)
    # Gas block, and the brake with its cuts
    + mid("blued", 0.34, -0.35, 0.92, -12.6, -9.8)
    + lathe("steel", [(-19.0, 0.28), (-18.9, 0.40), (-16.6, 0.40), (-16.4, 0.30)])
    + [f for z in np.arange(-18.5, -16.9, 0.42) for f in block("bore", (-0.46, 0.05, z), (0.46, 0.25, z + 0.20))]
    + tube("bore", 0.13, -19.02, -18.9)
    + tube("steel", 0.09, -15.0, -9.8, y=-0.62)
    + loft("blued", [(0.4, 0.10, 0.62, 0.58), (6.8, 0.10, 0.64, 0.58), (7.8, -0.25, 0.48, 0.44)])
    + block("bore", (0.42, 0.24, 2.0), (0.652, 0.56, 4.8))
    + trigger(6.6, top=-1.5)
    + irons(-12.0, -0.7, base=0.6, ears=True, leaf=1.8),
    "bolt": block("steel", (0.30, 0.20, 2.0), (0.665, 0.52, 4.6))
    + sweep("steel", [(0.62, 0.36, 2.6), (1.05, 0.38, 2.6), (1.45, 0.40, 2.55)], 0.13),
    "magazine": curved("blued", 1.6, 4.2, -1.0, -4.0, 0.36, bend=-0.45)
    + ribs("blued", 1.6, 4.2, -1.8, -3.9, 0.36, bend=-0.40)
    + mid("steel", 0.40, -4.12, -3.96, 1.05, 3.85),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -19.0),
    "knob": (1.4, 0.40, 2.55),
    "fore": (-0.1, -1.25, -3.2),
    "travel": 3.0,
    "lift": 0.0,
    "feed": "magazine",
    "load_at": (-0.1, -3.4, 2.7),
    "load_dir": (0.0, -1.0, -0.1),
    "rail": (0.68, 2.6),
    "lug": -0.70,
}
DISPLAY = LONG
