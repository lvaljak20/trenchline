"""The Type 100: the Japanese submachine gun, with a curved magazine at its left side."""

from .parts import *

HOLES = [f for t in range(4) for f in turned(dots(-9.4, -2.2, 1.05, 0.55, 0.532, 0.0, 0.14), "z", 90 * t + 45)]
PARTS = {
    "body": stock("wood", -2.6, grip=True, slim=0.95) + lathe("blued", [(-10.4, 0.40), (-10.2, 0.53), (-1.8, 0.53), (-1.6, 0.62), (7.4, 0.62), (7.6, 0.48), (7.9, 0.48)], sides=8) + HOLES
    + barrel(-11.8, back=-10.2, r0=0.27, r1=0.28) + tube("blued", 0.20, -10.6, -2.4, y=-0.82) + band(-10.4, y0=-1.06, y1=0.56, half=0.34, length=0.5)
    + block("blued", (-1.35, -0.42, -0.2), (-0.45, 0.42, 1.7)) + block("bore", (0.35, 0.0, -0.1), (0.628, 0.36, 1.6)) + block("bore", (0.35, 0.14, 1.9), (0.628, 0.28, 5.6)) + trigger(6.7, top=-1.45)
    + band(-2.6, y0=-1.18, y1=0.60, half=0.78, length=0.4) + irons(-9.8, 3.4, base=0.5, leaf=1.8),
    "bolt": sweep("steel", [(0.5, 0.21, 2.3), (0.9, 0.21, 2.3), (1.25, 0.21, 2.25)], 0.14) + ball("steel", 0.20, (1.3, 0.21, 2.25)),
    # It bends forward as it goes out to the left
    "magazine": turned(moved(curved("blued", 0.1, 1.4, 1.1, 6.0, 0.30, bend=-1.1) + ribs("blued", 0.1, 1.4, 1.6, 5.6, 0.30, bend=-1.1), (0, 0, 0)), "z", 90),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -11.8), "knob": (1.3, 0.21, 2.25), "fore": (-0.1, -1.35, -1.6), "travel": 3.0, "lift": 0.0, "feed": "magazine", "load_at": (-4.6, -0.2, 0.4), "load_dir": (-1.0, -0.2, 0.0),
    "rail": (0.60, 1.4), "lug": -1.05, "port": (0.6, 0.2, 0.7), "well": (-1.25, 0.2), "under": (-1.0, -5.0),
}
DISPLAY = LONG
