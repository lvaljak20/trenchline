"""The Beretta M1934: the Italian officers' pistol, small and simple, with a rounded spur to its grip."""

from .beretta_m1915 import DISPLAY, GEOMETRY as OLDER, pistol  # noqa: F401

PARTS = pistol(2.8, True, "black")
GEOMETRY = OLDER | {"muzzle": (0.0, 0.24, -2.95)}
