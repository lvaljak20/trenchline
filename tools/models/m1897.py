"""The Winchester M1897 trench gun: a pump shotgun with a cooling cover over its barrel."""

from .parts import *

TOP = 1.15
a = np.linspace(0, np.pi, 5)


def cover(z0, z1):
    """A half pipe over the barrel."""
    ring = lambda r, z: np.stack([r * np.cos(a), 0.06 + r * np.sin(a), np.full(len(a), z)], -1)
    skin = rings("steel", [ring(0.60, z0), ring(0.60, z1)], closed=False, cap=(False, False))
    under = [(m, q, -n) for m, q, n in rings("black", [ring(0.56, z0), ring(0.56, z1)], closed=False, cap=(False, False))]
    return skin + under


def holes():
    out = []
    for z in np.arange(-10.9, -2.6, 0.95):
        for i, t in enumerate((22.5, 67.5, 112.5, 157.5)):
            dot = moved(turned(tube("bore", 0.13, -0.01, 0.02), "x", -90), (0, 0.56, 0))
            out += moved(turned(dot, "z", t - 90), (0, 0.06, z + (0.47 if i in (1, 2) else 0)))
    return out


PUMP = [(-7.5, 0.50)] + [(z + d, r) for z in np.arange(-7.3, -3.6, 0.42) for d, r in ((0, 0.62), (0.30, 0.62), (0.36, 0.55))] + [(-3.45, 0.50)]
PARTS = {
    "body": stock("wood_red", 7.0, grip=True, plate_material="black", from_z=(7.0, -0.62, 0.54, 0.62))
    + trigger(6.4, top=-1.25)
    + plate("blued", [(1.3, 0.60), (5.6, 0.62), (6.9, 0.40), (7.5, 0.0), (7.5, -1.10), (5.2, -1.38), (1.5, -1.30), (1.3, -1.0)], 0.62)
    + block("steel", (0.55, -0.30, 2.5), (0.645, 0.38, 5.0))
    + screw(-0.85, 6.6, 0.62)
    + screw(-0.95, 2.2, 0.62)
    # The hammer stands outside
    + plate("steel", [(6.7, 0.30), (7.1, 0.25), (7.85, 0.62), (7.80, 0.82), (7.45, 0.80), (6.85, 0.55)], 0.12)
    + hollow("blued", 0.38, 0.25, -14.2, 1.4, depth=1.6)
    + tube("blued", 0.36, -12.2, 1.4, y=-0.92)
    + tube("steel", 0.39, -12.5, -12.0, y=-0.92)
    + cover(-11.7, -2.3)
    + holes()
    + band(-12.9, y0=-1.36, y1=0.66, half=0.60, length=1.3)
    + tube("blued", 0.25, -14.0, -12.6, y=-1.30)
    + ball("brass", 0.10, (0, TOP - 0.08, -12.4))
    + plate("blued", [(-12.6, 0.6), (-12.2, 0.6), (-12.32, TOP - 0.1), (-12.48, TOP - 0.1)], 0.07)
    + [f for s in (-1, 1) for f in block("black", (s * 0.12, 0.55, 1.9), (s * 0.36, TOP, 2.15))],
    "bolt": lathe("wood_red", PUMP, y=-0.92) + block("steel", (-0.50, -1.15, -3.6), (-0.42, -0.85, 1.4)),
    "round": lathe("red", [(2.5, 0.27), (2.6, 0.30), (3.9, 0.30)]) + lathe("brass", [(3.85, 0.31), (4.35, 0.31), (4.36, 0.35), (4.45, 0.35)]),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -14.2),
    "sight_line": TOP,
    "fore": (-0.1, -1.55, -5.4),
    "lift": 0.0,
    "feed": "gate",
    "load_at": (0.0, -1.1, 3.6),
    "load_dir": (-0.1, -1.0, 0.0),
    "rail": (0.60, 3.6),
    "lug": -1.30,
    "port": (0.55, 0.1, 2.0),
}
DISPLAY = LONG
