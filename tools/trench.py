"""The blocks of a trench, the flags and the horse armour: textures, models, states, drops, recipes."""

import json
import zlib

import numpy as np
from PIL import Image

import cloth
import traps

MOD = "trenchline"
MORE = (traps,)  # what these add is written with the rest
SIDES = {"north": 0, "east": 90, "south": 180, "west": 270}
FLAGS = {
    "britain": "British", "france": "French", "russia": "Russian", "united_states": "American",
    "italy": "Italian", "germany": "German", "austria_hungary": "Austro-Hungarian",
    # The second war's, where it differs. The Reich's has an Iron Cross where its party's sign was.
    "soviet_union": "Soviet", "japan": "Japanese", "free_france": "Free French", "german_reich": "German Reich",
}
SACK, TIMBER, IRON = (172, 152, 108), (112, 82, 52), (134, 140, 144)


def rng(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


def picture(a):
    a = np.clip(np.asarray(a, float), 0, 255).astype(np.uint8)
    return Image.fromarray(a)


def grain(name, colour, rough=0.06):
    return np.array(colour, float) * (1 + rng(name).choice([-1.0, 0, 0, 0.8], (16, 16, 1)) * rough)


def boards(name, colour, wide=4, down=False):
    a = grain(name, colour, 0.05)
    for i in range(0, 16, wide):
        a[i : i + wide] *= rng(f"{name}{i}").uniform(0.88, 1.1)
        a[min(i + wide, 16) - 1] *= 0.66
    return a.transpose(1, 0, 2) if down else a


def textures():
    sack = grain("sack", SACK, 0.07)
    bags = sack.copy()
    for y in range(16):
        row = y // 4
        bags[y] *= (1.12, 1.02, 0.94, 0.62)[y % 4]
        for x in (0, 8) if row % 2 else (4, 12):
            bags[y, x] *= 0.68
    iron = grain("iron", IRON, 0.04)
    iron *= np.array([1.15, 1.0, 0.72, 0.92] * 4)[None, :, None]
    for x, y in rng("rust").integers(0, 16, (26, 2)):
        iron[y, x] = iron[y, x] * 0.4 + np.array((150, 82, 44)) * 0.6
    wall = boards("wall", TIMBER)
    for x in (1, 2, 3, 12, 13, 14):
        wall[:, x] = np.array((86, 62, 40)) * (1.12 if x in (1, 12) else 0.8 if x in (3, 14) else 1)
    wattle = grain("wattle", (120, 92, 58), 0.1)
    for y in range(16):
        for x in range(16):
            wattle[y, x] *= (1.15 if (x // 4 + y // 2) % 2 else 0.78) * (0.75 if y % 2 else 1)
    wire = np.zeros((16, 16, 4))
    steel = lambda x, y, k=1.0: wire.__setitem__((y % 16, x % 16), (*(np.array((112, 114, 118)) * k), 255))
    for i in range(16):
        steel(i, int(round(5 + 3 * np.sin(i * np.pi / 4))))
        steel(i, int(round(11 + 3 * np.cos(i * np.pi / 4))), 0.8)
    for x, y in ((1, 9), (4, 4), (6, 12), (9, 7), (12, 13), (14, 3)):
        steel(x, y, 1.45), steel(x + 1, y - 1, 1.3), steel(x - 1, y + 1, 1.3)
    crate = boards("crate", (98, 102, 64), 5)
    crate[:, [0, 15]] *= 0.6
    crate[[0, 15]] *= 0.7
    crate_top = crate.copy()
    crate[6:8, 5:11] = (52, 40, 30)  # a rope handle
    for x in (4, 7, 10):
        crate[10:13, x] = (206, 200, 170)
    crate_top[5:11, 3:13] *= 0.85
    crate_top[7:9, 4:12:2] = (206, 200, 170)
    roof = boards("roof", (92, 60, 44), 3)
    loft = boards("loft", (150, 118, 78), 4)
    loft[:, [0, 15]] *= 0.65
    front = loft.copy()
    for x0, y0 in ((2, 3), (9, 3), (2, 10), (9, 10)):
        front[y0 : y0 + 4, x0 : x0 + 5] = (34, 26, 22)
        front[y0 + 4, x0 : x0 + 5] = (190, 154, 104)
    front[4:7, 10:12] = (128, 134, 148)
    front[4, 11], front[5, 12] = (220, 90, 40), (226, 190, 120)
    return {
        "sandbag": sack, "sandbags": bags, "corrugated_iron": iron, "trench_boards": wall, "wattle": wattle,
        "barbed_wire": wire, "ammo_crate_side": crate, "ammo_crate_top": crate_top, "loft_side": loft,
        "loft_front": front, "loft_top": roof, "timber": boards("timber", TIMBER, 8), "wire_steel": grain("wire", (104, 106, 110), 0.1),
        "flagpole": grain("pole", (214, 208, 192), 0.03), "finial": grain("finial", (222, 178, 74), 0.05),
    } | {k: v for more in MORE for k, v in more.textures(grain).items()}


# ---------------------------------------------------------------- flags

WIDE, TALL = 22, 16
RED, WHITE, BLUE, GREEN, BLACK = (190, 36, 44), (238, 236, 228), (34, 56, 128), (38, 124, 66), (30, 30, 32)


def flag(land):
    a = np.zeros((TALL, WIDE, 3))
    y, x = np.mgrid[0:TALL, 0:WIDE]
    across, down = x * 3 // WIDE, y * 3 // TALL
    pick = lambda which, colours: np.array(colours, float)[which]
    if land == "france":
        a = pick(across, [BLUE, WHITE, RED])
    elif land == "italy":  # the kingdom's, with the arms of Savoy
        a = pick(across, [GREEN, WHITE, RED])
        a[4:12, 8:14] = BLUE
        a[5:11, 9:13] = RED
        a[7:9, 9:13] = WHITE
        a[5:11, 10:12] = WHITE
        a[11, [8, 13]] = WHITE
    elif land == "russia":
        a = pick(down, [WHITE, BLUE, RED])
    elif land == "germany":  # the empire's black, white and red
        a = pick(down, [BLACK, WHITE, RED])
    elif land == "soviet_union":
        a[:] = RED
        gold = (230, 184, 62)
        for r, c in ((1, 3), (2, 2), (2, 3), (2, 4), (4, 2), (4, 3), (5, 4), (6, 4), (7, 3), (7, 2), (6, 1), (5, 2), (6, 3), (8, 5)):
            a[r, c + 1] = gold
    elif land == "japan":
        a[:] = WHITE
        a[np.hypot(x - (WIDE - 1) / 2, y - (TALL - 1) / 2) < TALL * 0.3] = RED
    elif land == "german_reich":
        a[:] = RED
        u, v = abs(x - (WIDE - 1) / 2), abs(y - (TALL - 1) / 2)
        a[np.hypot(u, v) < TALL * 0.42] = WHITE
        # The cross's arms widen outward.
        a[((u < 1) & (v < 4)) | ((v < 1) & (u < 4)) | ((np.maximum(u, v) > 2.4) & (np.maximum(u, v) < 4) & (np.minimum(u, v) < 2))] = BLACK
    elif land == "free_france":
        a = pick(across, [BLUE, WHITE, RED])
        middle = (WIDE - 1) / 2
        a[(abs(x - middle) < 1) & (y >= 2) & (y < TALL - 2)] = RED
        a[(abs(x - middle) < 2.6) & (y == 5)] = RED
        a[(abs(x - middle) < 3.6) & (y == 8)] = RED
    elif land == "austria_hungary":
        a = pick(down, [RED, WHITE, RED])
        a[(down == 2) & (x >= WIDE // 2)] = GREEN
        a[5:10, 5:9], a[5:10, 13:17] = RED, RED
        a[7, 5:9], a[[6, 8], 13:17] = WHITE, WHITE
        a[4, 5:9], a[4, 13:17] = (214, 172, 70), (214, 172, 70)
    elif land == "united_states":
        a = pick(y % 2, [RED, WHITE])
        a[:8, :10] = BLUE
        for i in range(1, 8, 2):
            a[i, (1 if i % 4 == 1 else 2) : 10 : 2] = WHITE
    else:  # the Union Flag
        a[:] = BLUE
        u, v = (x + 0.5) / WIDE * 2 - 1, (y + 0.5) / TALL * 2 - 1
        off = np.minimum(abs(u - v), abs(u + v))
        a[off < 0.24], a[off < 0.09] = WHITE, RED
        cx, cy = abs(x - (WIDE - 1) / 2), abs(y - (TALL - 1) / 2)
        a[(cx < 3) | (cy < 3)] = WHITE
        a[(cx < 2) | (cy < 2)] = RED
    return a * (1 + rng(land).choice([-0.04, 0, 0.03], (TALL, WIDE, 1)))


def flag_icon(land):
    small = picture(flag(land)).resize((11, 8), Image.BOX)
    if land == "united_states":  # its stripes are too thin to shrink
        small = np.array([[BLUE if y < 4 and x < 5 else (RED, WHITE)[y % 2] for x in range(11)] for y in range(8)], np.uint8)
        small[[1, 1, 2], [1, 3, 2]] = WHITE
    out = np.zeros((16, 16, 4), np.uint8)
    out[2:10, 4:15, :3], out[2:10, 4:15, 3] = np.array(small), 255
    out[1:15, 3], out[1, 3] = (150, 146, 134, 255), (222, 178, 74, 255)
    return out


# ---------------------------------------------------------------- horses


def horse(land, material):
    """A cloth over back and chest, a leather bridle. Laid out as vanilla's horse is, 64 by 64."""
    a, r = np.zeros((64, 64, 4)), rng(land)
    c = cloth.colour(material)

    def fill(x, y, w, h, colour, rough=0.05):
        a[y : y + h, x : x + w, :3] = np.array(colour, float) * (1 + r.choice([-1.0, 0, 0, 0.7], (h, w, 1)) * rough)
        a[y : y + h, x : x + w, 3] = 255

    leather, brass, edge = (92, 58, 36), (212, 170, 76), c * 0.66
    if land != "gas":
        fill(22, 32, 10, 22, c * 1.05)  # the back
        for x in (0, 32):  # its two sides, hanging to a hem
            fill(x, 54, 22, 7, c)
            fill(x, 60, 22, 1, edge)
        fill(22, 54, 10, 7, c)  # chest and rump
        fill(54, 54, 10, 6, c)
        fill(22, 60, 10, 1, edge)
        for x in (12, 44):  # saddle bags
            fill(x, 56, 5, 4, leather)
            a[57, x + 2, :3] = brass
        fill(22, 57, 10, 1, leather)
        a[57, 26:28, :3] = brass
        for x in (0, 11):  # a collar on the neck
            fill(x, 51, 7, 3, c)
        fill(7, 51, 4, 3, c), fill(18, 51, 4, 3, c)
        badge = np.array(picture(flag(land)).resize((5, 3), Image.BOX))
        for x in (5, 37):
            a[56:59, x : x + 5, :3] = badge
    # Head: a bridle, and a plate or a mask over the face
    for x in (0, 13):
        fill(x, 21, 7, 1, leather)
        fill(x + (5 if x else 1), 20, 1, 5, leather)
    fill(20, 21, 6, 1, leather)
    fill(7, 13, 6, 7, c * 1.05 if land != "gas" else (150, 136, 102))
    if land == "gas":  # a canvas bag over nose and mouth, with a round filter
        bag = (150, 136, 102)
        fill(5, 25, 4, 5, bag), fill(9, 25, 4, 5, bag)
        for x, w in ((0, 5), (5, 4), (9, 5), (14, 4)):
            fill(x, 30, w, 5, bag)
        fill(6, 31, 2, 2, (84, 92, 84))
        fill(0, 30, 18, 1, leather)
    else:
        fill(5, 25, 4, 5, leather)
        a[27, 6:8, :3] = brass
    return picture(a)


HORSE = """
................
...........#....
..........###...
.........#o###..
........#######.
.......#####.##.
.=======###.....
.========##.....
.========##.....
.=========......
.==--=====......
.#+.....+#......
.#.......#......
.#.......#......
.%.......%......
................"""


def horse_icon(land, material):
    c, hide = cloth.colour(material), np.array((112, 74, 46), float)
    tones = {"#": hide, "o": hide * 0.3, "=": c, "-": np.array((212, 170, 76)), "+": c * 0.7, "%": hide * 0.4}
    if land == "gas":
        tones["="] = hide * 1.05
        tones["-"] = hide * 1.05
        tones["+"] = hide * 0.8
    out = np.zeros((16, 16, 4), np.uint8)
    for y, row in enumerate(HORSE.strip().split("\n")):
        for x, k in enumerate(row):
            if k != ".":
                tone = np.array((150, 136, 102)) if land == "gas" and y in (4, 5) and x > 10 else tones[k]
                out[y, x] = (*np.clip(tone * (1.08 if (x + 2 * y) % 5 else 0.96), 0, 255), 255)
    return out


# ---------------------------------------------------------------- models


def box(x0, y0, z0, x1, y1, z1, tex="all", turn=None, faces="down up north south west east"):
    e = {"from": [x0, y0, z0], "to": [x1, y1, z1], "faces": {f: {"texture": f"#{tex}"} for f in faces.split()}}
    for f in e["faces"].values():  # what lies outside the block has no picture of its own there
        if min(e["from"]) < 0 or max(e["to"]) > 16:
            f["uv"] = [0, 0, 16, 4]
    if turn:
        e["rotation"] = {"origin": [8, 8, 8], "axis": turn[0], "angle": turn[1]}
    return e


def bag_rows(low, high):
    out = []
    for i in range(low, high):
        y = i * 4
        for k in (0, 8):
            g, h = (0.0, 0.35) if i % 2 else (0.35, 0.0)
            a = (k + 0.25, y, g, k + 7.75, y + 3.75, 16 - g) if i % 2 else (h, y, k + 0.25, 16 - h, y + 3.75, k + 7.75)
            out.append(box(*a))
    core = box(1, low * 4, 1, 15, high * 4 - 0.4, 15, "dark")
    return out + [core]


def flag_model():
    cloths, x = [], 8.75
    for i, (w, z) in enumerate(((7, 0.0), (8, 0.7), (7, -0.1))):
        u0, u1 = (x - 8.75) / 2, (x + w - 8.75) / 2
        e = box(x, 11, 7.6 + z, x + w, 27, 8.4 + z, "flag")
        for f in e["faces"]:
            e["faces"][f]["uv"] = [u0, 0, u1, 8] if f == "south" else [u1, 0, u0, 8] if f == "north" else [u0, 0, u0 + 0.5, 8]
        cloths.append(e)
        x += w
    pole = box(7.25, 0, 7.25, 8.75, 28, 8.75, "pole")
    return [pole, box(6.9, 28, 6.9, 9.1, 30, 9.1, "gold")] + cloths


def models():
    tex = lambda **k: {n: f"{MOD}:block/{v}" for n, v in k.items()}
    thing = lambda elements, textures, **k: {"parent": "minecraft:block/block", "textures": textures, "elements": elements} | k
    child = lambda parent, **k: {"parent": f"minecraft:block/{parent}", "textures": k}
    sack = tex(all="sandbag", particle="sandbag", dark="timber")
    m = {
        "sandbags": thing(bag_rows(0, 4), sack),
        "sandbag_slab": thing(bag_rows(0, 2), sack),
        "sandbag_slab_top": thing(bag_rows(2, 4), sack),
        "trench_boards": child("cube_all", **tex(all="trench_boards")),
        "corrugated_iron": child("cube_all", **tex(all="corrugated_iron")),
        "corrugated_iron_slab": child("slab", **tex(bottom="corrugated_iron", top="corrugated_iron", side="corrugated_iron")),
        "corrugated_iron_slab_top": child("slab_top", **tex(bottom="corrugated_iron", top="corrugated_iron", side="corrugated_iron")),
        "ammo_crate": child("cube_bottom_top", **tex(top="ammo_crate_top", bottom="ammo_crate_side", side="ammo_crate_side")),
        "pigeon_loft": child("orientable", **tex(top="loft_top", front="loft_front", side="loft_side")),
    }
    for part in ("post", "side", "side_tall"):
        m[f"sandbag_wall_{part}"] = child(f"template_wall_{part}", **tex(wall="sandbags"))
    m["sandbag_wall_inventory"] = child("wall_inventory", **tex(wall="sandbags"))
    for part in ("post", "side", "inventory"):
        m[f"wattle_fence_{part}"] = child(f"fence_{part}", **tex(texture="wattle"))
    wood = tex(all="timber", steel="wire_steel", particle="timber", wire="barbed_wire")
    planes = [box(0.8, 0, 8, 15.2, 16, 8, "wire", ("y", a), "north south") for a in (45, -45)]
    planes += [box(0, 0, z, 16, 16, z, "wire", None, "north south") for z in (3, 13)]
    planes += [box(x, 0, 0, x, 16, 16, "wire", None, "west east") for x in (3, 13)]
    m["barbed_wire"] = thing(planes, wood | {"particle": wood["steel"]}, ambientocclusion=False)
    m["wire_fence_post"] = thing([box(7, 0, 7, 9, 16, 9)], wood)
    strands = [box(7.7, y, 0, 8.3, y + 0.6, 7, "steel") for y in (3, 8, 13)]
    strands += [box(7.2, y - 0.4, z, 8.8, y + 1.0, z + 0.5, "steel") for y, z in ((3, 1.5), (8, 4), (13, 2), (13, 5.5), (3, 5))]
    m["wire_fence_side"] = thing(strands, wood)
    far = [json.loads(json.dumps(e)) for e in strands]
    for e in far:
        e["from"][2], e["to"][2] = 16 - e["to"][2], 16 - e["from"][2]
    m["wire_fence_inventory"] = thing([box(7, 0, 7, 9, 16, 9), *strands, *far], wood)
    stakes = [box(x, -1.5, 7.2, x + 1.6, 17.5, 8.8, "all", ("x", a)) for x in (2, 12.4) for a in (45, -45)]
    wraps = [box(x, 6.6, 6.6, x + 0.5, 9.4, 9.4, "steel") for x in (5, 7.7, 10.4)]
    lines = [box(0, y, z, 16, y + 0.5, z + 0.5, "steel") for y, z in ((13, 2.6), (13, 12.9), (3, 2.6), (3, 12.9))]
    m["knife_rest"] = thing([box(0, 7, 7, 16, 9, 9), *stakes, *wraps, *lines], wood)
    slats = [box(1, 1, z, 15, 2, z + 2.2) for z in (0.5, 3.7, 6.9, 10.1, 13.3)]
    m["duckboards"] = thing([box(2.5, 0, 0, 4.5, 1, 16), box(11.5, 0, 0, 13.5, 1, 16), *slats], wood)
    rungs = [box(2, y, 13.6, 14, y + 1.4, 15) for y in (1.5, 5.5, 9.5, 13.5)]
    m["trench_ladder"] = thing([box(2, 0, 14, 3.8, 16, 16), box(12.2, 0, 14, 14, 16, 16), *rungs], wood)
    poles = tex(pole="flagpole", gold="finial", particle="flagpole")
    m["flagpole"] = thing([box(7.25, 0, 7.25, 8.75, 16, 8.75, "pole")], poles)
    for land in FLAGS:
        m[f"{land}_flag"] = thing(flag_model(), poles | tex(flag=f"flag_{land}"))
    for more in MORE:
        m |= more.models(box, thing, tex)
    return m


def states():
    one = lambda name, **k: {"model": f"{MOD}:block/{name}"} | k
    facing = lambda name: {"variants": {f"facing={d}": one(name, **({"y": y} if y else {})) for d, y in SIDES.items()}}
    slab = lambda name, whole: {"variants": {"type=bottom": one(name), "type=top": one(f"{name}_top"), "type=double": one(whole)}}
    turned = lambda name, y, lock=True: one(name, **({"y": y} if y else {}), **({"uvlock": True} if lock else {}))
    s = {n: {"variants": {"": one(n)}} for n in ("sandbags", "trench_boards", "corrugated_iron", "ammo_crate", "barbed_wire", "flagpole")}
    s |= {n: facing(n) for n in ("knife_rest", "duckboards", "trench_ladder", *(f"{k}_flag" for k in FLAGS))}
    s["pigeon_loft"] = {"variants": facing("pigeon_loft")["variants"] | {f"facing={d}": one("pigeon_loft") for d in ("up", "down")}}
    s["sandbag_slab"] = slab("sandbag_slab", "sandbags")
    s["corrugated_iron_slab"] = slab("corrugated_iron_slab", "corrugated_iron")
    s["wattle_fence"] = {"multipart": [{"apply": one("wattle_fence_post")}] + [{"when": {d: "true"}, "apply": turned("wattle_fence_side", y)} for d, y in SIDES.items()]}
    s["wire_fence"] = {"multipart": [{"apply": one("wire_fence_post")}] + [{"when": {d: "true"}, "apply": turned("wire_fence_side", y, False)} for d, y in SIDES.items()]}
    wall = [{"when": {"up": "true"}, "apply": one("sandbag_wall_post")}]
    for d, y in SIDES.items():
        wall += [{"when": {d: tall}, "apply": turned(f"sandbag_wall_side{end}", y)} for tall, end in (("low", ""), ("tall", "_tall"))]
    s["sandbag_wall"] = {"multipart": wall}
    for more in MORE:
        s |= more.states(one, facing)
    return s


# What each block copies from vanilla, and what differs: name, template, hardness, blast resistance, sound
SOFT, WOOD, METAL = "minecraft:sand", "minecraft:oak_planks", "minecraft:iron_block"
POLE = [[0.4375, 0, 0.4375, 0.5625, 1, 0.5625]]
BLOCKS = {
    "sandbags": ("Sandbags", "smooth_stone", 1.2, 14, SOFT),
    "sandbag_slab": ("Sandbag Slab", "smooth_stone_slab", 1.2, 14, SOFT),
    "sandbag_wall": ("Sandbag Wall", "cobblestone_wall", 1.2, 14, SOFT),
    "barbed_wire": ("Barbed Wire", "cobweb", 1.5, 2, "minecraft:iron_bars"),
    "wire_fence": ("Wire Fence", "iron_bars", 1.5, 4, "minecraft:iron_bars"),
    "wattle_fence": ("Wattle Fence", "oak_fence", 1.5, 3, WOOD),
    "knife_rest": ("Knife Rest", "white_glazed_terracotta", 2.0, 6, WOOD),
    "trench_boards": ("Trench Boards", "smooth_stone", 2.0, 5, WOOD),
    "corrugated_iron": ("Corrugated Iron", "smooth_stone", 2.5, 8, METAL),
    "corrugated_iron_slab": ("Corrugated Iron Slab", "smooth_stone_slab", 2.5, 8, METAL),
    "duckboards": ("Duckboards", "white_glazed_terracotta", 1.0, 3, WOOD),
    "trench_ladder": ("Trench Ladder", "ladder", 0.6, 2, WOOD),
    "ammo_crate": ("Ammo Crate", "barrel", 2.0, 4, WOOD),
    "pigeon_loft": ("Pigeon Loft", "barrel", 2.0, 4, WOOD),
    "flagpole": ("Flagpole", "smooth_stone", 1.0, 3, WOOD),
} | {f"{k}_flag": (f"{v} Flag", "white_glazed_terracotta", 0.6, 2, WOOD) for k, v in FLAGS.items()}
SHAPES = {
    "knife_rest": [[0, 0, 0.125, 1, 0.9375, 0.875]],
    "duckboards": [[0, 0, 0, 1, 0.125, 1]],
    "flagpole": POLE,
} | {f"{k}_flag": POLE for k in FLAGS}
SHOWN = {n: n for n in BLOCKS} | {n: f"{n}_inventory" for n in ("sandbag_wall", "wire_fence", "wattle_fence")}
# These lie flat in a slot, as vanilla's ladder does.
FLAT = {"barbed_wire": "barbed_wire"}

W = lambda c: f"minecraft:{c}_wool"
KEYS = {
    "S": "minecraft:sand", "T": "minecraft:string", "P": "#minecraft:planks", "I": "minecraft:iron_ingot", "N": "minecraft:iron_nugget",
    "K": "minecraft:stick", "B": f"{MOD}:sandbags", "C": f"{MOD}:corrugated_iron", "H": "minecraft:chest", "Y": "#minecraft:wooden_slabs",
    "G": "minecraft:hay_block", "r": W("red"), "y": W("yellow"), "w": W("white"), "b": W("blue"), "g": W("green"), "k": W("black"),
}
RECIPES = {
    "sandbags": (["TST", "SSS", "TST"], 8),
    "sandbag_slab": (["BBB"], 6),
    "sandbag_wall": (["BBB", "BBB"], 6),
    "barbed_wire": (["N N", " I ", "N N"], 6),
    "wire_fence": (["KNK", "KNK"], 8),
    "wattle_fence": (["KKK", "PKP"], 6),
    "knife_rest": (["KNK", "PPP", "KNK"], 3),
    "trench_boards": (["PKP", "PKP"], 6),
    "corrugated_iron": (["III", "III"], 12),
    "corrugated_iron_slab": (["CCC"], 6),
    "duckboards": (["KKK", "Y Y"], 6),
    "trench_ladder": (["K K", "KPK", "K K"], 4),
    "ammo_crate": (["PIP", "PHP", "PPP"], 1),
    "pigeon_loft": (["YYY", "PGP", "PPP"], 1),
    "flagpole": (["K", "K", "K"], 3),
    "britain_flag": (["Krb", "Kwr"], 1),
    "france_flag": (["Kbw", "K r"], 1),
    "russia_flag": (["Kw", "Kb", "Kr"], 1),
    "united_states_flag": (["Kbr", "Kwr"], 1),
    "italy_flag": (["Kgw", "K r"], 1),
    "germany_flag": (["Kk", "Kw", "Kr"], 1),
    "austria_hungary_flag": (["Kr", "Kw", "Kg"], 1),
    "soviet_union_flag": (["Kr ", "Kry"], 1),
    "german_reich_flag": (["Krk", "Kwr"], 1),
    "japan_flag": (["Kw", "Kr", "Kw"], 1),
    "free_france_flag": (["Kbw", "Krr"], 1),
}


LOOT, NOTES = {}, {}
for more in MORE:
    BLOCKS |= more.BLOCKS
    SHAPES |= more.SHAPES
    KEYS |= more.KEYS
    RECIPES |= more.RECIPES
    LOOT |= more.LOOT
    NOTES |= more.NOTES
SHOWN = {n: n for n in BLOCKS} | SHOWN
WALKED_INTO = {"knife_rest", *traps.BLOCKS}


def write(root, write_json, lang):
    """Everything but the axe's tag, whose blocks are returned."""
    assets, data = root / "assets" / MOD, root / "data" / MOD
    folder = assets / "textures/block"
    folder.mkdir(parents=True, exist_ok=True)
    for name, a in textures().items():
        picture(a).save(folder / f"{name}.png")
    for land in FLAGS:
        whole = np.zeros((32, 32, 3))
        whole[:TALL, :WIDE] = flag(land)
        picture(whole).save(folder / f"flag_{land}.png")
    for name, m in models().items():
        write_json(assets / f"models/block/{name}.json", m)
    for name, s in states().items():
        write_json(assets / f"blockstates/{name}.json", s)
    item = lambda name, model: write_json(assets / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:{model}"}})
    flat = lambda name, layer: write_json(assets / f"models/item/{name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:{layer}"}})
    for name, (title, template, hard, blast, sound) in BLOCKS.items():
        lang[f"block.{MOD}.{name}"] = title
        if name in NOTES:
            lang[f"tooltip.{MOD}.{name}"] = NOTES[name]
        block = {
            "template": f"minecraft:{template}",
            "properties": {"hardness": hard, "explosion_resistance": float(blast), "sounds": sound, "requires_tool": False},
        }
        if name in SHAPES:
            block["shapes"] = {"default": SHAPES[name]}
        if name in WALKED_INTO:
            block["collision_shapes"] = {"default": []}
        if name in SHAPES or name in ("sandbags", "sandbag_slab"):
            block["properties"]["occludes"] = False
        write_json(data / f"horizon/block/{name}.json", block)
        if name.endswith("_flag"):
            Image.fromarray(flag_icon(name.removesuffix("_flag"))).save(assets / f"textures/item/{name}.png")
            flat(name, f"item/{name}"), item(name, f"item/{name}")
        elif name in FLAT:
            flat(name, f"block/{FLAT[name]}"), item(name, f"item/{name}")
        else:
            item(name, f"block/{SHOWN[name]}")
        entry = {"type": "minecraft:item", "name": f"{MOD}:{LOOT.get(name) or name}"}
        if name.endswith("_slab"):
            double = {"condition": "minecraft:block_state_property", "block": f"{MOD}:{name}", "properties": {"type": "double"}}
            entry["functions"] = [{"function": "minecraft:set_count", "count": 2, "conditions": [double]}]
        pool = {"rolls": 1, "entries": [entry], "conditions": [{"condition": "minecraft:survives_explosion"}]}
        write_json(data / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": [pool] if LOOT.get(name, name) else []})
        if name not in RECIPES:
            continue
        pattern, count = RECIPES[name]
        keys = {k: KEYS[k] for k in sorted(set("".join(pattern)) - {" "})}
        write_json(data / f"recipe/{name}.json", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": pattern, "key": keys, "result": {"id": f"{MOD}:{name}", "count": count}})
    tag = lambda path, names: write_json(root / f"data/minecraft/tags/block/{path}.json", {"values": [{"id": f"{MOD}:{n}", "required": False} for n in names]})
    tag("mineable/shovel", ["sandbags", "sandbag_slab", "sandbag_wall"])
    tag("mineable/pickaxe", ["corrugated_iron", "corrugated_iron_slab", "barbed_wire", "wire_fence"])
    tag("walls", ["sandbag_wall"]), tag("wooden_fences", ["wattle_fence"]), tag("climbable", ["trench_ladder"])
    return [n for n, b in BLOCKS.items() if b[4] == WOOD]


def horses(root, write_json, armour):
    """The horse armour's items: `armour` gives each one's country, cloth and armour points."""
    assets = root / "assets" / MOD
    folder = assets / "textures/entity/equipment/horse_body"
    folder.mkdir(parents=True, exist_ok=True)
    for name, h in armour.items():
        horse(h["land"], h["cloth"]).save(folder / f"{name}.png")
        write_json(assets / f"equipment/{name}.json", {"layers": {"horse_body": [{"texture": f"{MOD}:{name}"}]}})
        Image.fromarray(cloth_outline(horse_icon(h["land"], h["cloth"]))).save(assets / f"textures/item/{name}.png")
        write_json(assets / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}})
        write_json(assets / f"models/item/{name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
        modifier = {"type": "minecraft:armor", "id": "minecraft:armor.body", "amount": float(h["armor"]), "operation": "add_value", "slot": "body"}
        equippable = {
            "slot": "body", "equip_sound": "minecraft:item.armor.equip_leather", "asset_id": f"{MOD}:{name}",
            "allowed_entities": ["minecraft:horse"], "damage_on_hurt": False,
        }
        write_json(root / f"data/{MOD}/horizon/item/{name}.json", {"template": "minecraft:iron_horse_armor", "components": {"minecraft:equippable": equippable, "minecraft:attribute_modifiers": [modifier]}})


def ski_icon():
    out = np.zeros((16, 16, 4), np.uint8)
    for shift in (0, 4):
        for i in range(12):
            for w in range(2):
                out[13 - i, i + shift - w + 1 if i + shift - w + 1 < 16 else 15] = (178, 128, 72, 255) if w else (208, 160, 98, 255)
        out[8, 5 + shift] = out[7, 6 + shift] = (92, 58, 36, 255)
    out[1, 12] = (208, 160, 98, 255)
    return out


def cloth_outline(a):
    from generate import outline

    return outline(a)
