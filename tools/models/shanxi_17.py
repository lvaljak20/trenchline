"""The Shanxi Type 17: a Chinese warlord's broomhandle Mauser, grown to fire the American .45."""

from .c96 import DISPLAY, GEOMETRY as SMALLER, PARTS as MAUSER  # noqa: F401
from .parts import *

PARTS = MAUSER | {
    # The magazine reaches down past the guard
    "body": MAUSER["body"] + plate("blued", [(-1.75, -2.2), (0.40, -2.2), (0.40, -3.2), (0.2, -3.35), (-1.6, -3.35), (-1.75, -3.15)], 0.36) + hollow("blued", 0.29, 0.14, -6.5, -5.2) + block("steel", (-0.385, -0.50, 1.9), (-0.34, -0.20, 2.8)),
}
GEOMETRY = SMALLER | {"muzzle": (0.0, 0.0, -6.5), "well": (-3.2, -0.7)}
