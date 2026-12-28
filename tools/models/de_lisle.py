"""The De Lisle: a commando's carbine. Nearly all that is seen of it is its silencer."""

from .parts import *

PARTS = {
    "body": stock("wood_dark", -3.4, plate_material="brass") + lathe("blued", [(-12.2, 0.72), (-12.0, 0.88), (-0.2, 0.88), (0.0, 0.78)]) + tube("bore", 0.20, -12.22, -12.1) + lathe("blued", [(-11.9, 0.88), (-11.85, 0.92), (-11.4, 0.92), (-11.35, 0.88)])
    + receiver("blued") + trigger(6.6) + plate("blued", [(1.6, -1.2), (3.6, -1.2), (3.6, -1.9), (1.6, -1.9)], 0.40) + band(-3.5, y0=-1.12, y1=0.0, half=0.78, length=0.4)
    + blade(-11.0, base=0.8) + irons(-11.0, 0.2, base=0.8, leaf=1.6)[len(blade(-11.0, base=0.8)):],
    "bolt": bolt("bent"),
    "magazine": plate("blued", [(1.75, -1.4), (3.35, -1.4), (3.55, -3.7), (1.95, -3.7)], 0.28) + plate("steel", [(1.90, -3.68), (3.64, -3.68), (3.66, -3.86), (1.92, -3.86)], 0.34),
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -12.2), "fore": (-0.1, -1.3, -1.4), "feed": "magazine", "load_at": (-0.2, -3.4, 2.7), "load_dir": (0.0, -1.0, 0.1), "lug": -1.0, "well": (-1.6, 1.7), "under": (-0.92, -7.0)}
DISPLAY = LONG
