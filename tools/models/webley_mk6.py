"""The Webley Mk VI: the British revolver, big and square, loaded six at a time."""

from .parts import *

AXIS = -0.42
COUNT = 6
PARTS = {
    # The frame below and behind the cylinder
    "body": plate("blued", [(-1.1, -1.15), (1.35, -1.28), (1.35, 0.30), (2.05, 0.55), (2.45, 0.10), (2.75, -0.65), (2.70, -1.45), (1.6, -1.70), (-1.0, -1.55)], 0.36)
    + plate("grip", [(1.75, -1.35), (2.85, -0.85), (3.10, -1.25), (3.55, -3.55), (3.35, -3.85), (2.25, -3.85), (2.05, -3.55)], 0.44)
    + loop("steel", (0, -3.85, 2.85), 0.24, 0.24)
    + sweep("blued", [(0, -1.52, -0.45), (0, -2.05, -0.38), (0, -2.40, 0.10), (0, -2.35, 0.95), (0, -1.95, 1.65), (0, -1.6, 1.85)], 0.075, flat=2.0)
    + sweep("steel", [(0, -1.5, 0.65), (0, -1.85, 0.72), (0, -2.15, 0.48)], [0.10, 0.09, 0.06], flat=1.4)
    # Hammer, latch and thumb lever
    + plate("steel", [(2.25, -0.30), (2.55, 0.0), (3.05, 0.42), (3.10, 0.62), (2.80, 0.64), (2.45, 0.42), (2.15, 0.20)], 0.10)
    + plate("blued", [(1.55, -0.1), (2.10, -0.1), (2.10, 0.78), (1.70, 0.78)], 0.42)
    + block("steel", (-0.52, -0.65, 1.6), (-0.40, 0.30, 1.85))
    + [f for s in (-1, 1) for f in block("black", (s * 0.10, 0.70, 1.72), (s * 0.34, 0.98, 1.98))],
    # What tips down on the hinge
    "front": hollow("blued", 0.30, 0.15, -5.6, -5.0)
    + loft("blued", [(-5.45, 0.02, 0.30, 0.34), (-5.3, 0.02, 0.33, 0.38), (-0.8, 0.02, 0.37, 0.42), (-0.7, 0.02, 0.34, 0.38)])
    # The rib along the top, the lug under the barrel and its hinge
    + plate("blued", [(-5.4, 0.30), (2.1, 0.30), (2.1, 0.64), (-5.2, 0.60)], 0.13)
    + plate("blued", [(-3.4, -0.25), (-0.65, -0.25), (-0.65, -1.35), (-1.2, -1.40), (-2.3, -0.80)], 0.24)
    + across("steel", 0.22, -0.36, 0.36, -1.22, -0.95)
    + plate("black", [(-5.35, 0.55), (-4.55, 0.55), (-4.85, 0.96), (-5.1, 0.98)], 0.07),
    "bolt": cylinder(AXIS, 0.80, COUNT),
    "clip": [
        f
        for i in range(6)
        for f in cartridge(0.51 * np.cos(i * np.pi / 3 + np.pi / 2), AXIS + 0.51 * np.sin(i * np.pi / 3 + np.pi / 2), z=1.0, r=0.15, long=0.9, bullet=0.45, tip="steel")
    ]
    + tube("blued", 0.70, 0.95, 1.25, y=AXIS),
}
GEOMETRY = PISTOL | {
    "muzzle": (0.0, 0.0, -5.6),
    "sight_line": 0.98,
    "axis": AXIS,
    "lift": 360 / COUNT,
    "travel": 0.0,
    "feed": "gate",
    "load_at": (-0.1, -0.42, 1.7),
    "load_dir": (0.0, 0.0, 1.0),
    "rail": (0.60, -1.4),
    "grip": (0.12, -2.2, 2.7),
    "fore": (-0.30, -2.7, 2.6),
    "breaks": (-1.22, -0.95, 52.0),
}
DISPLAY = SHORT
