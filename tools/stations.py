"""The benches, two blocks wide, and what gunpowder and shells come from: what trench.py makes of them.

A block's front looks north. Lengths are in sixteenths of a block. A bench's own block is the left
one for who stands before it; the other half is to the right, at x from -16 to 0."""

import numpy as np

MOD = "trenchline"
WOOD, METAL, STONE = "minecraft:oak_planks", "minecraft:iron_block", "minecraft:stone"
TURNED = "white_glazed_terracotta"

# name, template, hardness, blast resistance, sound
BLOCKS = {
    "weapon_station": ("Weapon Station", TURNED, 2.5, 4, WOOD),
    "attachment_bench": ("Attachment Bench", TURNED, 2.5, 4, WOOD),
    "bench_end": ("Bench", TURNED, 2.5, 4, WOOD),
    "nitre_bed": ("Nitre Bed", TURNED, 1.5, 3, WOOD),
    "powder_mill": ("Powder Mill", TURNED, 2.5, 4, STONE),
    "shell_press": ("Shell Press", TURNED, 3.0, 8, METAL),
}
TABLE = [[0, 0, 0.03, 1, 0.84, 1]]
SHAPES = {
    "weapon_station": TABLE,
    "attachment_bench": TABLE,
    "bench_end": TABLE,
    "nitre_bed": [[0, 0, 0.06, 1, 0.44, 0.94]],
    "powder_mill": [[0, 0, 0, 1, 0.9, 1]],
    "shell_press": [[0.06, 0, 0.12, 0.94, 1, 0.88]],
}
NOTES = {
    "weapon_station": "Makes guns, ammunition and equipment. Takes two blocks of room.",
    "attachment_bench": "Puts sights and other parts on the gun in your hand. Takes two blocks of room.",
    "nitre_bed": "Grows saltpetre. Fill it with dirt, wheat and rotten flesh or bone meal, and keep it wet with a bucket or water near by.",
    "powder_mill": "Grinds saltpetre, charcoal and sulfur to gunpowder. Turn it with an empty hand, or with redstone. Keep fire and bullets away from it!",
    "shell_press": "Makes ammunition in bulk, five for the price of four. Sneak and use a round on it to choose what it makes from hoppers.",
}
LOOT = {"bench_end": ""}
KEYS = {
    "1": "minecraft:crafting_table", "2": "minecraft:smithing_table", "3": "minecraft:smooth_stone", "4": "minecraft:iron_block",
    "5": "minecraft:piston", "6": "minecraft:lever",
}
RECIPES = {
    "weapon_station": (["III", "P1P", "PPP"], 1),
    "attachment_bench": (["IcI", "P2P", "PPP"], 1),
    "nitre_bed": (["GGG", "K K", "PPP"], 1),
    "powder_mill": (["3K3", "III", "PPP"], 1),
    "shell_press": (["I4I", "I56", "III"], 1),
}
SHOWN = {}
NO_ITEM = ("bench_end",)


def textures(grain):
    r = np.random.default_rng(12)
    straw = grain("thatch", (206, 176, 92), 0.07)
    for x in range(16):  # stalks of many lengths
        straw[:, x] *= r.uniform(0.82, 1.12)
        straw[r.integers(0, 16), x] *= 0.7
    straw[[4, 10]] *= 0.72
    stone = grain("millstone", (150, 148, 142), 0.07)
    stone[[0, 15]], stone[:, [0, 15]] = stone[[0, 15]] * 0.85, stone[:, [0, 15]] * 0.85
    board = grain("tool_board", (122, 92, 58), 0.05)
    board[::4, 2::4] *= 0.55  # holes for pegs
    light = grain("light_wood", (176, 142, 92), 0.04)
    light[3::4] *= 0.85
    oak = grain("bench_wood", (116, 82, 50), 0.05)
    oak[3::4] *= 0.78
    out = {
        "thatch": straw, "millstone": stone, "tool_board": board, "light_wood": light, "bench_wood": oak,
        "bench_cloth": grain("bench_cloth", (52, 92, 62), 0.05), "gunpowder_heap": grain("heap", (70, 70, 74), 0.2),
        "saltpetre_heap": grain("nitre", (226, 224, 212), 0.06), "press_iron": grain("press", (62, 70, 72), 0.05),
        "copper_tip": grain("tip", (186, 104, 70), 0.06),
    }
    # What grows on the bed: more and more white on the dirt.
    order = r.permutation(256)
    for k, n in enumerate((26, 80, 170)):
        crust = np.zeros((16, 16, 4))
        for i in order[:n]:
            crust[i // 16, i % 16] = (*(np.array((236, 234, 222)) * r.uniform(0.88, 1.05)), 255)
        out[f"nitre_crust_{k}"] = crust
    return out


def tilted(b, axis, angle, origin):
    b["rotation"] = {"origin": list(origin), "axis": axis, "angle": angle}
    return b


def weapon_station(box):
    out = [box(x, 0, z, x + 3, 11, z + 3) for x in (-15.5, 12.5) for z in (1, 12.5)]
    out += [box(-16, 11, 0, 16, 13.4, 16), box(-12.5, 2, 3, 3, 3.2, 14)]
    out += [box(3, 2, 1.6, 12.5, 11, 15)]  # drawers
    for y in (2.6, 5.4, 8.2):
        out += [box(3.6, y, 1.1, 11.9, y + 2.3, 1.6, "light"), box(7.2, y + 0.8, 0.6, 8.4, y + 1.5, 1.1, "brass")]
    out += [box(-11, 3.2, 5, -5, 7, 11, "crate"), box(-4, 3.2, 6, 1, 5.6, 12, "dark")]
    # The board with the tools
    out += [box(-15.5, 13.4, 14.8, 15.5, 28, 15.8, "board"), box(-16, 28, 14.6, 16, 29, 16)]
    out += [box(-13, 18, 14.2, -12, 25, 14.8, "light"), box(-14.6, 24.4, 13.8, -10.4, 26.2, 14.8, "steel")]  # hammer
    out += [box(-8, 23.6, 14.4, -1.6, 25.8, 14.8, "steel"), box(-1.6, 23.2, 14.1, 0.6, 26.2, 14.8, "light")]  # saw
    out += [box(2.6, 18.4, 14.3, 3.5, 26, 14.8, "steel"), box(2, 25, 14.2, 4.1, 26.8, 14.8, "steel")]  # spanner
    out += [box(x, 19.4, 14.3, x + 0.6, 22.2, 14.8, "steel") for x in (-7.4, -5.6, -3.8)]
    out += [box(x - 0.2, 22.2, 14.2, x + 0.8, 24, 14.8, "red") for x in (-3.8,)]
    # The vice, with a barrel in it
    out += [box(-12.6, 13.4, 7.4, -7.4, 14.6, 12.6, "dark"), box(-12, 14.6, 7.6, -8, 18.4, 8.8, "press"), box(-12, 14.6, 10.2, -8, 18.4, 11.4, "press")]
    out += [box(-10.4, 15.4, 4.6, -9.6, 16.2, 7.6, "steel"), box(-11.8, 15.5, 4.2, -8.2, 16.1, 4.7, "steel")]
    out += [box(-15.8, 16.6, 8.9, 0.6, 17.7, 10.1, "gun"), box(-1.4, 16.3, 8.6, 0.8, 18, 10.4, "gun")]
    # The drill
    out += [box(7.6, 13.4, 6.6, 14.4, 14.6, 13.6, "press"), box(10.2, 14.6, 11.4, 11.8, 27.4, 13, "steel"), box(8.8, 16.8, 6.8, 13.2, 17.6, 11.6, "press")]
    out += [box(8.6, 22, 6.4, 13.4, 26.4, 13.2, "green"), box(10.4, 20, 8, 11.6, 22, 9.2, "steel"), box(10.75, 17.8, 8.35, 11.25, 20, 8.85, "dark")]
    out += [box(13.4, 23.6, 8.6, 14.6, 24.8, 9.8, "dark"), box(14.2, 21, 9, 14.8, 27.4, 9.4, "steel"), box(14.2, 24, 6, 14.8, 24.4, 12.4, "steel")]
    # The lamp
    out += [box(4.8, 28.8, 14.6, 5.6, 31, 15.4, "dark"), box(4.8, 30.2, 6.6, 5.6, 31, 14.6, "dark"), box(3, 28.4, 4.4, 7.4, 30.2, 8.8, "green"), box(4, 27.8, 5.4, 6.4, 28.4, 7.8, "glass")]
    return out


def attachment_bench(box):
    out = [box(x, 0, z, x + 2, 11.4, z + 2, "light") for x in (-15.5, 13.5) for z in (0.8, 13.6)]
    out += [box(-15.5, 3, 7.4, 15.5, 4, 8.6, "light"), box(-16, 11.4, 0, 16, 13, 16, "light"), box(-13.5, 9.4, 1.2, 13.5, 11.4, 14.8, "light")]
    for x in (-12.6, -4, 4.6):  # one long row of drawers
        out += [box(x, 9.7, 0.7, x + 7.8, 11.2, 1.2), box(x + 3.4, 10.1, 0.3, x + 4.4, 10.8, 0.7, "brass")]
    out += [box(-12.5, 13, 1.4, 6.5, 13.3, 11.4, "cloth")]
    # The cradle that a rifle lies in
    for x in (-9.6, 1.6):
        out += [box(x - 1.2, 13.3, 4, x + 2.4, 14.1, 9), box(x, 14.1, 6, x + 1.2, 16, 7.2), box(x, 16, 4.8, x + 1.2, 16.8, 8.4), box(x, 16.8, 4.8, x + 1.2, 18.2, 5.5), box(x, 16.8, 7.7, x + 1.2, 18.2, 8.4)]
    # A shelf at the back, with small drawers
    out += [box(-15.6, 13, 13, 7, 18, 15.6)]
    for x in np.arange(-15, 6.5, 3.6):
        for y in (13.4, 15.8):
            out += [box(x, y, 12.7, x + 3, y + 1.9, 13, "light"), box(x + 1.2, y + 0.7, 12.4, x + 1.8, y + 1.2, 12.7, "brass")]
    # The glass on its arm
    out += [box(8.4, 13, 11, 12.4, 13.8, 15, "dark"), box(10, 13.8, 12.6, 10.8, 24, 13.4, "brass"), box(10, 23.2, 6.6, 10.8, 24, 12.6, "brass")]
    out += [box(8, 23.1, 1.6, 12.8, 24.1, 2.4, "brass"), box(8, 23.1, 5.8, 12.8, 24.1, 6.6, "brass"), box(8, 23.1, 2.4, 8.8, 24.1, 5.8, "brass"), box(12, 23.1, 2.4, 12.8, 24.1, 5.8, "brass"), box(8.8, 23.4, 2.4, 12, 23.8, 5.8, "glass")]
    # A scope on its stand
    out += [box(9, 13, 3, 13, 13.6, 6.4, "dark"), box(10.6, 13.6, 4.2, 11.4, 16.2, 5, "steel"), box(7.8, 16.2, 3.8, 14.2, 17.8, 5.4, "gun"), box(13.4, 15.9, 3.5, 15.6, 18.1, 5.7, "gun"), box(7, 16, 3.6, 8.4, 18, 5.6, "gun"), box(10.6, 17.8, 4.2, 11.4, 18.6, 5, "brass")]
    # Trays of screws and springs
    for x, what in ((-15.6, "brass"), (13.2, "steel")):
        out += [box(x, 13, 7.4, x + 2.4, 13.5, 11.4, "dark"), box(x + 0.4, 13.5, 8, x + 1, 14, 8.6, what), box(x + 1.4, 13.5, 9, x + 2, 14, 9.6, what), box(x + 0.6, 13.5, 10, x + 1.2, 14.1, 10.6, what)]
    return out


def nitre_bed(box):
    out = [box(0, 0, 1, 16, 1, 15), box(0, 1, 1, 16, 7, 2.4), box(0, 1, 13.6, 16, 7, 15), box(0, 1, 2.4, 1.4, 7, 13.6), box(14.6, 1, 2.4, 16, 7, 13.6)]
    out += [box(x, 0, z, x + 1, 17.4, z + 1, "post") for x in (0.4, 14.6) for z in (0.4, 14.6)]
    out += [box(x, 17, 0.2, x + 1, 18, 15.8, "post") for x in (0.4, 14.6)]
    for side, z in ((22.5, 8), (-22.5, -2)):
        out += [tilted(box(-1, 21, z, 17, 22.4, z + 10, "straw"), "x", side, (8, 21, 8)), tilted(box(-1.4, 20.4, z + (7.6 if side > 0 else 0), 17.4, 21, z + (10 if side > 0 else 2.4), "straw"), "x", side, (8, 21, 8))]
    return [*out, box(-1.2, 21.4, 7, 17.2, 23, 9, "straw")]


def powder_mill(box):
    out = [box(0.5, 0, 0.5, 15.5, 3, 15.5, "stone"), box(1, 3, 1, 15, 4, 15, "dark")]
    out += [box(1, 4, 1, 15, 6, 2, "iron"), box(1, 4, 14, 15, 6, 15, "iron"), box(1, 4, 2, 2, 6, 14, "iron"), box(14, 4, 2, 15, 6, 14, "iron")]
    out += [box(0, 0, 6.8, 1, 19, 9.2, "wood"), box(15, 0, 6.8, 16, 19, 9.2, "wood"), box(0, 17, 6.4, 16, 19, 9.6, "wood")]
    out += [box(-0.3, 14.6, 6.4, 1.3, 15.8, 9.6, "iron"), box(14.7, 14.6, 6.4, 16.3, 15.8, 9.6, "iron")]
    return [*out, box(6.6, 15.8, 6.6, 9.4, 17, 9.4, "iron")]


def shell_press(box):
    out = [box(1, 0, 2, 15, 1.4, 14, "dark"), box(1.6, 1.4, 2.6, 14.4, 5, 13.4), box(5, 5, 5, 11, 7, 11, "steel")]
    out += [box(2, 5, 6.4, 4, 23, 9.6), box(12, 5, 6.4, 14, 23, 9.6), box(1, 23, 5.4, 15, 27, 10.6), box(6, 27, 6, 10, 28.4, 10, "dark")]
    out += [box(3, 24.2, 5, 13, 25.8, 5.4, "brass")]
    for k in range(6):  # the row of cases
        x = 2.4 + k * 2
        out += [box(x, 5, 3, x + 1.2, 7.6, 4.2, "brass"), box(x + 0.25, 7.6, 3.25, x + 0.95, 8.6, 3.95, "tip")]
    return out


def models(box, thing, tex):
    bench = tex(
        all="bench_wood", particle="bench_wood", light="light_wood", brass="brass", dark="dark_steel", steel="bare_steel", press="press_iron",
        green="army_green", red="red_paint", glass="lamp_glass", board="tool_board", cloth="bench_cloth", crate="ammo_crate_side", gun="dark_steel",
    )
    m = {
        "weapon_station": thing(weapon_station(box), bench),
        "attachment_bench": thing(attachment_bench(box), bench | tex(all="timber")),
        "bench_end": {"textures": tex(particle="bench_wood"), "elements": []},
        "nitre_bed": thing(nitre_bed(box), tex(all="trench_boards", particle="timber", post="timber", straw="thatch")),
        "powder_mill": thing(powder_mill(box), tex(all="millstone", particle="millstone", stone="millstone", dark="dark_steel", iron="press_iron", wood="timber")),
        "shell_press": thing(shell_press(box), tex(all="press_iron", particle="press_iron", dark="dark_steel", steel="bare_steel", brass="brass", tip="copper_tip")),
    }
    # In a slot a bench stands in the middle, and smaller.
    small = {"gui": {"rotation": [28, 200, 0], "translation": [-1.6, -1.6, 0], "scale": [0.36] * 3}, "fixed": {"rotation": [0, 0, 0], "translation": [0, -2, 0], "scale": [0.4] * 3}}
    for name in ("weapon_station", "attachment_bench"):
        m[name]["display"] = small
    for name in ("nitre_bed", "powder_mill", "shell_press"):
        m[name]["display"] = {"gui": {"rotation": [28, 210, 0], "translation": [0, -2.4, 0], "scale": [0.46] * 3}}
    for name, size in (("weapon_station", 0.2), ("attachment_bench", 0.2), ("nitre_bed", 0.3), ("powder_mill", 0.26), ("shell_press", 0.22)):
        held = {"rotation": [0, 225, 0], "translation": [0, 1, 0], "scale": [size] * 3}
        m[name]["display"] |= {"firstperson_righthand": held, "firstperson_lefthand": held, "thirdperson_righthand": held | {"rotation": [75, 225, 0], "translation": [0, 2.5, 0]}}
    return m


def states(one, facing):
    return {n: facing(n) for n in BLOCKS}


def saltpetre():
    """A little heap of white needles."""
    a, r = np.zeros((16, 16, 4), np.uint8), np.random.default_rng(3)
    for x in range(2, 14):
        top = 12 - int(round(6.5 * np.sin((x - 1.5) / 13 * np.pi) + r.uniform(-1, 1)))
        for y in range(top, 14):
            tone = 1.0 if y == top else 0.93 - 0.02 * (y - top) + r.choice((-0.1, 0, 0.05))
            a[y, x] = (*np.clip(np.array((238, 236, 224)) * tone, 0, 255), 255)
    for x, y in ((4, 11), (7, 8), (9, 10), (11, 12), (6, 12)):
        a[y, x] = (196, 204, 206, 255)
    return a
