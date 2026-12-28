"""The uniform a player puts together: its cuts, the colours they come in, and outfits to start from.

A cut is made of grey cloth or grey steel, which the game colours as it does leather armour. What is
not cloth (straps, buttons, boots' leather) keeps its own colour."""

import functools
import json

import numpy as np

import bake
import cloth
from models import gear as shapes, uniform, ww2 as later

CLOTH, CAMO, STEEL = "dye_cloth", "dye_camo", "dye_steel"
DYED = (CLOTH, CAMO, STEEL)
# How light the grey is. A colour is made that much lighter, to come out as it is meant.
GREY = 205
SLOTS = ("head", "chest", "legs", "feet", "horse")

# The cloths of the time, which cost nothing, and then the game's dyes in the order of its own list
CLOTHS = {
    "khaki": ("Khaki", (134, 116, 78)), "olive": ("Olive Drab", (98, 94, 60)), "tan": ("Tan", (156, 140, 98)), "field_grey": ("Field Grey", (92, 104, 92)),
    "horizon_blue": ("Horizon Blue", (122, 146, 172)), "pike_grey": ("Pike Grey", (124, 136, 150)), "grey_green": ("Grey-Green", (118, 128, 108)), "leather_brown": ("Leather Brown", (104, 66, 40)),
}
DYES = {
    "white": 0xF9FFFE, "light_gray": 0x9D9D97, "gray": 0x474F52, "black": 0x1D1D21, "brown": 0x835432, "red": 0xB02E26, "orange": 0xF9801D, "yellow": 0xFED83D,
    "lime": 0x80C71F, "green": 0x5E7C16, "cyan": 0x169C9C, "light_blue": 0x3AB3DA, "blue": 0x3C44AA, "purple": 0x8932B8, "magenta": 0xC74EBD, "pink": 0xF38BAA,
}


def packed(rgb):
    return int(rgb[0]) << 16 | int(rgb[1]) << 8 | int(rgb[2])


def tint(name):
    """The colour the game is told, by the colour's name."""
    if name in DYES:
        return DYES[name]
    return packed([min(255, round(v * 255 / GREY)) for v in CLOTHS[name][1]])


COLOURS = [*CLOTHS, *DYES]


def swapped(faces, old, new):
    return [(new if m == old else m, q, n) for m, q, n in faces]


def raw(*parts):
    return lambda: shapes.worn(*parts)


# Each: its name, a line about it, how it is made, its colour while nobody dyed it, and what it costs
# in wool, leather, iron ingots and gold nuggets.
METAL, SOFT, BRAIDED = (0, 1, 3, 0), (2, 1, 0, 0), (2, 1, 0, 2)
HATS = {
    "brodie": ("Brodie Helmet", "British, 1915. Its wide brim keeps off what falls from above.", lambda: shapes.brodie(STEEL), "olive", METAL),
    "adrian": ("Adrian Helmet", "French, 1915, with a crest along the top.", lambda: shapes.adrian(STEEL, "brass"), "horizon_blue", METAL),
    "stahlhelm": ("Stahlhelm", "German, 1916. It comes down over ears and neck.", lambda: swapped(shapes.stahlhelm(), "helmet_grey", STEEL), "field_grey", METAL),
    "pickelhaube": ("Pickelhaube", "German, before 1916. The spike turns no bullet.", lambda: swapped(shapes.pickelhaube(), "black", CLOTH), "black", (0, 3, 0, 2)),
    "m1": ("M1 Helmet", "American, 1941.", lambda: shapes.worn(*later.m1(STEEL)), "olive", METAL),
    "turtle": ("Turtle Helmet", "British, 1944.", lambda: shapes.worn(*later.turtle(STEEL)), "olive", METAL),
    "m40": ("M40 Helmet", "German, 1940.", lambda: shapes.worn(*later.m40(STEEL)), "field_grey", METAL),
    "pot": ("Round Helmet", "Such as Soviet, Italian and Japanese soldiers wore.", lambda: shapes.worn(*later.pot(STEEL)), "olive", METAL),
    "rimless": ("Paratrooper Helmet", "No brim to catch the wind, and a harness that holds.", lambda: shapes.worn(*later.rimless(STEEL)), "field_grey", METAL),
    "medic_helmet": ("Medic's Helmet", "With a green cross on it.", lambda: shapes.worn(*later.m1(STEEL), *later.cross(-4.85, 2.6)), "olive", METAL),
    "peaked_cap": ("Officer's Cap", "A peaked cap.", lambda: shapes.cap(CLOTH, "black", "leather"), "khaki", SOFT),
    "general_cap": ("General's Cap", "A peaked cap with a red band and gold on it.", lambda: shapes.cap(CLOTH, "felt_red", "brass"), "khaki", BRAIDED),
    "kepi": ("Kepi", "French, with a flat top.", lambda: shapes.kepi(CLOTH, CLOTH, "brass"), "horizon_blue", BRAIDED),
    "field_cap": ("Field Cap", "With flaps that button over the ears.", lambda: shapes.field_cap(CLOTH), "pike_grey", SOFT),
    "goggle_cap": ("Mountain Cap", "With snow goggles pushed up on it.", lambda: shapes.mountain_cap(CLOTH), "white", SOFT),
    "campaign": ("Campaign Hat", "American, with a wide brim against the sun.", lambda: shapes.campaign(CLOTH), "olive", SOFT),
    "beret": ("Beret", "Pulled down on one side.", lambda: shapes.worn(*later.beret(CLOTH)), "red", SOFT),
    "side_cap": ("Side Cap", "It folds flat: garrison cap, pilotka or bustina.", lambda: shapes.worn(*later.side_cap(CLOTH, "gold")), "olive", SOFT),
    "papakha": ("Papakha", "Russian, of sheepskin. Its cloth top is what is dyed.", lambda: shapes.papakha(CLOTH), "khaki", SOFT),
    "ushanka": ("Ushanka", "Soviet, with fur over the ears.", lambda: shapes.worn(*later.ushanka(CLOTH)), "olive", SOFT),
    "knit": ("Knitted Cap", "What a commando wears at night.", lambda: shapes.worn(*later.knit(CLOTH)), "khaki", SOFT),
    "hood": ("Hood", "The hood of a smock, up.", lambda: shapes.worn(*later.hood(CAMO)), "olive", SOFT),
    "crash": ("Leather Tank Helmet", "A pad round it, and goggles.", lambda: shapes.worn(*later.crash(CLOTH)), "leather_brown", (0, 4, 0, 0)),
    "padded": ("Padded Tank Helmet", "Quilted ridges that take the knocks.", lambda: shapes.worn(*later.padded(CLOTH)), "black", SOFT),
}
PLAIN, GOLD = (5, 2, 1, 0), (5, 2, 0, 4)
JACKETS = {  # the painter of the cloth under it, its rank there, then the raised parts
    "field_tunic": ("Field Tunic", "The first war's soldier: webbing, pouches and a pack.", ("tunic", "soldier"), lambda: uniform.tunic("britain", "soldier", CLOTH), "khaki", PLAIN),
    "greatpack_tunic": ("Marching Tunic", "Leather straps, and a blanket round the pack.", ("tunic", "soldier"), lambda: uniform.tunic("germany", "soldier", CLOTH), "field_grey", PLAIN),
    "battle_blouse": ("Battle Blouse", "Short, with two large pouches.", ("tunic", "soldier"), lambda: made(later.soldier("britain", CLOTH)), "khaki", PLAIN),
    "combat_jacket": ("Combat Jacket", "Ten small pouches round the belt, and a spade.", ("tunic", "soldier"), lambda: made(later.soldier("united_states", CLOTH)), "tan", PLAIN),
    "officer_tunic": ("Officer's Tunic", "An open collar, a tie and a pistol.", ("tunic", "officer"), lambda: made(later.leader("britain", "officer", CLOTH)), "khaki", GOLD),
    "general_tunic": ("General's Tunic", "Gold on the shoulders, and all the ribbons.", ("tunic", "general"), lambda: made(later.leader("britain", "general", CLOTH)), "khaki", (5, 2, 0, 9)),
    "jump_smock": ("Jump Smock", "A paratrooper's, in camouflage of any colour, with the harness.", ("jacket", "paratrooper"), lambda: made(later.paratrooper("britain", CAMO)), "olive", PLAIN),
    "commando_smock": ("Commando Smock", "Camouflage of any colour, a rucksack and a rope.", ("jacket", "commando"), lambda: made(later.commando("britain", CAMO)), "green", PLAIN),
    "tank_jacket": ("Tank Crew Jacket", "Short, with nothing to catch on a hatch.", ("jacket", "tank_crew"), lambda: made(later.tank_crew("germany", CLOTH)), "black", PLAIN),
    "medic_tunic": ("Medic's Tunic", "A bag on each hip, with a green cross.", ("jacket", "medic"), lambda: made(later.medic("britain", CLOTH)), "khaki", PLAIN),
    "greatcoat": ("Winter Coat", "Down to the shins, with a fur collar.", ("jacket", "winter"), lambda: made(later.winter("russia", CLOTH)), "khaki", (6, 3, 0, 0)),
    "desert_jacket": ("Desert Jacket", "Sleeves rolled up, a scarf and goggles at the neck.", ("jacket", "sas"), lambda: made(later.sas("britain", CLOTH)), "tan", PLAIN),
}
TROUSERS = {
    "trousers": ("Trousers", "Plain, with a patch on the knee.", "soldier", "khaki", (4, 1, 0, 0)),
    "breeches": ("Breeches", "Wide at the thigh, for riding boots.", "officer", "khaki", (4, 1, 0, 0)),
    "striped_trousers": ("General's Trousers", "With two red stripes.", "general", "khaki", (4, 1, 0, 2)),
}
BOOTS = {
    "puttee_boots": ("Boots and Puttees", "Cloth wound round the shins. It is the cloth that is dyed.", "puttees", "khaki", (1, 4, 0, 0)),
    "gaiter_boots": ("Boots and Gaiters", "Short gaiters with two straps.", "gaiters", "tan", (1, 4, 0, 0)),
    "jackboots": ("Jackboots", "Black leather, almost to the knee.", "jackboots", None, (0, 4, 1, 0)),
    "riding_boots": ("Riding Boots", "Brown leather, with spurs.", "riding", None, (0, 4, 1, 0)),
}
HORSE = ("Horse Armor", "A cavalry cloth of any colour. It never wears out.", "khaki", (5, 4, 2, 0))


def made(parts):
    body, arm, leg = parts
    return uniform.both({"body": body, "right_arm": arm} | ({"right_leg": leg} if leg else {}))


@functools.lru_cache(None)
def pieces():
    """By item: what `outfit` in generate.py and `rust` need. In each slot's order."""
    out = {}
    for k, (name, note, build, colour, cost) in HATS.items():
        out[f"uniform_{k}"] = {"slot": "head", "name": name, "note": note, "build": build, "colour": colour, "cost": cost, "armor": 2, "durability": 165, "metal": cost == METAL}
    for k, (name, note, paint, build, colour, cost) in JACKETS.items():
        out[f"uniform_{k}"] = {"slot": "chest", "name": name, "note": note, "paint": paint, "build": build, "colour": colour, "cost": cost, "armor": 3, "durability": 165}
    for k, (name, note, rank, colour, cost) in TROUSERS.items():
        out[f"uniform_{k}"] = {"slot": "legs", "name": name, "note": note, "paint": ("trousers", rank), "build": functools.partial(uniform.trousers, rank, CLOTH), "colour": colour, "cost": cost, "armor": 2, "durability": 155}
    for k, (name, note, kind, colour, cost) in BOOTS.items():
        out[f"uniform_{k}"] = {"slot": "feet", "name": name, "note": note, "paint": ("boots", kind), "build": functools.partial(uniform.boots, kind, CLOTH), "colour": colour, "cost": cost, "armor": 1, "durability": 130}
    name, note, colour, cost = HORSE
    out["uniform_horse_armor"] = {"slot": "horse", "name": name, "note": note, "colour": colour, "cost": cost, "armor": 5}
    return out


def parted(faces, part):
    """Its faces that keep their colour, and those that are dyed."""
    dyed = [f for f in faces if f[0] in DYED]
    plain = [f for f in faces if f[0] not in DYED]
    return {k: v for k, v in ((part, plain), (f"dye_{part}", dyed)) if v}


@functools.lru_cache(None)
def raised():
    """The raised parts of jackets, trousers and boots, as `raised` in generate.py has the others'."""
    out = {}
    for name, p in pieces().items():
        if p["slot"] in ("chest", "legs", "feet"):
            out[name] = {k: v for part, faces in p["build"]().items() for k, v in parted(faces, part).items()}
    return out


@functools.lru_cache(None)
def hats():
    return {name: parted(p["build"](), "all") for name, p in pieces().items() if p["slot"] == "head"}


def seams(first, second):
    """A picture painted twice, with two cloths: what differs is the cloth. Returns the cloth of the
    first, and the rest of it."""
    a, b = np.array(first), np.array(second)
    is_cloth = (a != b).any(-1)
    dyed, plain = a.copy(), a.copy()
    dyed[~is_cloth] = 0
    plain[is_cloth] = 0
    return dyed, plain


def painted(piece, seed):
    """What the game wraps round the body, and the icon: for each, the cloth and the rest."""
    how, rank = piece["paint"]
    camo = piece["slot"] == "chest" and rank in ("paratrooper", "commando")
    pictures = []
    for material in (CAMO, "camo_blots") if camo else (CLOTH, "battledress"):
        if how == "boots":
            sheet = cloth.boots(rank, material, seed)
        else:
            sheet = getattr(cloth, how)(material, rank, seed)
        pictures.append((sheet, cloth.icon(piece["slot"], sheet, "soldier" if how == "boots" else rank, material)))
    (a, icon), (b, other) = pictures
    return seams(a, b), icon, other


def rust(wool):
    """src/cuts.rs."""
    out = [
        "//! The cuts, colours and outfits of the uniform a player puts together, from tools/cuts.py.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::engine::sewing::{Colour, Cut, Outfit};",
        "",
        f"pub static WOOL: &[&str] = &{json.dumps([f'minecraft:{w}' for w in wool])};",
        "",
        "/// By slot: head, chest, legs, feet, and a horse's.",
        f"pub static CUTS: [&[Cut]; {len(SLOTS)}] = [",
    ]
    places = {}
    for slot in SLOTS:
        out.append("    &[")
        mine = [(n, p) for n, p in pieces().items() if p["slot"] == slot]
        for i, (name, p) in enumerate(mine):
            places[name.removeprefix("uniform_")] = i + 1
            colour = "None" if p["colour"] is None else f"Some({COLOURS.index(p['colour'])})"
            out.append(f'        Cut {{ id: "{name}", colour: {colour}, cost: {list(p["cost"])} }},')
        out.append("    ],")
    out += ["];", "", f"pub static COLOURS: [Colour; {len(COLOURS)}] = ["]
    for name in COLOURS:
        rgb = DYES[name] if name in DYES else packed(CLOTHS[name][1])
        dye = f'Some("minecraft:{name}_dye")' if name in DYES else "None"
        out.append(f'    Colour {{ id: "{name}", rgb: 0x{rgb:06X}, tint: 0x{tint(name):06X}, dye: {dye} }},')
    out += ["];", "", "pub static READY: &[Outfit] = &["]
    for k, (_, cuts, colours) in OUTFITS.items():
        cuts = [places[c] for c in cuts] + [0]
        colours = [COLOURS.index(c) for c in (colours if isinstance(colours, tuple) else (colours,) * 4)] + [0]
        out.append(f'    Outfit {{ id: "{k}", cuts: {cuts}, colours: {colours} }},')
    return "\n".join(out + ["];", ""])


_FEET = "puttee_boots"
OUTFITS = {
    "britain_1916": ("British, 1916", ("brodie", "field_tunic", "trousers", _FEET), ("olive", "khaki", "khaki", "khaki")),
    "france_1916": ("French, 1916", ("adrian", "greatpack_tunic", "trousers", _FEET), "horizon_blue"),
    "germany_1916": ("German, 1916", ("stahlhelm", "greatpack_tunic", "trousers", "jackboots"), "field_grey"),
    "russia_1916": ("Russian, 1916", ("papakha", "greatpack_tunic", "trousers", "jackboots"), "tan"),
    "italy_1916": ("Italian, 1916", ("adrian", "field_tunic", "trousers", _FEET), "grey_green"),
    "austria_1916": ("Austro-Hungarian, 1916", ("field_cap", "greatpack_tunic", "trousers", _FEET), "pike_grey"),
    "america_1918": ("American, 1918", ("brodie", "field_tunic", "breeches", _FEET), "olive"),
    "britain_1944": ("British, 1944", ("turtle", "battle_blouse", "trousers", "gaiter_boots"), ("olive", "khaki", "khaki", "tan")),
    "america_1944": ("American, 1944", ("m1", "combat_jacket", "trousers", "gaiter_boots"), ("olive", "tan", "olive", "tan")),
    "soviet_1943": ("Soviet, 1943", ("pot", "greatpack_tunic", "breeches", "jackboots"), ("olive", "tan", "tan", "tan")),
    "germany_1940": ("German, 1940", ("m40", "greatpack_tunic", "trousers", "jackboots"), "field_grey"),
    "japan_1941": ("Japanese, 1941", ("pot", "greatpack_tunic", "breeches", _FEET), ("olive", "tan", "tan", "tan")),
    "paratrooper": ("Paratrooper", ("beret", "jump_smock", "trousers", "gaiter_boots"), ("red", "olive", "khaki", "tan")),
    "commando": ("Commando", ("knit", "commando_smock", "trousers", "gaiter_boots"), ("black", "green", "olive", "tan")),
    "tank_crew": ("Tank Crew", ("crash", "tank_jacket", "trousers", "jackboots"), ("leather_brown", "black", "black", "black")),
    "desert": ("Desert Raider", ("beret", "desert_jacket", "trousers", "gaiter_boots"), "tan"),
    "winter": ("Winter", ("ushanka", "greatcoat", "trousers", "jackboots"), "white"),
    "medic": ("Medic", ("medic_helmet", "medic_tunic", "trousers", "gaiter_boots"), ("olive", "khaki", "khaki", "tan")),
    "officer": ("Officer", ("peaked_cap", "officer_tunic", "breeches", "riding_boots"), "khaki"),
    "general": ("General", ("general_cap", "general_tunic", "striped_trousers", "riding_boots"), "khaki"),
}


def lang(mod):
    out = {f"item.{mod}.{k}": p["name"] for k, p in pieces().items()}
    out |= {f"tooltip.{mod}.{k}": p["note"] + ("" if p["colour"] is None else " Can be dyed.") for k, p in pieces().items()}
    out |= {f"colour.{mod}.{k}": v[0] for k, v in CLOTHS.items()}
    out |= {f"colour.{mod}.{k}": k.replace("_", " ").title() for k in DYES}
    out |= {f"outfit.{mod}.{k}": v[0] for k, v in OUTFITS.items()}
    return out


def hat_layers(meshes, turn, shrunk, size=32, over=6):
    """A hat's icon as two pictures: what is dyed, and the rest."""
    big = bake.picture(list(meshes), bake.turned(*turn), (size * over, size * over), margin=over, textures=[bake.texture(), bake.marked(DYED)])
    whole, other = big[..., :4], big[..., 4:8]
    dyed = (whole[..., :3] != other[..., :3]).any(-1)
    out = []
    for keep in (dyed, ~dyed):
        part = whole.copy()
        part[~keep] = 0
        out.append(np.array(shrunk(part, size, over)))
    return out
