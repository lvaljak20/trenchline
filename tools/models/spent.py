"""What the guns throw out: empty cases and clips. Each lies about its own middle."""

from .parts import *


def case(r, long, neck=None):
    """A brass case, open and black in front. `neck` is its radius there, if it narrows."""
    z = long / 2
    shape = [(-z, neck or r), (-z + long * 0.2, neck or r), (-z + long * 0.32, r), (z - 0.12, r), (z - 0.08, r * 0.82), (z - 0.04, r), (z, r)]
    return lathe("brass", shape, sides=8) + tube("bore", (neck or r) * 0.8, -z - 0.01, -z + 0.05)


PIECES = {
    "rifle_round": case(0.19, 1.8, 0.13),
    "pistol_round": case(0.17, 0.75),
    "anti_tank_round": case(0.30, 3.2, 0.20),
    "shotgun_shell": lathe("red", [(-0.95, 0.30), (0.55, 0.30)], sides=8) + lathe("brass", [(0.5, 0.31), (0.88, 0.31), (0.9, 0.35), (0.95, 0.35)], sides=8),
    # Two walls and a back, as the rounds left it
    "clip": block("steel", (-0.36, -0.75, 0.30), (0.36, 0.75, 0.40))
    + [f for s in (-1, 1) for f in plate("steel", [(-0.45, -0.60), (0.36, -0.75), (0.36, 0.75), (-0.45, 0.60)], 0.04, x=s * 0.33)],
    "strip": block("steel", (-0.20, -1.05, -0.04), (0.20, 1.05, 0.04))
    + [f for s in (-1, 1) for f in block("steel", (s * 0.14, -1.05, -0.16), (s * 0.20, 1.05, 0.0))],
}
