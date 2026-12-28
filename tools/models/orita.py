"""The Orița M1941: the Romanian submachine gun, a short tube in a rifle's stock."""

from .parts import *

PARTS = {
    "body": stock("wood_light", -1.4, slim=0.96, plate_material="blued") + lathe("blued", [(-1.6, 0.46), (-1.4, 0.62), (7.2, 0.62), (7.4, 0.50), (8.0, 0.50), (8.1, 0.38)], sides=8) + barrel(-9.8, back=-1.3, r0=0.28, r1=0.42)
    + block("blued", (-0.46, -2.0, -0.7), (0.46, -0.9, 1.6)) + block("bore", (0.35, 0.08, -0.2), (0.628, 0.42, 1.6)) + block("bore", (-0.628, 0.14, 2.0), (-0.35, 0.28, 6.0)) + trigger(6.4, top=-1.5) + across("steel", 0.16, -0.72, 0.72, -0.9, 5.2)
    + band(-1.8, y0=-1.16, y1=0.62, half=0.76, length=0.5) + irons(-9.0, 1.8, base=0.45, leaf=2.4),
    "bolt": sweep("steel", [(-0.45, 0.21, 2.4), (-0.9, 0.21, 2.4), (-1.25, 0.21, 2.35)], 0.15) + ball("steel", 0.20, (-1.3, 0.21, 2.35)),
    "magazine": plate("blued", [(-0.3, -1.6), (1.2, -1.6), (1.2, -7.0), (-0.3, -7.0)], 0.31) + ribs("blued", -0.3, 1.2, -2.4, -6.8, 0.31) + mid("steel", 0.36, -7.12, -6.96, -0.38, 1.28),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -9.8), "knob": (-1.3, 0.21, 2.35), "fore": (-0.1, -1.9, 0.2), "travel": 3.0, "lift": 0.0, "feed": "magazine", "rack_left": True, "load_at": (-0.2, -5.0, 0.4), "load_dir": (0.0, -1.0, 0.0), "rail": (0.60, 4.0), "lug": -0.45,
    "well": (-1.5, -0.3), "port": (0.55, 0.3, 0.8), "under": (-0.42, -4.6),
}
DISPLAY = LONG
