"""For raids at night: a torpedo for wire and a balloon on a cable. What trench.py makes of them.

A block's front looks north. Lengths are in sixteenths of a block."""

MOD = "trenchline"
WOOD, METAL, CLOTH = "minecraft:oak_planks", "minecraft:iron_block", "minecraft:white_wool"
TURNED, CARPET = "white_glazed_terracotta", "white_carpet"
WIRES = ("none", "barbed", "concertina", "low")
TURNS = {"north": 0, "east": 90, "south": 180, "west": 270}

# name, template, hardness, blast resistance, sound
BLOCKS = {
    "bangalore_torpedo": ("Bangalore Torpedo", TURNED, 0.4, 0, METAL),
    "barrage_balloon": ("Barrage Balloon", TURNED, 2.0, 6, METAL),
}
ALONG, ACROSS = [[0.4, 0, 0, 0.6, 0.2, 1]], [[0, 0, 0.4, 1, 0.2, 0.6]]
SHAPES = {"bangalore_torpedo": ALONG, "barrage_balloon": [[0.06, 0, 0.06, 0.94, 0.75, 0.94]]}
OWN = {
    "bangalore_torpedo": {
        "state_properties": {"part": {"type": "enum", "values": ["nose", "pipe"]}, "wire": {"type": "enum", "values": list(WIRES)}},
        "default_state": {"part": "nose", "wire": "none"},
        "shapes": {"properties": ["facing"], "values": {f: ALONG if f in ("north", "south") else ACROSS for f in TURNS}, "default": ALONG},
    },
    "barrage_balloon": {
        "state_properties": {"balloon": {"type": "enum", "values": ["none", "down", "up"]}},
        "default_state": {"balloon": "down"},
    },
}
WALKED_INTO = ("bangalore_torpedo",)
NOTES = {
    "bangalore_torpedo": "Blows a lane through wire and sets off mines. Lay one before the wire and use more on it: they push out ahead of you, up to 8. Light it, or link it to a Blasting Machine.",
    "barrage_balloon": "Use it under the open sky and the balloon goes up on its cable. Whoever glides or floats into the cable falls. Bullets and flak bring it down; eight wool mend it.",
}
LOOT, SHOWN = {}, {"bangalore_torpedo": "bangalore_nose", "barrage_balloon": "balloon_winch_down"}
KEYS = {}
RECIPES = {
    "bangalore_torpedo": (["NIN", "uuu", "NIN"], 4),
    "barrage_balloon": (["zzz", "zTz", "III"], 1),
}
# What is left of a winch whose balloon burnt: no new balloon.
LEFT = {"barrage_balloon": ("balloon", "none", "minecraft:iron_ingot", 3)}


def pools(name):
    prop, burnt, left, count = LEFT[name]
    when = lambda v: {"type": "minecraft:match_block", "blocks": f"{MOD}:{name}", "state": {prop: v}}
    whole = [v for v in OWN[name]["state_properties"][prop]["values"] if v != burnt]
    one = lambda item, v, **more: {"rolls": 1, "entries": [{"type": "minecraft:item", "name": item} | more], "condition": when(v)}
    return [one(f"{MOD}:{name}", v) for v in whole] + [one(left, burnt, modifier=[{"type": "minecraft:set_count", "count": count}])]


# Things of the air, which src/balloon.rs shows: no items of the game.
PICTURES = ("balloon_body", "balloon_cable")


def textures(grain):
    skin = grain("balloon", (222, 226, 230), 0.03)
    skin[:, ::8] *= 0.9
    return {"balloon_skin": skin, "balloon_dark": grain("balloond", (186, 190, 196), 0.04)}


def models(box, thing, tex):
    pipe_look = tex(all="mine_green", dark="mine_dark", steel="wire_steel", gold="bronze", particle="mine_green")
    pipe = [box(6.8, 0.4, 0, 9.2, 2.8, 16), box(6.5, 0.1, 0, 9.5, 3.1, 1.6, "dark"), box(6.5, 0.1, 14.4, 9.5, 3.1, 16, "dark")]
    # North is ahead: a wooden plug that slides over the ground.
    nose = [box(6.8, 0.4, 5, 9.2, 2.8, 16), box(6.5, 0.1, 14.4, 9.5, 3.1, 16, "dark"), box(6.5, 0.1, 4, 9.5, 3.1, 5.4, "dark"), box(7.1, 0.7, 2.2, 8.9, 2.5, 4, "gold"), box(7.5, 1.1, 1, 8.5, 2.1, 2.2, "gold")]
    m = {}
    for name, parts in (("nose", nose), ("pipe", pipe)):
        m[f"bangalore_{name}"] = thing(parts, pipe_look)
        planes = [box(0.8, 0, 8, 15.2, 16, 8, "wire", ("y", a), "north south") for a in (45, -45)]
        planes += [box(0, 0, z, 16, 16, z, "wire", None, "north south") for z in (3, 13)]
        planes += [box(x, 0, 0, x, 16, 16, "wire", None, "west east") for x in (3, 13)]
        m[f"bangalore_{name}_wired"] = thing([*parts, *planes], pipe_look | tex(wire="barbed_wire"), ambientocclusion=False)

    iron = tex(all="army_green", steel="bare_steel", dark="dark_steel", wood="timber", skin="balloon_skin", rope="canvas", particle="army_green")
    winch = [
        box(1, 0, 1, 15, 1.6, 15, "wood"), box(2, 1.6, 4, 3.6, 9, 12), box(12.4, 1.6, 4, 14, 9, 12),
        box(3.6, 3.4, 5.6, 12.4, 8.2, 10.4, "steel"), box(4.4, 2.8, 5, 5.2, 8.8, 11, "dark"), box(10.8, 2.8, 5, 11.6, 8.8, 11, "dark"),
        box(14, 5.2, 7.4, 15.4, 6.4, 8.6, "dark"), box(15, 2.4, 7.4, 15.8, 6.4, 8.6, "dark"), box(7.2, 8.2, 7.2, 8.8, 9.6, 8.8, "dark"),
    ]
    folded = [box(1.6, 9.6, 2.6, 14.4, 12, 13.4, "skin"), box(2.8, 12, 3.8, 13.2, 13.6, 12.2, "skin"), box(1.4, 9.4, 5, 14.6, 12.2, 5.8, "rope"), box(1.4, 9.4, 10.2, 14.6, 12.2, 11, "rope")]
    m["balloon_winch_none"] = thing(winch, iron)
    m["balloon_winch_up"] = thing([*winch, box(7.75, 9.6, 7.75, 8.25, 16, 8.25, "dark")], iron)
    m["balloon_winch_down"] = thing([*winch, *folded], iron)

    # Drawn at four times this size, its nose to the north. The middle of the picture is where the cable ends.
    side = lambda z0, z1, r: [box(8 - r, 11 - r * 0.6, z0, 8 + r, 11 + r * 0.6, z1, "skin"), box(8 - r * 0.62, 11 - r, z0, 8 + r * 0.62, 11 + r, z1, "skin")]
    body = [e for z0, z1, r in ((-14, -11, 3), (-11, -6, 5), (-6, 8, 6.4), (8, 15, 5.6), (15, 21, 4.2), (21, 26, 2.8)) for e in side(z0, z1, r)]
    fins = [box(7.2, 15, 17, 8.8, 23, 28, "dark"), box(14, 8.6, 17, 1.0 + 20, 10.2, 28, "dark"), box(-5, 8.6, 17, 2, 10.2, 28, "dark"), box(11, 9.2, 19, 14, 9.8, 26, "dark"), box(2, 9.2, 19, 5, 9.8, 26, "dark")]
    lines = [box(x, 5, z, x + 0.3, 5.4 + (1.2 if z == 6 else 0.4), z + 0.3, "rope") for x in (4.4, 11.3) for z in (-4, 6)]
    bridle = []
    for z, angle in ((-4, -45), (15, 45)):
        rope = box(7.85, -4.6, 7.85, 8.15, 5.4, 8.15, "rope", None)
        rope["rotation"] = {"origin": [8, -4.4, 8], "axis": "x", "angle": angle}
        bridle.append(rope)
    m["balloon_body"] = thing([*body, *fins, *lines, *bridle, box(7.6, -5.6, 7.6, 8.4, -4.2, 8.4, "steel")], tex(all="balloon_skin", skin="balloon_skin", dark="balloon_dark", rope="canvas", steel="dark_steel", particle="balloon_skin"))
    m["balloon_cable"] = thing([box(7.7, 0, 7.7, 8.3, 16, 8.3)], tex(all="dark_steel", particle="dark_steel"))
    return m


def states(one, facing):
    look = lambda name, y: one(name, **({"y": y} if y else {}))
    torpedo = {f"facing={f},part={p},wire={w}": look(f"bangalore_{p}" + ("_wired" if w != "none" else ""), y) for f, y in TURNS.items() for p in ("nose", "pipe") for w in WIRES}
    winch = {f"facing={f},balloon={b}": look(f"balloon_winch_{b}", y) for f, y in TURNS.items() for b in ("none", "down", "up")}
    return {"bangalore_torpedo": {"variants": torpedo}, "barrage_balloon": {"variants": winch}}
