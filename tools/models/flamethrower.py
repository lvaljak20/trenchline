"""The M2 flamethrower's wand: two grips on a pipe, the igniter in front and the hose to the tank."""

from .parts import *

TOP = 1.25
PARTS = {
    "body": tube("olive_steel", 0.36, -12.0, 8.6) + lathe("steel", [(-16.6, 0.5), (-16.2, 0.72), (-12.4, 0.72), (-12.0, 0.45)], cap=(True, True)) + tube("bore", 0.34, -16.64, -16.5)
    + [f for t in range(6) for f in turned(block("bore", (0.66, -0.12, -15.6), (0.75, 0.12, -13.2)), "z", 60 * t)] + tube("steel", 0.13, -12.6, -5.0, y=-0.62)
    + block("olive_steel", (-0.6, -0.75, -5.4), (0.6, 0.6, -3.2)) + block("olive_steel", (-0.55, -0.7, 5.0), (0.55, 0.7, 8.2))
    + block("black", (-0.4, -3.6, -4.9), (0.4, -0.7, -3.7)) + block("black", (-0.4, -3.6, 5.7), (0.4, -0.7, 6.9))
    + sweep("steel", [(0, -0.8, 5.2), (0, -3.2, 4.7), (0, -3.6, 5.8)], 0.13)
    + sweep("black", [(0, 0, 8.4), (0.1, -0.4, 10.4), (0.6, -2.4, 12.4), (1.6, -6.0, 13.4), (3.4, -9.6, 13.6)], 0.42)
    + lathe("brass", [(8.2, 0.52), (9.0, 0.52)]) + block("blued", (-0.07, 0.6, -4.6), (0.07, TOP, -4.4)) + [f for q in (-0.36, 0.2) for f in block("blued", (q, 0.7, 5.6), (q + 0.16, TOP + 0.05, 5.8))],
    "bolt": block("steel", (-0.13, -2.6, 5.0), (0.13, -1.0, 5.35)),
    "clip": block("olive_steel", (-1.2, -6.6, 8.6), (1.2, -3.2, 10.4)) + block("red", (-1.25, -5.4, 8.5), (1.25, -4.7, 10.5)) + block("steel", (-0.35, -3.2, 9.0), (0.35, -2.6, 9.8)),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -16.6),
    "sight_line": TOP,
    "grip": (0.15, -2.4, 6.3),
    "fore": (-0.1, -2.4, -4.3),
    "travel": 0.4,
    "lift": 0.0,
    "feed": "gate",
    "load_at": (-0.6, -4.0, 8.0),
    "load_dir": (-0.7, -0.8, 0.0),
    "hip": (0.21, -0.20, -0.50),
}
DISPLAY = LONG
