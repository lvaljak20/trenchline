"""What blasts leave: heaps of rubble in four heights, and splintered trunks. What trench.py makes of them."""

import zlib

import numpy as np

MOD = "trenchline"
STONE, WOOD = "minecraft:stone", "minecraft:oak_planks"
WOODS = ("oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "pale_oak")
# What a heap is made of: the block most of it is, and what lies in between.
HEAPS = {
    "stone_rubble": ("Stone Rubble", STONE, ("cobblestone", "stone_bricks", "andesite")),
    "brick_rubble": ("Brick Rubble", STONE, ("bricks", "bricks", "granite")),
    "wood_rubble": ("Broken Timber", WOOD, ("oak_planks", "stripped_oak_log", "spruce_planks")),
}
LAYERS = 4

# name, template, hardness, blast resistance, sound
BLOCKS = {n: (title, "smooth_stone", 0.7, 1.5, sound) for n, (title, sound, _) in HEAPS.items()} | {
    "splintered_trunk": ("Splintered Trunk", "smooth_stone", 1.2, 1.5, WOOD),
}
SHAPES = {n: [[0, 0, 0, 1, 1 / LAYERS, 1]] for n in HEAPS} | {"splintered_trunk": [[0, 0, 0, 1, 0.55, 1]]}
OWN = {
    n: {
        "state_properties": {"layers": {"type": "enum", "values": [str(i + 1) for i in range(LAYERS)]}},
        "default_state": {"layers": "1"},
        "shapes": {"properties": ["layers"], "values": {str(i + 1): [[0, 0, 0, 1, (i + 1) / LAYERS, 1]] for i in range(LAYERS)}, "default": [[0, 0, 0, 1, 1 / LAYERS, 1]]},
    }
    for n in HEAPS
} | {"splintered_trunk": {"state_properties": {"wood": {"type": "enum", "values": list(WOODS)}}, "default_state": {"wood": "oak"}, "item": False}}
NOTES = {n: "What is left of a wall. Pays for a block of its kind when you rebuild with a Pioneer Hammer. Pile it up for cover." for n in HEAPS}
LOOT = {"splintered_trunk": "minecraft:stick"}
COUNT = {"splintered_trunk": 2}
KEYS, RECIPES, SHOWN = {}, {}, {n: f"{n}_2" for n in HEAPS}
NO_ITEM = ("splintered_trunk",)
# Four of a heap, laid in a square, give this.
SORTED = {"stone_rubble": ("minecraft:cobblestone", 2), "brick_rubble": ("minecraft:brick", 6), "wood_rubble": ("minecraft:stick", 6)}


def textures(grain):
    return {}


def shift(box, turn, spot, tex, axis, angle):
    e = box(*spot, tex)
    if angle:
        middle = [round((a + b) / 2, 2) for a, b in zip(e["from"], e["to"])]
        e["rotation"] = {"origin": middle, "axis": axis, "angle": angle}
    return e


def heap(name, high, box):
    """Broken pieces on a bed of smaller ones. It fills its block to the sides, so heaps join."""
    r = np.random.default_rng(zlib.crc32(f"{name}{high}".encode()))
    top = high * 16 / LAYERS
    bed = max(top - 2.6, 1.2)
    if high == 1:
        out = [box(0, 0, 0, 16, round(bed, 2), 16)]
    else:  # uneven steps, so that a heap is no cube
        out = [box(0, 0, 0, 16, round(bed - 2.5, 2), 16)]
        for x in range(0, 16, 4):
            for z in range(0, 16, 4):
                rise = r.uniform(-2.2, 0.4)
                out.append(box(x, round(bed - 2.5, 2), z, x + 4, round(bed + rise, 2), z + 4, ("all", "all", "second", "third")[r.integers(0, 4)]))
    long = name == "wood_rubble"
    cells = [(x, z) for x in range(4) for z in range(4)]
    r.shuffle(cells)
    for i, (cx, cz) in enumerate(cells[: 9 + high]):
        wide, deep = (r.uniform(7, 11), r.uniform(1.4, 2.4)) if long else (r.uniform(2.6, 5), r.uniform(2.4, 4.4))
        if i % 2:
            wide, deep = deep, wide
        tall = r.uniform(1.0, 1.6) if long else r.uniform(1.6, 2.9)
        x = float(np.clip(cx * 4 + 2 + r.uniform(-1, 1) - wide / 2, 0.3, 15.7 - wide))
        z = float(np.clip(cz * 4 + 2 + r.uniform(-1, 1) - deep / 2, 0.3, 15.7 - deep))
        y = bed - (r.uniform(0.2, 0.9) if high == 1 else r.uniform(0.6, 2.2))
        spot = [round(v, 2) for v in (x, y, z, x + wide, min(y + tall, 15.9), z + deep)]
        out.append(shift(box, None, spot, ("all", "second", "third")[r.integers(0, 3)], "y" if i % 3 else ("x" if i % 2 else "z"), float(r.choice([-22.5, 0, 22.5]))))
    return out


def splinters(box):
    """A trunk that was torn off: its foot whole, long splinters above, the pale wood inside."""
    r = np.random.default_rng(77)
    out = [box(0, 0, 0, 16, 5, 16, "bark")]
    out[0]["faces"]["up"]["texture"] = "#inside"
    for x in range(4):
        for z in range(4):
            rim = x in (0, 3) or z in (0, 3)
            high = r.uniform(6.5, 15.5) if rim else r.uniform(5.5, 9)
            if r.random() < 0.18:
                continue
            e = box(x * 4, 5, z * 4, x * 4 + 4, round(high, 1), z * 4 + 4, "inside")
            for side, at_rim in (("west", x == 0), ("east", x == 3), ("north", z == 0), ("south", z == 3)):
                if at_rim:
                    e["faces"][side]["texture"] = "#bark"
            out.append(e)
            if rim and high < 13:  # a thinner one on top
                out.append(box(x * 4 + 1, round(high, 1), z * 4 + 1, x * 4 + 2.6, round(high + r.uniform(1, 2.6), 1), z * 4 + 2.6, "inside"))
    return out


def models(box, thing, tex):
    m = {}
    for n, (_, _, (first, second, third)) in HEAPS.items():
        look = {k: f"minecraft:block/{v}" for k, v in {"all": first, "second": second, "third": third, "particle": first}.items()}
        for high in range(1, LAYERS + 1):
            m[f"{n}_{high}"] = thing(heap(n, high, box), look)
    for wood in WOODS:
        look = {"bark": f"minecraft:block/{wood}_log", "inside": f"minecraft:block/stripped_{wood}_log", "particle": f"minecraft:block/{wood}_log"}
        m[f"splintered_trunk_{wood}"] = thing(splinters(box), look)
    return m


def states(one, facing):
    turns = lambda name: [one(name, **({"y": y} if y else {})) for y in (0, 90, 180, 270)]
    s = {n: {"variants": {f"layers={i}": turns(f"{n}_{i}") for i in range(1, LAYERS + 1)}} for n in HEAPS}
    s["splintered_trunk"] = {"variants": {f"wood={w}": turns(f"splintered_trunk_{w}") for w in WOODS}}
    return s


def recipes(write_json, data):
    for n, (result, count) in SORTED.items():
        write_json(data / f"recipe/{n}_sorted.json", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["RR", "RR"], "key": {"R": f"{MOD}:{n}"}, "result": {"id": result, "count": count}})
