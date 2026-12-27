"""Mines, traps and charges: what trench.py makes of them. They are blocks one can walk into."""

MOD = "trenchline"
SOFT, WOOD, METAL = "minecraft:sand", "minecraft:oak_planks", "minecraft:iron_block"
LOADED = ("trip_wire_grenade", "trip_wire_flare", "trip_wire_bell")

# name, template, hardness, blast resistance, sound
CARPET, TURNED = "white_carpet", "white_glazed_terracotta"
BLOCKS = {
    "mine": ("Anti-Personnel Mine", CARPET, 0.6, 0, METAL),
    "s_mine": ("S-Mine", CARPET, 0.6, 0, METAL),
    "heavy_mine": ("Heavy Mine", CARPET, 1.0, 0, METAL),
    "gas_mine": ("Gas Mine", CARPET, 0.6, 0, METAL),
    "bear_trap": ("Bear Trap", CARPET, 1.0, 6, METAL),
    "bear_trap_shut": ("Bear Trap", CARPET, 1.0, 6, METAL),
    "spikes": ("Spikes", CARPET, 1.5, 3, WOOD),
    "dynamite": ("Dynamite", CARPET, 0.3, 0, SOFT),
    "satchel_charge": ("Satchel Charge", CARPET, 0.3, 0, SOFT),
    "trip_wire": ("Trip Wire", TURNED, 0.3, 0, WOOD),
} | {n: ("Trip Wire", TURNED, 0.3, 0, WOOD) for n in LOADED}

SHAPES = {
    "mine": [[0.28, 0, 0.28, 0.72, 0.16, 0.72]],
    "s_mine": [[0.34, 0, 0.34, 0.66, 0.3, 0.66]],
    "heavy_mine": [[0.14, 0, 0.14, 0.86, 0.22, 0.86]],
    "gas_mine": [[0.25, 0, 0.25, 0.75, 0.32, 0.75]],
    "bear_trap": [[0.12, 0, 0.12, 0.88, 0.16, 0.88]],
    "bear_trap_shut": [[0.2, 0, 0.12, 0.8, 0.5, 0.88]],
    "spikes": [[0.05, 0, 0.05, 0.95, 0.75, 0.95]],
    "dynamite": [[0.22, 0, 0.2, 0.78, 0.34, 0.8]],
    "satchel_charge": [[0.15, 0, 0.22, 0.85, 0.45, 0.78]],
} | {n: [[0, 0, 0.4, 1, 0.4, 0.6]] for n in ("trip_wire", *LOADED)}

NOTES = {
    "mine": "Goes off under whoever steps on it. Sneak past it, or sneak and use it with an empty hand to take it.",
    "s_mine": "Jumps up before it bursts, and reaches far around.",
    "heavy_mine": "Only horses, carts, boats or three together set it off.",
    "gas_mine": "Lets out chlorine when stepped on.",
    "bear_trap": "Bites and holds whoever steps in it. Use it to open it again.",
    "spikes": "Sharpened stakes. They slow and wound.",
    "dynamite": "Light it with flint and steel, or link it to a Blasting Machine.",
    "satchel_charge": "A bigger blast that also clears wire. Light it or link it to a Blasting Machine.",
    "trip_wire": "Use a grenade, a flare or a bell on it. Lines of up to 8 go off together. Sneaking steps over it.",
}

# Mines are only taken up whole by hand or with cutters.
LOOT = {n: None for n in ("mine", "s_mine", "heavy_mine", "gas_mine")} | {"bear_trap_shut": "bear_trap"} | {n: "trip_wire" for n in LOADED}

KEYS = {
    "u": "minecraft:gunpowder", "p": "minecraft:heavy_weighted_pressure_plate", "c": "minecraft:copper_ingot", "o": "minecraft:poisonous_potato",
    "a": "minecraft:paper", "l": "minecraft:leather", "x": "minecraft:lime_dye",
}
RECIPES = {
    "mine": (["NIN", "uuu", " I "], 2),
    "s_mine": (["NcN", "IuI", "IuI"], 2),
    "heavy_mine": (["III", "uuu", "IuI"], 1),
    "gas_mine": (["NIN", "oxu", "III"], 1),
    "bear_trap": (["N N", "NIN", "III"], 1),
    "spikes": (["K K", "KKK", "PPP"], 3),
    "dynamite": (["aTa", "uuu", "aaa"], 2),
    "satchel_charge": (["lTl", "uuu", "luu"], 1),
    "trip_wire": (["KTK", "K K"], 3),
}


def textures(grain):
    fuse = grain("charge", (164, 48, 36), 0.05)
    fuse[:, [3, 4, 11, 12]] *= 0.8
    return {
        "mine_green": grain("mine", (82, 88, 62), 0.05), "mine_dark": grain("mined", (44, 46, 42), 0.06),
        "trap_iron": grain("trap", (98, 92, 88), 0.09), "charge": fuse, "canvas_bag": grain("bag", (128, 116, 80), 0.07),
        "bronze": grain("bronze", (186, 146, 66), 0.05),
    }


def models(box, thing, tex):
    metal = tex(all="mine_green", dark="mine_dark", steel="wire_steel", gold="bronze", particle="mine_green")
    plate = lambda x, y0, y1, t="all": box(x, y0, x, 16 - x, y1, 16 - x, t)
    m = {
        "mine": thing([plate(4.7, 0, 1.6), plate(5.5, 1.6, 2.0, "dark"), plate(7, 2.0, 2.6, "steel")], metal),
        "s_mine": thing([plate(5.6, 0, 3.4), plate(6.2, 3.4, 3.8, "dark"), *[box(x, 3.8, z, x + 0.5, 5.2, z + 0.5, "steel") for x, z in ((6.6, 7.7), (8.9, 6.8), (8.9, 8.7))]], metal),
        "heavy_mine": thing([plate(2.4, 0, 2.2), plate(3.2, 2.2, 2.7, "dark"), plate(5.2, 2.7, 3.3), plate(7.2, 3.3, 3.7, "gold")], metal),
        "gas_mine": thing([plate(4.2, 0, 3.6), box(4.1, 1.4, 4.1, 11.9, 2.2, 11.9, "gold"), plate(6.4, 3.6, 4.2, "dark"), plate(7.3, 4.2, 5.0, "steel")], metal),
    }
    iron = tex(all="trap_iron", dark="mine_dark", particle="trap_iron")
    teeth = lambda x0, z0, up: [box(x0 + (i * 1.8 if up == "x" else 0), 1, z0 + (0 if up == "x" else i * 1.8), x0 + (i * 1.8 if up == "x" else 0) + 0.8, 2.4, z0 + (0 if up == "x" else i * 1.8) + 0.8) for i in range(6)]
    ring = [box(3, 0.3, 2.4, 13, 1.1, 3.6), box(3, 0.3, 12.4, 13, 1.1, 13.6), box(2.2, 0.3, 3, 3.2, 1.1, 13), box(12.8, 0.3, 3, 13.8, 1.1, 13)]
    base = [box(2, 0, 7.2, 14, 0.5, 8.8, "dark"), box(6, 0.5, 6, 10, 0.9, 10, "dark")]
    m["bear_trap"] = thing([*base, *ring, *teeth(3.2, 2.6, "x"), *teeth(3.2, 12.6, "x")], iron)
    jaw = lambda x: [box(x, 0.4, 2.6, x + 0.9, 6, 3.8), box(x, 0.4, 12.2, x + 0.9, 6, 13.4), box(x, 6, 2.6, x + 0.9, 7.2, 13.4)]
    bite = [box(6.6 + (i % 2) * 1.2, 5.2, 3.6 + i * 1.5, 8.2 + (i % 2) * 1.2, 6.2, 4.4 + i * 1.5) for i in range(6)]
    m["bear_trap_shut"] = thing([box(2, 0, 7.2, 14, 0.5, 8.8, "dark"), *jaw(6.2), *jaw(8.9), *bite], iron)
    stakes = []
    for i, (x, z) in enumerate((x, z) for x in (2, 7, 12) for z in (2, 7, 12)):
        h = 7 + (i * 5) % 4
        stakes += [box(x, 0, z, x + 2, h, z + 2), box(x + 0.4, h, z + 0.4, x + 1.6, h + 1.8, z + 1.6, "tip"), box(x + 0.75, h + 1.8, z + 0.75, x + 1.25, h + 3, z + 1.25, "tip")]
    m["spikes"] = thing(stakes, tex(all="timber", tip="wattle", particle="timber"))
    charge = tex(all="charge", dark="mine_dark", bag="canvas_bag", strap="timber", gold="bronze", particle="charge")
    m["dynamite"] = thing([box(4, 0, 3.4, 6.6, 2.6, 12.6), box(6.7, 0, 3.2, 9.3, 2.6, 12.4), box(9.4, 0, 3.6, 12, 2.6, 12.8), box(5.4, 2.6, 3.5, 7.9, 5.1, 12.5), box(8.1, 2.6, 3.3, 10.6, 5.1, 12.7),
                          box(3.8, 0, 7.2, 12.2, 2.8, 8.6, "dark"), box(5.2, 2.7, 7.2, 10.8, 5.3, 8.6, "dark"), box(7.7, 5.1, 7.6, 8.1, 7.6, 8.0, "gold")], charge)
    m["satchel_charge"] = thing([box(2.6, 0, 4, 13.4, 6.4, 12, "bag"), box(2.4, 4.2, 3.7, 13.6, 6.8, 12.3, "bag"), box(4.4, 0, 3.6, 5.6, 6.9, 12.4, "strap"), box(10.4, 0, 3.6, 11.6, 6.9, 12.4, "strap"),
                                 box(4.6, 3.2, 3.3, 5.4, 4.4, 3.7, "gold"), box(10.6, 3.2, 3.3, 11.4, 4.4, 3.7, "gold"), box(7.8, 6.8, 7.8, 8.2, 8.6, 8.2, "dark")], charge)
    wire = [box(0.2, 0, 7.4, 1.4, 6, 8.6), box(14.6, 0, 7.4, 15.8, 6, 8.6), box(0, 4, 7.85, 16, 4.3, 8.15, "steel")]
    wood = tex(all="timber", steel="wire_steel", green="mine_green", dark="mine_dark", red="charge", gold="bronze", particle="timber")
    m["trip_wire"] = thing(wire, wood)
    m["trip_wire_grenade"] = thing([*wire, box(1.5, 2.4, 6.9, 3.7, 5.4, 9.1, "green"), box(2.1, 5.4, 7.5, 3.1, 6.2, 8.5, "dark")], wood)
    m["trip_wire_flare"] = thing([*wire, box(1.5, 0.4, 7.2, 3.1, 4.8, 8.8, "gold"), box(1.5, 4.8, 7.2, 3.1, 6.8, 8.8, "red")], wood)
    m["trip_wire_bell"] = thing([*wire, box(1.4, 4.6, 6.7, 4.0, 5.2, 9.3, "gold"), box(1.7, 5.2, 7.0, 3.7, 7.2, 9.0, "gold"), box(2.4, 3.9, 7.7, 3.0, 4.6, 8.3, "dark")], wood)
    return m


def states(one, facing):
    turned = ("trip_wire", *LOADED)
    return {n: facing(n) if n in turned else {"variants": {"": one(n)}} for n in BLOCKS}
