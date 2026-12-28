"""The Standschütze Hellriegel of 1915: a water-cooled submachine gun, known from four photographs, with
its rounds pushed up a chute from a great drum."""

from .parts import *

TOP = 1.8
CHUTE = sweep("leather", [(0.0, -1.0, 1.4), (0.0, -1.8, 1.3), (-0.15, -2.5, 0.9)], [0.40, 0.44, 0.48], flat=1.5)
DRUM = moved(turned(lathe("blued", [(-0.72, 2.0), (-0.62, 2.25), (0.62, 2.25), (0.72, 2.0)], sides=12), "y", 0), (-0.25, -4.4, 0.2))
PARTS = {
    "body": stock("wood_dark", 5.0, from_z=(5.0, -0.75, 0.56, 0.62)) + lathe("steel", [(-13.6, 0.70), (-13.4, 0.86), (-1.6, 0.86), (-1.4, 0.70)]) + [f for z in (-13.0, -7.6, -2.3) for f in lathe("blued", [(z, 0.86), (z + 0.05, 0.92), (z + 0.45, 0.92), (z + 0.5, 0.86)])]
    + barrel(-15.6, back=-13.5, r0=0.30) + upright("brass", 0.18, 0.7, 1.12, 0, -4.0) + across("brass", 0.18, -1.05, -0.7, -0.4, -12.2)
    + lathe("blued", [(-1.6, 0.62), (-1.4, 0.70), (6.4, 0.70), (6.6, 0.60), (7.4, 0.60), (7.5, 0.48)], sides=8) + block("bore", (0.50, 0.12, 1.0), (0.71, 0.36, 5.6)) + plate("blued", [(-0.6, -0.5), (5.2, -0.5), (5.2, -1.2), (-0.6, -1.2)], 0.46)
    # A leather pad to hold the hot jacket by
    + lathe("leather", [(-10.2, 0.90), (-10.1, 0.97), (-6.6, 0.97), (-6.5, 0.90)]) + trigger(6.0, top=-1.2) + handle("wood_dark", -8.6, -0.8, -3.4, half=0.36, lean=0.0, wide=0.9)
    + blade(-12.6, top=TOP, base=0.8) + plate("blued", [(3.4, 0.6), (4.8, 0.6), (4.5, TOP - 0.3), (3.7, TOP - 0.3)], 0.2) + [f for s in (-1, 1) for f in block("black", (s * 0.11, TOP - 0.35, 4.0), (s * 0.34, TOP, 4.25))],
    "bolt": sweep("steel", [(0.55, 0.24, 1.8), (1.0, 0.24, 1.8), (1.35, 0.24, 1.75)], 0.15) + ball("steel", 0.22, (1.4, 0.24, 1.75)),
    "magazine": CHUTE + DRUM + moved(lathe("steel", [(-0.86, 0.5), (-0.70, 0.6)], sides=8), (-0.25, -4.4, 0.2)) + moved(lathe("steel", [(0.70, 0.6), (0.86, 0.5)], sides=8), (-0.25, -4.4, 0.2)),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (0.0, 0.0, -15.6), "knob": (1.4, 0.24, 1.75), "grip": (0.15, -1.45, 7.6), "fore": (-0.1, -2.3, -8.1), "travel": 3.2, "lift": 0.0, "hip": (0.20, -0.22, -0.42), "feed": "magazine", "load_at": (-0.8, -6.0, 0.2), "load_dir": (0.0, -1.0, 0.0),
    "rail": (0.68, 2.6), "port": (0.6, 0.3, 1.4), "under": (-0.92, -5.0),
}
DISPLAY = LONG
