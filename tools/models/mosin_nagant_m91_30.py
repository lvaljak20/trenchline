"""The Mosin-Nagant M91/30: the Red Army's rifle, with a round receiver, a hooded front sight and
a curved bed for the rear one."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_light", -14.2, slim=0.94, plate_material="blued")
    + handguard("wood_light", -14.0, -1.7, half=0.58)
    + barrel(-19.4, r0=0.29)
    + receiver("blued")
    + trigger(6.7, top=-1.55)
    + plate("blued", [(1.9, -1.3), (5.3, -1.3), (5.35, -2.35), (4.9, -3.05), (2.5, -3.15), (2.0, -2.7)], 0.32)
    + band(-6.0, y1=0.76, length=0.35)
    + band(-13.2, y0=-1.24, y1=0.74, half=0.78, length=0.35)
    + tube("steel", 0.10, -18.0, -14.0, y=-0.55)
    + across("steel", 0.22, -0.80, 0.80, -0.62, -9.0)
    + across("bore", 0.13, -0.81, 0.81, -0.62, -9.0)
    + across("steel", 0.22, -0.82, 0.82, -2.6, 14.2)
    + across("bore", 0.13, -0.83, 0.83, -2.6, 14.2)
    + irons(-18.5, -0.3, leaf=2.4)
    # A tube over the front sight, open at both ends
    + moved(lathe("blued", [(-19.0, 0.46), (-17.9, 0.46)], cap=(False, False), sides=8), (0, 1.42, 0))
    + inside_out(moved(lathe("black", [(-19.0, 0.40), (-17.9, 0.40)], cap=(False, False), sides=8), (0, 1.42, 0)))
    + screw(-0.62, 3.6, 0.80),
    "bolt": bolt("straight"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -19.4), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.55}
DISPLAY = LONG
