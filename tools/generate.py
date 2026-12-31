"""Writes everything that follows from weapons/*.json and tools/models/*.py.

    pip install pillow numpy scipy imageio-ffmpeg
    python tools/generate.py            # everything
    python tools/generate.py --no-sound # skip the sounds

Do not edit what it writes: src/weapons.rs, src/pages.rs, src/meshes.bin, src/attachments.rs, src/grenades.rs, src/recipes.rs, assets/ and data/.
"""

import argparse
import functools
import importlib
import json
import io
import struct
import subprocess
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import bake  # noqa: E402
import cloth  # noqa: E402
import sounds  # noqa: E402
import synth  # noqa: E402
import camp  # noqa: E402
import tunes  # noqa: E402
from models import artillery as placed
from models import gear as shapes, kit, spent, uniform, ww2 as later  # noqa: E402
import artillery
import cuts  # noqa: E402
import designs  # noqa: E402
import manual  # noqa: E402
import trench  # noqa: E402
from models.attachments import HEIGHTS, MODELS as ATTACHMENT_MODELS  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
MOD = "trenchline"
ASSETS = ROOT / "assets" / MOD
DATA = ROOT / "data" / MOD


def write_json(path, value):
    write_text(path, json.dumps(value, indent=2) + "\n")


def write_text(path, text):
    write_bytes(path, text.encode("utf-8"))


def write_rust(path, text):
    done = subprocess.run(["rustfmt", "--edition", "2024"], input=text.encode("utf-8"), capture_output=True, check=True)
    write_bytes(path, done.stdout.replace(b"\r\n", b"\n"))


def write_bytes(path, data):
    """Leaves a file alone that is so already. Another program may have it open for a moment."""
    path.parent.mkdir(parents=True, exist_ok=True)
    for wait in (0.05, 0.2, 0.5, 1, 2, None):
        try:
            if not path.exists() or path.read_bytes() != data:
                path.write_bytes(data)
            return
        except OSError:
            if wait is None:
                raise
            time.sleep(wait)


write_image = Image.Image.save


def save(image, to, *kind, **more):
    """Pictures are written like the other files."""
    if not isinstance(to, Path):
        return write_image(image, to, *kind, **more)
    data = io.BytesIO()
    write_image(image, data, *(kind or ("PNG",)), **more)
    write_bytes(to, data.getvalue())


Image.Image.save = save


def muzzle_flash():
    n = 32
    y, x = np.mgrid[0:n, 0:n] - (n - 1) / 2
    r, a = np.hypot(x, y) / (n / 2), np.arctan2(y, x)
    reach = 0.42 + 0.34 * np.abs(np.cos(2.5 * a)) ** 3 + 0.16 * np.abs(np.sin(4 * a + 0.6)) ** 4
    heat = np.clip(1 - r / reach, 0, 1)
    rgb = np.stack([np.full_like(heat, 255), 170 + 85 * heat**0.6, 60 + 195 * heat**1.2], -1)
    alpha = np.where(heat > 0.04, 255, 0)
    return Image.fromarray(np.dstack([rgb, alpha]).astype(np.uint8))


# ---------------------------------------------------------------- models


def bake_all(name):
    """One model's parts, baked. By name, so that each can be worked out by its own process."""
    if name.startswith("fitted_"):
        return {"all": bake.bake(ATTACHMENT_MODELS[name.removeprefix("fitted_")])}
    if name.startswith("spent_"):
        return {"all": bake.bake(spent.PIECES[name.removeprefix("spent_")])}
    if name.removeprefix("worn_") in cuts.raised():
        parts = cuts.raised()[name.removeprefix("worn_")]
        rest = lambda k: parts.get(k.removeprefix("dye_") if k.startswith("dye_") else f"dye_{k}", ())
        return {k: bake.bake(v, rest(k), **bake.UNIFORM) for k, v in parts.items()}
    if name.removeprefix("gear_") in cuts.hats():
        parts = cuts.hats()[name.removeprefix("gear_")]
        rest = lambda k: parts.get("all" if k == "dye_all" else "dye_all", ())
        return {k: bake.bake(v, rest(k), **bake.WORN) for k, v in parts.items()}
    if name.startswith("worn_"):
        return {k: bake.bake(v, **bake.UNIFORM) for k, v in raised()[name.removeprefix("worn_")].items()}
    if name.startswith("kit_"):
        density = 0.25 if name == "kit_canopy" else 1.5
        worn = kit.WORN[name.removeprefix("kit_")]
        worn = worn if isinstance(worn, dict) else {"body": worn}
        return {k: bake.bake(v, **(bake.UNIFORM | {"density": density})) for k, v in worn.items()}
    if name.startswith("placed_"):
        return {k: bake.bake(v, **bake.PLACED) for k, v in placed.PIECES[name.removeprefix("placed_")][0]().items()}
    if name.startswith("gear_"):
        name = name.removeprefix("gear_")
        if name in SHELLS:
            return {"all": bake.bake(placed.shell(SHELLS[name]["class"], SHELLS[name]["fill"]))}
        if name in kit.ITEMS:
            return {"all": bake.bake(kit.ITEMS[name])}
        if name in shapes.GRENADES:
            return {"all": bake.bake(shapes.GRENADES[name])}
        if name == "flare_pistol":
            return {"all": bake.bake(shapes.FLARE_PISTOL)}
        return {"all": bake.bake(headgear()[name][1], **bake.WORN)}
    parts = importlib.import_module(f"models.{name}").PARTS
    # The bolt lies in the shadow of the receiver; the rest is seen away from the gun.
    return {k: bake.bake(v, parts["body"] if k == "bolt" else ()) for k, v in parts.items()}


def aimed(name, parts):
    """A piece's meshes as they stand, with a mortar's barrel up."""
    up = np.radians({"mortar": 60, "heavy": 45, "flak": 40, "rocket": 35, "bofors": 40}.get(PIECES[name]["class"], {"flak_36": 40, "m2a1_howitzer": 30, "type_92_gun": 20}.get(name, 5)))
    tilt = lambda a: np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
    out = []
    for part, (pts, uv) in parts.items():
        if part == "flash":
            continue
        if part in ("barrel", "cradle") or part.startswith("load_"):
            pts = pts @ tilt(up).T
        if part == "bipod":
            collar = tilt(up) @ [0, 0, -placed.COLLAR]
            pts = pts @ tilt(np.arccos(min(1, (collar[1] + 0.9) / placed.LEG))).T + collar
        out.append((pts, uv))
    return out


def kind(name):
    """Which texture a model is drawn with: each kind has its own, or one would be too large."""
    return next((k for k in ("gear", "worn", "placed", "kit") if name.startswith(k + "_")), "gun")


# Items have their sheets cut into squares of so many pixels. The first time the game draws a model it
# goes through all of every texture the model names, which for a whole sheet took half a second.
TILE = 128
# How many squares wide and high a kind's sheet is, and which of them each part of a model uses.
SQUARES, USED = {}, {}


def find_tiles(sheets, models):
    for name, parts in models.items():
        k = kind(name)
        SQUARES[k] = wide, high = [n // TILE for n in sheets[k].size]
        for part, (_, uv) in parts.items():
            x, y = np.floor(uv.mean(1) * (wide, high)).astype(int).T
            USED[f"{name}/{part}"] = {int(n) for n in y * wide + x}


def save_tiles(sheet, folder):
    wide = sheet.width // TILE
    for n in range(wide * (sheet.height // TILE)):
        x, y = n % wide * TILE, n // wide * TILE
        square = sheet.crop((x, y, x + TILE, y + TILE))
        if square.getbbox():
            square.save(folder / f"{n}.png")


def item_model(names, display, at=(0, 0, 0)):
    """An item's model that the mod itself makes from its meshes (`mesh` in src/models.rs)."""
    look = kind(names[0])
    tiles = {str(n): f"{MOD}:item/{look}_materials/{n}" for n in sorted(set().union(*(USED.get(n, ()) for n in names)))}
    return {
        "loader": f"{MOD}:mesh",
        "mesh": names,
        "at": [round(float(v), 4) for v in at],
        "squares": SQUARES[look],
        "textures": tiles | {"particle": next(iter(tiles.values()))},
        "display": display,
    }


def uniforms():
    """Every piece of every uniform: its name, slot, rank, country and what it is made of."""
    data = read("uniforms.json")
    out = {}
    for land, c in data["countries"].items():
        for rank, r in data["ranks"].items():
            cloths = {"land": land, "rank": rank, "cloth": c["cloth"]}
            whose = f"{c['name']} {r['name']}"
            kind, hat = c["hats"][rank]
            words = {"head": f"{c['name']} {hat}", "chest": f"{whose} Tunic", "legs": f"{whose} {'Breeches' if rank == 'officer' else 'Trousers'}"}
            for i, (slot, name) in enumerate(words.items()):
                piece = {"head": "headgear", "chest": "tunic", "legs": "trousers"}[slot]
                out[f"{land}_{rank}_{piece}"] = {"name": name, "slot": slot, "armor": r["armor"][i], "durability": r["durability"][i], **cloths} | ({"hat": kind} if slot == "head" else {})
        r = data["ranks"]["soldier"]
        out[f"{land}_boots"] = {"name": f"{c['name']} Boots", "slot": "feet", "armor": r["armor"][3], "durability": r["durability"][3], "land": land, "rank": "soldier", "cloth": c["cloth"], "boots": c["boots"]}
    out["officer_boots"] = {"name": "Officer's Boots", "slot": "feet", "armor": r["armor"][3], "durability": r["durability"][3], "land": None, "rank": "officer", "cloth": "khaki", "boots": "riding"}
    r, white = data["ranks"]["soldier"], {"land": "mountain", "rank": "soldier", "cloth": "white_cloth"}
    for i, (slot, piece, name) in enumerate((("head", "headgear", "Cap"), ("chest", "tunic", "Smock"), ("legs", "trousers", "Trousers"))):
        out[f"mountain_soldier_{piece}"] = {"name": f"Mountain Troop {name}", "slot": slot, "armor": r["armor"][i], "durability": r["durability"][i], **white} | ({"hat": "mountain_cap"} if slot == "head" else {})
    return out


def ww2():
    """The second war's uniforms, as `uniforms` has the first's. `hat` is its model."""
    data = read("uniforms_ww2.json")
    out = {}
    for land, c in data["countries"].items():
        legs = c.get("legs", c["cloth"])
        for kind, k in data["kinds"].items():
            if kind not in c["hats"]:
                continue
            of = {"land": land, "rank": k.get("like", kind), "kind": kind, "country": c}
            cloth = {"soldier": c["cloth"], "medic": c["cloth"], "paratrooper": c["camo"], "tank_crew": c["tank"], "winter": c["coat"], "commando": c["commando_cloth"], "sas": "field_tan", "ss_soldier": "camo_peas"}.get(kind, legs)
            chest = {"soldier": c["chest"], "medic": c["chest"], "paratrooper": "Smock", "tank_crew": "Jacket", "winter": "Smock" if cloth == "white_cloth" else "Coat", "commando": "Smock", "sas": "Jacket", "ss_soldier": "Smock"}.get(kind, "Tunic")
            whose = f"WW2 {c['name']} {c.get(kind + '_name', k['name'])}"
            pieces = [("head", "headgear", f"WW2 {c['name']} {c['hats'][kind][1]}", cloth), ("chest", "tunic", f"{whose} {chest}", cloth), ("legs", "trousers", f"{whose} Trousers", legs)]
            for (slot, piece, name, made), armor, durability in zip(pieces, k["armor"], k["durability"]):
                out[f"ww2_{land}_{kind}_{piece}"] = {"name": name, "slot": slot, "armor": armor, "durability": durability, "cloth": made, **of}
                if slot == "head":
                    out[f"ww2_{land}_{kind}_{piece}"]["hat"] = c["hats"][kind]
        if "boots" in c:
            name, kind, cloth = c["boots"]
            out[f"ww2_{land}_boots"] = {"name": f"WW2 {c['name']} {name}", "slot": "feet", "armor": 1, "durability": 130, "cloth": cloth, "boots": kind, "land": land, "rank": "soldier", "kind": "soldier", "country": c}
    return out


def horses():
    """The horse armour, as weapons/gear.json would have it. The game keeps it whole: it does not wear."""
    out = {}
    for land, c in read("uniforms.json")["countries"].items():
        out[f"{land}_horse_armor"] = {
            "name": f"{c['name']} Horse Armor", "note": "Cavalry cloth for a horse.", "tab": "uniforms", "land": land, "cloth": c["cloth"],
            "armor": 5, "recipe": {"wool": 5, "leather": 4, "iron_ingot": 2},
        }
    out["horse_gas_mask"] = {
        "name": "Horse Gas Mask", "note": "Keeps gas from a horse. It never wears out.", "tab": "equipment", "land": "gas", "cloth": "canvas",
        "armor": 1, "recipe": {"leather": 4, "wool": 2, "charcoal": 3},
    }
    return out


def ghillies():
    """The pieces of the ghillie suits, as weapons/gear.json would have them."""
    data = read("ghillie.json")
    out = {}
    for land, t in data["terrains"].items():
        for piece, p in data["pieces"].items():
            made = {k: p[k] for k in ("wear", "armor", "durability")}
            made |= {"name": f"{t['name']} Ghillie {p['name']}", "note": data["note"], "tab": "equipment"}
            made |= {"terrain": land, "colours": t["colours"], "recipe": {"string": p["string"]} | t["recipe"]}
            out[f"ghillie_{land}_{piece}"] = made
    return out


METAL_HATS = ("brodie", "adrian", "stahlhelm", "pickelhaube", "turtle", "m1", "pot", "m40", "rimless", "cover")


@functools.lru_cache(None)
def raised():
    """The raised parts of what is worn on the body and legs, by item."""
    out = {}
    for name, u in uniforms().items():
        if u["slot"] == "chest":
            out[name] = uniform.tunic(u["land"], u["rank"], u["cloth"])
        elif u["slot"] == "legs":
            out[name] = uniform.trousers(u["rank"], u["cloth"])
        elif u["slot"] == "feet":
            out[name] = uniform.boots(u["boots"], u["cloth"])
    for name, u in ww2().items():
        if u["slot"] == "chest":
            out[name] = later.chest(u["land"], u["kind"], u["country"], u["cloth"])
        elif u["slot"] == "legs" and u["rank"] != "soldier":
            out[name] = uniform.trousers(u["rank"], u["cloth"])
        elif u["slot"] == "feet":
            out[name] = uniform.boots(u["boots"], u["cloth"])
    for name, g in ghillies().items():
        if g["wear"] != "head":
            out[name] = uniform.ghillie(g["wear"], g["colours"])
    return out | {"skis": uniform.skis()}


@functools.lru_cache(None)
def headgear():
    """The models of what is worn on the head, by item."""
    out = {k: (u["name"], shapes.hat(u["hat"], u["cloth"], u["rank"])) for k, u in uniforms().items() if u["slot"] == "head"}
    for k, u in ww2().items():
        if u["slot"] == "head":
            out[k] = (u["name"], later.hat(u["hat"][0], u["kind"], u["country"], u["hat"][-1]))
    out |= {k: (g["name"], shapes.ghillie_hood(*g["colours"])) for k, g in ghillies().items() if g["wear"] == "head"}
    return out | {"gas_mask": ("Gas Mask", shapes.gas_mask())}


ICON_FROM = {"reflector_sight": (-35, 15, 0), "trench_magazine": (-60, 10, 0), "drum_magazine": (-35, 12, 0), "snail_drum": (-35, 12, 0), "foregrip": (-60, 10, 0), "bipod": (-65, 35, 30), "barrel_lamp": (-50, 20, 30), "butt_boot": (60, 12, 0), "cheek_rest": (-60, 25, 20)}


def icon(meshes, size, turn=(-90, 0, 45), over=6):
    """The gun from its right side, muzzle to the upper right, as Minecraft draws tools."""
    return shrunk(bake.picture(list(meshes), bake.turned(*turn), (size * over, size * over), margin=over), size, over)


def gun_icons(parts):
    """A gun's icon as it is, then with each finish."""
    textures = [bake.texture(), *(bake.finished(k) for k in bake.FINISHES)]
    img = bake.picture(parts, bake.turned(-90, 0, 45), (384, 384), margin=6, textures=textures)
    return [shrunk(img[..., i * 4 : i * 4 + 4], 64, 6) for i in range(len(textures))]


def tin(colours):
    """A small tin of paint or varnish, open, with a brush across it."""
    img = np.zeros((16, 16, 4), np.uint8)
    c = [tuple(int(v) for v in colours[i % len(colours)]) for i in range(3)]
    for y in range(6, 15):
        for x in range(3, 12):
            if (y, x) in ((14, 3), (14, 11)):
                continue
            shade = (176, 178, 184) if x < 6 else (146, 149, 156) if x < 9 else (112, 115, 122)
            img[y, x] = (*shade, 255)
    for x in range(3, 12):
        img[9, x], img[10, x], img[11, x] = (*c[(x // 3) % 3], 255), (*c[(x // 2 + 1) % 3], 255), (*c[(x // 3 + 2) % 3], 255)
    img[6, 3:12] = (206, 208, 212, 255)
    img[7, 4:11] = (*c[0], 255)
    img[8, 5] = (*c[0], 255)
    for k in range(6):  # the brush
        img[6 - k, 7 + k] = (*((150, 104, 62) if k > 1 else (196, 172, 120)), 255)
    return Image.fromarray(outline(img))


def shrunk(img, size, over):
    img = img.astype(float)
    big = img.reshape(size, over, size, over, 4).transpose(0, 2, 1, 3, 4).reshape(size, size, -1, 4)
    seen = big[..., 3] > 0
    share = seen.mean(-1)
    colour = (big[..., :3] * seen[..., None]).sum(2) / np.maximum(seen.sum(-1), 1)[..., None]
    out = np.zeros((size, size, 4), np.uint8)
    # A little lighter, to be seen on the dark slots; thin parts keep their place.
    solid = share > 0.22
    out[solid, :3] = np.clip(colour[solid] * 1.15 + 8, 0, 255)
    out[solid, 3] = 255
    return Image.fromarray(outline(out))


def outline(a):
    """Darkens the lower right edge, as vanilla's items have it."""
    solid = a[..., 3] > 0
    below = np.pad(solid, 1)[2:, 1:-1]
    right = np.pad(solid, 1)[1:-1, 2:]
    edge = solid & (~below | ~right)
    a[edge, :3] = (a[edge, :3] * 0.7).astype(np.uint8)
    return a


def meshes_file(models):
    """What src/models.rs reads. Numbers are little-endian; a name is its length and its bytes.

    models (u16), then for each: name, parts (u8), then for each: name, faces (u16), then for each
    face four corners of x, y, z (i16, 400 to a unit) and u, v (u16, of the texture)."""
    name = lambda n: struct.pack("B", len(n)) + n.encode()
    out = [struct.pack("<H", len(models))]
    corner = np.dtype([("at", "<i2", 3), ("uv", "<u2", 2)])
    for model, parts in models.items():
        out += [name(model), struct.pack("B", len(parts))]
        for part, (pts, uv) in parts.items():
            data = np.zeros(pts.shape[:2], corner)
            assert np.abs(pts).max() < 80, model
            data["at"], data["uv"] = np.round(pts * 400), np.round(uv * 65535)
            out += [name(part), struct.pack("<H", len(pts)), data.tobytes()]
    return b"".join(out)


# ---------------------------------------------------------------- weapons


def read_guns():
    """The guns, each with what its category gives it. A gun's own file may set any of it instead."""
    folder = ROOT / "weapons"
    categories = json.loads((folder / "categories.json").read_text("utf-8"))
    guns = []
    for path in sorted(folder.glob("*.json")):
        if path.name not in ("categories.json", "attachments.json", "ammo.json", "grenades.json", "gear.json", "kit.json", "uniforms.json", "uniforms_ww2.json", "ghillie.json", "artillery.json"):
            gun = json.loads(path.read_text("utf-8"))
            category = dict(categories[gun["category"]])
            gun["category_name"] = category.pop("name")
            guns.append(category | gun)
    order = list(COUNTRIES)
    return sorted(guns, key=lambda g: (TABS.index(GUN_TABS[g["category"]]), list(categories).index(g["category"]), order.index(g["country"]), g["name"]))


PIECES, SHELLS = json.loads((ROOT / "weapons/artillery.json").read_text("utf-8")).values()

# Where a gun is from, as its tooltip says it.
COUNTRIES = {
    "britain": "Britain",
    "france": "France",
    "russia": "Russia",
    "united_states": "the United States",
    "italy": "Italy",
    "germany": "Germany",
    "austria_hungary": "Austria-Hungary",
    "japan": "Japan",
    # Rare guns, which say more of where they are "from".
    "exotic": "",
}
# "Any planks" and "any wool". A recipe names these; the rest are vanilla items.
WOODS = "oak spruce birch jungle acacia dark_oak mangrove cherry pale_oak bamboo crimson warped".split()
COLOURS = (
    "white light_gray gray black brown red orange yellow lime green cyan light_blue blue purple magenta pink".split()
)
GROUPS = {"planks": [f"{w}_planks" for w in WOODS], "wool": [f"{c}_wool" for c in COLOURS], "slabs": [f"{w}_slab" for w in WOODS], "coals": ["coal", "charcoal"]}


def read(name):
    return json.loads((ROOT / "weapons" / name).read_text("utf-8"))


def fits(attachment, gun):
    a = attachment
    return (
        gun["category"] in a["categories"]
        and gun["id"] not in a.get("guns_except", [])
        and gun["id"] in a.get("guns_only", [gun["id"]])
    )


def rust_name(word):
    return "".join(w.title() for w in word.split("_"))


def rust_attachments(guns, attachments):
    out = [
        "//! The attachments' effects, from weapons/attachments.json.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::engine::fit::{Attachment, Slot};",
        "use crate::engine::spec::Overlay;",
        "",
        "pub static ATTACHMENTS: &[Attachment] = &[",
    ]
    f = lambda v: repr(float(v))
    some = lambda v: f"Some({v})" if v is not None else "None"
    known = set("name slot categories guns_only guns_except note recipe zoom overlay stab quiet magazine lobs hip_spread hides_flash rest lamp held bend peek night cuts".split())
    known |= {"aim_spread", "aim_seconds", "range", "recoil", "reload"}
    for name, a in attachments.items():
        assert set(a) <= known, set(a) - known
        zoom = f(a["zoom"]) if "zoom" in a else None
        height = f(HEIGHTS[name]) if name in HEIGHTS else None
        out.append(f"""    Attachment {{
        id: "{name}",
        slot: Slot::{rust_name(a['slot'])},
        fits: &{json.dumps([g['id'] for g in guns if fits(a, g)])},
        zoom: {some(zoom)},
        overlay: Overlay::{rust_name(a.get('overlay', 'none'))},
        height: {some(height)},
        magazine: {some(a.get('magazine'))},
        aim_seconds: {f(a.get('aim_seconds', 1))},
        aim_spread: {f(a.get('aim_spread', 1))},
        recoil: {f(a.get('recoil', 1))},
        range: {f(a.get('range', 1))},
        reload: {f(a.get('reload', 1))},
        quiet: {str(a.get('quiet', False)).lower()},
        stab: {f(a.get('stab', 0))},
        lobs: {str(a.get('lobs', False)).lower()},
        hip_spread: {f(a.get('hip_spread', 1))},
        hides_flash: {str(a.get('hides_flash', False)).lower()},
        rest: {f(a.get('rest', 1))},
        lamp: {str(a.get('lamp', False)).lower()},
        bend: {f(a.get('bend', 0))},
        peek: {[float(v) for v in a.get('peek', (0, 0))]},
        night: {str(a.get('night', False)).lower()},
        cuts: {str(a.get('cuts', False)).lower()},
        held: {str(a.get('held', False)).lower()},
    }},""")
    return "\n".join(out + ["];", ""])


def rust_grenades(grenades, gear):
    out = [
        "//! The grenades' numbers, from weapons/grenades.json.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::engine::cloud::Kind;",
        "use crate::engine::thrown::{Effect, Grenade};",
        "",
        "pub static GRENADES: &[Grenade] = &[",
    ]
    f = lambda v: repr(float(v))
    for name, g in grenades.items():
        assert set(g) <= set("name note fuse impact speed blast cloud count recipe sticky rifle".split()), name
        if "blast" in g:
            effect = f"Effect::Blast {{ damage: {f(g['blast'][0])}, radius: {f(g['blast'][1])} }}"
        else:
            effect = f"Effect::Cloud(Kind::{rust_name(g['cloud'])})"
        impact = str(g.get("impact", False)).lower()
        out.append(f'    Grenade {{ id: "{name}", effect: {effect}, fuse: {g["fuse"]}, impact: {impact}, speed: {f(g["speed"])}, sticky: {str("sticky" in g).lower()}, rifle: {str("rifle" in g).lower()} }},')
    clothes = json.dumps([*raised(), *cuts.raised()])
    noted = json.dumps([*grenades, *gear, *PIECES, *trench.NOTES, "saltpetre", *cuts.pieces()])
    out += ["];", "", "/// The items that a line under their name explains.", f"pub static NOTED: &[&str] = &{noted};", ""]
    out += ["/// What is worn on the body and legs, and has raised parts.", f"pub static CLOTHES: &[&str] = &{clothes};", ""]
    return "\n".join(out)


# These are in the creative tab of the trench's blocks.
BENCHES = ("weapon_station", "attachment_bench")
FIELD = ("messenger_pigeon", "skis", "ski_pole")
TABS = ["ammunition", "explosives", "equipment", "attachments", "pistols", "submachine_guns", "rifles", "shotguns", "machine_guns", "heavy", "artillery", "uniforms"]
GUN_TABS = {
    "pistol": "pistols", "submachine_gun": "submachine_guns", "shotgun": "shotguns", "machine_gun": "machine_guns",
    **dict.fromkeys(("bolt_action_rifle", "lever_action_rifle", "semi_auto_rifle", "assault_rifle"), "rifles"),
    **dict.fromkeys(("anti_tank_rifle", "launcher", "flamethrower"), "heavy"),
}


def rust_recipes(guns, attachments, ammo, grenades, gear):
    out = [
        "//! What the Weapon Station makes, from weapons/*.json.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::engine::craft::{Cost, Recipe};",
        "",
        "/// The station's tabs, in order. A recipe names its tab by its place here.",
        f"pub static TABS: &[&str] = &{json.dumps(TABS)};",
        "",
        "pub static RECIPES: &[Recipe] = &[",
    ]
    def add(name, count, tab, recipe):
        out.append(f'    Recipe {{ result: "{name}", count: {count}, tab: {TABS.index(tab)}, cost: &[')
        for item, n in recipe.items():
            items = [f"minecraft:{i}" for i in GROUPS.get(item, [item])]
            group = f'Some("{item}")' if item in GROUPS else "None"
            out.append(f"        Cost {{ items: &{json.dumps(items)}, group: {group}, count: {n} }},")
        out.append("    ] },")

    for name, a in ammo.items():
        add(name, a["count"], "ammunition", a["recipe"])
    for name, a in attachments.items():
        add(name, 1, "attachments", a["recipe"])
    for name, g in grenades.items():
        add(name, g["count"], "explosives", g["recipe"])
    for name, g in gear.items():
        if g["tab"] != "uniforms" and "recipe" in g:  # the countries' old horse armour, and what is cooked
            add(name, g.get("count", 1), g["tab"], g["recipe"])
    for g in guns:
        add(g["id"], 1, GUN_TABS[g["category"]], g["recipe"])
    for name, p in PIECES.items():
        add(name, 1, "artillery", p["recipe"])
    return "\n".join(out + ["];", ""])


MECHANISMS = ("open_bolt", "holds_open", "fixed_handle", "drops_clip")


def mechanism(g):
    has = g.get("mechanism", [])
    assert set(has) <= set(MECHANISMS), g["id"]
    return "\n    ".join(f"{m}: {str(m in has).lower()}," for m in MECHANISMS)


def rust_geometry(g):
    f = lambda v: repr(float(v))
    p = lambda v: "[" + ", ".join(f(x) for x in v) + "]"
    some = lambda v, write: "None" if v is None else f"Some({write(v)})"
    return f"""Geometry {{
        muzzle: {p(g['muzzle'])},
        knob: {p(g['knob'])},
        grip: {p(g['grip'])},
        fore: {p(g['fore'])},
        travel: {f(g['travel'])},
        lift: {f(g['lift'])},
        axis: {f(g['axis'])},
        hip: {p(g['hip'])},
        eye: {f(g['eye'])},
        feed: Feed::{g['feed'].title()},
        load_at: {p(g['load_at'])},
        load_dir: {p(g['load_dir'])},
        rack_left: {str(g['rack_left']).lower()},
        side: {f(g['side'])},
        rail: {p(g['rail'])},
        lug: {f(g['lug'])},
        well: {p(g['well'])},
        under: {p(g['under'])},
        butt: {p(g['butt'])},
        port: {p(g['port'])},
        throws: {p(g['throws'])},
        pan: {some(g['pan'], f)},
        breaks: {some(g['breaks'], p)},
        toggle: {some(g['toggle'], p)},
        lever: {some(g['lever'], p)},
    }}"""


def fires(g):
    f = lambda v: repr(float(v))
    if "rocket" in g:
        r = g["rocket"]
        damage, radius = r["blast"]
        return f'Fires::Rocket(Rocket {{ shown: "{r["shown"]}", speed: {f(r["speed"])}, drop: {f(r["drop"])}, sights: {f(r["sights"])}, damage: {f(damage)}, radius: {f(radius)}, behind: {str(r.get("behind", False)).lower()} }})'
    return "Fires::Flame" if "flame" in g else "Fires::Bullets"


def rust_weapons(guns, geometry):
    out = [
        "//! The guns' numbers, from weapons/*.json.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::engine::load::Load;",
        "use crate::engine::spec::{",
        "    Action, Feed, Fires, Geometry, GunSpec, Overlay, RecoilSpec, ReloadSpec, Rocket, SpreadSpec,",
        "};",
        "",
    ]
    f = lambda v: repr(float(v))
    for g in guns:
        r, s, k = g["reload"], g["spread"], g["recoil"]
        out.append(f"""pub static {g['id'].upper()}: GunSpec = GunSpec {{
    id: "{g['id']}",
    category: "{g['category']}",
    country: "{g['country']}",
    ammo: "{g['ammo']}",
    fires: {fires(g)},
    action: Action::{rust_name(g['action'])},
    automatic: {str(g.get('automatic', False)).lower()},
    selects: {str(g.get('selects', False)).lower()},
    pellets: {g.get('pellets', 1)},
    magazine: {g['magazine']},
    damage: {f(g['damage'])},
    headshot_multiplier: {f(g['headshot_multiplier'])},
    range: {f(g['range'])},
    falloff_start: {f(g['effective_range'])},
    falloff_end_multiplier: {f(g['damage_at_range'])},
    bolt_ticks: {g['bolt_ticks']},
    draw_ticks: {g['draw_ticks']},
    reload: ReloadSpec {{
        whole: {str(g.get('whole_reload', False)).lower()},
        open_ticks: {r['open_ticks']},
        clip_rounds: {r['clip_rounds']},
        clip_ticks: {r['clip_ticks']},
        round_ticks: {r['round_ticks']},
        close_ticks: {r['close_ticks']},
    }},
    spread: SpreadSpec {{
        hip: {f(s['hip'])},
        aim: {f(s['aim'])},
        moving: {f(s['moving'])},
        airborne: {f(s['airborne'])},
        crouch_multiplier: {f(s['crouch_multiplier'])},
        rest: {f(g.get('rest', 1))},
    }},
    recoil: RecoilSpec {{
        pitch: {f(k['pitch'])},
        yaw: {f(k['yaw'])},
        aim_multiplier: {f(k['aim_multiplier'])},
        recovery: {f(k['recovery'])},
    }},
    aim_seconds: {f(g['aim_seconds'])},
    aim_zoom: {f(g['aim_zoom'])},
    sight_line: {f(geometry[g['id']]['sight_line'])},
    overlay: Overlay::None,
    heavy: {str(g["category"] == "anti_tank_rifle").lower()},
    quiet: {str(g.get("quiet", False)).lower()},
    pings: {str("last" in g["sounds"]).lower()},
    {mechanism(g)}
    stab: 0.0,
    lobs: false,
    hides_flash: {str("flame" in g).lower()},
    heat: {f(1 / g['heat_shots'] if 'heat_shots' in g else 0)},
    load: Load::Ball,
    lamp: false,
    bend: 0.0,
    peek: [0.0, 0.0],
    night: false,
    cuts: false,
    geometry: {rust_geometry(geometry[g['id']])},
}};
""")
    names = ", ".join("&" + g["id"].upper() for g in guns)
    out.append(f"pub static GUNS: &[&GunSpec] = &[{names}];\n")
    return "\n".join(out)


def cartridges(length, half, case, tip, colours):
    """Two cartridges side by side, points to the upper right. `case` is where the bullet starts."""
    img = np.zeros((16, 16, 4), np.uint8)
    body, light, point, point_light = colours
    for ox, oy in ((-3, -3), (2, 2)):
        for x in range(16):
            for y in range(16):
                along, across = x - ox + (15 - y) + oy, x - ox - (15 - y) - oy
                wide = half if along <= case else half - 1 if along < length else max(0, half - 1 - tip)
                if 8 <= along <= length and abs(across) <= wide:
                    lit = across < 0
                    colour = (light if lit else body) if along <= case else (point_light if lit else point)
                    img[y, x] = (*colour, 255)
    return Image.fromarray(outline(img))


BRASS, LEAD = ((190, 146, 62), (232, 196, 112)), ((168, 92, 60), (206, 128, 90))
AMMO_ICONS = {
    "rifle_round": lambda: cartridges(21, 2, 16, 1, BRASS + LEAD),
    "pistol_round": lambda: cartridges(17, 2, 13, 0, BRASS + LEAD),
    "anti_tank_round": lambda: cartridges(23, 3, 15, 1, BRASS + ((52, 54, 60), (104, 108, 118))),
    "shotgun_shell": lambda: cartridges(19, 3, 10, 0, BRASS + ((158, 40, 34), (206, 74, 62))),
}


# The special rounds are the plain ones with a coloured tip.
TIPS = {"tracer": ((196, 58, 40), (240, 104, 70)), "piercing": ((40, 42, 48), (92, 96, 106)), "incendiary": ((54, 92, 158), (98, 146, 214))}
for _tip, _colours in TIPS.items():
    AMMO_ICONS[f"rifle_round_{_tip}"] = functools.partial(cartridges, 21, 2, 16, 1, BRASS + _colours)
    AMMO_ICONS[f"pistol_round_{_tip}"] = functools.partial(cartridges, 17, 2, 13, 0, BRASS + _colours)


def layered(name, mesh, display):
    """An item drawn as a flat icon in slots and as its model in hands, on heads and in the air."""
    plain = lambda m: {"type": "minecraft:model", "model": f"{MOD}:item/{m}"}
    write_json(ASSETS / f"models/item/{name}.json", item_model([f"{mesh}/all"], display))
    write_json(
        ASSETS / f"models/item/{name}_icon.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}_icon"}},
    )
    cases = [{"when": ["gui", "fixed", "on_shelf"], "model": plain(f"{name}_icon")}]
    write_json(
        ASSETS / f"items/{name}.json",
        {"model": {"type": "minecraft:select", "property": "minecraft:display_context", "cases": cases, "fallback": plain(name)}},
    )


def wearable(name, slot, armor, durability, asset=None, overlay=None, repair="minecraft:leather", also=None):
    """An item worn in a slot. With no picture of its own (`asset`), the game draws its model on the head."""
    template = {"head": "helmet", "chest": "chestplate", "legs": "leggings", "feet": "boots"}[slot]
    equippable = {"slot": slot, "equip_sound": "minecraft:item.armor.equip_leather"}
    if asset:
        equippable["asset_id"] = f"{MOD}:{asset}"
    if overlay:
        equippable["camera_overlay"] = f"{MOD}:{overlay}"
    modifier = {"type": "minecraft:armor", "id": f"minecraft:armor.{template if slot in ('head', 'legs', 'feet') else 'chestplate'}", "amount": float(armor), "operation": "add_value", "slot": slot}
    components = {
        "minecraft:max_damage": durability,
        "minecraft:equippable": equippable,
        "minecraft:attribute_modifiers": [
            modifier,
            *({"type": f"minecraft:{k}", "id": f"{MOD}:{name}.{k}", "amount": v, "operation": "add_value", "slot": slot} for k, v in (also or {}).items()),
        ],
        "minecraft:repairable": {"items": repair},
    }
    write_json(DATA / f"horizon/item/{name}.json", {"template": f"minecraft:iron_{template}", "components": components})


def asset(name, layers):
    """The pictures the game wraps round the wearer: {layer: picture}."""
    for layer, image in layers.items():
        path = ASSETS / f"textures/entity/equipment/{layer}/{name}.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        image.save(path)
    write_json(ASSETS / f"equipment/{name}.json", {"layers": {k: [{"texture": f"{MOD}:{name}"}] for k in layers}})


def flat_item(name, picture):
    Image.fromarray(picture).save(ASSETS / f"textures/item/{name}.png")
    write_json(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}})
    write_json(ASSETS / f"models/item/{name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})


# What is said over the radio, in the orders of `WORDS` and `MISSIONS` in src/radio.rs.
RADIO = {
    "enemy": "Enemy sighted!", "help": "Need help here!", "medic": "Medic!", "ammo": "Need ammunition!", "attack": "Attack!", "hold": "Hold the line!",
    "fall_back": "Fall back!", "clear": "All clear.", "barrage": "Artillery barrage", "smoke": "Smoke screen", "supplies": "Supply drop", "star": "Star shell", "gas": "Gas shells", "heavy": "Heavy shell", "guns_one": "One round", "guns_all": "Fire for effect", "guns_creep": "Creeping barrage", "guns_stop": "Cease fire",
}

MESSAGES = {
    "code_new": "New code: %s. Your side's messages go in it.",
    "code_waits": "The code is %s. You can set a new one in %s seconds.",
    "code_copied": "You copied the enemy's code: %s. Listening sets now read all they say.",
    "overheard": "Overheard, %s: %s",
    "overheard_where": "Overheard, %s: %s (%s blocks to the %s)",
    "overheard_code": "Overheard, in code: %s   Letters found: %s",
    "gun_way": "A microphone hears an enemy gun to the %s. Another one would tell how far.",
    "gun_rough": "Microphones put an enemy gun about %s blocks to the %s. A third would find it.",
    "gun_found": "Microphones found an enemy gun %s blocks to the %s. It is marked.",
    "torpedo_blocked": "There is no room for a pipe here.",
    "torpedo_long": "A torpedo has 8 pipes at most. Light it.",
    "balloon_up": "The balloon rises. Use the winch again to bring it down.",
    "balloon_down": "The balloon comes down.",
    "balloon_sky": "The balloon needs open sky over the winch.",
    "balloon_burnt": "The balloon is burnt. Use 8 wool on the winch to mend it.",
    "balloon_caught": "You flew into the cable of a barrage balloon!",
    "hook_holds": "It holds. Jump climbs, sneak slides down, and using it again lets go.",
    "hook_lies": "It found nothing to hold on to. Use it again to pull it back.",
    "hook_no_edge": "There is no edge before you to climb down from.",
    "stretcher_empty": "Look at someone wounded, a villager or a small animal.",
    "stretcher_lifted": "Use it again to set them down, or carry them to an Operating Table.",
    "table_well": "Nothing is wrong with them.",
    "table_needs": "Needs a bandage, a medkit or morphine, on you or in a Medicine Cabinet near by.",
    "table_left": "The operation was broken off.",
    "table_works": "Operating %s",
    "table_done": "Good as new",
    "post_full": "The Field Post is full of letters.",
    "post_sent": "Posted to %s. It waits at any Field Post.",
    "post_sent_parcel": "Letter and parcel posted to %s. They wait at any Field Post.",
    "post_waits": "There is post for you at the Field Post.",
    "post_friends": "Post from friends: %s",
    "post_home": "A letter from home, and a parcel",
    "post_none": "No post for you today.",
    "bench_room": "There is no room for it: it needs the block to the right as well.",
    "bed_grows": "Saltpetre is growing: %s more to come",
    "bed_needs": "The Nitre Bed needs %s",
    "bed_full": "The Nitre Bed is full of saltpetre.",
    "mill_ready": "Turn it with an empty hand: %s gunpowder to come",
    "mill_poor": "Without sulfur it makes only half: %s gunpowder to come",
    "mill_needs": "The Powder Mill needs %s",
    "mill_full": "The Powder Mill is full. Sneak and use it to empty it.",
    "press_makes": "From hoppers it now makes: %s",
    "press_not": "The Shell Press cannot make that.",
    "repair_needs": "Needs %s", "repair_nothing": "Nothing here is broken", "repair_aim": "Aim at a gap",
    "bridge_far": "There is no other side within %s blocks.",
    "prop_needs": "This takes %s Tunnel Props.",
    "bridge_needs": "This takes %s Bridge Decks.",
    "geophone_digs": "Digging! %s blocks %s, %s down",
    "geophone_steps": "Steps %s blocks %s, %s down",
    "geophone_quiet": "Nothing below.",
    "guns_none": "No gun answers. Place or use a gun first.", "guns_far": "No gun of yours reaches that.", "guns_busy": "Your guns fire for someone else.",
    "guns_answer_one": "One gun answers", "guns_answer": "%s guns answer", "guns_shot": "Shot! It lands in %s s", "guns_empty": "Your guns have no shells. Put some in a shell crate beside them.",
    "guns_yours": "Fire mission! %s rounds, the gun is laid", "guns_stopped": "Your guns cease fire", "guns_idle": "Your guns are not firing.", "guns_no_target": "First call for one round on a target.",
    "need_compost": "%s more plants or rotten things", "need_water": "water",
    "need_saltpetre": "%s saltpetre", "need_charcoal": "charcoal", "and": "%s, %s",
    "fooled": "Shot at from the %s, %s m away",
    "you_are_down": "You are wounded. A friend with morphine or a medkit can save you: %s s",
    "friend_is_down": "%s is wounded, %s m away. Bring morphine or a medkit: %s s",
    "you_are_saved": "%s got you up again",
    "you_saved": "You saved %s",
    "target_hit": "%s  ·  %s m  ·  %s damage",
    "ring_gold": "Bullseye!", "ring_red": "Red", "ring_blue": "Blue", "ring_black": "Black", "ring_white": "White", "ring_none": "Edge",
    "rack_guns": "Only guns go here.",
    "rack_pistols": "Only pistols go here.",
    "rack_hats": "Only helmets and caps go here.",
    "rack_full": "It is full.",
    "crate_gave": "Ammo crate: %s × %s",
    "light_off": "Searchlight out",
    "radio": "[Radio] %s: %s",
    "radio_where": "[Radio] %s: %s (%s m %s)",
    "radio_needed": "Only a field radio reaches the guns.",
    "radio_waits": "Not ready for another %s s.",
    "radio_no_target": "Nothing there to aim at.",
    "radio_costs": "That takes %s × %s.",
    "danger_close": "Danger close! %s is %s m from the target.",
    "danger_you": "Danger close! You are %s m from the target.",
    "radio_off": "Radio off",
    "tuned": "♪ %s",
    "light_held": "It turns with your eyes. Sneak to let go.",
    "light_left": "Searchlight left as it is",
    "charge_linked": "Charge linked. %s on this Blasting Machine.",
    "charge_unlinked": "Charge taken off. %s on this Blasting Machine.",
    "charge_full": "This Blasting Machine already has %s charges.",
    "charge_none": "No linked charge is near enough.",
    "trip_bell": "A trip wire's bell rings near by!",
    "no_rifle_grenade": "You carry no rifle grenades.",
    "flag_raised": "%s raised: %s",
    "flag_flies": "%s raised a flag",
    "pigeon_home": "This pigeon now lives in this loft.",
    "pigeon_lost": "This pigeon has no home yet. Use it on a Pigeon Loft first.",
    "pigeon_far": "Its loft is in another dimension.",
    "pigeon_sent": "The pigeon flies home with your message.",
    "pigeon_empty": "The pigeon flies home without a message.",
    "pigeon_landed": "A pigeon landed in the loft at %s, %s, %s.",
    "pigeon_shot": "A pigeon was shot down.",
}


GEAR_SLOTS = {"backpack": ("backpack", "Backpack"), "pouch": ("ammo_pouch", "Ammo pouch"), "optic": ("binoculars", "Binoculars or periscope"), "chute": ("parachute", "Parachute"), "tag": ("dog_tag", "Dog tag"), "medal": ("victoria_cross", "Medal"), "face": ("face_paint", "Face paint"), "feet": ("cloth_boots", "Cloth overshoes")}


def gear_window(item, gear, lang):
    """The window with the slots for gear: its menus, and what the empty slots show."""
    folder = ASSETS / "textures/gui/sprites/gear"
    folder.mkdir(parents=True, exist_ok=True)
    for slot, (like, name) in GEAR_SLOTS.items():
        a = np.array(Image.open(item / f"{like}_icon.png").convert("RGBA").resize((16, 16), Image.LANCZOS)).astype(float)
        grey = a[..., :3].mean(-1)
        ghost = np.stack([*[70 + grey * 0.25] * 3, np.where(a[..., 3] > 110, 130, 0)], -1)
        Image.fromarray(ghost.astype(np.uint8)).save(folder / f"{slot}.png")
        lang[f"slot.{MOD}.gear.{slot}"] = name
    small = np.array(Image.open(item / "backpack_icon.png").convert("RGBA").resize((10, 10), Image.LANCZOS))
    small[..., 3] = np.where(small[..., 3] > 110, 255, 0)
    Image.fromarray(small).save(folder / "button.png")
    write_json(DATA / "horizon/menu/gear.json", {"slots": 10})
    write_json(DATA / "horizon/menu/backpack.json", {"slots": 27})
    # Holds what is worn. Never in anyone's inventory.
    write_json(DATA / "horizon/item/gear_roll.json", {"template": "minecraft:stick", "max_stack_size": 1})
    write_json(ASSETS / "items/gear_roll.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/backpack_icon"}})
    lang |= {
        f"item.{MOD}.gear_roll": "Gear",
        f"screen.{MOD}.gear": "Gear",
        f"screen.{MOD}.right_opens": "Right-click to open",
        f"screen.{MOD}.open_backpack": "Open",
        f"key.{MOD}.gear": "Gear and Backpack",
        f"message.{MOD}.awarded": "%s awarded %s the %s!",
        f"message.{MOD}.medals_full": "%s already wears three medals.",
        f"message.{MOD}.tag_name": "Dog Tag of %s",
        f"message.{MOD}.tag_by": "Killed by %s",
        f"message.{MOD}.tag_fell": "Fell in the field",
        f"message.{MOD}.over_the_top": "Over the top!",
        f"subtitles.{MOD}.whistle": "Whistle blows",
        f"subtitles.{MOD}.siren": "Siren howls",
        **{f"subtitles.{MOD}.{k}": v for k, v in (("morse", "Morse beeps"), ("ring", "Telephone rings"), ("incoming", "Shells come down"), ("music", "Radio plays"))},
        **{f"tune.{MOD}.{k}": v[0] for k, v in (tunes.TUNES | tunes.TUNES_ALONE).items()},
        **{f"letter.{MOD}.{i}": words for i, (_, _, _, words) in enumerate(camp.LETTERS)},
        f"subtitles.{MOD}.harmonica": "Harmonica plays",
        **{f"radio.{MOD}.{k}": v for k, v in RADIO.items()},
        **{f"compass.{MOD}.{k}": k.replace("north", "north-").replace("south", "south-").strip("-") for k in ("north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest")},
        f"screen.{MOD}.sew": "Make",
        f"screen.{MOD}.no_hat": "No hat",
        f"screen.{MOD}.no_jacket": "No jacket",
        f"screen.{MOD}.no_trousers": "No trousers",
        f"screen.{MOD}.no_boots": "No boots",
        f"screen.{MOD}.no_horse": "No horse armor",
        f"screen.{MOD}.no_badge": "No badge",
        f"screen.{MOD}.badge": "Badge on the sleeves",
        f"screen.{MOD}.badge_hint": "Carry a flag that you painted to use it.",
        f"screen.{MOD}.takes_dye": "Takes one dye for each piece",
        f"screen.{MOD}.free_cloth": "Takes no dye",
        f"screen.{MOD}.not_dyed": "This piece is not dyed.",
        f"screen.{MOD}.radio_words": "Say",
        f"screen.{MOD}.radio_guns": "Your guns", f"screen.{MOD}.radio_shells": "× %s   %s shells",
        f"screen.{MOD}.guns_one": "To range in. Correct it with the arrow keys.",
        f"screen.{MOD}.guns_all": "Three rounds from every gun.",
        f"screen.{MOD}.guns_creep": "Four volleys, each further from you.",
        f"screen.{MOD}.guns_stop": "They fire no more.",
        f"hud.{MOD}.fire_left": "Left", f"hud.{MOD}.fire_right": "Right", f"hud.{MOD}.fire_add": "Add", f"hud.{MOD}.fire_drop": "Drop",
        f"hud.{MOD}.arrows": "Arrow keys", f"hud.{MOD}.fire_correct": "Correct your guns",
        f"key.{MOD}.fire_left": "Fire Further Left", f"key.{MOD}.fire_right": "Fire Further Right", f"key.{MOD}.fire_add": "Fire Further Away", f"key.{MOD}.fire_drop": "Fire Nearer",
        f"screen.{MOD}.radio_missions": "Call in",
        f"screen.{MOD}.radio_target": "Target",
        f"screen.{MOD}.radio_look": "Where you look",
        f"screen.{MOD}.radio_place": "Marked place",
        f"screen.{MOD}.radio_hint": "Mark targets with binoculars.",
        **{f"hud.{MOD}.{k}": v for k, v in (("danger", "Danger close"), ("mark_enemy", "Mark enemy"), ("mark_attack", "Attack here"), ("mark_defend", "Defend here"), ("mark_next", "Other mark"), ("mark_clear", "Remove my marks"), ("mark_call", "Call"), ("mark_calls", "Other call"))},
        f"subtitles.{MOD}.bell": "Gas bell rings",
        f"subtitles.{MOD}.blast_far": "Explosion far away",
        f"subtitles.{MOD}.blast_ring": "Ears ring",
        f"subtitles.{MOD}.canopy": "Parachute opens",
    }


def dyed_item(name, layers, colour, mesh=None):
    """An item in two layers, of which the game dyes the first. With a `mesh` it is that in the hand."""
    dye = {"tints": [{"type": "minecraft:dye", "default": cuts.tint(colour) - (1 << 24)}]} if colour else {}
    flat = f"{name}_icon" if mesh else name
    names = [f"{flat}_cloth", flat] if colour else [flat]
    for n, picture in zip(names, layers if colour else layers[1:]):
        Image.fromarray(picture).save(ASSETS / f"textures/item/{n}.png")
    write_json(ASSETS / f"models/item/{flat}.json", {"parent": "minecraft:item/generated", "textures": {f"layer{i}": f"{MOD}:item/{n}" for i, n in enumerate(names)}})
    plain = lambda m: {"type": "minecraft:model", "model": f"{MOD}:item/{m}"} | dye
    model = plain(flat)
    if mesh:
        write_json(ASSETS / f"models/item/{name}.json", item_model([f"{mesh}/{k}" for k in cuts.hats()[name]], shapes.HAT_SHOWN))
        model = {"type": "minecraft:select", "property": "minecraft:display_context", "cases": [{"when": ["gui", "fixed", "on_shelf"], "model": model}], "fallback": plain(name)}
    write_json(ASSETS / f"items/{name}.json", {"model": model})


def dyed_asset(name, layer, pictures, colour):
    """What the game wraps round the wearer: the cloth, which it dyes, and the rest over it."""
    folder = ASSETS / f"textures/entity/equipment/{layer}"
    folder.mkdir(parents=True, exist_ok=True)
    layers = []
    for picture, dyes in zip(pictures, (True, False)):
        if (dyes and not colour) or not picture[..., 3].any():
            continue
        n = f"{name}_cloth" if dyes else name
        Image.fromarray(picture).save(folder / f"{n}.png")
        layers.append({"texture": f"{MOD}:{n}"} | ({"dyeable": {"color_when_undyed": cuts.tint(colour) - (1 << 24)}} if dyes else {}))
    write_json(ASSETS / f"equipment/{name}.json", {"layers": {layer: layers}})


def sewn(models, lang, tags):
    """The uniform that players put together, tools/cuts.py."""
    lang |= cuts.lang(MOD)
    dyeable = []
    for seed, (name, p) in enumerate(cuts.pieces().items()):
        slot, colour = p["slot"], p["colour"]
        if colour:
            dyeable.append(name)
            write_json(DATA / f"recipe/{name}_dyed.json", {"type": "minecraft:crafting_dye", "dye": "#minecraft:dyes", "group": "dyed_uniform", "target": f"{MOD}:{name}", "result": {"id": f"{MOD}:{name}"}})
        if slot == "horse":
            sheets = [np.array(trench.horse("plain", m)) for m in (cuts.CLOTH, "battledress")]
            dyed_asset(name, "horse_body", cuts.seams(*sheets), colour)
            icons = [trench.horse_icon("plain", m) for m in (cuts.CLOTH, "battledress")]
            dyed_item(name, two_layers(*icons), colour)
            modifier = {"type": "minecraft:armor", "id": "minecraft:armor.body", "amount": float(p["armor"]), "operation": "add_value", "slot": "body"}
            equippable = {"slot": "body", "equip_sound": "minecraft:item.armor.equip_leather", "asset_id": f"{MOD}:{name}", "allowed_entities": ["minecraft:horse"], "damage_on_hurt": False}
            write_json(DATA / f"horizon/item/{name}.json", {"template": "minecraft:iron_horse_armor", "components": {"minecraft:equippable": equippable, "minecraft:attribute_modifiers": [modifier]}})
            continue
        tags[slot].append(name)
        if slot == "head":
            dyed_item(name, cuts.hat_layers(models[f"gear_{name}"].values(), (152, 18, 0), shrunk), colour, mesh=f"gear_{name}")
            wearable(name, slot, p["armor"], p["durability"], repair="minecraft:iron_ingot" if p["metal"] else "#minecraft:wool")
            continue
        sheets, icon_, other = cuts.painted(p, 500 + seed)
        dyed_asset(name, "humanoid_leggings" if slot == "legs" else "humanoid", sheets, colour)
        dyed_item(name, two_layers(icon_, other), colour)
        wearable(name, slot, p["armor"], p["durability"], asset=name, repair="minecraft:leather" if slot == "feet" else "#minecraft:wool")
    write_json(ROOT / "data/minecraft/tags/item/cauldron_can_remove_dye.json", {"values": [f"{MOD}:{n}" for n in dyeable]})


def two_layers(first, second):
    """An icon painted with two cloths, as its cloth and the rest, each with the icon's dark edge."""
    first, second = np.array(first), np.array(second)
    is_cloth = (first != second).any(-1, keepdims=True)
    whole = outline(first.copy())
    return whole * is_cloth, whole * ~is_cloth


def outfit(models, grenades, gear, lang):
    """The grenades, flares, masks and uniforms."""
    item = ASSETS / "textures/item"
    show = lambda name, turn: icon(models[f"gear_{name}"].values(), 32, turn).save(item / f"{name}_icon.png")
    lang[f"tooltip.{MOD}.blast"] = "Blast: %s damage, %s blocks"
    for name, g in (grenades | gear).items():
        lang[f"item.{MOD}.{name}"] = g["name"]
        lang[f"tooltip.{MOD}.{name}"] = g["note"]
        if "wear" in g or "land" in g:
            continue
        if name == "flare_pistol":
            show(name, (-90, 0, 45))
            layered(name, f"gear_{name}", shapes.PISTOL_SHOWN)
        else:
            show(name, kit.TURNS.get(name, (25, 20, -15)) if name in kit.ITEMS else (25, 20, -35 if name in ("stick_grenade", "bundled_charge") else -15))
            layered(name, f"gear_{name}", shapes.SKIS_SHOWN if name == "skis" else shapes.HOOK_SHOWN if name == "grappling_hook" else shapes.PACK_SHOWN if name in ("backpack", "fuel_tank", "night_battery", "parachute", "medkit", "medics_bag") else shapes.PISTOL_SHOWN if name == "binoculars" else shapes.GRENADE_SHOWN)
        write_json(DATA / f"horizon/item/{name}.json", {"template": g.get("template", "minecraft:stick"), "max_stack_size": g.get("stack", 16)} | ({"components": g["components"]} if "components" in g else {}))
    from_front = (152, 18, 0)
    show("gas_mask", from_front)
    layered("gas_mask", "gear_gas_mask", shapes.HAT_SHOWN)
    folder = ASSETS / "textures/misc"
    folder.mkdir(parents=True, exist_ok=True)
    cloth.lenses().save(folder / "gas_mask.png")
    wearable("gas_mask", "head", gear["gas_mask"]["armor"], gear["gas_mask"]["durability"], overlay="misc/gas_mask")
    Image.fromarray(outline(trench.ski_icon())).save(item / "skis_icon.png")
    trench.horses(ROOT, write_json, horses())
    for name, g in ghillies().items():
        slot, kind = g["wear"], f"ghillie_{g['terrain']}"
        if slot == "head":
            show(name, from_front)
            layered(name, f"gear_{name}", shapes.HAT_SHOWN)
        else:
            sheet = cloth.ghillie(slot, 5, *g["colours"])
            if slot == "chest":
                asset(kind, {"humanoid": sheet, "humanoid_leggings": cloth.ghillie("legs", 5, *g["colours"])})
            flat_item(name, outline(cloth.ghillie_icon(slot, sheet)))
        wearable(name, slot, g["armor"], g["durability"], asset=None if slot == "head" else kind, repair="minecraft:string")

    gear_window(item, gear, lang)
    tags = {slot: [] for slot in ("head", "chest", "legs", "feet")}
    for name, g in gear.items():
        if "wear" in g:
            tags[g["wear"]].append(name)
    for seed, (name, u) in enumerate((uniforms() | ww2()).items()):
        lang[f"item.{MOD}.{name}"] = u["name"]
        slot, kind = u["slot"], f"{'ww2_' if 'country' in u else ''}{u['land']}_{u.get('kind', u['rank'])}"
        tags[slot].append(name)
        if slot == "head":
            show(name, from_front)
            layered(name, f"gear_{name}", shapes.HAT_SHOWN)
            wearable(name, slot, u["armor"], u["durability"], repair="minecraft:iron_ingot" if (u["hat"] if isinstance(u["hat"], str) else u["hat"][0]) in METAL_HATS else "#minecraft:wool")
            continue
        if slot == "feet":
            kind = name
            sheet = cloth.boots(u["boots"], u["cloth"], seed)
            asset(kind, {"humanoid": sheet})
        elif slot == "chest":
            sheet = cloth.jacket(u["cloth"], u["rank"], seed) if u["rank"] in cloth.KINDS else cloth.tunic(u["cloth"], u["rank"], seed)
            legs = u["country"].get("legs", u["country"]["cloth"]) if "country" in u else u["cloth"]
            asset(kind, {"humanoid": sheet, "humanoid_leggings": cloth.trousers(legs, u["rank"], seed)})
        else:
            sheet = cloth.trousers(u["cloth"], u["rank"], seed)
        wearable(name, slot, u["armor"], u["durability"], asset=kind, repair="minecraft:leather" if slot == "feet" else "#minecraft:wool")
        flat_item(name, outline(cloth.icon(slot, sheet, u["rank"], u["cloth"])))
    sewn(models, lang, tags)
    # What may be enchanted as armour, and worn at all
    for slot, names in tags.items():
        write_json(ROOT / f"data/minecraft/tags/item/{slot}_armor.json", {"values": [f"{MOD}:{n}" for n in names]})
    write_json(
        DATA / f"horizon/creative_tab/uniforms.json",
        {
            "title": f"itemGroup.{MOD}.uniforms",
            "icon": f"{MOD}:uniform_brodie",
            "items": [f"{MOD}:{n}" for n in [*(k for k, g in gear.items() if "wear" in g), *(k for k in cuts.pieces() if k != "uniform_horse_armor")]],
        },
    )
    lang[f"itemGroup.{MOD}.uniforms"] = "Trenchline: Uniforms"
    field = [*(b for b in trench.BLOCKS if b in trench.RECIPES and b not in BENCHES), *trench.ruins.HEAPS, "saltpetre", *FIELD, "uniform_horse_armor", "horse_gas_mask"]
    write_json(DATA / f"horizon/creative_tab/field.json", {"title": f"itemGroup.{MOD}.field", "icon": f"{MOD}:sandbags", "items": [f"{MOD}:{n}" for n in field]})
    lang[f"itemGroup.{MOD}.field"] = "Trenchline: Field"
    lang |= {f"message.{MOD}.{k}": v for k, v in MESSAGES.items()}
    for kind, note in {"grenade": "was blown up", "gas": "was gassed", "piercing_bullet": "was shot"}.items():
        lang[f"death.attack.{MOD}.{kind}"] = f"%1$s {note}"
        lang[f"death.attack.{MOD}.{kind}.player"] = lang[f"death.attack.{MOD}.{kind}.item"] = f"%1$s {note} by %2$s"
        write_json(DATA / f"damage_type/{kind}.json", {"message_id": f"{MOD}.{kind}", "exhaustion": 0.1, "scaling": "when_caused_by_living_non_player"})
    # As with the bullet: optional, or the game would drop the whole tag.
    tagged = {"is_explosion": ["grenade"], "bypasses_armor": ["gas", "piercing_bullet"], "no_knockback": ["gas"]}
    for tag, kinds in tagged.items():
        write_json(ROOT / f"data/minecraft/tags/damage_type/{tag}.json", {"values": [{"id": f"{MOD}:{kind}", "required": False} for kind in kinds]})


def soft(distance, width=1.0):
    """How much of a pixel a shape covers whose edge is `distance` away, for smooth edges."""
    return np.clip(0.5 - distance / width, 0, 1)


def reticle():
    """The reflex sight's glowing dot in a thin ring. The game draws a pixel or leaves it out."""
    n = 128
    y, x = np.mgrid[0:n, 0:n] - (n - 1) / 2
    r = np.hypot(x, y)
    ring, dot = np.abs(r - 50) < 1.6, r < 5.5
    ticks = (r > 50) & (r < 60) & ((np.abs(x) < 1.6) | (np.abs(y) < 1.6)) & (y > -50)
    img = np.zeros((n, n, 4), np.uint8)
    img[ring | ticks] = (255, 74, 40, 255)
    img[dot] = (255, 74, 40, 255)
    img[r < 2.6] = (255, 190, 150, 255)
    return Image.fromarray(img)


def two_rings():
    """What binoculars show: two round pictures that run into one, black around them."""
    x, y = np.meshgrid(np.arange(512) + 0.5, np.arange(256) + 0.5)
    far = np.minimum(np.hypot(x - 180, y - 128), np.hypot(x - 332, y - 128))
    black = np.clip((far - 112) / 8, 0, 1) ** 1.5
    return Image.fromarray(np.dstack([np.zeros((256, 512, 3)), black * 255]).astype(np.uint8))


def dark_edges():
    """White, clear in the middle and thicker towards the corners. The game gives it its colour."""
    n = 256
    y, x = (np.mgrid[0:n, 0:n] - (n - 1) / 2) / (n / 2)
    t = np.clip((np.hypot(x, y) - 0.60) / 0.75, 0, 1)
    alpha = t * t * (3 - 2 * t) * 0.92
    # A little noise, so that no bands show
    alpha += (np.random.default_rng(5).random((n, n)) - 0.5) / 255
    white = np.full((n, n, 3), 255.0)
    return Image.fromarray(np.dstack([white, np.clip(alpha, 0, 1) * 255]).astype(np.uint8))


def scope_ring():
    """What a scope shows round the picture: black, with a soft edge, a pointed post and wires."""
    n = 512
    y, x = np.mgrid[0:n, 0:n] - (n - 1) / 2
    r = np.hypot(x, y)
    out = r / (n / 2)
    alpha = np.maximum(np.clip((out - 0.93) / 0.03, 0, 1), np.clip((out - 0.70) / 0.25, 0, 1) ** 2 * 0.5)
    ax, ay = np.abs(x), np.abs(y)
    wires = np.maximum(soft(ay - 0.7) * (ax > 16), soft(ax - 0.7) * (ay > 16) * (y > 0))
    # The side bars and the post run to a point
    bars = soft(ay - np.clip((ax - 96) / 5, 0, 4.5)) * (ax > 96)
    post = soft(ax - np.clip((y - 90) / 5, 0, 4.5)) * (y > 90)
    marks = np.zeros_like(r)
    for k in range(1, 4):  # to hold over at range
        marks = np.maximum(marks, soft(np.abs(y - 24 * k) - 0.7) * (ax < 9 - 2 * k))
    dot = soft(r - 1.6)
    for shape in (wires, bars, post, marks, dot):
        alpha = np.maximum(alpha, shape * 0.95)
    img = np.zeros((n, n, 4), np.uint8)
    img[..., 3] = (alpha * 255).astype(np.uint8)
    return Image.fromarray(img)


def content(guns, icons, models, sheets, displays, geometry, attachments, ammo, grenades, gear):
    item = ASSETS / "textures" / "item"
    entity = ASSETS / "textures" / "entity"
    item.mkdir(parents=True, exist_ok=True)
    entity.mkdir(parents=True, exist_ok=True)
    # The item sheet is for the model in hands and on the ground, the entity one for first person.
    # What is worn is never drawn as an item.
    for name, sheet in sheets.items():
        first, _, look = name.partition("_")
        name = f"{first}_materials_{look}" if look else f"{first}_materials"
        if first not in ("worn", "kit"):
            save_tiles(sheet, item / name)
        if first != "gear":  # only ever items
            sheet.save(entity / f"{name}.png")
    muzzle_flash().save(entity / "muzzle_flash.png")
    reticle().save(entity / "reticle.png")
    gui = ASSETS / "textures/gui/sprites"
    gui.mkdir(parents=True, exist_ok=True)
    scope_ring().save(gui / "scope.png")
    two_rings().save(gui / "binoculars.png")
    dark_edges().save(gui / "edges.png")

    lang = {
        f"itemGroup.{MOD}.{MOD}": "Trenchline",
        f"tab.{MOD}.ammunition": "Ammunition",
        f"tab.{MOD}.attachments": "Attachments",
        f"tab.{MOD}.explosives": "Grenades",
        f"tab.{MOD}.equipment": "Equipment",
        **{f"tab.{MOD}.{k}": v for k, v in {
            "pistols": "Pistols", "submachine_guns": "Submachine Guns", "rifles": "Rifles", "shotguns": "Shotguns", "machine_guns": "Machine Guns",
            "heavy": "Heavy Weapons", "artillery": "Artillery", "uniforms": "Uniforms",
        }.items()},
        **designs.words(MOD),
        **{f"screen.{MOD}.flag{k}": v for k, v in {
            "": "Paint Your Flag", "_brush": "Brush", "_line": "Line", "_box": "Box", "_disc": "Circle", "_fill": "Fill", "_emblem": "Emblem", "_pick": "Pick",
            "_mirror": "Mirror", "_undo": "Undo", "_redo": "Redo", "_copy": "Copy", "_paste": "Paste", "_flies": "Wide", "_hangs": "Tall", "_normal": "Normal", "_big": "Big",
            "_ready": "Ready flags", "_emblems": "Emblems", "_done": "Done", "_size_hint": "Size (or the wheel)", "_pick_hint": "Right click takes a colour",
        }.items()},
        f"slot.{MOD}.sight": "Sight",
        f"slot.{MOD}.muzzle": "Muzzle",
        f"slot.{MOD}.barrel": "Barrel",
        f"slot.{MOD}.magazine": "Magazine",
        f"slot.{MOD}.stock": "Stock",
        f"screen.{MOD}.craft": "Craft",
        f"screen.{MOD}.fit": "Fit",
        f"screen.{MOD}.remove": "Remove",
        f"screen.{MOD}.any_planks": "Any planks",
        f"screen.{MOD}.any_wool": "Any wool",
        f"screen.{MOD}.manual_recipes": "Recipes",
        f"screen.{MOD}.manual_search": "Search...",
        f"screen.{MOD}.manual_none": "Nothing is called that.",
        f"screen.{MOD}.manual_pick": "Pick a kind on the left, or search for a name. Then click a thing to see what it is made of.",
        f"screen.{MOD}.manual_by_hand": "At a crafting table",
        f"screen.{MOD}.manual_station": "At a Weapon Station",
        f"screen.{MOD}.manual_takes": "Takes",
        f"screen.{MOD}.manual_back": "Back",
        f"screen.{MOD}.no_gun": "Hold a gun to change its attachments.",
        f"screen.{MOD}.no_fits": "Nothing fits this gun.",
        f"screen.{MOD}.none_carried": "You carry none",
        f"screen.{MOD}.craft_many": "Shift: craft up to 8",
        f"hud.{MOD}.reloading": "Reloading",
        f"hud.{MOD}.reload": "Reload",
        f"hud.{MOD}.no_ammo": "No ammo",
        **{f"stat.{MOD}.{k}": v for k, v in {
            "zoom": "Zoom", "magazine": "Magazine", "stab": "Stab damage", "aim_seconds": "Aim time", "aim_spread": "Aimed spread",
            "recoil": "Recoil", "range": "Range", "reload": "Reload time", "quiet": "Quiet, no flash", "lobs": "Fires rifle grenades", "damage": "Damage",
            "hip_spread": "Hip spread", "rest": "Spread at rest", "hides_flash": "No flash", "lamp": "Lights the way", "bend": "Shoots 30° to the right", "peek": "Aims over cover", "night": "Sees in the dark with its battery", "cuts": "Cuts barbed wire", "looks": "Only for looks",
        }.items()},
        f"slot.{MOD}.under": "Under the barrel",
        f"slot.{MOD}.finish": "Finish",
        f"hud.{MOD}.too_hot": "Too hot",
        f"hud.{MOD}.wind": "Wind to the",
        **{f"hud.{MOD}.to_{k}": v for k, v in dict(n="north", ne="north-east", e="east", se="south-east", s="south", sw="south-west", w="west", nw="north-west").items()},
        f"hud.{MOD}.tracer": "Tracer",
        f"hud.{MOD}.piercing": "Armour-piercing",
        f"hud.{MOD}.incendiary": "Incendiary",
        f"tooltip.{MOD}.load_tracer": "Loaded with tracer rounds",
        f"tooltip.{MOD}.load_piercing": "Loaded with armour-piercing rounds",
        f"tooltip.{MOD}.load_incendiary": "Loaded with incendiary rounds",
        f"key.{MOD}.load": "Next Kind of Round",
        f"key.{MOD}.look": "Look the Gun Over",
        f"key.{MOD}.select": "Single Shots or Automatic",
        f"key.{MOD}.door": "Open Door While Aiming",
        f"hud.{MOD}.single": "Single shots", f"hud.{MOD}.automatic": "Automatic",
        f"tooltip.{MOD}.selects": "Single shots or automatic",
        f"key.{MOD}.lie": "Lie Down",
        f"key.{MOD}.crouch": "Stay Crouched",
        f"hud.{MOD}.rack_take": "Take",
        f"hud.{MOD}.rack_swap": "Swap",
        f"hud.{MOD}.rack_put": "Put here",
        f"screen.{MOD}.empty_slot": "Empty",
        f"screen.{MOD}.fitted": "fitted",
        f"tooltip.{MOD}.damage": "Damage: %s",
        f"tooltip.{MOD}.range": "Range: %s blocks (maximum %s)",
        f"tooltip.{MOD}.pellets": "Damage: %s, %s pellets",
        f"tooltip.{MOD}.magazine": "Magazine: %s rounds",
        f"tooltip.{MOD}.once": "Fires once, then it is thrown away",
        f"tooltip.{MOD}.needs_tank": "Needs a Fuel Tank on your back",
        f"message.{MOD}.no_tank": "Wear a Fuel Tank first: press H for your gear.",
        f"tooltip.{MOD}.rate": "Rate of fire: %s a minute",
        f"tooltip.{MOD}.stab": "Bayonet: %s",
        f"tooltip.{MOD}.quiet": "Silenced",
        f"tooltip.{MOD}.heavy": "Goes through armour. Kicks hard unless you crouch or lie down",
        f"key.{MOD}.reload": "Reload",
        f"key.{MOD}.stab": "Bayonet or Rifle Butt",
        f"key.{MOD}.lob": "Rifle Grenade",
        f"key.categories.{MOD}": "Trenchline",
        f"death.attack.{MOD}.bullet": "%1$s was shot",
        f"death.attack.{MOD}.bullet.player": "%1$s was shot by %2$s",
        f"death.attack.{MOD}.bullet.item": "%1$s was shot by %2$s using %3$s",
        f"subtitles.{MOD}.gun.dry_fire": "Gun clicks",
    }
    flat = lambda name, stack: (
        write_json(DATA / f"horizon/item/{name}.json", {"template": "minecraft:iron_nugget", "max_stack_size": stack}),
        write_json(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}}),
        write_json(
            ASSETS / f"models/item/{name}.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}},
        ),
    )
    for name, a in ammo.items():
        lang[f"item.{MOD}.{name}"] = a["name"]
        if name in shapes.GRENADES:  # large enough to be seen as what it is
            icon(models[f"gear_{name}"].values(), 32, (0, 0, -40)).save(item / f"{name}_icon.png")
            write_json(DATA / f"horizon/item/{name}.json", {"template": "minecraft:iron_nugget", "max_stack_size": a.get("stack", 64)})
            layered(name, f"gear_{name}", shapes.GRENADE_SHOWN)
            continue
        AMMO_ICONS[name]().save(item / f"{name}.png")
        flat(name, 64)
    for name, a in attachments.items():
        lang[f"item.{MOD}.{name}"] = a["name"]
        lang[f"tooltip.{MOD}.{name}"] = a["note"]
        if a["slot"] == "finish":
            paint = bake.FINISHES[name]
            colours = next(iter(paint.values()))
            tin(colours if isinstance(colours, list) else [colours]).save(item / f"{name}.png")
            flat(name, 16)
            continue
        shown = ICON_FROM.get(name, (-90, 0, 45))
        icon(models[f"fitted_{name}"].values(), 32, shown).save(item / f"{name}.png")
        flat(name, 16)
    blocks(trench.write(ROOT, write_json, lang))
    outfit(models, grenades, gear, lang)
    artillery.write(ROOT, write_json, PIECES, SHELLS, item_model, lang)
    for name in PIECES:
        icon(aimed(name, models[f"placed_{name}"]), 32, (62, 24, 0)).save(item / f"{name}_icon.png")
    for g in guns:
        gid = g["id"]
        lang[f"item.{MOD}.{gid}"] = g["name"]
        lang[f"tooltip.{MOD}.{g['category']}"] = g["category_name"]
        lang[f"tooltip.{MOD}.{gid}"] = g.get("from") or f"From {COUNTRIES[g['country']]}"
        write_json(
            DATA / f"horizon/item/{gid}.json",
            {
                "template": "minecraft:stick",
                "max_stack_size": 1,
                "arm_pose": "item" if g["category"] == "pistol" else "crossbow_hold",
            },
        )
        held = [k for k in models[gid] if k in ("body", "bolt", "magazine", "front", "link", "belt")]
        # A magazine that can be changed for another is a layer of its own.
        swaps = "magazine" in held and any(a["slot"] == "magazine" and fits(a, g) for a in attachments.values())
        fixed = [k for k in held if not (swaps and k == "magazine")]
        looks = {"": "gun_materials"} | {f"_{k}": f"gun_materials_{k}" for k in bake.FINISHES if fits(attachments[k], g)}
        for look, sheet in looks.items():
            painted = lambda m: m | {"textures": {k: t.replace("gun_materials/", f"{sheet}/") for k, t in m["textures"].items()}}
            write_json(ASSETS / f"models/item/{gid}{look}.json", painted(item_model([f"{gid}/{k}" for k in fixed], displays[gid])))
            if swaps:
                write_json(ASSETS / f"models/item/{gid}_magazine{look}.json", painted(item_model([f"{gid}/magazine"], displays[gid])))
        for image, look in zip(icons[gid], ("", *(f"_{k}" for k in bake.FINISHES))):
            if look in looks:
                image.save(item / f"{gid}{look}_icon.png")
                write_json(
                    ASSETS / f"models/item/{gid}{look}_icon.json",
                    {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{gid}{look}_icon"}},
                )
        plain = lambda m: {"type": "minecraft:model", "model": f"{MOD}:item/{m}"}
        # The fitted attachments are named in the item's custom model data, one string a slot.
        chosen = lambda index, cases, fallback: {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": index, "cases": cases, "fallback": fallback} if cases else fallback  # the game refuses an empty list
        finished = lambda name, end="": chosen(SLOTS.index("finish"), [{"when": look[1:], "model": plain(f"{name}{look}{end}")} for look in looks if look], plain(f"{name}{end}"))
        layers = [finished(gid)]
        for index, slot in enumerate(SLOTS[:-1]):
            cases = []
            for name, a in attachments.items():
                if a["slot"] == slot and fits(a, g):
                    path = f"fitted/{gid}/{name}"
                    model = item_model([f"fitted_{name}/all"], displays[gid], mount(geometry[gid], slot))
                    write_json(ASSETS / f"models/item/{path}.json", model)
                    cases.append({"when": name, "model": plain(path)})
            if cases:
                own = slot == "magazine" and swaps
                layers.append(chosen(index, cases, finished(f"{gid}_magazine") if own else {"type": "minecraft:empty"}))
        write_json(
            ASSETS / f"items/{gid}.json",
            {
                "model": {
                    "type": "minecraft:select",
                    "property": "minecraft:display_context",
                    "cases": [{"when": ["gui", "ground", "fixed", "on_shelf"], "model": finished(gid, "_icon")}],
                    "fallback": {"type": "minecraft:composite", "models": layers},
                }
            },
        )
    write_json(
        DATA / f"horizon/creative_tab/{MOD}.json",
        {
            "title": f"itemGroup.{MOD}.{MOD}",
            "icon": f"{MOD}:{guns[0]['id']}",
            "items": [f"{MOD}:{n}" for n in [*BENCHES, *(g["id"] for g in guns), *ammo, *attachments, *grenades, *(k for k, g in gear.items() if "wear" not in g and "land" not in g and k not in FIELD and k not in SHELLS)]],
        },
    )
    write_json(
        DATA / "damage_type/bullet.json",
        {"message_id": f"{MOD}.bullet", "exhaustion": 0.1, "scaling": "when_caused_by_living_non_player"},
    )
    # The game checks this tag before it knows the bullet. Were the bullet required, the whole tag
    # would be dropped, and arrows would no longer be projectiles.
    write_json(ROOT / "data/minecraft/tags/damage_type/is_projectile.json", {"values": [{"id": f"{MOD}:{k}", "required": False} for k in ("bullet", "piercing_bullet")]})

    lang[f"subtitles.{MOD}.artillery.fire"] = "Artillery fires"
    lang[f"subtitles.{MOD}.mounted.fire"] = "Machine gun fires"
    lang[f"subtitles.{MOD}.artillery.load"] = "Shell is loaded"
    events = {
        **{f"artillery.fire_{k}": ([(sounds.files(f)[0], p)], f"subtitles.{MOD}.artillery.fire") for k, f, p in (("small", "fire_cannon", 1.5), ("field", "fire_cannon", 1.0), ("mortar", "fire_mortar", 1.0), ("heavy", "fire_cannon", 0.7))},
        "mounted.fire_belt": ([(f, 0.92) for f in sounds.files("fire_mg")], f"subtitles.{MOD}.mounted.fire"),
        "mounted.fire_flak": ([(f, 0.62) for f in sounds.files("fire_mg")], f"subtitles.{MOD}.mounted.fire"),
        "mounted.fire_bofors": ([(sounds.files("fire_cannon")[0], 1.75)], f"subtitles.{MOD}.artillery.fire"),
        "artillery.load": ([(f, 0.7) for f in sounds.files("bolt_bolt_close")], f"subtitles.{MOD}.artillery.load"),
        "blast.far": ([("blast/far", 1.0)], f"subtitles.{MOD}.blast_far"),
        "blast.ring": ([("blast/ring", 1.0)], f"subtitles.{MOD}.blast_ring"),
        "radio.morse": ([("radio/morse", 1.0)], f"subtitles.{MOD}.morse"),
        "radio.ring": ([("radio/ring", 1.0)], f"subtitles.{MOD}.ring"),
        "radio.incoming": ([("radio/incoming", 1.0)], f"subtitles.{MOD}.incoming"),
        **{f"radio.{k}": ([(f"radio/{k}", 1.0)], f"subtitles.{MOD}.music") for k in tunes.TUNES},
        **{f"harmonica.{k}": ([(f"harmonica/{k}", 1.0)], f"subtitles.{MOD}.harmonica") for k in tunes.HARMONICA},
        "base.siren": ([("base/siren", 1.0)], f"subtitles.{MOD}.siren"),
        "base.bell": ([("base/bell", 1.0)], f"subtitles.{MOD}.bell"),
        "kit.whistle": ([("kit/whistle", 1.0)], f"subtitles.{MOD}.whistle"),
        "kit.canopy": ([("kit/canopy", 1.0)], f"subtitles.{MOD}.canopy"),
        "gun.dry_fire": ([("gun/dry_fire", 1.0)], f"subtitles.{MOD}.gun.dry_fire"),
    }
    for g in guns:
        gid = g["id"]
        for event, words in {
            "fire": "fires",
            "fire_quiet": "fires quietly",
            "bolt": "action works",
            "bolt_open": "opens",
            "bolt_close": "closes",
            "clip": "is loaded",
            "round": "is loaded",
        }.items():
            key = f"subtitles.{MOD}.gun.{gid}.{event}"
            lang[key] = f"{g['name']} {words}"
            family = event if event == "fire_quiet" else f"fire_{g['sounds']['fire']}" if event == "fire" else event
            if family not in ("fire_quiet", f"fire_{g['sounds']['fire']}"):
                family = f"{g['sounds']['action']}_{event}"
            pitch = g["sounds"]["pitch"] if event.startswith("fire") else 1.0
            found = GAME_SOUNDS.get(family) or sounds.files(family)
            events[f"gun.{gid}.{event}"] = ([(f, pitch) for f in found], key)
        if "last" in g["sounds"]:
            key = f"subtitles.{MOD}.gun.{gid}.last"
            lang[key] = f"{g['name']}'s clip pings"
            events[f"gun.{gid}.last"] = ([(f, 1.0) for f in sounds.files(g["sounds"]["last"])], key)
    lang[f"subtitles.{MOD}.gun.crack"] = "Bullet cracks past"
    events["gun.crack"] = ([(f"gun/crack_{k}", 1.0) for k in range(3)], f"subtitles.{MOD}.gun.crack")
    named = lambda f: f if ":" in f else f"{MOD}:{f}"
    write_json(
        ASSETS / "sounds.json",
        {k: {"subtitle": sub, "sounds": [{"name": named(f), "pitch": p} if p != 1 else named(f) for f, p in files]} for k, (files, sub) in events.items()},
    )
    lang |= manual.words(lang)
    write_json(DATA / "recipe/field_manual.json", {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ["minecraft:book", "minecraft:iron_nugget"], "result": {"id": f"{MOD}:field_manual", "count": 1}})
    write_json(ASSETS / "lang/en_us.json", lang)


# What the game itself has a good sound for.
GAME_SOUNDS = {"fire_flame": ["minecraft:mob/ghast/fireball4"]}
SLOTS = ["sight", "muzzle", "barrel", "magazine", "under", "stock", "finish"]


def mount(g, slot):
    """Where a slot's part goes on a gun. src/engine/fit.rs says the same."""
    return {
        "sight": (g["side"], *g["rail"]),
        "muzzle": g["muzzle"],
        "barrel": (0, g["lug"], g["muzzle"][2]),
        "magazine": (0, *g["well"]),
        "under": (0, *g["under"]),
        "stock": (0, *g["butt"]),
    }[slot]


# How far along the barrel things hang where it is not at the usual place.
UNDER = {"m1897": -10.5, "mp18": -2.4, "m1_carbine": -2.6, "m1_garand": -3.4, "svt_40": -4.0, "mp40": -5.5}


def measured(gid, module):
    """A gun's geometry, with where things hang below its barrel and hook on its back."""
    g = dict(module.GEOMETRY)
    body = [np.array(f[1], float) for f in module.PARTS["body"]]
    if g["butt"][1] > 10 and max(q[:, 2].max() for q in body) > 10:
        z = UNDER.get(gid, g["under"][1])
        low = [q[:, 1].min() for q in body if q[:, 2].min() <= z <= q[:, 2].max() and (abs(q[:, 0]).min() < 0.7 or q[:, 0].min() < 0 < q[:, 0].max())]
        return g | {"under": (float(min(low)), z)}
    pts = np.concatenate(body)
    back = pts[(pts[:, 1] < -1.8) & (pts[:, 1] > -3.6)]
    return g | {"under": (-0.7, -2.0), "butt": (-2.7, float(back[:, 2].max()))}


def blocks(wooden):
    write_json(ROOT / "data/minecraft/tags/block/mineable/axe.json", {"values": [f"{MOD}:{n}" for n in wooden]})


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--no-sound", action="store_true")
    args = args.parse_args()
    guns = read_guns()
    modules = {g["id"]: importlib.import_module(f"models.{g['id']}") for g in guns}
    displays = {k: m.DISPLAY for k, m in modules.items()}
    # A pistol is held out at arm's length, so its grip lies in the fist and not over the wrist.
    for g in guns:
        if g["category"] == "pistol":
            lower = lambda d: d | {"translation": [d["translation"][0], round(d["translation"][1] - 3.6, 2), round(d["translation"][2] - 2.6, 2)]}
            displays[g["id"]] = {k: lower(v) if k.startswith("thirdperson") else v for k, v in displays[g["id"]].items()}
    geometry = {k: measured(k, m) for k, m in modules.items()}
    attachments, ammo, grenades, gear = (read(f"{n}.json") for n in ("attachments", "ammo", "grenades", "gear"))
    gear |= read("kit.json")
    gear |= ghillies() | horses() | artillery.gear(SHELLS)
    names = [*modules, *(f"fitted_{k}" for k in ATTACHMENT_MODELS)]
    names += [f"gear_{k}" for k in (*shapes.GRENADES, *kit.ITEMS, "flare_pistol", *headgear(), *cuts.hats())]
    names += [f"kit_{k}" for k in kit.WORN]
    names += [f"spent_{k}" for k in spent.PIECES]
    names += [f"worn_{k}" for k in (*raised(), *cuts.raised())]
    names += [f"gear_{k}" for k in SHELLS] + [f"placed_{k}" for k in PIECES]
    with ProcessPoolExecutor(6) as pool:
        models = dict(zip(names, pool.map(bake_all, names)))
        shown = ("body", "bolt", "magazine", "front", "link", "belt")
        icons = dict(zip(modules, pool.map(gun_icons, [[m for k, m in models[g].items() if k in shown] for g in modules])))
    write_rust(ROOT / "src/weapons.rs", rust_weapons(guns, geometry))
    sheets, placed_in = {}, {}
    for k in ("gun", "gear", "worn", "placed", "kit"):
        sheets[k], some = bake.sheet({name: m for name, m in models.items() if kind(name) == k}, entity=k != "gear")
        placed_in |= some
    of_guns = {name: m for name, m in models.items() if kind(name) == "gun"}
    for k in bake.FINISHES:
        sheets[f"gun_{k}"] = bake.sheet(of_guns, whole=bake.finished(k))[0]
    write_bytes(ROOT / "src/meshes.bin", meshes_file({name: placed_in[name] for name in models}))
    find_tiles(sheets, placed_in)
    write_rust(ROOT / "src/attachments.rs", rust_attachments(guns, attachments))
    write_rust(ROOT / "src/recipes.rs", rust_recipes(guns, attachments, ammo, grenades, gear))
    write_rust(ROOT / "src/designs.rs", designs.rust())
    write_rust(ROOT / "src/cuts.rs", cuts.rust(GROUPS["wool"]))
    write_rust(ROOT / "src/grenades.rs", rust_grenades(grenades, gear))
    write_rust(ROOT / "src/pieces.rs", artillery.rust(PIECES, SHELLS, placed.PIECES))
    content(guns, icons, models, sheets, displays, geometry, attachments, ammo, grenades, gear)
    write_rust(ROOT / "src/pages.rs", manual.rust(DATA / "recipe", GROUPS))
    synth.write(ASSETS / "sounds")
    rows = "".join(f'    ("{k}", {tunes.ticks(k)}),\n' for k in tunes.TUNES)
    head = "//! Written by tools/generate.py from tools/tunes.py. Do not edit.\n\n"
    alone = "".join(f'    ("{k}", {tunes.ticks(k, tunes.alone(k))}),\n' for k in tunes.HARMONICA)
    letters = "".join(f'    ("{by}", "{item}", {n}),\n' for by, item, n, _ in camp.LETTERS)
    more = f"\n/// The same for a harmonica.\npub const HARMONICA: [(&str, i64); {len(tunes.HARMONICA)}] = [\n{alone}];\n\n/// The letters from home of tools/camp.py: who writes, what is in the parcel and how many.\npub const LETTERS: [(&str, &str, i32); {len(camp.LETTERS)}] = [\n{letters}];\n"
    note = "/// The tunes of a radio set, and how long each is, in ticks.\n"
    write_text(ROOT / "src/tunes.rs", f"{head}{note}pub const TUNES: [(&str, i64); {len(tunes.TUNES)}] = [\n{rows}];\n{more}")
    if not args.no_sound:
        sounds.write(ASSETS / "sounds")


if __name__ == "__main__":
    main()
