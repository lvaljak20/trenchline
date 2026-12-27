"""The M1 Carbine: small, light American carbine for those who could not carry a Garand."""

from .parts import *

PARTS = {
    "body": stock("wood", -5.6, slim=0.88, plate_material="blued")
    + handguard("wood", -5.4, 0.4, half=0.56, y=0.10, h=0.48)
    + band(-5.7, y0=-0.98, y1=0.62, half=0.68, length=0.4)
    + loop("blued", (0, -0.95, -5.5), 0.30, 0.24)
    + barrel(-11.4, r0=0.25, r1=0.38)
    + loft("blued", [(0.4, 0.02, 0.60, 0.54), (6.6, 0.02, 0.62, 0.54), (7.5, -0.25, 0.46, 0.44)])
    + block("bore", (0.40, 0.20, 2.0), (0.632, 0.50, 4.4))
    + trigger(6.2, top=-1.45)
    # The magazine's catch, and the oiler that holds the sling in the butt
    + mid("blued", 0.44, -1.62, -1.2, 1.5, 4.0)
    + across("steel", 0.20, -0.80, 0.80, -2.5, 13.4)
    + blade(-10.5, base=0.25, ears=True)
    + aperture(6.7, 0.45),
    "bolt": block("steel", (0.56, -0.12, -1.4), (0.78, 0.18, 2.4))
    + block("steel", (0.40, 0.22, 2.1), (0.70, 0.48, 3.4))
    + sweep("steel", [(0.70, 0.18, 2.4), (1.05, 0.22, 2.5), (1.25, 0.24, 2.35)], 0.13),
    "magazine": curved("blued", 1.75, 3.55, -1.0, -4.0, 0.34, lean=-0.10)
    + ribs("blued", 1.75, 3.55, -1.7, -3.9, 0.34, lean=-0.08)
    + mid("steel", 0.38, -4.12, -3.98, 1.6, 3.5),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -11.4),
    "knob": (1.2, 0.24, 2.4),
    "fore": (-0.1, -1.20, -2.6),
    "travel": 2.4,
    "lift": 0.0,
    "feed": "magazine",
    "load_at": (-0.1, -3.4, 2.6),
    "load_dir": (0.0, -1.0, 0.0),
    "rail": (0.58, 1.4),
    "lug": -0.65,
}
DISPLAY = LONG
