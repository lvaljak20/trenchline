"""The Gewehr 43: the German rifle that loads itself, roughly made, with gas works above its barrel."""

from .parts import *

PARTS = {
    "body": stock("wood_light", -9.0, grip=True, plate_material="blued")
    + loft("grip", [(-8.9, 0.36, 0.52, 0.52), (-8.6, 0.38, 0.62, 0.64), (-0.5, 0.36, 0.66, 0.64), (0.4, 0.34, 0.62, 0.60)]) + [f for s in (-1, 1) for y in (0.10, 0.45) for f in block("bore", (s * 0.62, y, -7.6), (s * 0.672, y + 0.14, -1.6))]
    + barrel(-15.6, r0=0.28) + mid("blued", 0.34, -0.32, 0.95, -11.0, -9.4) + tube("steel", 0.17, -9.6, -8.8, y=0.62)
    + band(-9.2, y0=-1.08, y1=0.98, half=0.74, length=0.5) + loop("blued", (0, -1.0, -8.9), 0.32, 0.26)
    + loft("blued", [(0.4, 0.05, 0.66, 0.66), (1.8, 0.05, 0.70, 0.68), (1.9, -0.28, 0.72, 0.42), (5.8, -0.28, 0.72, 0.42), (5.9, 0.0, 0.70, 0.66), (7.8, -0.1, 0.62, 0.56), (8.6, -0.5, 0.46, 0.38)])
    # The rail for a scope at the right
    + block("steel", (0.70, 0.0, 6.0), (0.84, 0.35, 7.6))
    + trigger(6.8, top=-1.5) + irons(-14.6, -0.1, base=0.35, ears=True, leaf=1.8),
    "bolt": loft("steel", [(1.9, 0.30, 0.50, 0.26), (5.7, 0.30, 0.54, 0.30)]) + sweep("steel", [(-0.5, 0.34, 2.5), (-1.0, 0.36, 2.5), (-1.3, 0.38, 2.4)], 0.17),
    "magazine": plate("blued", [(1.4, -1.0), (4.4, -1.0), (4.1, -3.9), (1.5, -3.7)], 0.38) + ribs("blued", 1.4, 4.2, -1.8, -3.6, 0.38) + plate("steel", [(1.42, -3.70), (4.16, -3.88), (4.16, -4.04), (1.42, -3.86)], 0.42),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -15.6), "knob": (-1.3, 0.38, 2.4), "fore": (-0.1, -1.25, -4.0), "travel": 3.0, "lift": 0.0, "feed": "magazine", "load_at": (-0.1, -3.2, 2.8), "load_dir": (0.0, -1.0, 0.0), "rack_left": True,
    "rail": (0.66, 6.6), "lug": -0.75, "port": (0.1, 0.7, 3.4), "throws": (40.0, 70.0, 10.0), "well": (-1.6, 1.4),
}
DISPLAY = LONG
