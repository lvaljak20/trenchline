"""Writes everything that follows from weapons/*.json and tools/models/*.py.

    pip install pillow numpy scipy imageio-ffmpeg
    python tools/generate.py            # everything
    python tools/generate.py --no-sound # skip the sounds, which take the longest

Do not edit what it writes: src/weapons.rs, src/models.rs, assets/ and data/.
"""

import argparse
import importlib
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import sounds  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
MOD = "trenchline"
ASSETS = ROOT / "assets" / MOD
DATA = ROOT / "data" / MOD

# The materials texture is a 4 by 4 grid of 16-pixel tiles.
TILES = 4
MATERIALS = {
    "wood": (0, (122, 76, 42), "grain"),
    "wood_dark": (1, (92, 55, 30), "grain"),
    "steel": (2, (104, 108, 114), "brushed"),
    "steel_dark": (3, (58, 61, 67), "brushed"),
    "brass": (4, (196, 154, 70), "brushed"),
    "copper": (5, (178, 104, 66), "brushed"),
    "black": (6, (28, 29, 32), "brushed"),
}
# Pixels of texture to a model unit.
DENSITY = 2.0


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8", newline="\n")


def write_text(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


# ---------------------------------------------------------------- textures


def materials():
    rng = np.random.default_rng(1914)
    size = TILES * 16
    img = np.zeros((size, size, 4), np.uint8)
    for index, base, style in MATERIALS.values():
        base = np.array(base, float)
        if style == "grain":  # lines along the tile's width
            lines = rng.normal(0, 0.09, (16, 1)).repeat(16, 1)
            shade = 1 + lines + rng.normal(0, 0.035, (16, 16))
        else:
            shade = 1 + rng.normal(0, 0.03, (16, 16)) + rng.normal(0, 0.02, (16, 1))
        tile = np.clip(base * shade[..., None], 0, 255)
        x, y = index % TILES * 16, index // TILES * 16
        img[y : y + 16, x : x + 16, :3] = tile
        img[y : y + 16, x : x + 16, 3] = 255
    return Image.fromarray(img)


def muzzle_flash():
    n = 32
    y, x = np.mgrid[0:n, 0:n] - (n - 1) / 2
    r, a = np.hypot(x, y) / (n / 2), np.arctan2(y, x)
    reach = 0.42 + 0.34 * np.abs(np.cos(2.5 * a)) ** 3 + 0.16 * np.abs(np.sin(4 * a + 0.6)) ** 4
    heat = np.clip(1 - r / reach, 0, 1)
    rgb = np.stack([np.full_like(heat, 255), 170 + 85 * heat**0.6, 60 + 195 * heat**1.2], -1)
    alpha = np.where(heat > 0.04, 255, 0)
    return Image.fromarray(np.dstack([rgb, alpha]).astype(np.uint8))


# ---------------------------------------------------------------- box models

FACES = {
    # corners in Minecraft's order for a baked box, and the axes its texture runs along
    "down": ([5, 4, 0, 1], (0, 2), (0, -1, 0)),
    "up": ([2, 3, 7, 6], (0, 2), (0, 1, 0)),
    "west": ([0, 4, 7, 3], (2, 1), (-1, 0, 0)),
    "north": ([1, 0, 3, 2], (0, 1), (0, 0, -1)),
    "east": ([5, 1, 2, 6], (2, 1), (1, 0, 0)),
    "south": ([4, 5, 6, 7], (0, 1), (0, 0, 1)),
}


def face_uv(box, face):
    """The face's rectangle in the materials texture, in pixels. Grain runs along the longer side."""
    size = [b - a for a, b in zip(box["from"], box["to"])]
    ax, ay = FACES[face][1]
    w = min(15.0, max(1.0, size[ax] * DENSITY))
    h = min(15.0, max(1.0, size[ay] * DENSITY))
    index = MATERIALS[box["material"]][0]
    seed = sum(ord(c) for c in face) + int(sum(abs(v) for v in box["from"]) * 10)
    u = index % TILES * 16 + (seed * 7 % 16) / 16 * (15.5 - w) + 0.25
    v = index // TILES * 16 + (seed * 5 % 16) / 16 * (15.5 - h) + 0.25
    return [round(n, 3) for n in (u, v, u + w, v + h)]


def corners(box):
    (x0, y0, z0), (x1, y1, z1) = box["from"], box["to"]
    pts = np.array(
        [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        float,
    )
    return turn(pts, box)


def turn(pts, box, normal=False):
    if not box.get("pitch"):
        return pts
    a = np.radians(box["pitch"])
    c, s = np.cos(a), np.sin(a)
    m = np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
    pivot = np.zeros(3) if normal else np.array(box["pivot"], float)
    return (pts - pivot) @ m.T + pivot


def item_model(parts, display):
    elements = []
    for box in (b for part in parts.values() for b in part):
        el = {
            "from": [round(v + 8, 4) for v in box["from"]],
            "to": [round(v + 8, 4) for v in box["to"]],
            "faces": {},
        }
        for face in FACES:
            uv = [round(v / TILES, 4) for v in face_uv(box, face)]
            el["faces"][face] = {"uv": uv, "texture": "#materials"}
        if box.get("pitch"):
            el["rotation"] = {"origin": [v + 8 for v in box["pivot"]], "axis": "x", "angle": box["pitch"]}
        elements.append(el)
    return {
        "textures": {"materials": f"{MOD}:item/gun_materials", "particle": f"{MOD}:item/gun_materials"},
        "elements": elements,
        "display": display,
    }


def icon(parts, size=32, over=8):
    """The gun from its right side, muzzle to the upper right, as Minecraft draws tools."""
    n = size * over
    img = np.zeros((n, n, 4), np.uint8)
    depth = np.full((n, n), -np.inf)
    s = np.sqrt(0.5)
    boxes = [b for part in parts.values() for b in part]
    every = np.concatenate([corners(b) for b in boxes])
    side = lambda p: np.stack([(-p[:, 2] - p[:, 1]) * s, (-p[:, 2] + p[:, 1]) * s], -1)
    lo, hi = side(every).min(0), side(every).max(0)
    scale = (size - 1) * over / (hi - lo).max()
    middle = (lo + hi) / 2
    # Thin parts would vanish at 32 pixels, so the gun is drawn a little taller than it is.
    for box in sorted(boxes, key=lambda b: b["to"][0]):
        pts = corners(box)
        quad = side(pts[[5, 1, 2, 6]])
        quad = (quad - middle) * scale + n / 2
        colour = np.array(MATERIALS[box["material"]][1], float)
        light = 0.92 + 0.16 * (box["to"][1] > 0)
        fill(img, depth, quad, np.clip(colour * light, 0, 255), box["to"][0])
    small = Image.fromarray(img[::-1]).resize((size, size), Image.BOX)
    a = np.array(small)
    solid = a[..., 3] > 90
    out = np.zeros_like(a)
    out[solid] = a[solid]
    out[solid, 3] = 255
    # Undo the darkening of pixels the gun only half covers.
    big = np.array(Image.fromarray(img[::-1])).reshape(size, over, size, over, 4)
    weight = (big[..., 3] > 0).sum((1, 3))
    total = (big[..., :3] * (big[..., 3:] > 0)).sum((1, 3))
    out[solid, :3] = (total[solid] / weight[solid][:, None]).astype(np.uint8)
    return Image.fromarray(outline(out))


def fill(img, depth, quad, colour, z):
    n = img.shape[0]
    y, x = np.mgrid[0:n, 0:n] + 0.5
    sign = None
    inside = np.ones((n, n), bool)
    for i in range(4):
        a, b = quad[i], quad[(i + 1) % 4]
        side = (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
        if sign is None:
            c = quad[(i + 2) % 4]
            sign = np.sign((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
        inside &= side * sign >= 0
    inside &= z >= depth
    depth[inside] = z
    img[inside, :3] = colour
    img[inside, 3] = 255


def outline(a):
    """Darkens the lower right edge, as vanilla's items have it."""
    solid = a[..., 3] > 0
    below = np.pad(solid, 1)[2:, 1:-1]
    right = np.pad(solid, 1)[1:-1, 2:]
    edge = solid & (~below | ~right)
    a[edge, :3] = (a[edge, :3] * 0.62).astype(np.uint8)
    return a


def rust_models(models):
    out = [
        "//! The guns' boxes, for drawing them in first person with moving parts.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "/// A face: its corners, normal and texture, in texels and 0 to 1.",
        "pub struct Face {",
        "    pub corners: [[f32; 3]; 4],",
        "    pub normal: [f32; 3],",
        "    pub uv: [f32; 4],",
        "}",
        "",
        "pub struct Part {",
        "    pub name: &'static str,",
        "    pub faces: &'static [Face],",
        "}",
        "",
    ]
    num = lambda v: repr(round(float(v), 4) + 0.0)
    arr = lambda vs: "[" + ", ".join(num(v) for v in vs) + "]"
    for name, parts in models.items():
        out.append(f"pub static {name.upper()}: &[Part] = &[")
        for part, boxes in parts.items():
            out += ["    Part {", f'        name: "{part}",', "        faces: &["]
            for box in boxes:
                pts = corners(box)
                for face, (order, _, normal) in FACES.items():
                    n = turn(np.array([normal], float), box, normal=True)[0]
                    uv = [v / (TILES * 16) for v in face_uv(box, face)]
                    out.append(
                        "            Face { corners: ["
                        + ", ".join(arr(pts[i]) for i in order)
                        + f"], normal: {arr(n)}, uv: {arr(uv)} }},"
                    )
            out += ["        ],", "    },"]
        out += ["];", ""]
    return "\n".join(out)


# ---------------------------------------------------------------- weapons


def read_guns():
    """The guns, each with what its category gives it. A gun's own file may set any of it instead."""
    folder = ROOT / "weapons"
    categories = json.loads((folder / "categories.json").read_text("utf-8"))
    guns = []
    for path in sorted(folder.glob("*.json")):
        if path.name != "categories.json":
            gun = json.loads(path.read_text("utf-8"))
            category = dict(categories[gun["category"]])
            gun["category_name"] = category.pop("name")
            guns.append(category | gun)
    return guns


def rust_weapons(guns):
    out = [
        "//! The guns' numbers, from weapons/*.json.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::engine::spec::{GunSpec, RecoilSpec, ReloadSpec, SpreadSpec};",
        "",
    ]
    f = lambda v: repr(float(v))
    for g in guns:
        r, s, k = g["reload"], g["spread"], g["recoil"]
        out.append(f"""pub static {g['id'].upper()}: GunSpec = GunSpec {{
    id: "{g['id']}",
    ammo: "{g['ammo']}",
    magazine: {g['magazine']},
    damage: {f(g['damage'])},
    headshot_multiplier: {f(g['headshot_multiplier'])},
    range: {f(g['range'])},
    falloff_start: {f(g['effective_range'])},
    falloff_end_multiplier: {f(g['damage_at_range'])},
    bolt_ticks: {g['bolt_ticks']},
    draw_ticks: {g['draw_ticks']},
    reload: ReloadSpec {{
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
    }},
    recoil: RecoilSpec {{
        pitch: {f(k['pitch'])},
        yaw: {f(k['yaw'])},
        aim_multiplier: {f(k['aim_multiplier'])},
        recovery: {f(k['recovery'])},
    }},
    aim_seconds: {f(g['aim_seconds'])},
    aim_zoom: {f(g['aim_zoom'])},
}};
""")
    names = ", ".join("&" + g["id"].upper() for g in guns)
    out.append(f"pub static GUNS: &[&GunSpec] = &[{names}];\n")
    return "\n".join(out)


def rifle_round():
    """Two cartridges side by side, points to the upper right."""
    img = np.zeros((16, 16, 4), np.uint8)
    brass, light, tip, tip_light = (190, 146, 62), (232, 196, 112), (168, 92, 60), (206, 128, 90)
    for ox, oy in ((-3, -3), (2, 2)):
        for x in range(16):
            for y in range(16):
                along, across = x - ox + (15 - y) + oy, x - ox - (15 - y) - oy
                if 8 <= along <= 21 and abs(across) <= (2 if along <= 16 else 1 if along <= 20 else 0):
                    lit = across < 0
                    colour = (light if lit else brass) if along <= 16 else (tip_light if lit else tip)
                    img[y, x] = (*colour, 255)
    return Image.fromarray(outline(img))


def tooltip(gun):
    """The lines under the gun's name: its category, then its numbers."""
    line = lambda key, colour, *values: {
        "translate": f"tooltip.{MOD}.{key}",
        "with": [f"{v:g}" for v in values],
        "color": colour,
        "italic": False,
    }
    return [
        line(gun["category"], "gold"),
        line("damage", "gray", gun["damage"]),
        line("range", "gray", gun["effective_range"], gun["range"]),
        line("magazine", "gray", gun["magazine"]),
    ]


def content(guns, models, displays):
    item = ASSETS / "textures" / "item"
    entity = ASSETS / "textures" / "entity"
    item.mkdir(parents=True, exist_ok=True)
    entity.mkdir(parents=True, exist_ok=True)
    # The item sheet is for the model in hands and on the ground, the entity one for first person.
    materials().save(item / "gun_materials.png")
    materials().save(entity / "gun_materials.png")
    muzzle_flash().save(entity / "muzzle_flash.png")
    rifle_round().save(item / "rifle_round.png")

    lang = {
        f"itemGroup.{MOD}.{MOD}": "Trenchline",
        f"item.{MOD}.rifle_round": "Rifle Round",
        f"tooltip.{MOD}.damage": "Damage: %s",
        f"tooltip.{MOD}.range": "Range: %s blocks (maximum %s)",
        f"tooltip.{MOD}.magazine": "Magazine: %s rounds",
        f"key.{MOD}.reload": "Reload",
        f"key.categories.{MOD}": "Trenchline",
        f"death.attack.{MOD}.bullet": "%1$s was shot",
        f"death.attack.{MOD}.bullet.player": "%1$s was shot by %2$s",
        f"death.attack.{MOD}.bullet.item": "%1$s was shot by %2$s using %3$s",
        f"subtitles.{MOD}.gun.dry_fire": "Gun clicks",
    }
    write_json(DATA / "horizon/item/rifle_round.json", {"template": "minecraft:iron_nugget", "max_stack_size": 64})
    write_json(ASSETS / "items/rifle_round.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/rifle_round"}})
    write_json(
        ASSETS / "models/item/rifle_round.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/rifle_round"}},
    )
    for g in guns:
        gid = g["id"]
        lang[f"item.{MOD}.{gid}"] = g["name"]
        lang[f"tooltip.{MOD}.{g['category']}"] = g["category_name"]
        write_json(
            DATA / f"horizon/item/{gid}.json",
            {
                "template": "minecraft:stick",
                "max_stack_size": 1,
                "arm_pose": "crossbow_hold",
                "components": {"minecraft:lore": tooltip(g)},
            },
        )
        held = {k: v for k, v in models[gid].items() if k in ("body", "bolt")}
        write_json(ASSETS / f"models/item/{gid}.json", item_model(held, displays[gid]))
        icon(held).save(item / f"{gid}_icon.png")
        write_json(
            ASSETS / f"models/item/{gid}_icon.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{gid}_icon"}},
        )
        plain = lambda m: {"type": "minecraft:model", "model": f"{MOD}:item/{m}"}
        write_json(
            ASSETS / f"items/{gid}.json",
            {
                "model": {
                    "type": "minecraft:select",
                    "property": "minecraft:display_context",
                    "cases": [{"when": ["gui", "ground", "fixed", "on_shelf"], "model": plain(f"{gid}_icon")}],
                    "fallback": plain(gid),
                }
            },
        )
    write_json(
        DATA / f"horizon/creative_tab/{MOD}.json",
        {
            "title": f"itemGroup.{MOD}.{MOD}",
            "icon": f"{MOD}:{guns[0]['id']}",
            "items": [f"{MOD}:{g['id']}" for g in guns] + [f"{MOD}:rifle_round"],
        },
    )
    write_json(
        DATA / "damage_type/bullet.json",
        {"message_id": f"{MOD}.bullet", "exhaustion": 0.1, "scaling": "when_caused_by_living_non_player"},
    )
    # The game checks this tag before it knows the bullet. Were the bullet required, the whole tag
    # would be dropped, and arrows would no longer be projectiles.
    write_json(ROOT / "data/minecraft/tags/damage_type/is_projectile.json", {"values": [{"id": f"{MOD}:bullet", "required": False}]})

    events = {
        "gun.dry_fire": (["gun/dry_fire"], f"subtitles.{MOD}.gun.dry_fire"),
    }
    for g in guns:
        gid = g["id"]
        for event, words in {
            "fire": "fires",
            "bolt": "bolt works",
            "bolt_open": "bolt opens",
            "bolt_close": "bolt closes",
            "clip": "is loaded",
            "round": "is loaded",
        }.items():
            key = f"subtitles.{MOD}.gun.{gid}.{event}"
            lang[key] = f"{g['name'].split()[0]} {words}"
            events[f"gun.{gid}.{event}"] = ([f"gun/{gid}/{event}"], key)
    write_json(
        ASSETS / "sounds.json",
        {k: {"subtitle": sub, "sounds": [f"{MOD}:{f}" for f in files]} for k, (files, sub) in events.items()},
    )
    write_json(ASSETS / "lang/en_us.json", lang)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--no-sound", action="store_true")
    args = args.parse_args()
    guns = read_guns()
    modules = {g["id"]: importlib.import_module(f"models.{g['id']}") for g in guns}
    models = {k: m.PARTS for k, m in modules.items()}
    displays = {k: m.DISPLAY for k, m in modules.items()}
    write_text(ROOT / "src/weapons.rs", rust_weapons(guns))
    write_text(ROOT / "src/models.rs", rust_models(models))
    subprocess.run(["rustfmt", "--edition", "2024", ROOT / "src/weapons.rs", ROOT / "src/models.rs"], check=True)
    content(guns, models, displays)
    if not args.no_sound:
        sounds.write(ASSETS / "sounds/gun", [g["id"] for g in guns])


if __name__ == "__main__":
    main()
