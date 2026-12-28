"""The MG 08/15: the heavy German machine gun with its water jacket, given a stock and a bipod."""

from .parts import *

TOP = 2.25
BELT = [f for i in range(4) for f in cartridge(0.95 + 0.30 * i, 0.30 - 0.08 * i * i, z=1.9)]
PARTS = {
    "body": lathe("gun_khaki", [(-17.4, 1.0), (-17.2, 1.16), (-2.2, 1.16), (-2.0, 1.02)])
    + [f for z in (-16.9, -9.8, -2.9) for f in lathe("blued", [(z, 1.16), (z + 0.05, 1.22), (z + 0.5, 1.22), (z + 0.55, 1.16)])]
    + lathe("blued", [(-20.0, 0.50), (-19.9, 0.62), (-18.3, 0.62), (-17.4, 0.5)], cap=(False, True), sides=8) + [(m, q, -n) for m, q, n in lathe("bore", [(-20.0, 0.48), (-19.0, 0.30)], cap=(False, True), sides=8)]
    + upright("blued", 0.24, 1.1, 1.5, 0, -14.2) + across("blued", 0.22, 1.0, 1.4, -0.4, -15.6)
    # The box, narrower than the jacket, with a hinged cover
    + loft("gun_khaki", [(-2.1, -0.3, 0.74, 1.16), (8.4, -0.3, 0.74, 1.16)]) + loft("blued", [(-1.4, 0.92, 0.70, 0.12), (-1.1, 0.96, 0.78, 0.18), (7.6, 0.96, 0.78, 0.18), (8.2, 0.90, 0.66, 0.10)])
    + block("steel", (0.70, 0.05, 0.4), (1.30, 0.20, 2.4)) + [f for z in (-1.2, 3.2, 7.4) for f in across("steel", 0.10, -0.78, 0.78, -1.05, z)]
    + across("steel", 0.42, 0.74, 0.90, -0.2, 5.4)
    + handle("wood_dark", 6.0, -1.4, -4.3, half=0.42, lean=1.1, wide=1.3) + guard(3.4, 6.2, -1.45, -2.6)
    + loft("wood_red", [(8.4, -0.5, 0.50, 0.70), (10.2, -0.9, 0.56, 0.66), (13.0, -1.6, 0.70, 1.2), (17.2, -2.2, 0.78, 1.8)]) + loft("steel", [(17.2, -2.2, 0.80, 1.82), (17.5, -2.2, 0.76, 1.78)])
    + bipod(-7.2, -1.35, 7.4, spread=0.95)
    + blade(-16.2, top=TOP, base=1.1) + irons(-16.2, 2.4, top=TOP, base=1.1, leaf=2.0)[len(blade(-16.2, top=TOP, base=1.1)):],
    "bolt": sweep("steel", [(0.92, -0.2, 5.4), (1.05, 0.25, 4.9), (1.10, 0.75, 4.3)], 0.15) + ball("steel", 0.22, (1.12, 0.85, 4.2)),
    # A drum that the belt is wound up in, hung at the right
    "magazine": moved(turned(lathe("gun_khaki", [(-0.75, 1.55), (-0.68, 1.75), (0.68, 1.75), (0.75, 1.55)], sides=12), "y", 0), (1.95, -1.95, 1.4)) + moved(lathe("steel", [(-0.90, 0.32), (-0.74, 0.42)], sides=4), (1.95, -1.95, 1.4)) + block("blued", (0.85, -0.6, 0.7), (1.8, -0.1, 2.1)),
    "belt": BELT,
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (0.0, 0.0, -20.0), "knob": (1.12, 0.85, 4.2), "grip": (0.12, -2.6, 7.2), "fore": (-0.1, -1.55, -1.0), "travel": 1.4, "lift": 0.0, "hip": (0.22, -0.25, -0.42),
    "feed": "magazine", "load_at": (1.6, -3.0, 1.4), "load_dir": (0.7, -0.8, 0.0), "rail": (1.14, 5.4), "port": (0.0, -1.4, 1.0), "throws": (4.0, -46.0, 6.0), "butt": (-2.2, 17.5),
}
DISPLAY = LONG
