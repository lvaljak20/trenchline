"""The Tankgewehr of 1918: a Mauser grown to the size of a man, the first gun ever made against tanks."""

from .parts import *

TOP = 1.7
PARTS = {
    "body": [(m, q * np.array([1.22, 1.22, 1.0]), n) for m, q, n in stock("wood_red", -9.4, slim=1.0)] + barrel(-28.4, back=0.9, r0=0.38, r1=0.62) + [(m, q * np.array([1.18, 1.18, 1.0]), n) for m, q, n in receiver("steel", clip=False)]
    + handle("grip", 7.6, -1.6, -4.9, half=0.50, lean=0.9, wide=1.5) + guard(5.0, 8.0, -1.65, -2.9) + sweep("steel", [(0, -1.7, 6.2), (0, -2.1, 6.4), (0, -2.55, 6.1)], [0.13, 0.12, 0.08], flat=1.6)
    + band(-9.6, y0=-1.36, y1=0.62, half=0.94, length=0.7) + band(-5.4, y0=-1.50, y1=0.68, half=1.02, length=0.5) + bipod(-8.4, -1.35, 7.4, spread=1.0)
    + blade(-27.6, top=TOP, base=0.35) + irons(-27.6, -1.8, top=TOP, base=0.6, leaf=3.0)[len(blade(-27.6, top=TOP, base=0.6)):],
    "bolt": [(m, q * np.array([1.2, 1.2, 1.0]), n) for m, q, n in bolt("bent")],
    "round": cartridge(0, 0.24, z=5.2, r=0.26, long=3.0, bullet=1.1, tip="black"),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (0.0, 0.0, -28.4), "knob": (BENT_KNOB[0] * 1.2, BENT_KNOB[1] * 1.2, BENT_KNOB[2]), "grip": (0.15, -3.0, 8.5), "fore": (-0.1, -1.65, -3.6), "travel": 3.4, "hip": (0.21, -0.22, -0.42), "rail": (1.10, 2.0), "butt": (-3.5, 17.9),
}
DISPLAY = LONG
