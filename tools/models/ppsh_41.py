"""The PPSh-41: the Soviet submachine gun, a slotted steel jacket over a wooden stock, with a drum of
71 rounds."""

from .parts import *

DRUM = moved(lathe("blued", [(-0.95, 1.30), (-0.88, 1.75), (-0.72, 1.92), (0.72, 1.92), (0.88, 1.75), (0.95, 1.30)], sides=12), (0, -2.75, 1.15))
PARTS = {
    "body": stock("wood_light", -0.9, plate_material="blued")
    + loft("blued", [(-1.6, 0.10, 0.58, 0.66), (7.6, 0.10, 0.60, 0.66), (8.6, -0.20, 0.50, 0.44)])
    # The jacket slants back at the muzzle, which helps to hold the gun down
    + plate("blued", [(-10.2, -0.52), (-9.2, 0.60), (-1.6, 0.66), (-1.6, -0.56)], 0.50)
    + [f for z in np.arange(-8.4, -2.4, 1.5) for s in (-1, 1) for f in block("bore", (s * 0.49, -0.16, z), (s * 0.512, 0.20, z + 1.0))]
    + [f for z in np.arange(-8.0, -2.4, 1.5) for f in mid("bore", 0.20, 0.60, 0.672, z, z + 0.9)]
    + hollow("steel", 0.26, 0.12, -10.0, -9.0)
    + mid("blued", 0.50, -1.25, -0.4, 0.2, 2.1)
    + block("bore", (0.44, 0.10, 1.4), (0.605, 0.42, 6.2))
    + mid("bore", 0.32, 0.72, 0.768, 0.2, 1.9)
    + trigger(6.7, top=-1.45)
    + mid("steel", 0.12, -1.75, -1.4, 4.4, 5.0)
    + loop("blued", (0, -0.5, -7.6), 0.30, 0.22)
    + irons(-8.6, 0.0, base=0.6, ears=True, leaf=0.9),
    "bolt": sweep("steel", [(0.45, 0.26, 2.0), (1.0, 0.26, 2.0), (1.5, 0.26, 2.0)], 0.15) + ball("steel", 0.23, (1.5, 0.26, 2.0)),
    "magazine": DRUM
    + plate("blued", [(0.35, -0.6), (1.95, -0.6), (1.95, -1.6), (0.35, -1.6)], 0.40)
    + moved(lathe("steel", [(-1.06, 0.50), (-0.94, 0.55)], sides=8), (0, -2.75, 1.15))
    + moved(lathe("steel", [(0.94, 0.80), (1.05, 0.72)], sides=8), (0, -2.75, 1.15)),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -10.2),
    "knob": (1.45, 0.26, 2.0),
    "fore": (-0.4, -3.9, 0.9),
    "travel": 3.4,
    "lift": 0.0,
    "feed": "magazine",
    "load_at": (-0.5, -4.4, 1.1),
    "load_dir": (0.0, -1.0, -0.2),
    "rail": (0.76, 3.6),
    "port": (0.0, 0.75, 1.2),
    "throws": (8.0, 92.0, 10.0),
}
DISPLAY = LONG
