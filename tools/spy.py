"""For listening to the enemy and for fooling them. What trench.py makes of these blocks.

A block's front looks north. Lengths are in sixteenths of a block."""

MOD = "trenchline"
WOOD, METAL, CLOTH = "minecraft:oak_planks", "minecraft:iron_block", "minecraft:white_wool"
TURNED = "white_glazed_terracotta"

# name, template, hardness, blast resistance, sound
BLOCKS = {
    "microphone": ("Sound Ranging Microphone", TURNED, 0.8, 1, METAL),
    "code_machine": ("Code Machine", TURNED, 1.0, 2, WOOD),
    "listening_set": ("Listening Set", TURNED, 1.0, 2, WOOD),
    "dummy_gun": ("Dummy Gun", TURNED, 0.6, 0, WOOD),
}
SHAPES = {
    "microphone": [[0.15, 0, 0.15, 0.85, 0.9, 0.85]],
    "code_machine": [[0.1, 0, 0.1, 0.9, 0.5, 0.9]],
    "listening_set": [[0.1, 0, 0.15, 0.9, 0.62, 0.85]],
    "dummy_gun": [[0.05, 0, 0.05, 0.95, 0.95, 0.95]],
}
OWN, WALKED_INTO, LOOT, KEYS = {}, (), {}, {}
NOTES = {
    "microphone": "Hears enemy guns up to 256 blocks away. One tells you the way to them, two their rough place, and three mark them. Set them 10 blocks apart or more.",
    "code_machine": "While it stands, all that your side says by radio goes in code. Use it to set a new one. An enemy who uses it copies your code.",
    "listening_set": "Overhears enemy radios and telephones within 48 blocks, for everyone on your side with a radio. Every message in code gives you one of its three letters.",
    "dummy_gun": "A gun of wood and canvas. Use it or give it redstone, and it flashes and bangs: enemy microphones and monsters take it for a real one.",
}
RECIPES = {
    "microphone": (["NON", " R ", "K K"], 2),
    "code_machine": (["NvN", "ROR", "PcP"], 1),
    "listening_set": (["clc", "ORO", "PPP"], 1),
    "dummy_gun": (["zKz", "KPP", "PKP"], 1),
}
SHOWN = {}
# What src/paradummy.rs shows in the air and on the ground.
PICTURES = ("paradummy_drop", "paradummy_down")


def textures(grain):
    keys = grain("typekeys", (44, 40, 38), 0.05)
    for y in (2, 6, 10):
        for x in range(1 + y % 4 // 2, 15, 3):
            keys[y : y + 2, x : x + 2] = (206, 198, 176)
    lamps = grain("codelamps", (38, 36, 36), 0.04)
    for y in (3, 8, 12):
        for x in range(2, 15, 3):
            lamps[y : y + 2, x : x + 2] = (240, 196, 96) if (x * 5 + y) % 4 == 0 else (96, 88, 70)
    dial = grain("dial", (58, 62, 54), 0.04)
    for cx in (4, 11):
        for y in range(16):
            for x in range(16):
                if (x - cx) ** 2 + (y - 7) ** 2 <= 8:
                    dial[y, x] = (214, 206, 180)
        dial[5:8, cx] = (150, 40, 34)
    bark = grain("dummy_bark", (74, 58, 42), 0.12)
    bark[:, ::4] *= 0.75
    return {"type_keys": keys, "code_lamps": lamps, "radio_dial": dial, "dummy_bark": bark, "dummy_cloth": grain("dummy_cloth", (112, 116, 78), 0.09), "dummy_sack": grain("dummy_sack", (150, 134, 96), 0.09)}


def whole(b, face, name):
    b["faces"][face] = {"texture": f"#{name}", "uv": [0, 0, 16, 16]}
    return b


def wheel(box, x0, x1, y, z, r, tex):
    """A round of planks: two squares, one of them turned by an eighth."""
    s = r * 0.76
    turned = box(x0 + 0.05, y - s, z - s, x1 - 0.05, y + s, z + s, tex)
    turned["rotation"] = {"origin": [x0, y, z], "axis": "x", "angle": 45}
    return [box(x0, y - s, z - s, x1, y + s, z + s, tex), turned]


def models(box, thing, tex):
    m = {}
    iron = tex(all="army_green", steel="bare_steel", dark="dark_steel", wood="timber", brass="brass", rope="canvas", lid="cabinet_front", particle="army_green")
    legs = []
    for x, z, axis, angle in ((8, 8, "x", 22.5), (8, 8, "z", 22.5), (8, 8, "z", -22.5)):
        leg = box(x - 0.6, -0.4, z - 0.6, x + 0.6, 8, z + 0.6, "wood")
        leg["rotation"] = {"origin": [8, 8, 8], "axis": axis, "angle": angle}
        legs.append(leg)
    m["microphone"] = thing([
        *legs, box(7, 7.6, 7, 9, 9, 9, "dark"), box(4.4, 8.4, 5, 11.6, 14, 11), box(5.2, 7.8, 5.4, 10.8, 14.6, 10.6),
        box(5, 9, 4.2, 11, 13.4, 5, "steel"), box(5.8, 9.6, 3.9, 10.2, 12.8, 4.2, "dark"), box(7.4, 10.6, 3.6, 8.6, 11.8, 3.9, "brass"),
        box(7.6, 0, 11, 8.2, 10, 11.6, "dark"), box(7.6, 0, 11, 8.2, 0.6, 16, "dark"),
    ], iron)
    case = tex(all="timber", dark="dark_steel", steel="bare_steel", brass="brass", keys="type_keys", lamps="code_lamps", dial="radio_dial", rope="canvas", leather="dark_steel", particle="timber")
    rotors = [e for x in (4.6, 7, 9.4) for e in (box(x, 5, 9.6, x + 1.8, 7.8, 12.4, "steel"), box(x + 0.6, 4.8, 9.4, x + 1.2, 8, 12.6, "brass"))]
    # Its lid stands open at the back.
    m["code_machine"] = thing([
        box(2, 0, 2, 14, 5, 14), whole(box(2.6, 5, 2.6, 13.4, 5.5, 6.6, "dark"), "up", "keys"), whole(box(2.6, 5, 6.8, 13.4, 5.4, 9.2, "dark"), "up", "lamps"),
        *rotors, box(2.6, 5, 9.3, 4.2, 6.4, 12.8, "dark"), box(11.6, 5, 9.3, 13.4, 6.4, 12.8, "dark"), box(2, 5, 13.2, 14, 14.4, 14), box(7.2, 2.4, 1.7, 8.8, 3.6, 2, "brass"),
    ], case)
    ears = [box(3.4, 9.8, 5.4, 6.2, 11.4, 8.2, "dark"), box(9.8, 9.8, 5.4, 12.6, 11.4, 8.2, "dark"), box(4.4, 9.8, 8.2, 5.2, 10.6, 11, "steel"), box(10.8, 9.8, 8.2, 11.6, 10.6, 11, "steel"), box(4.4, 9.8, 10.2, 11.6, 10.6, 11, "steel")]
    m["listening_set"] = thing([
        whole(box(2, 0, 3.4, 14, 9.4, 13, "all"), "north", "dial"), box(1.6, 9.4, 3, 14.4, 9.8, 13.4, "dark"), *ears,
        box(3.4, 1.4, 2.4, 5, 3, 3.4, "brass"), box(7.2, 1.4, 2.4, 8.8, 3, 3.4, "brass"), box(11, 1.4, 2.4, 12.6, 3, 3.4, "brass"),
        # Its wires go to pins in the ground.
        box(0, 0, 12, 0.8, 7, 12.8, "steel"), box(15.2, 0, 12, 16, 7, 12.8, "steel"), box(0.8, 5.6, 12.2, 2, 6.2, 12.6, "dark"), box(14, 5.6, 12.2, 15.2, 6.2, 12.6, "dark"),
    ], case)
    log = tex(all="timber", bark="dummy_bark", cloth="dummy_cloth", rope="canvas", dark="dark_steel", particle="timber")
    barrel = [box(6.6, 10, -14, 9.4, 12.8, 14, "bark"), box(7, 9.6, -13.9, 9, 13.2, 13.8, "bark"), box(6.3, 9.7, -14.6, 9.7, 13.1, -12.4), box(7.2, 10.6, -14.7, 8.8, 12.2, -14.6, "dark")]
    shield = [box(0.6, 6, -0.4, 6.4, 17, 0.4, "cloth"), box(9.6, 6, -0.4, 15.4, 17, 0.4, "cloth"), box(6.4, 13.4, -0.4, 9.6, 17, 0.4, "cloth"), box(0.2, 5.4, 0.4, 1.2, 17.4, 1.2), box(14.8, 5.4, 0.4, 15.8, 17.4, 1.2), box(0.2, 16.4, 0.4, 15.8, 17.4, 1.2)]
    trail = [box(4.6, 1, 8, 6.2, 3, 30), box(9.8, 1, 8, 11.4, 3, 30), box(4.6, 0, 27, 11.4, 2, 28.6)]
    binding = [box(6.2, 9.3, z, 9.8, 13.5, z + 1, "rope") for z in (-7, 5)]
    m["dummy_gun"] = thing([
        *barrel, *shield, *trail, *binding, box(6.8, 4, 4, 9.2, 10, 9), box(-1.6, 6, 6.2, 17.6, 7.6, 7.8),
        *wheel(box, -1.2, 0.2, 6.8, 7, 6.6, "all"), *wheel(box, 15.8, 17.2, 6.8, 7, 6.6, "all"),
    ], log)
    # A soldier of sacking: the head with a painted face, arms out, legs that dangle.
    look = tex(all="dummy_sack", cloth="dummy_cloth", canopy="canopy_cloth", rope="canvas", dark="dark_steel", particle="dummy_sack")
    def figure(y):
        return [
            box(6, y + 10, 6.4, 10, y + 13.6, 9.6), box(5.6, y + 12.4, 6, 10.4, y + 14.4, 10, "cloth"), box(6.8, y + 11.6, 6.3, 7.5, y + 12.2, 6.4, "dark"), box(8.5, y + 11.6, 6.3, 9.2, y + 12.2, 6.4, "dark"),
            box(5.4, y + 4.4, 6.6, 10.6, y + 10, 9.4, "cloth"), box(5.3, y + 5.6, 6.5, 10.7, y + 6.2, 9.5, "rope"), box(1, y + 8, 7, 5.4, y + 9.8, 9, "cloth"), box(10.6, y + 8, 7, 15, y + 9.8, 9, "cloth"),
            box(5.5, y, 6.8, 7.7, y + 4.4, 9.2, "cloth"), box(8.3, y, 6.8, 10.5, y + 4.4, 9.2, "cloth"),
        ]
    lines = []
    for axis, angle in (("x", 22.5), ("x", -22.5), ("z", 22.5), ("z", -22.5)):
        line = box(7.9, 9, 7.9, 8.15, 24, 8.15, "rope")
        line["rotation"] = {"origin": [8, 9, 8], "axis": axis, "angle": angle}
        lines.append(line)
    dome = [box(1, 25, 1, 15, 26.2, 15, "canopy"), box(-2, 23, 1, 1, 25.4, 15, "canopy"), box(15, 23, 1, 18, 25.4, 15, "canopy"), box(1, 23, -2, 15, 25.4, 1, "canopy"), box(1, 23, 15, 15, 25.4, 18, "canopy")]
    m["paradummy_drop"] = thing([*figure(0), *lines, *dome], look)
    m["paradummy_down"] = thing(figure(0), look)
    return m


def states(one, facing):
    return {n: facing(n) for n in BLOCKS}
