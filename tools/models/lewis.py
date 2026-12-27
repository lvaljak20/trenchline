"""The Lewis gun: the British light machine gun, a fat cooling jacket with a round pan on top."""

from .parts import *

TOP = 2.9
flat = lambda shape, y, z: moved(turned(shape, "x", 90), (0, y, z))


def pan():
    """The round pan: ribbed on top, with its rounds showing under the rim."""
    out = flat(lathe("blued", [(-0.86, 0.55), (-0.84, 1.85), (-0.74, 2.05), (-0.20, 2.10), (-0.10, 2.02), (0.0, 1.95)]), 0.98, 2.4)
    out += flat(tube("steel", 0.55, -1.02, -0.80), 0.98, 2.4)
    out += flat(tube("blued", 0.22, -1.14, -0.95), 0.98, 2.4)
    for i in range(16):
        t = 2 * np.pi * i / 16
        c, s = np.cos(t), np.sin(t)
        rib = sweep("blued", [(0.75 * c, 1.83, 2.4 + 0.75 * s), (1.80 * c, 1.83, 2.4 + 1.80 * s), (2.06 * c, 1.66, 2.4 + 2.06 * s), (2.10 * c, 1.22, 2.4 + 2.10 * s)], 0.045)
        out += rib
    return out


PARTS = {
    "body": stock("wood", 8.2, from_z=(8.2, -0.75, 0.60, 0.80))
    + trigger(7.4, top=-1.35)
    # The jacket: open behind the muzzle, with clamps round it
    + lathe("steel", [(-13.7, 0.85), (-13.5, 1.10), (-13.3, 1.14), (-0.9, 1.14), (-0.6, 1.0)])
    + lathe("blued", [(-16.2, 0.52), (-16.1, 0.60), (-14.6, 0.60), (-13.6, 0.86)], cap=(False, True))
    + [(m, q, -n) for m, q, n in lathe("bore", [(-16.2, 0.52), (-15.0, 0.50)], cap=(False, True))]
    + hollow("blued", 0.26, 0.12, -15.9, -14.9)
    + [f for z in (-12.9, -7.2, -1.3) for f in lathe("blued", [(z, 1.14), (z + 0.05, 1.20), (z + 0.45, 1.20), (z + 0.5, 1.14)])]
    # Receiver, gas tube and pistol grip
    + plate("blued", [(-0.8, 0.72), (7.9, 0.72), (8.4, 0.35), (8.4, -1.20), (6.0, -1.35), (-0.8, -1.05)], 0.62)
    + tube("blued", 0.36, -11.8, -0.4, y=-1.30)
    + plate("wood", [(8.05, -1.0), (9.15, -1.0), (9.85, -3.15), (9.55, -3.45), (8.80, -3.35)], 0.40)
    + plate("steel", [(4.0, -1.0), (6.0, -1.0), (5.8, -1.9), (5.0, -2.2), (4.2, -1.9)], 0.16)
    # A block to carry other sights, and tall sights of its own, to see over the pan
    + plate("blued", [(4.8, 0.7), (6.6, 0.7), (6.4, 1.62), (5.0, 1.62)], 0.26)
    + plate("blued", [(-13.2, 1.0), (-12.1, 1.0), (-12.4, 2.3), (-12.85, 2.3)], 0.20)
    + plate("black", [(-12.8, 2.2), (-12.5, 2.2), (-12.6, TOP), (-12.72, TOP)], 0.07)
    + [f for s in (-1, 1) for f in plate("blued", [(-13.1, 1.0), (-12.2, 1.0), (-12.4, TOP + 0.25), (-12.9, TOP + 0.25)], 0.05, x=s * 0.42)]
    + plate("blued", [(6.7, 0.6), (7.7, 0.6), (7.4, 2.45), (7.1, 2.45)], 0.30)
    + mid("black", 0.42, 2.35, 2.62, 7.1, 7.35)
    + [f for s in (-1, 1) for f in block("black", (s * 0.12, 2.58, 7.1), (s * 0.42, TOP, 7.35))]
    # The bipod, folded back
    + lathe("blued", [(-12.5, 0.95), (-12.4, 1.24), (-12.0, 1.24), (-11.9, 0.95)])
    + [f for s in (-1, 1) for f in sweep("blued", [(s * 0.55, -1.20, -12.2), (s * 0.80, -1.55, -10.5), (s * 0.80, -1.60, -5.0)], 0.12)]
    + [f for s in (-1, 1) for f in ball("blued", 0.20, (s * 0.80, -1.60, -5.0))],
    "bolt": sweep("steel", [(0.55, 0.10, 5.4), (1.0, 0.10, 5.4), (1.4, 0.10, 5.4)], 0.12) + ball("steel", 0.23, (1.5, 0.10, 5.4)),
    "magazine": pan(),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -16.2),
    "sight_line": TOP,
    "knob": (1.5, 0.1, 5.4),
    "grip": (0.15, -2.0, 9.3),
    "fore": (-0.1, -1.7, -2.4),
    "travel": 3.0,
    "lift": 0.0,
    "hip": (0.21, -0.23, -0.42),
    "feed": "magazine",
    "load_at": (-1.8, 1.4, 2.4),
    "load_dir": (-0.35, 1.0, 0.0),
    "rail": (1.62, 5.7),
    "port": (0.6, -0.2, 3.4),
    "pan": 2.4,
}
DISPLAY = LONG
