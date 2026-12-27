"""The M1A1 bazooka: a steel tube over the shoulder, with its sights on the left."""

from .parts import *

LEFT = -2.2
TOP = 1.5
tube_ = hollow("olive_steel", 0.95, 0.72, -23.0, 11.5, depth=2.5)
rings_ = [f for z in (-22.9, -12.0, -3.5, 5.6, 11.0) for f in lathe("black", [(z, 1.06), (z + 0.45, 1.06)])]
wire = [f for z in np.arange(-22.0, -19.6, 0.6) for f in lathe("steel", [(z, 1.03), (z + 0.2, 1.03)])]
front_sight = block("blued", (LEFT - 0.08, 0.2, -21.6), (LEFT + 0.08, TOP, -21.35)) + block("blued", (LEFT - 0.6, 0.0, -21.6), (-0.7, 0.25, -21.35))
rear_sight = block("blued", (LEFT - 0.55, 0.0, 0.6), (-0.7, 0.3, 0.9)) + [f for q in (-0.42, 0.24) for f in block("blued", (LEFT + q, 0.3, 0.6), (LEFT + q + 0.18, TOP + 0.05, 0.8))]
PARTS = {
    "body": tube_ + rings_ + wire + front_sight + rear_sight
    # Two grips of wood, the trigger between, and the block that rests on the shoulder
    + block("wood_dark", (-0.42, -3.6, 4.0), (0.42, -0.9, 5.2)) + block("wood_dark", (-0.42, -3.4, -2.6), (0.42, -0.9, -1.5))
    + block("blued", (-0.2, -1.6, 2.0), (0.2, -0.9, 4.1)) + sweep("blued", [(0, -1.0, 2.0), (0, -2.3, 2.3), (0, -2.4, 3.9)], 0.12)
    + plate("wood", [(7.0, -0.8), (11.0, -0.8), (11.2, -3.4), (10.4, -3.6), (8.2, -2.0), (7.0, -1.8)], 0.42),
    "bolt": block("steel", (-0.14, -1.7, 3.1), (0.14, -1.1, 3.4)),
    "round": lathe("olive_steel", [(6.2, 0.1), (7.6, 0.6), (9.6, 0.62), (10.4, 0.36), (15.0, 0.36)]) + [f for a in (0, 60, 120) for f in turned(block("steel", (-0.62, -0.05, 13.4), (0.62, 0.05, 15.4)), "z", a)],
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -23.0),
    "sight_line": TOP,
    "side": LEFT,
    "grip": (0.15, -2.4, 4.6),
    "fore": (-0.1, -2.4, -2.0),
    "travel": 0.4,
    "lift": 0.0,
    "feed": "gate",
    "load_at": (0.0, 0.0, 12.0),
    "load_dir": (0.0, 0.25, 1.0),
    "hip": (0.24, -0.20, -0.52),
}
DISPLAY = LONG
