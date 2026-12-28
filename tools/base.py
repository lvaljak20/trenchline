"""Racks, stands and what else belongs in a base: what trench.py makes of them.

A block's front looks north. Lengths are in sixteenths of a block."""

import numpy as np

MOD = "trenchline"
SOFT, WOOD, METAL, STONE = "minecraft:sand", "minecraft:oak_planks", "minecraft:iron_block", "minecraft:stone"
TURNED, PLAIN, WEB = "white_glazed_terracotta", "smooth_stone", "cobweb"
NETS = {
    "camo_net": ("Camouflage Net", ((86, 98, 52), (62, 76, 44), (112, 98, 62))),
    "camo_net_desert": ("Desert Camouflage Net", ((196, 170, 116), (166, 138, 90), (214, 196, 148))),
    "camo_net_snow": ("Snow Camouflage Net", ((232, 236, 240), (204, 210, 218), (246, 248, 250))),
}

# name, template, hardness, blast resistance, sound
BLOCKS = {
    "gun_rack": ("Gun Rack", TURNED, 1.5, 3, WOOD),
    "rifle_rack": ("Rifle Rack", TURNED, 1.5, 3, WOOD),
    "pistol_stand": ("Pistol Stand", TURNED, 1.0, 3, WOOD),
    "helmet_stand": ("Helmet Stand", TURNED, 1.0, 3, WOOD),
    "uniform_stand": ("Uniform Stand", TURNED, 1.0, 3, WOOD),
    "ammo_shelf": ("Ammo Shelf", TURNED, 1.5, 3, WOOD),
    "field_bed": ("Field Bed", "white_bed", 0.4, 1, WOOD),
    "map_table": ("Map Table", "cartography_table", 1.5, 3, WOOD),
    "trench_lantern": ("Trench Lantern", "lantern", 0.8, 3, METAL),
    "searchlight": ("Searchlight", TURNED, 2.0, 6, METAL),
    "siren": ("Air Raid Siren", TURNED, 2.0, 6, METAL),
    "field_telephone": ("Field Telephone", TURNED, 1.0, 4, WOOD),
    "radio_set": ("Radio Set", TURNED, 1.0, 4, WOOD),
    "gas_bell": ("Gas Bell", TURNED, 1.0, 4, METAL),
    "firestep": ("Firestep", "oak_stairs", 1.8, 5, WOOD),
    "bunker_concrete": ("Bunker Concrete", PLAIN, 6.0, 60, STONE),
    "bunker_slit": ("Bunker Slit", TURNED, 6.0, 60, STONE),
    "tank_trap": ("Tank Trap", TURNED, 5.0, 40, METAL),
    "dragons_tooth": ("Dragon's Tooth", PLAIN, 6.0, 60, STONE),
    "concertina_wire": ("Concertina Wire", WEB, 1.5, 2, "minecraft:iron_bars"),
    "low_wire": ("Low Wire", WEB, 1.2, 2, "minecraft:iron_bars"),
    "shooting_target": ("Shooting Target", TURNED, 1.0, 6, WOOD),
    "helmet_on_a_stick": ("Helmet on a Stick", TURNED, 0.4, 2, WOOD),
} | {n: (title, TURNED, 0.3, 1, "minecraft:white_wool") for n, (title, _) in NETS.items()}

SHAPES = {
    "gun_rack": [[0, 0.1, 0.62, 1, 0.9, 1]],
    "rifle_rack": [[0, 0, 0.15, 1, 0.9, 0.85]],
    "pistol_stand": [[0.18, 0, 0.3, 0.82, 0.55, 0.7]],
    "helmet_stand": [[0.22, 0, 0.22, 0.78, 0.75, 0.78]],
    "map_table": [[0.03, 0, 0.03, 0.97, 0.86, 0.97]],
    "ammo_shelf": [[0, 0, 0.5, 1, 1, 1]],
    "searchlight": [[0.15, 0, 0.15, 0.85, 1, 0.85]],
    "siren": [[0.15, 0, 0.15, 0.85, 0.95, 0.85]],
    "field_telephone": [[0.15, 0, 0.27, 0.95, 0.67, 0.78]],
    "radio_set": [[0.1, 0, 0.26, 0.9, 0.84, 0.82]],
    "gas_bell": [[0.1, 0, 0.35, 0.9, 1, 0.65]],
    "bunker_slit": [[0, 0, 0, 1, 0.5, 1], [0, 0.72, 0, 1, 1, 1]],
    "tank_trap": [[0.1, 0, 0.1, 0.9, 0.9, 0.9]],
    "dragons_tooth": [[0.06, 0, 0.06, 0.94, 0.5, 0.94], [0.22, 0.5, 0.22, 0.78, 1, 0.78]],
    "shooting_target": [[0.06, 0, 0.42, 0.94, 1, 0.66]],
    "helmet_on_a_stick": [[0.2, 0.3, 0.18, 0.8, 0.85, 0.82]],
} | {n: [[0, 0.85, 0, 1, 1, 1]] for n in NETS}
# How a net hangs: under what is above it, on what is below it, or down the side of a block, a wall or a post.
HANGS = {"high": 0, "low": 0, "wall": 0, "pillar": 4, "post": 6}
THIN = {"north": [0, 0, 0.9, 1, 1, 1], "south": [0, 0, 0, 1, 1, 0.1], "west": [0.9, 0, 0, 1, 1, 1], "east": [0, 0, 0, 0.1, 1, 1]}
NET_SHAPES = {f"{d},{h}": [THIN[d]] for d in THIN for h in ("wall", "pillar", "post")} | {f"{d},low": [[0, 0, 0, 1, 0.12, 1]] for d in THIN}
# States of their own, and shapes by state.
OWN = {n: {"state_properties": {"hangs": {"type": "enum", "values": list(HANGS)}}, "default_state": {"hangs": "high"}, "shapes": {"properties": ["facing", "hangs"], "values": NET_SHAPES, "default": [[0, 0.85, 0, 1, 1, 1]]}} for n in NETS}
WALKED_INTO = tuple(NETS)

NOTES = {
    "gun_rack": "Hangs on a wall. Holds two guns, with all that is on them.",
    "rifle_rack": "Holds three guns, standing.",
    "pistol_stand": "Shows one pistol.",
    "helmet_stand": "Shows one helmet or cap.",
    "uniform_stand": "Wears a whole uniform. Use clothes on it, or sneak and use it to change clothes with it. Hit it to take it up.",
    "ammo_shelf": "Shows six stacks of anything.",
    "searchlight": "Use it and it turns with your eyes until you sneak. Sneak and use it to put it out.",
    "siren": "Use it to start or stop it. Redstone starts it too.",
    "field_telephone": "Speaks to everyone on your side with a radio or near a telephone. It rings when they call.",
    "radio_set": "Plays old music. Use it for the next tune, and sneak and use it to turn it off.",
    "gas_bell": "Ring it when gas comes. It is heard far away.",
    "helmet_on_a_stick": "Set it on the edge of the trench. Whoever shoots at it gives away where they are.",
    "shooting_target": "Shoot it to read the ring, the distance and the damage.",
    "ammo_crate": "Put ammunition in it. Whoever stands near with a gun is given rounds for it.",
    "shell_crate": "Put shells in it and set it beside a gun: the gun is loaded from it.",
    "firestep": "A step to look and shoot over the trench's edge from.",
}
LOOT = {}
KEYS = {
    "t": "minecraft:torch", "v": "minecraft:glass", "R": "minecraft:redstone", "A": "minecraft:cobblestone", "V": "minecraft:gravel",
    "d": "minecraft:green_dye", "D": "minecraft:sand", "W": "minecraft:snowball", "L": "minecraft:redstone_lamp", "O": "minecraft:note_block",
}
RECIPES = {
    "gun_rack": (["K K", "PPP", "K K"], 1),
    "rifle_rack": (["KKK", "K K", "PPP"], 1),
    "pistol_stand": (["K", "Y"], 1),
    "helmet_stand": (["P", "K", "Y"], 1),
    "uniform_stand": (["KPK", " P ", "K K"], 1),
    "ammo_shelf": (["PYP", "PYP"], 1),
    "field_bed": (["www", "KTK"], 1),
    "map_table": (["aaa", "PPP", "K K"], 1),
    "trench_lantern": (["NIN", "vtv", "NIN"], 2),
    "searchlight": (["III", "vLI", " I "], 1),
    "siren": (["III", "ROR", " I "], 1),
    "field_telephone": (["PcP", "PRP", "PIP"], 1),
    "radio_set": (["PPP", "OcR", "PPP"], 1),
    "gas_bell": (["KKK", "KcK", "K K"], 1),
    "firestep": (["K  ", "PK ", "PPK"], 4),
    "bunker_concrete": (["AVA", "SIS", "AVA"], 8),
    "bunker_slit": (["AAA", "I I", "AAA"], 4),
    "tank_trap": (["I I", " I ", "I I"], 2),
    "dragons_tooth": ([" A ", "AIA", "AVA"], 3),
    "concertina_wire": (["NIN", "I I", "NIN"], 4),
    "low_wire": (["K K", "NIN"], 4),
    "shooting_target": (["www", "wGw", "K K"], 1),
    "helmet_on_a_stick": (["III", " K ", " K "], 1),
    "camo_net": (["TdT", "dTd", "TdT"], 6),
    "camo_net_desert": (["TDT", "DTD", "TDT"], 6),
    "camo_net_snow": (["TWT", "WTW", "TWT"], 6),
}


def net(colours, seed):
    """Strips of cloth knotted into a net, with the sky between them."""
    r, a = np.random.default_rng(seed), np.zeros((16, 16, 4))
    for i in range(16):
        for k in range(0, 16, 4):
            a[i, k], a[k, i] = (*np.array(colours[1]) * 0.55, 255), (*np.array(colours[1]) * 0.6, 255)
    for _ in range(30):
        x, y, tone = *r.integers(0, 16, 2), np.array(colours[r.integers(0, 3)], float)
        for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1), (2, 1), (1, 2))[: r.integers(3, 7)]:
            a[(y + dy) % 16, (x + dx) % 16] = (*(tone * r.uniform(0.85, 1.1)), 255)
    return a


def falling(snow):
    """Rain or snow as it comes down past a block, four blocks high."""
    r, a = np.random.default_rng(41 + snow), np.zeros((256, 64, 4))
    for _ in range(90 if snow else 46):
        x, y, light = r.integers(0, 63), r.integers(0, 256), r.uniform(0.85, 1.1)
        if snow:
            n = r.integers(1, 3)
            a[(y + np.arange(n)[:, None]) % 256, x + np.arange(n)] = (*np.minimum(np.array((236, 242, 250)) * light, 255), 235)
        else:
            long = r.integers(8, 26)
            a[(y + np.arange(long)) % 256, x] = (*(np.array((72, 98, 200)) * light), 190)
    return a


def rings():
    """The target's face: white, black, blue, red and a gold middle."""
    a = np.zeros((32, 32, 3))
    for y in range(32):
        for x in range(32):
            far = np.hypot(x - 15.5, y - 15.5)
            tones = ((2.6, (240, 200, 70)), (5.6, (196, 52, 46)), (8.8, (66, 118, 176)), (12.2, (44, 44, 48)), (15.2, (236, 232, 220)))
            a[y, x] = next((t for d, t in tones if far < d), (190, 158, 104))
    return a * (1 + np.random.default_rng(4).choice([-0.04, 0, 0, 0.03], (32, 32, 1)))


def war_map():
    """Paper with a river, two lines of trenches and the arrows of an attack."""
    a = np.full((16, 16, 3), (222, 206, 166), float) * (1 + np.random.default_rng(6).choice([-0.04, 0, 0.03], (16, 16, 1)))
    a[[0, 15]], a[:, [0, 15]] = (112, 82, 52), (112, 82, 52)
    for x in range(1, 15):
        a[int(4 + 1.6 * np.sin(x * 0.7)), x] = (92, 142, 176)
        a[8 + (x // 2) % 2, x] = (60, 84, 150)
        a[11 + (x // 2) % 2, x] = (170, 50, 44)
    for x in (4, 10):
        a[6:8, x], a[7, [x - 1, x + 1]] = (170, 50, 44), (170, 50, 44)
    a[2, 11:14] = a[3, 12] = (96, 122, 70)
    return a


def textures(grain):
    olive, steel, dark = (92, 98, 66), (110, 114, 116), (54, 56, 58)
    concrete = grain("concrete", (158, 156, 148), 0.05)
    for y in (5, 11):
        concrete[y] *= 0.9  # the marks of the boards it was poured between
    coil = np.zeros((16, 16, 4))
    for k in range(200):
        t = k * np.pi / 100
        coil[int(round(7.5 + 7 * np.sin(t))), int(round(7.5 + 7 * np.cos(t)))] = (118, 120, 124, 255)
    for k in range(8):
        t = k * np.pi / 4 + 0.2
        coil[int(round(7.5 + 5.8 * np.sin(t))), int(round(7.5 + 5.8 * np.cos(t)))] = (166, 168, 172, 255)
    glass = np.full((16, 16, 3), (255, 214, 128), float)
    glass[4:12, 4:12] = (255, 244, 206)
    lens = np.full((16, 16, 3), (252, 246, 220), float)
    lens[::5] *= 0.93
    canvas = grain("canvas", (120, 124, 84), 0.06)
    canvas[:, [1, 14]] *= 0.8
    blanket = grain("blanket", (112, 104, 88), 0.06)
    blanket[12:14] = (150, 48, 42)
    beam = np.zeros((16, 16, 4))
    beam[..., :3] = (255, 246, 214)
    # Brightest along its middle and at the lamp, which is at the bottom.
    beam[..., 3] = 92 * np.sin(np.linspace(0.12, np.pi - 0.12, 16))[None, :] ** 1.3 * np.linspace(0.04, 1, 16)[:, None] ** 1.4
    return {
        "bunker_concrete": concrete, "army_green": grain("olive", olive, 0.05), "dark_steel": grain("dark", dark, 0.06),
        "bare_steel": grain("steel", steel, 0.06), "brass": grain("brass", (206, 164, 78), 0.07), "lamp_glass": glass, "lens": lens,
        "lens_off": lens * (0.5, 0.54, 0.6), "light_beam": beam, "target_face": rings(), "war_map": war_map(), "coil": coil,
        "canvas": canvas, "canopy_cloth": grain("silk", (226, 222, 206), 0.03), "blanket": blanket, "pillow": grain("pillow", (206, 198, 176), 0.04), "red_paint": grain("red", (156, 48, 40), 0.07),
    } | {"rain": falling(False), "snow": falling(True)} | {n: net(tones, i) for i, (n, (_, tones)) in enumerate(NETS.items())}


def models(box, thing, tex):
    wood = tex(all="timber", particle="timber", dark="dark_steel", steel="bare_steel")
    iron = tex(steel="bare_steel", all="army_green", particle="army_green", dark="dark_steel", brass="brass", glass="lamp_glass", red="red_paint", wood="timber")
    m = {}
    pegs = [b for y in (4, 9.5) for x in (2.6, 12.4) for b in (box(x, y, 11, x + 1, y + 1, 14.5), box(x, y, 10, x + 1, y + 2.2, 11))]
    m["gun_rack"] = thing([box(0, 2, 14.5, 16, 14, 16), *pegs], wood)
    teeth = [box(x, 12, 8, x + 1.4, 13.4, 10) for x in (0, 4.9, 9.7, 14.6)]
    m["rifle_rack"] = thing([box(0, 0, 3, 16, 1.6, 13), box(0, 1.6, 10, 1.4, 13.4, 12), box(14.6, 1.6, 10, 16, 13.4, 12), box(1.4, 12, 10, 14.6, 13.4, 12), *teeth, box(0, 1.6, 3, 16, 2.6, 4)], wood)
    m["pistol_stand"] = thing([box(3, 0, 5, 13, 1.4, 11), box(7.3, 1.4, 8, 8.7, 6.4, 9.4), box(5, 5.4, 8, 6.2, 6.4, 9.4), box(6.2, 5.4, 8.2, 7.3, 6.4, 9.2)], wood)
    m["helmet_stand"] = thing([box(4, 0, 4, 12, 1.4, 12), box(7.2, 1.4, 7.2, 8.8, 4.5, 8.8), box(5, 4.5, 5, 11, 10.4, 11)], wood)
    m["uniform_stand"] = thing([box(4.2, 0, 6.2, 7.8, 12, 9.8), box(8.2, 0, 6.2, 11.8, 12, 9.8), box(4, 12, 6, 12, 24, 10), box(0.4, 12, 6.2, 3.8, 24, 9.8), box(12.2, 12, 6.2, 15.6, 24, 9.8), box(4, 24, 4, 12, 31.9, 12)], wood)
    boards = [box(1, y, 8, 15, y + 1, 15) for y in (0, 7.5, 15)]
    m["ammo_shelf"] = thing([box(0, 0, 8, 1, 16, 16), box(15, 0, 8, 16, 16, 16), box(1, 0, 15, 15, 16, 16), *boards], wood)
    bed = tex(all="canvas", particle="canvas", wood="timber", blanket="blanket", pillow="pillow")
    frame = lambda z0, z1, legs: [box(1, 5, z0, 2, 6.4, z1, "wood"), box(14, 5, z0, 15, 6.4, z1, "wood"), *(box(x, 0, legs, x + 1, 5.6, legs + 1.2, "wood") for x in (1, 14)), box(2, 5.4, z0, 14, 6, z1)]
    m["field_bed_head"] = thing([*frame(0.5, 16, 2), box(3.4, 6, 1.6, 12.6, 7.6, 6.2, "pillow"), box(1.8, 6, 8, 14.2, 7, 16, "blanket")], bed)
    m["field_bed_foot"] = thing([*frame(0, 15.5, 12.8), box(1.8, 6, 0, 14.2, 7, 14, "blanket")], bed)
    m["field_bed"] = thing([*(e for e in m["field_bed_foot"]["elements"])], bed)
    legs = [box(x, 0, z, x + 2, 12, z + 2) for x in (1, 13) for z in (1, 13)]
    top = box(0, 12, 0, 16, 13.4, 16)
    paper = box(1, 13.4, 1, 15, 13.7, 15, "map", None, "up")
    paper["faces"]["up"]["uv"] = [0, 0, 16, 16]
    pins = [box(x, 13.6, z, x + 0.8, 15.2, z + 0.8, "red") for x, z in ((4, 7), (10.6, 5))]
    m["map_table"] = thing([*legs, top, paper, *pins], wood | tex(map="war_map", red="red_paint"))
    lamp = lambda y: [box(5, y, 5, 11, y + 1.4, 11), box(5.6, y + 1.4, 5.6, 10.4, y + 6.4, 10.4, "glass"), box(5, y + 6.4, 5, 11, y + 7.6, 11), box(6.6, y + 7.6, 6.6, 9.4, y + 9, 9.4, "dark"), *(box(x, y + 1.4, z, x + 0.7, y + 6.4, z + 0.7, "dark") for x in (5, 10.3) for z in (5, 10.3))]
    m["trench_lantern"] = thing(lamp(0), iron)
    m["trench_lantern_hanging"] = thing([*lamp(3), box(7.7, 12, 7.7, 8.3, 16, 8.3, "dark")], iron)
    m["searchlight"] = thing([box(3, 0, 3, 13, 1.6, 13), box(6, 1.6, 6, 10, 3, 10, "dark"), box(2, 3, 7, 14, 4, 9), box(2, 4, 7, 3, 10.4, 9), box(13, 4, 7, 14, 10.4, 9)], iron)
    # For a slot: with its lamp, which else the mod draws, as it turns.
    m["searchlight_inventory"] = thing([*m["searchlight"]["elements"], box(3.4, 5, 4.4, 12.6, 14, 11.6), box(4.2, 5.8, 4, 11.8, 13.2, 4.4, "glass")], iron)
    horn = lambda z, s: [box(5.4, 6.4, z, 10.6, 11.6, z + 1.6, "red"), box(4.4, 5.4, z + 1.6 * s, 11.6, 12.6, z + 1.6 * s + 1.6, "red"), box(3.2, 4.2, z + 3.2 * s, 12.8, 13.8, z + 3.2 * s + 1.4, "red")]
    m["siren"] = thing([box(4, 0, 4, 12, 1.4, 12), box(6.8, 1.4, 6.8, 9.2, 6.4, 9.2, "dark"), box(6, 7, 5.6, 10, 11, 10.4), *horn(4, -1), *horn(10.4, 1), box(7.4, 7.6, 0.5, 8.6, 10.4, 0.9, "dark"), box(10, 8.4, 7.4, 12.6, 9.4, 8.6, "dark"), box(12.6, 6, 7.4, 13.6, 9.4, 8.6, "wood")], iron)
    m["field_telephone"] = thing([
        box(3, 0, 5, 13, 7, 12, "wood"), box(2.6, 7, 4.6, 13.4, 8, 12.4, "wood"), box(4, 2, 4.6, 7, 5, 5, "dark"), box(9.4, 2.6, 4.4, 11.8, 5, 5, "brass"),
        box(13, 3, 7.6, 14.6, 4, 8.6, "steel"), box(14.2, 3, 7.6, 15, 6, 8.6, "steel"), box(5.4, 8, 7.6, 6.4, 9.4, 9.4, "dark"), box(9.6, 8, 7.6, 10.6, 9.4, 9.4, "dark"),
        box(4, 9.4, 7.7, 12, 10.6, 9.3, "dark"), box(3, 8.4, 7.2, 5, 10.8, 9.8, "dark"), box(11, 8.4, 7.2, 13, 10.8, 9.8, "dark"),
    ], iron)
    m["radio_set"] = thing([
        box(1.6, 0, 4.4, 14.4, 1, 13, "wood"), box(2, 1, 5, 14, 11, 12.4, "wood"), box(3, 11, 5, 13, 12.4, 12.4, "wood"), box(4.6, 12.4, 5, 11.4, 13.4, 12.4, "wood"),
        box(4.4, 5, 4.7, 11.6, 11.4, 5, "canvas"), box(7.6, 5, 4.5, 8.4, 11.4, 4.8, "wood"), box(4.4, 7.8, 4.5, 11.6, 8.6, 4.8, "wood"),
        box(5.6, 2.8, 4.7, 10.4, 4.4, 5, "glass"), box(3.2, 2.6, 4.2, 4.8, 4.2, 5, "brass"), box(11.2, 2.6, 4.2, 12.8, 4.2, 5, "brass"),
    ], tex(all="timber", particle="timber", wood="timber", canvas="canvas", glass="lamp_glass", brass="brass"))
    # A supply crate and its parachute, drawn at twice this size.
    cloth = tex(all="canopy_cloth", particle="canopy_cloth", rope="canvas", crate="ammo_crate_side", lid="ammo_crate_top")
    lines = [box(x, -3, z, x + 0.25, 11.4, z + 0.25, "rope", (axis, turn)) for x, z, axis, turn in ((7.9, 7.9, "x", 22.5), (7.9, 7.9, "x", -22.5), (7.9, 7.9, "z", 22.5), (7.9, 7.9, "z", -22.5))]
    for one in lines:  # they spread from the crate's lid
        one["rotation"]["origin"] = [8, -2, 8]
    load = box(4, -10, 4, 12, -2, 12, "crate")
    for side, face in load["faces"].items():
        face |= {"uv": [0, 0, 16, 16], "texture": "#lid" if side in ("up", "down") else "#crate"}
    m["supply_drop"] = thing([box(1, 12, 1, 15, 13.4, 15), box(-2, 10.4, 1, 1, 12.4, 15), box(15, 10.4, 1, 18, 12.4, 15), box(1, 10.4, -2, 15, 12.4, 1), box(1, 10.4, 15, 15, 12.4, 18), load, *lines], cloth)
    m["gas_bell"] = thing([box(1.6, 0, 7, 3.2, 16, 9, "wood"), box(12.8, 0, 7, 14.4, 16, 9, "wood"), box(1.6, 14.4, 6.8, 14.4, 16, 9.2, "wood"), box(7.7, 12, 7.7, 8.3, 14.4, 8.3, "dark"), box(6, 5, 6, 10, 12, 10, "brass"), box(5.6, 4.4, 5.6, 10.4, 5.4, 10.4, "brass"), box(12, 5, 5.6, 12.8, 11, 6.4, "dark")], iron)
    plank = tex(bottom="trench_boards", top="timber", side="trench_boards", particle="timber")
    for end, parent in (("", "stairs"), ("_inner", "inner_stairs"), ("_outer", "outer_stairs")):
        m[f"firestep{end}"] = {"parent": f"minecraft:block/{parent}", "textures": plank}
    stone = tex(all="bunker_concrete", particle="bunker_concrete")
    m["bunker_concrete"] = {"parent": "minecraft:block/cube_all", "textures": tex(all="bunker_concrete")}
    m["bunker_slit"] = thing([box(0, 0, 0, 16, 8, 16), box(0, 11.5, 0, 16, 16, 16), box(0, 8, 0, 1.4, 11.5, 16), box(14.6, 8, 0, 16, 11.5, 16)], stone)
    m["dragons_tooth"] = thing([box(1, 0, 1, 15, 3.5, 15), box(2.4, 3.5, 2.4, 13.6, 8, 13.6), box(3.8, 8, 3.8, 12.2, 12.5, 12.2), box(5, 12.5, 5, 11, 16, 11)], stone)
    beam = lambda x, turn: [box(x, -2.4, 7, x + 0.6, 18.4, 9.4, "all", turn), box(x + 0.6, -2.4, 7.9, x + 2.4, 18.4, 8.5, "all", turn), box(x + 2.4, -2.4, 7, x + 3, 18.4, 9.4, "all", turn)]
    third = [box(7, -2.4, z, 9.4, 18.4, z + 0.6, "all", ("z", 45)) for z in (10.4, 12.2)] + [box(7.9, -2.4, 11, 8.5, 18.4, 12.2, "all", ("z", 45))]
    m["tank_trap"] = thing([*beam(4, ("x", 45)), *beam(8.6, ("x", -45)), *third], tex(all="bare_steel", particle="bare_steel"))
    wire = tex(all="timber", particle="wire_steel", coil="coil", steel="wire_steel", wire="barbed_wire")
    coils = [box(x, 0, 0, x, 16, 16, "coil", ("y", a), "west east") for x, a in ((1.5, 22.5), (4.5, -22.5), (7.5, 22.5), (10.5, -22.5), (13.5, 22.5))]
    m["concertina_wire"] = thing([*coils, box(7.6, 0, 7.6, 8.4, 15, 8.4)], wire, ambientocclusion=False)
    low = [box(0, 0, z, 16, 7, z, "wire", None, "north south") for z in (2, 8, 14)] + [box(x, 0, 0, x, 7, 16, "wire", None, "west east") for x in (2, 8, 14)]
    m["low_wire"] = thing([*low, *(box(x, 0, z, x + 1, 8, z + 1) for x, z in ((1.5, 1.5), (13.5, 1.5), (7.5, 7.5), (1.5, 13.5), (13.5, 13.5)))], wire, ambientocclusion=False)
    board = box(1, 2, 7.2, 15, 16, 9, "straw")
    board["faces"]["north"] = {"texture": "#face", "uv": [0, 0, 16, 16]}
    m["helmet_on_a_stick"] = thing([box(7.3, 0, 7.3, 8.7, 8.5, 8.7, "wood"), box(4.6, 7.6, 4.2, 11.4, 12.4, 11.8), box(5.4, 12.4, 5.2, 10.6, 13.4, 10.8), box(3.6, 6.8, 3.0, 12.4, 7.8, 13.0), box(5.6, 5.2, 7.6, 6.2, 7.0, 8.4, "wood"), box(9.8, 5.2, 7.6, 10.4, 7.0, 8.4, "wood")], iron)
    m["shooting_target"] = thing([board, box(2, 0, 9, 3.4, 16, 10.4), box(12.6, 0, 9, 14, 16, 10.4)], wood | tex(face="target_face", straw="sandbag"))
    for n in NETS:
        sheet = lambda y, uv: box(0, y, 0, 16, y, 16, "net", None, "up down") | {"faces": {f: {"texture": "#net", "uv": uv} for f in ("up", "down")}}
        curtain = lambda z, uv: box(0, 0, z, 16, 16, z, "net", None, "north south") | {"faces": {f: {"texture": "#net", "uv": uv} for f in ("north", "south")}}
        look = tex(net=n, particle=n)
        m[n] = thing([sheet(15.4, [0, 0, 16, 16]), sheet(14.3, [16, 16, 0, 0])], look, ambientocclusion=False)
        # On a post the second layer sags below its top; on the ground it is hidden.
        m[f"{n}_low"] = thing([sheet(0.4, [0, 0, 16, 16]), sheet(-0.8, [16, 16, 0, 0])], look, ambientocclusion=False)
        for how in ("wall", "pillar", "post"):
            z = 15.7 + HANGS[how]
            m[f"{n}_{how}"] = thing([curtain(z, [0, 0, 16, 16]), curtain(z - 1.1, [16, 0, 0, 16])], look, ambientocclusion=False)
    return m


def stairs():
    """As the game turns its own."""
    out, turn = {}, {"east": 0, "south": 90, "west": 180, "north": 270}
    for facing, y0 in turn.items():
        for half in ("bottom", "top"):
            for shape in ("straight", "inner_left", "inner_right", "outer_left", "outer_right"):
                y = y0 - 90 * ((half == "bottom") == shape.endswith("left")) * (shape != "straight") if half == "bottom" else y0 + 90 * shape.endswith("right")
                y %= 360
                one = {"model": f"{MOD}:block/firestep" + ("" if shape == "straight" else "_" + shape.split("_")[0])}
                one |= ({"x": 180} if half == "top" else {}) | ({"y": y} if y else {})
                out[f"facing={facing},half={half},shape={shape}"] = one | ({"uvlock": True} if len(one) > 1 else {})
    return {"variants": out}


def states(one, facing):
    plain = ("bunker_concrete", "dragons_tooth", "concertina_wire", "low_wire", "map_table")
    s = {n: {"variants": {"": one(n)}} if n in plain else facing(n) for n in BLOCKS}
    s["firestep"] = stairs()
    turn = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}}
    for n in NETS:
        s[n] = {"variants": {f"facing={d},hangs={h}": one(n if h == "high" else f"{n}_{h}", **y) for d, y in turn.items() for h in HANGS}}
    s["trench_lantern"] = {"variants": {"hanging=false": one("trench_lantern"), "hanging=true": one("trench_lantern_hanging")}}
    # A bed's head lies the way it faces.
    s["field_bed"] = {"variants": {f"facing={d},part={p}": one(f"field_bed_{p}", **({"y": y} if y else {})) for d, y in (("north", 0), ("east", 90), ("south", 180), ("west", 270)) for p in ("head", "foot")}}
    return s


SHOWN = {"searchlight": "searchlight_inventory", "field_bed": "field_bed_head"}


def wooden_skin():
    """The figure under a uniform on its stand: planed wood, with dark joints."""
    a = np.zeros((64, 64, 4), np.uint8)
    r = np.random.default_rng(9)
    tone = np.array((176, 138, 92), float) * (1 + r.choice([-0.06, -0.02, 0, 0.03], (64, 64, 1)))
    tone[::4] *= 0.95
    for x, y, w, h in ((0, 0, 32, 16), (0, 16, 56, 16), (16, 48, 32, 16)):
        a[y : y + h, x : x + w, :3], a[y : y + h, x : x + w, 3] = tone[y : y + h, x : x + w], 255
    for y in (25, 57):  # elbows and knees
        a[y, :56, :3] = a[y, :56, :3] * 0.62
    a[25, 16:40, :3] = tone[25, 16:40]
    return a
