"""What is thrown and worn. A grenade stands about the origin. Headgear is built in pixels of a
player's head, which reaches from -4 to 4 each way with the face at -z, then made 1.6 times as big:
the game draws what is worn on the head at 0.625."""

import numpy as np

from .parts import *

HEAD = 1.6


def box(material, x0, y0, z0, x1, y1, z1):
    return block(material, (x0, y0, z0), (x1, y1, z1))


def worn(*shapes):
    return [(m, q * HEAD, n) for shape in shapes for m, q, n in shape]


def upright_round(material, profile):
    """A profile of (height, radius) turned about the upright."""
    return turned(lathe(material, [(-y, r) for y, r in profile]), "x", 90)


# ---------------------------------------------------------------- grenades


def lever():
    return sweep("steel", [(0.2, 2.15, 0), (0.95, 2.0, 0), (1.45, 0.9, 0), (1.45, -0.6, 0)], 0.12) + sweep(
        "brass", [(-0.35, 1.9, 0), (-0.9, 2.2, 0), (-1.2, 1.8, 0), (-0.9, 1.4, 0), (-0.35, 1.9, 0)], 0.07
    )


def pineapple(body, groove, levels, r):
    out = upright_round(groove, [(-1.6, r * 0.6), (-1.2, r * 0.92), (1.1, r * 0.92), (1.6, r * 0.55)])
    for i in range(levels):
        y = -1.25 + i * 2.4 / levels
        out += upright_round(body, [(y, r), (y + 2.4 / levels - 0.18, r)])
    return out


def stick(at=(0, 0, 0)):
    out = upright_round("helmet_grey", [(1.0, 0.85), (3.4, 0.85)]) + upright_round("steel", [(3.4, 0.88), (3.6, 0.88)])
    out += box("steel", 0.8, 1.3, -0.25, 1.0, 3.0, 0.25)
    out += upright_round("wood_light", [(-3.4, 0.36), (1.0, 0.36)]) + upright_round("steel", [(-3.7, 0.42), (-3.3, 0.42)])
    return moved(out, at)


def canister(body, band):
    out = upright_round(body, [(-1.9, 1.05), (1.6, 1.05)]) + upright_round(band, [(0.2, 1.09), (0.8, 1.09)])
    out += upright_round("steel", [(-2.0, 1.12), (-1.8, 1.12)]) + upright_round("steel", [(1.5, 1.12), (1.7, 1.12)])
    return out + upright_round("steel", [(1.7, 0.45), (2.2, 0.45)]) + lever()


def cartridge_(tip):
    return upright_round("brass", [(-1.3, 0.72), (-1.1, 0.72)]) + upright_round("brass", [(-1.1, 0.6), (-0.4, 0.6)]) + upright_round(tip, [(-0.4, 0.58), (1.3, 0.58)])


def pigeon():
    """Wings out, a message tube on one leg. It flies towards -z."""
    wing = lambda s: box("pigeon", s * 1.0, 0.5, -1.4, s * 3.4, 0.9, 1.2) + box("pigeon_dark", s * 3.4, 0.6, -1.0, s * 5.4, 0.9, 1.0)
    return [
        *box("pigeon", -1.1, -0.9, -2.0, 1.1, 1.0, 1.8),
        *box("pigeon_dark", -0.8, -0.2, 1.8, 0.8, 0.3, 3.9),
        *box("signal_green", -0.85, 0.2, -2.7, 0.85, 1.3, -1.7),
        *box("pigeon_dark", -0.8, 0.9, -3.4, 0.8, 2.3, -1.9),
        *box("white", -0.35, 1.3, -4.0, 0.35, 1.7, -3.4),
        *[f for s in (-1, 1) for f in box("flame", s * 0.75, 1.6, -3.0, s * 0.95, 2.0, -2.6)],
        *wing(-1), *wing(1),
        *[f for s in (-1, 1) for f in box("red", s * 0.45, -1.7, -0.3, s * 0.75, -0.9, 0.0)],
        *box("brass", 0.3, -1.6, -0.5, 0.9, -1.1, 0.4),
    ]


def ski_pole():
    basket = box("leather", -1.4, -7.6, -0.3, 1.4, -7.1, 0.3) + box("leather", -0.3, -7.6, -1.4, 0.3, -7.1, 1.4)
    grip = box("leather", -0.45, 5.0, -0.45, 0.45, 7.6, 0.45) + sweep("leather", [(0, 7.0, 0.4), (0, 6.3, 1.4), (0, 5.2, 0.4)], 0.14)
    return box("ski_wood", -0.3, -8.4, -0.3, 0.3, 7.6, 0.3) + box("steel", -0.16, -9.6, -0.16, 0.16, -8.4, 0.16) + basket + grip


def skis():
    """A pair, carried together with their tips up."""
    one = lambda x: [
        *box("ski_wood", x - 0.75, -8.0, -0.15, x + 0.75, 7.0, 0.15),
        *box("ski_wood", x - 0.7, 6.9, -0.45, x + 0.7, 8.0, -0.05),
        *box("ski_wood", x - 0.5, 7.9, -0.95, x + 0.5, 8.8, -0.35),
        *box("ski_dark", x - 0.78, -6.6, -0.18, x + 0.78, -5.9, 0.18),
        *box("ski_dark", x - 0.78, 5.0, -0.18, x + 0.78, 5.7, 0.18),
        *box("steel", x - 0.85, -0.4, -0.7, x + 0.85, 0.5, 0.2),
        *box("black_leather", x - 0.9, 0.0, -0.95, x + 0.9, 0.35, 0.1),
        *box("black_leather", x - 0.9, -2.2, -0.7, x + 0.9, -1.8, 0.1),
    ]
    return one(-0.95) + one(0.95)


def wire_cutters():
    grips = [f for s in (-1, 1) for f in sweep("red", [(s * 0.25, 0.6, 0), (s * 0.95, -1.4, 0), (s * 1.0, -4.6, 0)], 0.36)]
    jaws = [f for s in (-1, 1) for f in box("steel", *sorted((s * 0.08, s * 0.95))[:1], 0.9, -0.3, sorted((s * 0.08, s * 0.95))[1], 3.2, 0.3)]
    return grips + jaws + box("black", -0.6, 0.3, -0.42, 0.6, 1.3, 0.42)


def pioneer_hammer():
    """A heavy hammer: an iron head, flat at one end and a wedge at the other, on an ash handle."""
    head = box("steel", -2.9, 2.6, -1.0, 1.9, 4.6, 1.0) + box("black", -3.3, 2.4, -1.2, -2.7, 4.8, 1.2) + box("steel", 1.9, 2.9, -0.7, 2.8, 4.3, 0.7) + box("steel", 2.8, 3.2, -0.4, 3.6, 4.0, 0.4)
    handle = box("ski_wood", -0.5, -6.4, -0.45, 0.5, 5.1, 0.45) + box("black_leather", -0.62, -6.2, -0.57, 0.62, -3.4, 0.57) + box("steel", -0.62, 4.6, -0.6, 0.62, 5.0, 0.6)
    return head + handle


def mine_detector():
    """The coil at the end of a long pole, its battery box by the hand."""
    coil = box("helmet_green", -3.0, -8.0, -3.0, 3.0, -7.4, 3.0) + box("black", -1.8, -7.5, -1.8, 1.8, -7.2, 1.8)
    pole = box("ski_wood", -0.3, -7.3, -0.3, 0.3, 7.0, 0.3) + box("steel", -0.45, -7.3, -0.45, 0.45, -5.6, 0.45)
    return coil + pole + box("helmet_green", -1.1, 2.6, 0.3, 1.1, 5.4, 1.9) + box("brass", -0.4, 4.4, 1.9, 0.4, 5.0, 2.1)


def blasting_machine():
    case = box("wood_dark", -2.4, -2.6, -1.7, 2.4, 1.6, 1.7) + box("steel", -2.5, -2.7, -1.8, 2.5, -2.2, 1.8) + box("steel", -2.5, 1.2, -1.8, 2.5, 1.7, 1.8)
    return case + box("steel", -0.25, 1.7, -0.25, 0.25, 4.4, 0.25) + box("wood", -1.9, 4.2, -0.4, 1.9, 5.0, 0.4) + box("brass", -1.6, 1.7, 0.8, -1.0, 2.2, 1.4) + box("brass", 1.0, 1.7, 0.8, 1.6, 2.2, 1.4)


GRENADES = {
    "bazooka_rocket": upright_round("olive_steel", [(-3.6, 0.45), (0.8, 0.45), (1.4, 1.0), (3.4, 1.0), (4.8, 0.1)]) + upright_round("ochre", [(1.9, 1.04), (2.3, 1.04)]) + [f for a in (0, 60, 120) for f in turned(box("steel", -1.05, -4.4, -0.08, 1.05, -2.6, 0.08), "y", a)],
    "piat_bomb": upright_round("olive_steel", [(-2.0, 0.4), (0.2, 0.5), (1.6, 1.4), (3.4, 1.3), (4.2, 0.4)]) + upright_round("ochre", [(1.9, 1.43), (2.3, 1.43)]) + upright_round("steel", [(-3.6, 1.15), (-2.0, 1.15)]) + upright_round("steel", [(4.2, 0.35), (4.7, 0.35)]),
    "flame_fuel": box("olive_steel", -1.9, -3.0, -1.1, 1.9, 2.2, 1.1) + box("red", -1.95, -1.4, -1.15, 1.95, -0.2, 1.15) + box("steel", 0.8, 2.2, -0.4, 1.6, 3.0, 0.4) + box("black", -1.5, 2.2, -0.2, 0.3, 2.9, 0.2),
    "wire_cutters": wire_cutters(),
    "pioneer_hammer": pioneer_hammer(),
    "mine_detector": mine_detector(),
    "blasting_machine": blasting_machine(),
    "sticky_bomb": upright_round("canvas", [(-0.2, 0.9), (0.3, 1.5), (1.4, 1.8), (2.5, 1.5), (3.0, 0.9)]) + upright_round("wood", [(-3.6, 0.45), (-0.2, 0.45)]) + upright_round("steel", [(-0.5, 0.7), (-0.1, 0.7)]),
    "molotov": upright_round("glass", [(-2.2, 1.0), (0.4, 1.0), (1.1, 0.45), (2.2, 0.42)]) + upright_round("ochre", [(-2.0, 1.03), (-0.6, 1.03)]) + box("white_cloth", -0.35, 2.1, -0.35, 0.35, 3.2, 0.35) + box("flame", -0.25, 3.1, -0.25, 0.3, 3.7, 0.25),
    "rifle_grenade": upright_round("helmet_grey", [(-0.4, 0.8), (1.6, 0.8), (2.4, 0.3)]) + upright_round("steel", [(-3.4, 0.4), (-0.4, 0.4)]) + upright_round("brass", [(0.2, 0.84), (0.6, 0.84)]),
    "messenger_pigeon": pigeon(),
    "skis": skis(),
    "ski_pole": ski_pole(),
    "mills_bomb": pineapple("helmet_green", "black", 4, 1.25) + upright_round("brass", [(1.5, 0.5), (1.9, 0.5)]) + upright_round("brass", [(-1.9, 0.55), (-1.5, 0.55)]) + lever(),
    "f1_grenade": pineapple("helmet_blue", "black", 5, 1.12) + upright_round("copper", [(1.5, 0.5), (2.4, 0.4)]) + lever(),
    "stick_grenade": stick(),
    "egg_grenade": upright_round("black", [(-1.5, 0.6), (-1.0, 0.95), (0.7, 0.95), (1.2, 0.6)]) + upright_round("black", [(-0.35, 1.02), (0.05, 1.02)]) + upright_round("brass", [(1.2, 0.35), (2.0, 0.35)]),
    "no69_grenade": upright_round("black", [(-1.7, 0.95), (0.9, 0.95)]) + upright_round("black", [(0.9, 0.8), (1.9, 0.62)]) + upright_round("canvas", [(-0.6, 1.0), (-0.1, 1.0)]) + upright_round("steel", [(1.9, 0.4), (2.2, 0.4)]),
    "bundled_charge": stick()
    + [f for i in range(6) for f in moved(upright_round("helmet_grey", [(1.0, 0.8), (3.3, 0.8)]), (1.65 * np.cos(i * np.pi / 3), 0, 1.65 * np.sin(i * np.pi / 3)))]
    + upright_round("canvas", [(1.6, 2.5), (1.95, 2.5)])
    + upright_round("canvas", [(2.5, 2.5), (2.85, 2.5)]),
    "smoke_grenade": canister("helmet_grey", "white"),
    "incendiary_grenade": upright_round("glass", [(-1.8, 0.95), (0.6, 0.95), (1.2, 0.45), (1.9, 0.4)]) + upright_round("flame", [(-1.6, 0.98), (-0.2, 0.98)]) + upright_round("steel", [(1.9, 0.46), (2.1, 0.46)]) + box("canvas", -0.2, 2.1, -0.2, 0.2, 2.7, 0.2),
    "tear_gas_grenade": canister("canvas", "white"),
    "chlorine_grenade": canister("helmet_grey", "chlorine"),
    "phosgene_grenade": canister("helmet_grey", "black"),
    "mustard_gas_grenade": canister("helmet_grey", "mustard"),
    "white_flare": cartridge_("white"),
    "red_flare": cartridge_("red"),
    "green_flare": cartridge_("signal_green"),
}

# Short, with a barrel as wide as a cup.
FLARE_PISTOL = (
    hollow("brass", 0.72, 0.55, -5.2, 0.4, depth=2.0)
    + lathe("brass", [(-5.35, 0.62), (-5.3, 0.82), (-4.9, 0.82), (-4.85, 0.72)], cap=(False, True))
    + plate("brass", [(-0.6, 0.62), (1.3, 0.62), (2.0, 0.2), (2.2, -0.6), (1.5, -1.2), (-1.0, -1.0)], 0.42)
    + plate("grip", [(1.0, -0.9), (2.3, -0.5), (3.2, -3.4), (2.0, -3.8)], 0.44)
    + sweep("brass", [(0, -0.95, -0.7), (0, -1.9, -0.5), (0, -2.0, 0.5), (0, -1.6, 1.2)], 0.09, flat=2.0)
    + sweep("steel", [(0, -0.9, 0.3), (0, -1.6, 0.2)], 0.09)
    + plate("steel", [(1.4, 0.4), (2.2, 0.3), (2.6, 0.9), (2.2, 1.1)], 0.12)
)


# ---------------------------------------------------------------- headgear


def strap():
    sides = [box("leather", s * 4.12, -3.9, -0.6, s * 4.32, 1.6, 0.2) for s in (-1, 1)]
    return [f for b in sides for f in b] + box("leather", -4.32, -4.3, -0.6, 4.32, -4.05, 0.2)


def brodie(steel):
    return worn(box(steel, -4.6, 1.7, -4.6, 4.6, 4.3, 4.6), box(steel, -3.6, 4.3, -3.6, 3.6, 5.2, 3.6), box(steel, -6.4, 1.3, -6.6, 6.4, 1.8, 6.6), strap())


def adrian(steel, badge):
    return worn(
        box(steel, -4.7, 0.9, -4.7, 4.7, 4.4, 4.7),
        box(steel, -3.7, 4.4, -3.9, 3.7, 5.3, 3.9),
        box(steel, -0.6, 5.0, -3.4, 0.6, 6.2, 4.4),
        box(steel, -4.4, 0.8, -6.3, 4.4, 1.35, -4.6),
        box(steel, -4.4, 0.3, 4.6, 4.4, 1.2, 6.0),
        box(badge, -0.9, 1.9, -5.0, 0.9, 3.9, -4.6),
        strap(),
    )


def stahlhelm():
    m = "helmet_grey"
    return worn(
        box(m, -4.8, 0.6, -4.8, 4.8, 4.6, 4.8),
        box(m, -3.9, 4.6, -4.0, 3.9, 5.5, 4.0),
        box(m, -5.7, -1.8, -1.4, -4.75, 0.9, 5.7),
        box(m, 4.75, -1.8, -1.4, 5.7, 0.9, 5.7),
        box(m, -4.8, -1.8, 4.75, 4.8, 0.9, 5.7),
        box(m, -5.0, 0.3, -6.1, 5.0, 0.95, -4.7),
        box("steel", -5.5, 2.4, -1.4, -4.75, 3.3, -0.5),
        box("steel", 4.75, 2.4, -1.4, 5.5, 3.3, -0.5),
        strap(),
    )


def cap(cloth, band, metal):
    return worn(
        box(band, -4.55, 2.0, -4.55, 4.55, 3.7, 4.55),
        box(cloth, -5.5, 3.7, -5.7, 5.5, 5.1, 5.3),
        box(cloth, -4.8, 5.1, -5.4, 4.8, 5.9, -2.2),
        box("black", -4.0, 1.7, -6.7, 4.0, 2.2, -4.5),
        box(metal, -4.0, 2.2, -4.8, 4.0, 2.55, -4.5),
        box(metal, -0.7, 2.8, -4.95, 0.7, 4.4, -4.5) if metal != "leather" else box("brass", -0.7, 2.8, -4.95, 0.7, 4.2, -4.5),
    )


def kepi(cloth, band, metal):
    return worn(
        box(band, -4.5, 1.8, -4.5, 4.5, 3.5, 4.5),
        box(metal, -4.6, 3.4, -4.6, 4.6, 3.75, 4.6),
        box(cloth, -4.4, 3.75, -4.3, 4.4, 5.7, 4.4),
        box(metal, -4.5, 5.55, -4.4, 4.5, 5.85, 4.5),
        box(cloth, -4.1, 5.8, -4.0, 4.1, 6.1, 4.1),
        box("black", -3.9, 1.5, -6.5, 3.9, 2.0, -4.4),
        box("brass", -0.8, 2.1, -4.8, 0.8, 3.2, -4.4),
    )


def field_cap(cloth):
    return worn(
        box(cloth, -4.5, 1.6, -4.5, 4.5, 5.5, 4.5),
        box(cloth, -4.8, 1.5, -4.0, 4.8, 3.7, 4.8),
        box("black", -3.9, 1.3, -6.4, 3.9, 1.8, -4.4),
        box("brass", -0.6, 3.9, -4.8, 0.6, 5.0, -4.4),
        box("brass", -0.9, 2.3, -4.75, -0.4, 2.8, -4.4),
        box("brass", 0.4, 2.3, -4.75, 0.9, 2.8, -4.4),
    )


def pickelhaube():
    return worn(
        box("black", -4.7, 1.2, -4.7, 4.7, 4.4, 4.7),
        box("black", -3.7, 4.4, -3.8, 3.7, 5.3, 3.8),
        box("black", -4.3, 0.9, -6.2, 4.3, 1.4, -4.6),
        box("black", -4.3, 0.6, 4.6, 4.3, 1.4, 5.9),
        box("brass", -4.4, 0.8, -6.35, 4.4, 1.05, -6.1),
        box("brass", -1.6, 1.7, -5.0, 1.6, 4.0, -4.6),
        box("brass", -1.1, 5.2, -1.1, 1.1, 5.6, 1.1),
        box("brass", -0.7, 5.6, -0.7, 0.7, 6.6, 0.7),
        box("brass", -0.35, 6.6, -0.35, 0.35, 8.8, 0.35),
        strap(),
    )


def papakha(cloth):
    return worn(box("fur", -4.9, 1.3, -4.9, 4.9, 6.0, 4.9), box(cloth, -4.4, 6.0, -4.4, 4.4, 6.4, 4.4), box("brass", -0.7, 3.2, -5.15, 0.7, 4.6, -4.8))


def campaign(cloth):
    return worn(
        box(cloth, -7.0, 1.6, -7.2, 7.0, 2.1, 7.2),
        box(cloth, -4.5, 2.1, -4.5, 4.5, 5.0, 4.5),
        box(cloth, -2.9, 5.0, -2.9, 2.9, 6.5, 2.9),
        box("brass", -4.65, 2.1, -4.65, 4.65, 2.65, 4.65),
    )


def gas_mask():
    eyes = [f for s in (-1, 1) for f in box("steel", s * 0.7, -1.4, -5.2, s * 3.5, 1.3, -4.4) + box("glass", s * 1.1, -1.0, -5.35, s * 3.1, 0.9, -5.1)]
    straps = [f for s in (-1, 1) for f in box("leather", s * 4.1, -0.5, -4.2, s * 4.35, 0.4, 4.2) + box("leather", s * 2.4, 4.1, -4.2, s * 3.1, 4.35, 4.2)]
    nose = turned(lathe("helmet_grey", [(-3.0, 1.55), (0.6, 1.55)]) + lathe("steel", [(-3.15, 1.3), (-2.9, 1.65), (-2.5, 1.65)]), "x", -25)
    return worn(
        box("canvas", -4.4, -4.5, -4.8, 4.4, 2.2, -2.6),
        eyes,
        straps,
        box("leather", -4.35, -0.5, 4.1, 4.35, 0.4, 4.35),
        box("leather", 2.4, 0.3, 4.1, 3.1, 4.35, 4.35),
        box("leather", -3.1, 0.3, 4.1, -2.4, 4.35, 4.35),
        moved(nose, (0, -3.2, -5.2)),
    )


def ghillie_hood(main, dark, light):
    out = [
        box(main, -4.7, 3.9, -4.7, 4.7, 5.0, 4.8),
        box(main, -4.9, -4.2, -3.2, -4.15, 4.2, 4.8),
        box(main, 4.15, -4.2, -3.2, 4.9, 4.2, 4.8),
        box(main, -4.7, -4.2, 4.15, 4.7, 4.2, 5.0),
        box(main, -4.6, 1.8, -5.0, 4.6, 4.2, -4.2),
        box("canvas", -4.3, -4.4, -4.6, 4.3, -1.6, -4.15),
    ]
    rng = np.random.default_rng(1916)
    for i in range(46):
        a = rng.uniform(0, 2 * np.pi)
        x, z = np.clip([7 * np.cos(a), 7 * np.sin(a)], -5.05, 5.05)
        low, long = rng.uniform(-3.6, 3.2), rng.uniform(1.4, 2.8)
        if z < -4 and low < 1.6:  # not before the eyes
            low = 1.7
        m = (main, light, dark)[i % 3]
        out.append(box(m, x - 0.32, low, z - 0.32, x + 0.32, min(low + long, 5.4), z + 0.32))
    for i in range(14):
        x, z = rng.uniform(-4, 4, 2)
        m = (light, dark)[i % 2]
        out.append(box(m, x - 0.9, 4.8, z - 0.35, x + 0.9, rng.uniform(5.2, 5.9), z + 0.35))
    return worn(*out)


def mountain_cap(cloth):
    """A field cap with snow goggles pushed up on it."""
    lens = lambda s: box("steel", s * 0.5, 2.4, -5.5, s * 3.3, 4.6, -4.6) + box("glass", s * 0.9, 2.8, -5.7, s * 2.9, 4.2, -5.4)
    return worn(
        box(cloth, -4.5, 1.6, -4.5, 4.5, 5.5, 4.5),
        box(cloth, -4.8, -2.4, -2.6, -4.2, 3.2, 4.8),
        box(cloth, 4.2, -2.4, -2.6, 4.8, 3.2, 4.8),
        box(cloth, -4.8, -2.4, 4.2, 4.8, 3.2, 4.8),
        box("black", -3.9, 1.2, -6.6, 3.9, 1.7, -4.4),
        box("leather", -4.95, 3.0, -4.7, 4.95, 3.9, 4.95),
        lens(-1), lens(1), box("steel", -0.5, 3.2, -5.2, 0.5, 3.7, -4.6),
    )


HELMET = {"khaki": "helmet_green", "olive": "olive", "horizon_blue": "helmet_blue", "italian": "italian"}


def hat(kind, cloth, rank):
    general = rank == "general"
    metal = "brass" if general else "leather"
    if kind == "brodie":
        return brodie(HELMET[cloth])
    if kind == "adrian":
        return adrian(HELMET[cloth], "brass" if cloth == "horizon_blue" else "black")
    if kind == "cap":
        return cap(cloth, "felt_red" if general else cloth, metal)
    if kind == "kepi":
        top = "felt_red" if general and cloth == "horizon_blue" else cloth
        band = {"horizon_blue": "navy"}.get(cloth, "felt_red") if general else cloth
        return kepi(top, band, "brass")
    if kind in ("field_cap", "papakha", "campaign", "mountain_cap"):
        return globals()[kind](cloth)
    return {"stahlhelm": stahlhelm, "pickelhaube": pickelhaube}[kind]()


def same(turn, at, scale):
    return {"rotation": list(turn), "translation": list(at), "scale": [scale] * 3}


def held(first, third, ground):
    out = {"firstperson_righthand": first, "thirdperson_righthand": third, "ground": ground}
    return out | {k.replace("right", "left"): v for k, v in out.items() if "right" in k}


GRENADE_SHOWN = held(same((0, -15, 10), (1.5, 3.4, 0.5), 0.85), same((0, 0, 0), (0, 2.5, 0.5), 0.8), same((0, 0, 0), (0, 3, 0), 0.8))
HOOK_SHOWN = held(same((0, -15, 10), (1.8, 2.6, 0.5), 0.6), same((0, 0, 0), (0, 2.5, 0.5), 0.8), same((0, 0, 0), (0, 3, 0), 0.8))
# Something large, carried by its top.
PACK_SHOWN = held(same((5, 200, 0), (2.0, 2.0, 0.0), 0.5), same((0, 0, 0), (0, 1.0, 0.5), 0.6), same((0, 0, 0), (0, 3, 0), 0.6))
SKIS_SHOWN = held(same((0, 0, 0), (0, 3.4, 0.5), 1.0), same((0, 20, 12), (1.0, 3.0, 0), 0.75), same((0, 0, 90), (0, 3, 0), 0.9))
PISTOL_SHOWN = held(same((0, 2, 0), (1.0, 3.6, -1.0), 0.9), same((0, 0, 0), (0, 3.6, 1.6), 0.85), same((0, 0, 0), (0, 3, 0), 0.7))
HAT_SHOWN = held(same((10, 160, 0), (1.5, 2.5, 0), 0.42), same((0, 0, 0), (0, 2.0, 0), 0.4), same((0, 0, 0), (0, 2, 0), 0.45)) | {"head": same((0, 0, 0), (0, 0, 0), 1.0)}
