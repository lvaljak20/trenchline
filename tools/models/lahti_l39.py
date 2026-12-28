"""The Lahti L-39: the Finnish 'Elephant Gun', a 20 mm cannon with a stock, on skis in the snow."""

from .parts import *

TOP, SIDE = 2.4, -1.1
aside = lambda faces: moved(faces, (SIDE, 0, 0))
PARTS = {
    "body": barrel(-26.6, back=-1.4, r0=0.42, r1=0.60) + lathe("steel", [(-30.2, 0.48), (-30.1, 0.68), (-26.6, 0.68), (-26.4, 0.48)], sides=8) + [f for z in np.arange(-29.7, -26.9, 0.62) for f in across("bore", 0.16, -0.70, 0.70, 0.0, z)] + tube("bore", 0.26, -30.22, -30.1)
    + lathe("wood_light", [(-13.6, 0.72), (-13.4, 0.92), (-2.0, 0.98), (-1.8, 0.80)]) + [f for z in (-12.6, -7.8, -3.0) for f in lathe("blued", [(z, 0.94), (z + 0.05, 1.04), (z + 0.45, 1.04), (z + 0.5, 0.94)])] + dots(-11.6, -3.6, 1.2, 0.6, 0.93, 0.0, 0.14)
    + loft("blued", [(-1.8, -0.20, 0.80, 0.98), (-1.4, -0.20, 0.96, 1.16), (9.0, -0.20, 0.96, 1.16), (9.8, -0.30, 0.80, 0.94)]) + mid("blued", 0.66, 0.8, 1.35, 0.6, 4.8) + [f for z in (-0.6, 5.6, 8.4) for y in (-1.0, 0.6) for f in across("steel", 0.12, -1.0, 1.0, y, z)]
    + across("steel", 0.62, 0.90, 1.12, -0.4, 6.2) + handle("grip", 8.6, -1.2, -4.8, half=0.48, lean=1.0, wide=1.4) + guard(5.8, 8.9, -1.3, -2.8)
    + loft("wood_light", [(9.6, -0.4, 0.60, 0.66), (13.4, -0.7, 0.66, 0.90), (15.2, -0.9, 0.76, 1.5)]) + loft("leather", [(15.2, -0.9, 0.80, 1.7), (16.6, -0.9, 0.74, 1.6)])
    # Two legs with a small ski each
    + lathe("blued", [(-10.8, 1.06), (-9.8, 1.06)], sides=8) + [f for s in (-1, 1) for f in sweep("blued", [(s * 0.7, -0.8, -10.3), (s * 1.6, -3.8, -10.3)], 0.22)] + [f for s in (-1, 1) for f in sweep("wood_light", [(s * 1.6, -3.5, -14.0), (s * 1.6, -4.0, -13.0), (s * 1.6, -4.0, -8.0)], 0.20, flat=2.6)]
    + block("blued", (SIDE - 0.1, 0.3, -13.4), (0.0, 0.52, -12.7)) + aside(blade(-13.0, top=TOP, base=0.3)) + block("blued", (SIDE - 0.2, 0.5, 6.4), (-0.4, 0.8, 7.4)) + aside(aperture(6.9, 0.7, top=TOP)),
    "bolt": sweep("steel", [(1.05, -0.4, 6.2), (1.3, 0.3, 5.7), (1.35, 0.8, 5.3)], 0.17) + sweep("steel", [(1.3, 0.8, 5.3), (2.0, 0.8, 5.3)], 0.22),
    "magazine": curved("blued", 0.9, 4.5, 1.2, 5.0, 0.52, bend=-0.6) + ribs("blued", 0.9, 4.5, 1.8, 4.6, 0.52, bend=-0.6),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -30.2), "knob": (1.9, 0.8, 5.3), "grip": (0.12, -3.0, 9.8), "fore": (-0.1, -1.2, -4.0), "travel": 2.2, "lift": 0.0, "hip": (0.24, -0.27, -0.38), "feed": "magazine",
    "load_at": (-0.5, 4.2, 2.6), "load_dir": (-0.25, 1.0, 0.0), "rail": (0.96, 6.6), "port": (0.0, -1.4, 3.4), "throws": (4.0, -40.0, 6.0), "butt": (-0.9, 16.6),
}
DISPLAY = LONG
