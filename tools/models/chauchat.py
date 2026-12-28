"""The Chauchat: rough, light and slow, with a half-moon of a magazine that is open to the mud."""

from .parts import *

TOP, SIDE = 1.7, -0.75
t = np.radians(np.linspace(8, 172, 12))
moon = lambda r: [(1.2 - r * np.cos(v), -0.9 - r * np.sin(v)) for v in t]
PARTS = {
    "body": lathe("gun_khaki", [(-2.2, 0.56), (-2.0, 0.68), (11.6, 0.68), (11.9, 0.55)], sides=8) + lathe("blued", [(-9.4, 0.42), (-9.2, 0.56), (-2.1, 0.60)], sides=8) + dots(-8.6, -3.2, 1.1, 0.6, 0.565, 0.0, 0.13)
    + barrel(-15.6, back=-9.0, r0=0.27, r1=0.30) + lathe("steel", [(-17.6, 0.62), (-17.5, 0.68), (-15.8, 0.30)], cap=(False, True), sides=8) + [(m, q, -n) for m, q, n in lathe("bore", [(-17.6, 0.60), (-16.3, 0.26)], cap=(False, True), sides=8)]
    + plate("gun_khaki", [(-1.6, -0.5), (8.4, -0.5), (8.2, -1.25), (-1.4, -1.15)], 0.42) + block("bore", (0.45, -0.1, 1.4), (0.692, 0.30, 7.6))
    # The front grip, like a tool's, then the pistol grip and a plain straight butt
    + handle("wood_red", -4.2, -0.6, -3.7, half=0.36, lean=0.2, wide=0.95) + handle("grip", 6.4, -1.15, -4.1, half=0.40, lean=0.8, wide=1.25) + guard(4.2, 6.7, -1.2, -2.4)
    + plate("wood_red", [(11.0, -0.2), (17.2, -0.4), (17.4, -0.8), (17.4, -3.4), (16.8, -3.5), (12.4, -1.7), (11.0, -1.3)], 0.42) + mid("steel", 0.46, -3.5, -0.4, 17.3, 17.55)
    + bipod(-10.4, -0.6, 7.6, spread=0.6)
    # Its sights stand at the left
    + block("blued", (SIDE - 0.12, 0.2, -9.0), (-0.3, 0.45, -8.3)) + moved(blade(-8.6, top=TOP, base=0.3), (SIDE, 0, 0)) + block("blued", (SIDE - 0.3, 0.3, 3.2), (-0.4, 0.55, 5.2)) + moved(irons(-8.6, 4.8, top=TOP, base=0.45, leaf=1.6)[len(blade(-8.6, top=TOP, base=0.45)):], (SIDE, 0, 0)),
    "bolt": sweep("steel", [(0.60, 0.1, 2.2), (1.05, 0.1, 2.2), (1.45, 0.1, 2.2)], 0.15) + ball("steel", 0.24, (1.5, 0.1, 2.2)),
    # The open side shows the rounds
    "magazine": plate("blued", moon(3.1) + [(1.9, -0.9), (0.5, -0.9)], 0.30) + plate("black", [(1.2 - r * np.cos(v), -1.1 - r * np.sin(v)) for r, vs in ((2.75, t[1:-1]), (1.9, t[1:-1][::-1])) for v in vs], 0.315)
    + [f for v in t[1:-1] for s in (-1, 1) for f in block("brass", (s * 0.315, -1.1 - 2.3 * np.sin(v) - 0.12, 1.2 - 2.3 * np.cos(v) - 0.12), (s * 0.335, -1.1 - 2.3 * np.sin(v) + 0.12, 1.2 - 2.3 * np.cos(v) + 0.12))],
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -17.6), "knob": (1.5, 0.1, 2.2), "grip": (0.12, -2.4, 7.4), "fore": (-0.1, -2.2, -3.7), "travel": 3.6, "lift": 0.0, "hip": (0.21, -0.22, -0.42), "feed": "magazine",
    "load_at": (-0.2, -3.6, 1.2), "load_dir": (0.0, -1.0, -0.2), "rail": (0.70, 5.0), "port": (0.6, 0.1, 3.0), "butt": (-2.0, 17.5),
}
DISPLAY = LONG
