"""What a soldier carries besides a gun: `ITEMS` as they lie in the hand, `WORN` on the body, in the
frame of `uniform`."""

import numpy as np

from .gear import box, upright_round
from .parts import *
from .uniform import b, pair, slanted


def backpack():
    return (
        box("canvas", -3.4, -3.8, -1.9, 3.4, 3.4, 1.9) + box("webbing", -3.6, 1.0, -2.1, 3.6, 3.8, 2.1)
        + box("khaki", -3.7, 3.8, -1.5, 3.7, 5.6, 1.5) + box("leather", -2.4, -0.6, -2.3, -1.6, 3.9, -2.0) + box("leather", 1.6, -0.6, -2.3, 2.4, 3.9, -2.0)
        + box("brass", -2.5, -0.2, -2.45, -1.5, 0.5, -2.2) + box("brass", 1.5, -0.2, -2.45, 2.5, 0.5, -2.2)
    )


def radio():
    knob = lambda x, y, r: moved(lathe("smooth_black", [(-0.7, r), (0.0, r)], sides=10), (x, y, -1.9))
    return (
        box("helmet_green", -3.2, -4.2, -1.9, 3.2, 3.8, 1.9) + box("olive", -3.4, 3.4, -2.1, 3.4, 4.2, 2.1) + box("black", -2.7, 0.9, -2.05, 0.4, 2.8, -1.85)
        + knob(1.7, 2.0, 0.75) + knob(-1.8, -0.4, 0.6) + knob(0.0, -0.4, 0.6) + knob(1.8, -0.4, 0.6) + box("black", -2.4, -3.4, -2.05, 2.4, -1.8, -1.85)
        + box("steel", 2.3, 4.2, 0.6, 2.7, 13.0, 1.0) + box("brass", 2.2, 13.0, 0.5, 2.8, 13.6, 1.1)
        + box("black", -4.4, -2.4, -0.7, -3.2, 2.8, 0.7) + box("black", -4.7, -2.8, -0.9, -3.4, -1.4, 0.9) + box("black", -4.7, 1.8, -0.9, -3.4, 3.2, 0.9)
        + sweep("black", [(-4.0, -2.8, 0), (-3.8, -4.4, -0.4), (-2.6, -4.6, -1.2), (-2.2, -3.6, -1.9)], 0.16)
    )


def pouch():
    one = lambda x: box("leather", x, -1.8, -0.9, x + 2.2, 1.6, 0.9) + box("riding_leather", x - 0.1, 0.4, -1.1, x + 2.3, 1.9, 1.0) + box("brass", x + 0.8, 0.1, -1.25, x + 1.4, 0.7, -1.0)
    return one(-3.6) + one(-1.1) + one(1.4) + box("riding_leather", -4.4, 0.9, 0.9, 4.4, 1.7, 1.2)


def binoculars():
    side = []
    for s in (-1, 1):
        side += moved(lathe("smooth_black", [(-2.6, 1.15), (-1.0, 1.15), (0.2, 0.75), (1.6, 0.75), (1.7, 0.9), (2.2, 0.9)], sides=12), (s * 1.35, 0, 0))
        side += moved(lathe("smooth_brass", [(-2.75, 1.2), (-2.45, 1.2)], sides=12), (s * 1.35, 0, 0)) + moved(lathe("lens", [(-2.78, 0.95), (-2.74, 0.95)], sides=12), (s * 1.35, 0, 0))
    return side + box("black", -0.7, -0.3, -0.6, 0.7, 0.3, 1.0)


def periscope():
    return (
        box("wood_dark", -0.9, -5.0, -0.9, 0.9, 5.0, 0.9) + box("helmet_green", -1.05, 3.0, -1.05, 1.05, 5.2, 1.05) + box("helmet_green", -1.05, -5.2, -1.05, 1.05, -3.2, 1.05)
        + box("glass", -0.7, 3.4, -1.15, 0.7, 4.8, -1.0) + box("glass", -0.7, -4.8, 1.0, 0.7, -3.4, 1.15) + box("wood", -0.35, -7.6, -0.35, 0.35, -5.2, 0.35)
    )


def parachute():
    return box("canvas", -2.8, -2.4, -1.6, 2.8, 2.4, 1.6) + box("webbing", -3.0, -0.4, -1.8, 3.0, 0.4, 1.8) + box("webbing", -0.4, -2.6, -1.8, 0.4, 2.6, 1.8) + sweep("red", [(2.9, 1.0, 0), (3.8, 0.6, 0), (3.8, -0.6, 0), (2.9, -1.0, 0)], 0.16)


def tag():
    one = lambda x, y, z: box("steel", x - 1.0, y - 1.5, z, x + 1.0, y + 1.5, z + 0.18) + box("black", x - 0.7, y - 0.5, z - 0.04, x + 0.7, y - 0.2, z) + box("black", x - 0.7, y + 0.2, z - 0.04, x + 0.7, y + 0.5, z)
    return one(-0.5, -1.2, 0.1) + one(0.6, -1.6, -0.2) + sweep("steel", [(0, 0.0, 0), (-1.6, 2.4, 0), (-1.0, 4.2, 0), (1.0, 4.2, 0), (1.6, 2.4, 0), (0, 0.0, 0)], 0.09)


def whistle():
    return turned(lathe("smooth_steel", [(-0.55, 1.15), (0.55, 1.15)], sides=12), "y", 90) + box("steel", -0.55, 0.45, -3.2, 0.55, 1.15, 0.2) + box("bore", -0.3, 0.9, -1.2, 0.3, 1.2, -0.7) + sweep("steel", [(0, -1.0, 0.8), (0, -1.6, 1.4), (0, -1.0, 1.9), (0, -0.5, 1.2)], 0.09)


def bandage():
    roll = turned(lathe("white_cloth", [(-1.1, 1.5), (1.1, 1.5)], sides=8), "y", 90)
    return roll + box("canvas", -1.15, -0.4, -0.4, 1.15, 0.4, 0.4) + box("white_cloth", -1.05, -1.75, -0.2, 1.05, -1.4, 2.6)


def cross(material, x, y, z, long, wide):
    return box(material, x - long, y - wide, z - 0.06, x + long, y + wide, z) + box(material, x - wide, y - long, z - 0.06, x + wide, y + long, z)


def medkit():
    return box("canvas", -3.4, -2.3, -1.2, 3.4, 2.0, 1.2) + box("webbing", -3.5, 0.9, -1.35, 3.5, 2.2, 1.35) + box("white", -1.3, -1.7, -1.3, 1.3, 0.8, -1.2) + cross("red", 0, -0.45, -1.3, 1.0, 0.33) + sweep("leather", [(-1.4, 2.1, 0), (-1.2, 3.1, 0), (1.2, 3.1, 0), (1.4, 2.1, 0)], 0.2)


def morphine():
    return upright_round("glass", [(-1.4, 0.55), (1.3, 0.55)]) + upright_round("steel", [(1.3, 0.62), (1.7, 0.62)]) + upright_round("steel", [(-1.8, 0.35), (-1.4, 0.55)]) + upright_round("steel", [(-3.4, 0.08), (-1.8, 0.08)]) + upright_round("steel", [(1.7, 0.18), (2.7, 0.18)]) + upright_round("steel", [(2.6, 0.7), (2.9, 0.7)]) + upright_round("white", [(-0.2, 0.58), (0.7, 0.58)])


def canteen(cloth="khaki"):
    return upright_round(cloth, [(-2.4, 1.6), (-2.0, 2.0), (1.0, 2.0), (1.8, 1.0)]) + upright_round("steel", [(1.8, 0.55), (2.4, 0.55)]) + upright_round("brass" if cloth == "khaki" else "black", [(2.4, 0.7), (3.1, 0.7)]) + box("leather", -2.1, -0.4, -2.1, 2.1, 0.1, 2.1)


def rations():
    return upright_round("steel", [(-1.8, 1.7), (0.4, 1.7)]) + upright_round("smooth_brass", [(-1.2, 1.74), (-0.2, 1.74)]) + moved(turned(upright_round("steel", [(0, 1.6), (0.14, 1.6)]), "z", 35), (1.0, 1.1, 0)) + upright_round("red", [(0.4, 1.4), (0.5, 1.4)]) + box("ski_wood", -3.6, -1.8, -1.2, -1.9, -1.3, 1.2) + box("ski_wood", -3.5, -1.3, -1.1, -2.0, -0.8, 1.1)


def tea():
    return hollow_cup("steel") + sweep("steel", [(1.5, 0.9, 0), (2.5, 0.7, 0), (2.5, -0.7, 0), (1.5, -0.9, 0)], 0.2)


def hollow_cup(material):
    return upright_round(material, [(-1.6, 1.45), (1.5, 1.6)]) + upright_round("leather", [(1.5, 1.35), (1.53, 1.35)])


def club():
    spikes = [f for y in (3.4, 4.6, 5.8) for s in (-1, 1) for f in box("steel", *sorted((s * 1.0, s * 1.7))[:1], y - 0.2, -0.2, sorted((s * 1.0, s * 1.7))[1], y + 0.2, 0.2) + box("steel", -0.2, y - 0.2, sorted((s * 1.0, s * 1.7))[0], 0.2, y + 0.2, sorted((s * 1.0, s * 1.7))[1])]
    return upright_round("wood", [(-6.0, 0.55), (1.8, 0.6), (2.6, 1.05), (6.8, 1.1)]) + upright_round("steel", [(2.7, 1.15), (3.0, 1.15)]) + upright_round("steel", [(6.2, 1.18), (6.6, 1.18)]) + upright_round("leather", [(-5.6, 0.62), (-3.2, 0.62)]) + spikes


def knife():
    guard = [f for y in (-3.3, -2.2, -1.1, 0.0) for f in box("brass", -0.3, y - 0.5, -1.7, 0.3, y + 0.3, -1.0)]
    return plate("steel", [(-0.7, 0.8), (0.7, 0.8), (0.6, 5.0), (0.0, 6.6), (-0.7, 5.2)], 0.14) + box("wood_dark", -0.4, -3.6, -0.6, 0.4, 0.5, 0.6) + box("brass", -0.45, 0.4, -1.7, 0.45, 0.9, 1.0) + box("brass", -0.3, -4.0, -1.7, 0.3, -3.5, 0.7) + guard


def dagger():
    """A slim blade with two edges, and a grip like a bottle."""
    grip = upright_round("black", [(-3.6, 0.42), (-2.6, 0.55), (-1.0, 0.42), (0.2, 0.36)]) + [f for y in (-3.0, -2.3, -1.6, -0.9) for f in upright_round("steel", [(y, 0.58), (y + 0.14, 0.58)])]
    return plate("steel", [(-0.5, 0.7), (0.5, 0.7), (0.42, 4.6), (0.0, 7.0), (-0.42, 4.6)], 0.16) + box("bore", -0.1, 0.9, -0.06, 0.1, 5.0, 0.06) + box("brass", -0.3, 0.2, -1.4, 0.3, 0.7, 1.4) + grip + upright_round("brass", [(-4.1, 0.4), (-3.6, 0.5)])


def kukri():
    """Its blade bends forward and is widest near the end."""
    blade = plate("steel", [(-0.45, 0.6), (0.55, 0.6), (0.7, 2.6), (1.6, 4.6), (1.5, 6.4), (0.2, 7.6), (-0.7, 6.0), (-0.6, 3.4)], 0.18)
    return blade + box("wood_dark", -0.45, -3.6, -0.55, 0.45, 0.4, 0.55) + box("brass", -0.5, 0.2, -0.7, 0.5, 0.7, 0.7) + box("brass", -0.55, -4.1, -0.75, 0.55, -3.5, 0.75) + box("steel", -0.5, -1.7, -0.6, 0.5, -1.4, 0.6)


def mace():
    """An iron head with ribs on a stout stick."""
    ribs = [f for a in range(8) for f in turned(box("black", -0.22, 3.0, -1.75, 0.22, 6.2, -0.9), "y", 45 * a)]
    return upright_round("wood", [(-6.4, 0.55), (3.0, 0.6)]) + upright_round("steel", [(2.4, 0.95), (3.0, 1.3), (6.0, 1.3), (6.8, 0.8)]) + ribs + upright_round("leather", [(-6.0, 0.64), (-3.0, 0.64)]) + sweep("leather", [(0, -6.2, 0), (0.9, -7.0, 0), (0.4, -7.8, 0), (-0.4, -7.0, 0), (0, -6.2, 0)], 0.14)


def sword():
    return plate("steel", [(-0.5, 0.8), (0.5, 0.8), (0.4, 10.5), (-0.1, 12.0), (-0.5, 10.8)], 0.13) + box("black", -0.4, -3.2, -0.5, 0.4, 0.5, 0.5) + box("gold", -0.8, 0.4, -1.5, 0.8, 0.85, 1.0) + sweep("gold", [(0, 0.5, -1.4), (0, -1.0, -1.7), (0, -2.6, -1.2), (0, -3.4, -0.2)], 0.2) + box("gold", -0.5, -3.8, -0.6, 0.5, -3.1, 0.6)


def spade():
    return upright_round("wood", [(-6.2, 0.45), (2.4, 0.45)]) + box("wood", -1.4, -6.8, -0.4, 1.4, -6.1, 0.4) + turned(plate("steel", [(-1.7, 2.2), (1.7, 2.2), (1.7, 5.6), (0.9, 6.8), (-0.9, 6.8), (-1.7, 5.6)], 0.16), "y", 90) + box("steel", -0.6, 1.4, -0.55, 0.6, 3.4, 0.55)


# ribbon, its stripe, the metal and the shape
MEDALS = {
    "victoria_cross": ("maroon", "maroon", "copper", "cross"),
    "croix_de_guerre": ("signal_green", "red", "brass", "cross"),
    "st_george_cross": ("flame", "black", "steel", "cross"),
    "medal_of_honor": ("beret_blue", "beret_blue", "gold", "star"),
    "medal_of_valor": ("tank_blue", "tank_blue", "gold", "disc"),
    "iron_cross": ("black", "white", "black", "edged"),
    "bravery_medal": ("red", "white", "steel", "disc"),
    "gold_star": ("red", "red", "gold", "star"),
    "golden_kite": ("signal_green", "white", "gold", "star"),
}


def medal(ribbon, stripe, metal, shape):
    out = box(ribbon, -1.3, 0.6, -0.12, 1.3, 4.0, 0.12) + box(stripe, -0.35, 0.58, -0.16, 0.35, 4.02, 0.16) + box("steel", -1.5, 3.8, -0.2, 1.5, 4.3, 0.2)
    z = -0.2
    if shape in ("cross", "edged"):
        arm = lambda m, long, wide, z: [f for a in range(4) for f in turned(turned(plate(m, [(0.0, 0.25), (long, wide), (long, -wide), (0.0, -0.25)], 0.16), "y", 90), "z", 90 * a)]
        out += moved(arm("steel" if shape == "edged" else metal, 2.2, 1.15, z), (0, -1.5, 0))
        if shape == "edged":
            out += moved([(m, q * (1, 1, 1.5), n) for m, q, n in arm("black", 1.95, 0.9, z)], (0, -1.5, 0))
    elif shape == "star":
        tips = [(np.sin(i * np.pi / 5) * (2.2 if i % 2 == 0 else 0.95), np.cos(i * np.pi / 5) * (2.2 if i % 2 == 0 else 0.95)) for i in range(10)]
        out += moved(turned(plate(metal, tips, 0.18), "y", 90), (0, -1.5, 0))
    else:
        out += moved(lathe(metal, [(-0.18, 1.7), (0.18, 1.7)], sides=12), (0, -1.4, 0))
    return out


def fuel_tank():
    """Two bottles of fuel with the small one for the pressure between them."""
    bottle = lambda x: moved(upright_round("olive_steel", [(-4.4, 0.8), (-3.9, 1.7), (3.4, 1.7), (4.1, 0.8)]), (x, 0, 0))
    return bottle(-1.8) + bottle(1.8) + moved(upright_round("steel", [(-3.0, 0.5), (-2.7, 0.9), (4.4, 0.9), (4.8, 0.4)]), (0, 0, -1.7)) + box("webbing", -3.6, 1.2, -1.8, 3.6, 1.9, 1.8) + box("webbing", -3.6, -2.2, -1.8, 3.6, -1.5, 1.8) + sweep("black", [(0, 4.7, -1.7), (1.4, 5.4, -1.0), (1.8, 4.0, 0)], 0.25)


def night_battery():
    """A wooden box with the battery, and the cable that runs up to the lamp."""
    out = box("wood_dark", -3.2, -4.2, -1.6, 3.2, 3.4, 1.6) + box("black", -3.4, 2.6, -1.8, 3.4, 3.8, 1.8) + box("webbing", -2.4, -4.4, -1.8, -1.6, 4.0, 1.8) + box("webbing", 1.6, -4.4, -1.8, 2.4, 4.0, 1.8)
    return out + box("brass", -0.6, 3.8, -0.6, 0.6, 4.5, 0.6) + sweep("black", [(0, 4.3, 0), (1.6, 5.6, 0), (3.6, 4.6, 0), (4.2, 1.6, 0)], 0.28)


def wire_roll():
    """Barbed wire wound on a wooden drum, with a stick through it to carry it by."""
    drum = [f for y in (-2.9, 2.3) for f in upright_round("wood", [(y, 2.9), (y + 0.6, 2.9)])] + upright_round("ski_wood", [(-4.6, 0.4), (4.6, 0.4)])
    coils = [f for i, y in enumerate((-2.2, -1.4, -0.6, 0.2, 1.0, 1.8)) for f in upright_round("steel" if i % 2 else "black", [(y - 0.3, 2.2 + 0.2 * (i % 2)), (y + 0.35, 2.2 + 0.2 * (i % 2))])]
    barbs = [f for i in range(9) for f in turned(box("steel", 2.2, -2.2 + i * 0.5, -0.12, 3.0, -1.95 + i * 0.5, 0.12), "y", i * 83)]
    return drum + coils + barbs


def geophone():
    """Two wooden drums that stand on the ground, and a tube from each to the ears."""
    drums = [f for x in (-2.3, 2.3) for f in moved(upright_round("wood_dark", [(-4.2, 1.7), (-2.4, 1.7)]) + upright_round("brass", [(-2.5, 1.78), (-2.1, 1.78)]) + upright_round("brass", [(-2.1, 0.5), (-1.5, 0.5)]), (x, 0, 0))]
    tubes = [f for x in (-2.3, 2.3) for f in box("black", x - 0.25, -1.5, -0.25, x + 0.25, 2.6, 0.25)] + box("black", -2.55, 2.6, -0.25, 2.55, 3.1, 0.25)
    ears = [f for x in (-1.5, 1.5) for f in box("steel", x - 0.2, 3.1, -0.2, x + 0.2, 4.9, 0.2) + box("black_leather", x - 0.45, 4.7, -0.5, x + 0.45, 5.5, 0.5)]
    return drums + tubes + ears


def stretcher():
    """Rolled up on its two poles."""
    poles = [f for x in (-0.9, 0.9) for f in moved(upright_round("wood", [(-7.0, 0.42), (7.0, 0.42)]), (x, 0, 0))]
    roll = upright_round("canvas", [(-5.0, 1.5), (5.0, 1.5)])
    return poles + roll + [f for y in (-3.4, 3.0) for f in upright_round("leather", [(y, 1.62), (y + 0.6, 1.62)])] + box("white", -1.2, -1.2, -1.66, 1.2, 1.2, -1.4) + cross("signal_green", 0, 0, -1.66, 0.9, 0.3)


def medics_bag():
    return box("canvas", -3.0, -2.2, -1.4, 3.0, 1.8, 1.4) + box("khaki", -3.15, -0.2, -1.6, 3.15, 2.1, 1.6) + box("white", -1.2, -0.1, -1.7, 1.2, 1.9, -1.6) + cross("signal_green", 0, 0.9, -1.7, 0.85, 0.28) + sweep("webbing", [(-2.9, 2.0, 0), (-2.2, 4.4, 0), (2.2, 4.4, 0), (2.9, 2.0, 0)], 0.3) + box("brass", -0.3, -0.7, -1.7, 0.3, -0.2, -1.5)


def stew(hot):
    """A mess tin, with its handle to the side."""
    tin = upright_round("steel", [(-1.4, 1.9), (0.9, 2.05)]) + upright_round("smooth_steel", [(0.7, 2.15), (0.95, 2.15)]) + upright_round("leather" if hot else "wood_dark", [(0.95, 1.8), (1.0, 1.8)])
    bits = [f for i, (x, z) in enumerate(((-0.9, 0.3), (0.5, -0.8), (0.8, 0.7), (-0.2, -0.2), (-0.6, 1.0))) for f in box(("flame", "ski_wood", "riding_leather")[i % 3], x - 0.3, 0.9, z - 0.3, x + 0.3, 1.35, z + 0.3)]
    steam = [f for x, y in ((-0.7, 1.9), (0.5, 2.5)) for f in sweep("white", [(x, y, 0), (x + 0.3, y + 0.6, 0), (x, y + 1.2, 0)], 0.12)] if hot else []
    return tin + bits + steam + box("steel", 2.0, 0.1, -0.35, 5.2, 0.5, 0.35)


def hardtack():
    one = lambda x, y, z: box("ski_wood", x - 1.7, y, z - 1.7, x + 1.7, y + 0.7, z + 1.7) + [f for i in (-1, 0, 1) for k in (-1, 0, 1) for f in box("wood", x + i - 0.12, y + 0.68, z + k - 0.12, x + i + 0.12, y + 0.72, z + k + 0.12)]
    return one(0, -1.0, 0) + one(0.35, -0.3, 0.25) + one(-0.2, 0.4, -0.1)


def coffee():
    return upright_round("white", [(-1.5, 1.4), (1.4, 1.5)]) + upright_round("smooth_black", [(1.35, 1.52), (1.5, 1.52)]) + upright_round("wood_dark", [(1.5, 1.25), (1.53, 1.25)]) + sweep("white", [(1.4, 0.8, 0), (2.4, 0.6, 0), (2.4, -0.7, 0), (1.4, -0.9, 0)], 0.2)


def harmonica():
    holes = [f for i in range(8) for f in box("bore", -2.55 + i * 0.66, -0.25, -1.08, -2.1 + i * 0.66, 0.25, -0.95)]
    return box("smooth_steel", -3.0, 0.35, -0.9, 3.0, 0.95, 0.9) + box("smooth_steel", -3.0, -0.95, -0.9, 3.0, -0.35, 0.9) + box("wood_red", -3.1, -0.35, -1.0, 3.1, 0.35, 0.95) + holes + box("brass", -1.6, 0.94, -0.35, 1.6, 1.0, 0.35)


def manual():
    """A small cloth-bound book: covers, pages between them, a paper label and a strap."""
    covers = [f for z in (-0.95, 0.65) for f in box("olive", -2.3, -3.0, z, 2.3, 3.0, z + 0.3)]
    labels = [f for z in (-1.02, 0.92) for f in box("canvas", -1.4, 0.4, z, 1.4, 2.2, z + 0.1)]
    lines = [f for z in (-1.06, 0.98) for y, w in ((1.6, 1.0), (1.0, 0.7)) for f in box("black", -w, y, z, w, y + 0.22, z + 0.08)]
    return covers + box("olive_steel", -2.5, -3.0, -0.95, -2.1, 3.0, 0.95) + box("white", -2.1, -2.75, -0.65, 2.1, 2.75, 0.65) + labels + lines + box("leather", 1.5, -3.08, -1.08, 1.95, 3.08, 1.08) + box("brass", 1.42, -0.4, -1.16, 2.03, 0.4, 1.16)


def grappling_hook():
    """Four prongs that curl back over a shaft, with the rope tied to the ring at its lower end."""
    prong = sweep("steel", [(0, 3.6, 0), (0, 4.9, -1.2), (0, 5.0, -2.6), (0, 3.9, -3.7), (0, 2.3, -4.2)], 0.36)
    barbs = box("black", -0.22, 1.5, -4.45, 0.22, 2.5, -3.95)
    shaft = upright_round("steel", [(-3.6, 0.42), (3.4, 0.42), (4.4, 0.7)]) + upright_round("black", [(3.0, 0.72), (3.5, 0.72)])
    ring = sweep("steel", [(0, -3.5, 0), (0.9, -4.3, 0), (0.7, -5.4, 0), (-0.7, -5.4, 0), (-0.9, -4.3, 0), (0, -3.5, 0)], 0.22)
    rope = [f for i in range(4) for f in upright_round("canvas", [(-3.1 + i * 0.75, 0.72), (-2.5 + i * 0.75, 0.72)])]
    return shaft + ring + rope + [f for a in range(4) for f in turned(prong + barbs, "y", 90 * a)]


def face_paint():
    """A flat tin with its lid beside it: three colours and a thumb's mark."""
    tin = upright_round("smooth_black", [(-0.9, 2.5), (0.0, 2.6)]) + upright_round("steel", [(0.0, 2.62), (0.12, 2.62)])
    wedge = lambda m, x0, z0, x1, z1: box(m, x0, 0.1, z0, x1, 0.32, z1)
    paint = wedge("signal_green", -1.9, -1.4, -0.1, 1.4) + wedge("wood_dark", 0.1, -1.7, 1.9, -0.1) + wedge("black", 0.1, 0.1, 1.9, 1.7)
    lid = moved(turned(upright_round("olive_steel", [(-0.2, 2.7), (0.3, 2.7)]) + upright_round("brass", [(0.3, 0.9), (0.36, 0.9)]), "x", -62), (0, 1.9, 2.9))
    return tin + paint + lid


def cloth_boots():
    """Two sacks with strings, to tie round the boots."""
    one = lambda x: box("canvas", x - 1.1, -2.2, -2.6, x + 1.1, -0.4, 1.4) + box("canvas", x - 1.0, -0.6, -0.7, x + 1.0, 2.6, 1.3) + box("khaki", x - 1.2, 2.3, -0.9, x + 1.2, 2.9, 1.5) + box("leather", x - 1.12, 0.8, -0.82, x + 1.12, 1.2, 1.42) + box("leather", x - 1.2, -1.5, -1.2, x + 1.2, -1.1, -0.8) + box("leather", x - 0.2, 0.7, -1.3, x + 0.6, 1.3, -0.7)
    return one(-1.4) + one(1.4)


def paradummy():
    """A soldier of sacking with his parachute rolled up on top."""
    cloth, sack = "olive", "canvas"
    body = box(cloth, -1.8, -1.6, -1.0, 1.8, 2.4, 1.0) + box("leather", -1.9, -0.6, -1.1, 1.9, -0.1, 1.1) + box(sack, -1.3, 2.4, -1.1, 1.3, 4.8, 1.1) + box(cloth, -1.6, 4.0, -1.4, 1.6, 5.4, 1.4)
    limbs = [f for s in (-1, 1) for f in box(cloth, min(s * 1.8, s * 4.8), 1.0, -0.7, max(s * 1.8, s * 4.8), 2.3, 0.7) + box(cloth, min(s * 0.2, s * 1.7), -5.0, -0.8, max(s * 0.2, s * 1.7), -1.6, 0.8)]
    face = box("black", -0.9, 3.4, -1.2, -0.4, 3.8, -1.1) + box("black", 0.4, 3.4, -1.2, 0.9, 3.8, -1.1)
    return body + limbs + face + box("white_cloth", -2.2, 0.2, 1.0, 2.2, 3.2, 2.4) + box("webbing", -0.4, 0.0, 0.9, 0.4, 3.4, 2.6)


ITEMS = {
    "commando_dagger": dagger(),
    "kukri": kukri(),
    "trench_mace": mace(),
    "paradummy": paradummy(),
    "face_paint": face_paint(),
    "cloth_boots": cloth_boots(),
    "grappling_hook": grappling_hook(),
    "field_manual": manual(),
    "stretcher": stretcher(),
    "medics_bag": medics_bag(),
    "cold_stew": stew(False),
    "trench_stew": stew(True),
    "hardtack": hardtack(),
    "mug_of_coffee": coffee(),
    "harmonica": harmonica(),
    "night_battery": night_battery(),
    "fuel_tank": fuel_tank(),
    "backpack": backpack(),
    "field_radio": radio(),
    "ammo_pouch": pouch(),
    "binoculars": binoculars(),
    "trench_periscope": periscope(),
    "parachute": parachute(),
    "dog_tag": tag(),
    "officers_whistle": whistle(),
    "bandage": bandage(),
    "medkit": medkit(),
    "morphine": morphine(),
    "canteen": canteen(),
    "empty_canteen": canteen("feldgrau"),
    "field_rations": rations(),
    "mug_of_tea": tea(),
    "trench_club": club(),
    "trench_knife": knife(),
    "officers_sword": sword(),
    "digging_spade": spade(),
    "wire_roll": wire_roll(),
    "geophone": geophone(),
    **{k: medal(*v) for k, v in MEDALS.items()},
}

# How an icon is turned: from the front unless it is long.
TURNS = (
    {k: (0, 0, -45) for k in ("trench_club", "trench_mace", "kukri", "commando_dagger", "trench_knife", "officers_sword", "digging_spade", "morphine", "stretcher")}
    | {k: (180, 0, 0) for k in (*MEDALS, "dog_tag")}
    | {k: (160, 20, 0) for k in ("backpack", "fuel_tank", "night_battery", "medkit", "ammo_pouch", "field_radio", "medics_bag", "harmonica", "field_manual")}
    | {"face_paint": (50, 20, 0), "cloth_boots": (20, 145, 0), "paradummy": (160, 20, 0)}
    | {"binoculars": (40, 150, 0), "wire_roll": (25, 0, -35), "geophone": (15, 25, 0), "officers_whistle": (20, 60, 0)}
)


# ---------------------------------------------------------------- on the body


def chest_medals(n):
    out = []
    for i, (ribbon, metal) in enumerate((("red", "gold"), ("beret_blue", "steel"), ("signal_green", "brass"))[:n]):
        x = 1.0 + i * 1.35
        out += b(ribbon, x, 2.0, -3.75, x + 1.0, 3.3, -3.4) + b(metal, x + 0.05, 3.3, -3.85, x + 0.95, 4.2, -3.4)
    return out


CANOPY = 2.5


def canopy():
    """The dome over the wearer's head, open below, and its lines."""
    rings_ = [(0.0, 40.0), (7.0, 36.0), (13.0, 27.0), (17.0, 14.0), (18.5, 3.0)]
    dome = lathe("white_cloth", [(-y, r) for y, r in rings_], cap=(False, True), sides=12)
    dome += [(m, q * 0.99, -n) for m, q, n in lathe("canvas", [(-y, r) for y, r in rings_], cap=(False, True), sides=12)]
    out = moved(turned(dome, "x", 90), (0, 56, 0))
    for i in range(12):
        a = np.pi / 6 * i + np.pi / 12
        s = -1 if np.cos(a) < 0 else 1
        out += sweep("canvas", [(s * 4.0, 0.5, 0.0), (39.0 * np.cos(a), 56.2, 39.0 * np.sin(a))], 0.16)
    # A model reaches 32 at most: src/client/worn.rs draws this one as many times larger.
    return [(m, q / CANOPY, n) for m, q, n in out]


def painted_face():
    """Dark stripes across the face, over the hat layer that a skin may have."""
    z = -4.62
    front = b("signal_green", -4.6, -6.6, z, 0.6, -5.6, -4.5) + b("black", -1.2, -5.7, z - 0.04, 4.6, -4.9, -4.5) + b("wood_dark", -4.6, -3.0, z, -1.0, -1.9, -4.5)
    front += b("signal_green", 1.2, -3.0, z, 4.6, -2.0, -4.5) + b("black", -2.6, -1.3, z, 1.6, -0.5, -4.5)
    sides = b("signal_green", -4.64, -6.6, -4.6, -4.5, -5.6, -0.6) + b("wood_dark", -4.64, -3.0, -4.6, -4.5, -1.9, -1.4) + b("black", 4.5, -5.7, -4.6, 4.64, -4.9, -1.0) + b("signal_green", 4.5, -3.0, -4.6, 4.64, -2.0, -0.4)
    return front + sides


def wrapped_foot():
    return b("canvas", -3.2, 7.6, -3.25, 3.2, 12.35, 3.2) + b("khaki", -3.3, 11.0, -3.9, 3.3, 12.4, 3.3) + b("leather", -3.34, 8.6, -3.4, 3.34, 9.2, 3.34) + b("leather", -3.4, 10.4, -3.5, 3.4, 11.0, 3.4) + b("khaki", -3.4, 7.0, -3.4, 3.4, 7.9, 3.4)


WORN = {
    "face_paint": {"head": painted_face()},
    "cloth_boots": {"right_leg": wrapped_foot(), "left_leg": wrapped_foot()},
    "medics_bag": b("canvas", 3.9, 9.4, -3.0, 6.6, 14.6, 3.0) + b("khaki", 3.8, 9.0, -3.2, 6.9, 12.0, 3.2) + b("white", 6.85, 9.6, -1.4, 7.0, 12.2, 1.4) + b("signal_green", 6.95, 10.6, -1.1, 7.1, 11.2, 1.1) + b("signal_green", 6.95, 9.8, -0.3, 7.1, 12.0, 0.3)
    + slanted("webbing", 5.0, 9.4, -4.0, -1.4, 3.15, 3.55, 0.9) + slanted("webbing", 5.0, 9.4, -4.0, -1.4, -3.55, -3.15, 0.9) + b("webbing", -4.4, -1.5, -3.5, -3.2, -1.1, 3.5),
    "night_battery": b("wood_dark", -3.4, 0.4, 3.0, 3.4, 8.6, 6.4) + b("black", -3.7, -0.4, 2.9, 3.7, 0.8, 6.7) + pair("webbing", 1.6, -0.6, 3.0, 2.4, 8.8, 6.6) + b("brass", -0.6, -1.0, 4.4, 0.6, -0.4, 5.6) + b("black", 0.4, -1.4, 4.7, 4.6, -0.8, 5.3) + b("black", 4.0, -1.0, 4.7, 4.6, 5.0, 5.3)
    + pair("leather", 2.6, -1.3, -3.5, 3.9, 7.4, -3.1) + pair("leather", 2.6, -1.5, -3.5, 3.9, -1.0, 3.2),
    "fuel_tank": [f for s in (-1, 1) for f in b("olive_steel", min(s * 0.3, s * 4.2), -1.0, 3.2, max(s * 0.3, s * 4.2), 9.4, 7.0) + b("olive_steel", min(s * 0.9, s * 3.6), -1.7, 3.8, max(s * 0.9, s * 3.6), -1.0, 6.4) + b("olive_steel", min(s * 0.9, s * 3.6), 9.4, 3.8, max(s * 0.9, s * 3.6), 10.1, 6.4)]
    + b("steel", -1.1, -0.4, 6.8, 1.1, 8.0, 9.0) + b("webbing", -4.4, 1.4, 3.0, 4.4, 2.4, 7.2) + b("webbing", -4.4, 6.2, 3.0, 4.4, 7.2, 7.2) + b("brass", -0.4, -1.2, 7.4, 0.4, -0.4, 8.4) + b("black", 3.4, 8.2, 2.0, 4.8, 9.4, 6.0)
    + pair("leather", 2.6, -1.3, -3.5, 3.9, 8.4, -3.1) + pair("leather", 2.6, -1.5, -3.5, 3.9, -1.0, 3.2),
    "field_radio": b("helmet_green", -4.2, -1.6, 3.0, 4.2, 9.4, 7.2) + b("olive", -4.4, -2.0, 2.9, 4.4, -0.8, 7.4) + b("black", -3.4, 1.0, 7.1, 0.4, 3.4, 7.35) + b("black", 1.4, 1.2, 7.1, 3.2, 3.0, 7.7)
    + b("black", -3.2, 5.0, 7.1, -1.6, 6.6, 7.6) + b("black", 1.4, 5.0, 7.1, 3.0, 6.6, 7.6) + b("steel", 3.2, -14.0, 5.6, 3.6, -2.0, 6.0) + b("brass", 3.1, -14.6, 5.5, 3.7, -14.0, 6.1)
    + b("black", -5.4, 0.6, 4.2, -4.2, 6.0, 5.6) + pair("leather", 2.6, -1.3, -3.5, 3.9, 8.4, -3.1) + pair("leather", 2.6, -1.5, -3.5, 3.9, -1.0, 3.2),
    "backpack": b("canvas", -4.2, -0.2, 3.0, 4.2, 8.8, 6.6) + b("webbing", -4.4, -0.4, 3.0, 4.4, 3.4, 6.9) + b("khaki", -4.7, -2.6, 3.2, 4.7, -0.3, 5.6) + pair("leather", 1.8, 2.6, 6.8, 2.8, 5.6, 7.15) + pair("brass", 1.7, 4.6, 7.0, 2.9, 5.4, 7.3) + pair("leather", 2.6, -1.3, -3.5, 3.9, 7.4, -3.1) + pair("leather", 2.6, -1.5, -3.5, 3.9, -1.0, 3.2),
    "ammo_pouch": pair("riding_leather", 1.0, 8.6, -5.2, 2.9, 11.6, -3.2) + pair("riding_leather", 3.0, 8.6, -5.2, 4.9, 11.6, -3.2) + pair("leather", 0.9, 8.4, -5.4, 5.0, 9.6, -3.2) + pair("brass", 1.7, 9.5, -5.55, 2.2, 10.0, -5.2) + pair("brass", 3.7, 9.5, -5.55, 4.2, 10.0, -5.2),
    "binoculars": pair("black", 0.35, 4.6, -5.4, 1.9, 7.4, -3.7) + pair("steel", 0.25, 7.2, -5.5, 2.0, 7.7, -3.6) + b("black", -0.5, 5.2, -5.0, 0.5, 6.2, -4.0) + slanted("black_leather", -3.0, -1.0, -1.1, 5.0, 3.35, 3.65, 0.5) + slanted("black_leather", 3.0, -1.0, 1.1, 5.0, 3.35, 3.65, 0.5),
    "parachute": b("canvas", -4.4, 9.0, 3.0, 4.4, 13.2, 6.4) + b("webbing", -4.55, 10.6, 3.0, 4.55, 11.4, 6.6) + pair("webbing", 3.9, -1.2, -3.55, 4.9, 11.0, -3.1) + b("webbing", -4.8, 4.0, -3.6, 4.8, 4.8, -3.1) + b("steel", -0.6, 3.8, -3.8, 0.6, 5.0, -3.4),
    "dog_tag": b("steel", -0.6, 2.4, -3.75, 0.5, 3.9, -3.4) + slanted("steel", -1.6, -1.0, -0.1, 2.5, 3.3, 3.5, 0.18) + slanted("steel", 1.6, -1.0, 0.0, 2.5, 3.3, 3.5, 0.18),
    "m2_mortar": slanted("olive_steel", -4.6, -3.6, 4.6, 12.6, 4.0, 5.6, 1.7) + b("steel", -3.2, 0.6, 5.7, 3.2, 6.6, 6.5) + b("steel", -0.9, 2.7, 6.4, 0.9, 4.5, 7.3)
    + slanted("olive_steel", 4.2, -2.8, -3.2, 11.0, 3.2, 3.9, 0.8) + slanted("olive_steel", 3.2, -3.0, -4.2, 10.4, 3.2, 3.9, 0.8) + b("webbing", -4.4, 7.4, 3.0, 4.4, 8.4, 6.0)
    + pair("leather", 2.6, -1.3, -3.5, 3.9, 8.4, -3.1) + pair("leather", 2.6, -1.5, -3.5, 3.9, -1.0, 3.2),
    "medals_1": chest_medals(1),
    "medals_2": chest_medals(2),
    "medals_3": chest_medals(3),
    "canopy": canopy(),
}
