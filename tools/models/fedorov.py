"""The Fedorov Avtomat of 1916: an automatic rifle before its time, with a grip in front."""

from .parts import *

PARTS = {
    "body": stock("wood_light", -4.0, grip=True) + barrel(-12.6, r0=0.28, r1=0.42) + loft("blued", [(-9.4, -0.30, 0.42, 0.30), (-9.2, -0.30, 0.54, 0.46), (-4.0, -0.30, 0.56, 0.50)])
    + [f for s in (-1, 1) for z in np.arange(-8.8, -4.4, 0.9) for f in block("bore", (s * 0.50, -0.36, z), (s * 0.565, -0.12, z + 0.55))]
    + handle("wood_light", -4.6, -0.7, -3.5, half=0.42, lean=0.3, wide=1.2) + band(-4.4, y0=-1.12, y1=0.52, half=0.80, length=0.4)
    + loft("blued", [(-0.8, 0.0, 0.62, 0.56), (-0.6, 0.0, 0.70, 0.64), (1.6, 0.0, 0.70, 0.64), (1.7, -0.3, 0.72, 0.40), (5.4, -0.3, 0.72, 0.40), (5.5, 0.0, 0.70, 0.62), (7.8, -0.05, 0.62, 0.56), (8.5, -0.5, 0.42, 0.36)])
    + plate("blued", [(1.2, -1.2), (4.6, -1.3), (4.6, -1.75), (1.2, -1.75)], 0.46) + trigger(6.8, top=-1.5) + irons(-11.8, -0.4, base=0.3),
    "bolt": lathe("steel", [(1.8, 0.30), (1.9, 0.36), (5.3, 0.36)], y=0.2) + sweep("steel", [(0.3, 0.3, 4.6), (0.95, 0.3, 4.6), (1.35, 0.3, 4.55)], 0.15) + ball("steel", 0.22, (1.4, 0.3, 4.55)),
    "magazine": curved("blued", 1.4, 4.3, -1.2, -5.4, 0.36, bend=-0.9) + ribs("blued", 1.4, 4.3, -1.9, -5.0, 0.36, bend=-0.9),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -12.6), "knob": (1.4, 0.3, 4.55), "fore": (-0.1, -2.1, -4.0), "travel": 2.6, "lift": 0.0, "feed": "magazine", "load_at": (-0.2, -4.2, 2.6), "load_dir": (0.0, -1.0, 0.0),
    "rail": (0.64, 6.4), "lug": -0.6, "port": (0.2, 0.6, 3.0), "under": (-0.78, -6.6), "well": (-1.6, 1.3),
}
DISPLAY = LONG
