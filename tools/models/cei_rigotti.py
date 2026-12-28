"""The Cei-Rigotti: an Italian captain's rifle of 1900 that fired one round or all of them."""

from .parts import *

PARTS = {
    "body": stock("wood_light", -8.4, slim=0.92) + handguard("wood_light", -8.2, -1.6, half=0.54, h=0.46) + barrel(-15.4, r0=0.27, r1=0.42) + receiver("steel") + trigger(6.8, top=-1.5)
    + plate("steel", [(1.4, -1.2), (4.8, -1.3), (4.8, -1.7), (1.4, -1.7)], 0.42) + band(-5.6, y0=-1.14, y1=0.60, half=0.76, length=0.4) + band(-8.6, y0=-1.08, y1=0.56, half=0.70, length=0.7)
    + tube("steel", 0.18, -11.6, -8.4, y=-0.52) + mid("steel", 0.32, -0.74, 0.34, -11.8, -11.0) + plate("blued", [(-12.6, -0.8), (-11.8, -0.8), (-11.8, -0.5), (-12.5, -0.52)], 0.14) + irons(-14.6, -0.8),
    # The long rod at its right side goes back and forth with every shot
    "bolt": lathe("steel", [(1.6, 0.30), (1.7, 0.36), (6.4, 0.36), (6.8, 0.26)], y=0.12) + tube("steel", 0.13, -7.6, 5.0, y=0.10, x=0.78) + sweep("steel", [(0.3, 0.1, 5.0), (0.95, 0.1, 5.0), (1.35, 0.0, 4.95)], 0.16) + ball("steel", 0.24, (1.45, 0.0, 4.95)),
    "magazine": curved("steel", 1.6, 4.5, -1.4, -5.6, 0.32, bend=-1.1) + ribs("steel", 1.6, 4.5, -2.0, -5.2, 0.32, bend=-1.1),
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -15.4), "knob": (1.45, 0.0, 4.95), "travel": 2.6, "lift": 0.0, "feed": "magazine", "load_at": (-0.2, -4.4, 2.8), "load_dir": (0.0, -1.0, 0.0), "lug": -0.62, "well": (-1.6, 1.6)}
DISPLAY = LONG
