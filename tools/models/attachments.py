"""The attachments' models. A sight stands on y = 0; a muzzle or barrel part points to -z from
z = 0; a magazine hangs from y = 0 and runs back from z = 0."""

from .parts import *

# The height of each sight's middle above its foot, for the line of sight.
HEIGHTS = {"reflector_sight": 1.30, "trench_scope": 1.30, "sniper_scope": 1.30}


def scope(length, r, bell, y):
    a, b = -length / 2, length / 2
    tube_ = [(a, bell * 0.94), (a + 0.05, bell), (a + 1.1, bell), (a + 1.5, r), (b - 1.3, r), (b - 0.95, bell * 0.92), (b - 0.05, bell * 0.92), (b, bell * 0.86)]
    out = lathe("blued", tube_, y=y)
    out += lathe("brass", [(a + 0.18, bell + 0.005), (a + 0.2, bell + 0.03), (a + 0.38, bell + 0.03), (a + 0.4, bell + 0.005)], y=y)
    out += lathe("brass", [(b - 0.3, bell * 0.93), (b - 0.28, bell * 0.97), (b - 0.12, bell * 0.97), (b - 0.1, bell * 0.93)], y=y)
    out += tube("glass", bell * 0.82, a - 0.015, a + 0.1, y=y) + tube("glass", bell * 0.74, b - 0.1, b + 0.015, y=y)
    # Range drum on top, and two mounts that clasp the tube
    out += upright("brass", 0.24, y + r * 0.7, y + r + 0.34, 0, 0.1) + upright("blued", 0.16, y + r + 0.3, y + r + 0.42, 0, 0.1)
    for z in (a * 0.42, b * 0.42):
        out += lathe("steel", [(z - 0.24, r), (z - 0.2, r + 0.09), (z + 0.2, r + 0.09), (z + 0.24, r)], y=y)
        out += plate("steel", [(z - 0.32, -0.12), (z + 0.32, -0.12), (z + 0.18, y - r * 0.6), (z - 0.18, y - r * 0.6)], 0.22)
        out += across("steel", 0.09, -0.40, 0.40, 0.25, z)
    return out


RING = [(0.72 * np.cos(t), 1.30 + 0.72 * np.sin(t), 0.0) for t in np.linspace(0, 2 * np.pi, 9) + np.pi / 8]
MODELS = {
    # A brass ring that holds the glass, on a lamp housing with a milled battery cap
    "reflector_sight": sweep("brass", RING, 0.085, flat=2.2)
    + plate("blued", [(-0.95, -0.1), (1.05, -0.1), (1.0, 0.32), (0.45, 0.50), (-0.5, 0.50), (-0.95, 0.30)], 0.30)
    + plate("brass", [(-0.22, 0.40), (0.22, 0.40), (0.14, 0.68), (-0.14, 0.68)], 0.30)
    + across("brass", 0.21, 0.28, 0.62, 0.18, 0.45)
    + across("blued", 0.15, 0.60, 0.70, 0.18, 0.45)
    + across("steel", 0.10, -0.40, 0.0, 0.15, -0.45),
    "trench_scope": scope(4.8, 0.27, 0.42, 1.30),
    "sniper_scope": scope(8.8, 0.25, 0.44, 1.30),
    "bayonet": plate("steel", [(-0.1, -0.32), (-7.2, -0.28), (-8.8, 0.02), (-8.3, 0.12), (-0.1, 0.14)], 0.065)
    + [f for s in (-1, 1) for f in block("blued", (s * 0.058, -0.04, -6.2), (s * 0.068, 0.05, -0.4))]
    + plate("steel", [(-0.22, -0.72), (0.06, -0.72), (0.06, 1.05), (-0.22, 1.05)], 0.20)
    + plate("steel", [(0.0, -0.40), (2.4, -0.36), (2.95, -0.55), (3.0, 0.15), (0.0, 0.15)], 0.13)
    + plate("wood", [(0.15, -0.44), (2.35, -0.40), (2.45, 0.08), (0.15, 0.10)], 0.24)
    + [f for z in (0.7, 1.8) for f in across("brass", 0.07, -0.26, 0.26, -0.16, z)],
    "suppressor": lathe("blued", [(0.35, 0.36), (0.3, 0.50), (0.05, 0.56), (0.0, 0.60)] + [(z, r) for k in range(5) for z, r in ((-0.15 - k * 0.24, 0.60), (-0.19 - k * 0.24, 0.55), (-0.31 - k * 0.24, 0.55), (-0.35 - k * 0.24, 0.60))] + [(-5.3, 0.60), (-5.4, 0.52)])
    + tube("steel", 0.40, -5.46, -5.3)
    + tube("bore", 0.15, -5.48, -5.3),
    "trench_magazine": plate("blued", [(0.0, 0.1), (3.4, 0.1), (3.3, -5.0), (0.25, -5.35)], 0.46)
    + plate("steel", [(0.12, -5.05), (3.45, -4.72), (3.42, -5.12), (0.15, -5.48)], 0.50)
    + [f for s in (-1, 1) for z in (0.75, 1.65, 2.55) for f in block("blued", (s * 0.44, -4.6, z), (s * 0.50, -0.6, z + 0.22))],
}
