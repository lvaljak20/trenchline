"""The guns that stand on the ground: their blocks and items, and src/pieces.rs."""

import json

STACKS = {"flak": 64, "bofors": 64}  # how many shells of a class lie on each other, if not 16
MOD = "trenchline"
CLASSES = {"small": "37 mm shells", "field": "field shells", "mortar": "mortar bombs", "heavy": "heavy shells", "belt": "rifle rounds", "flak": "2 cm shells", "rocket": "artillery rockets", "bofors": "4 cm shells"}
# Boxes, in blocks, that one walks into and points at. The model is larger.
SHAPES = {
    "field": [[0.1, 0, 0.1, 0.9, 1.1, 0.9]],
    "small": [[0.2, 0, 0.2, 0.8, 0.8, 0.8]],
    "mortar": [[0.1, 0, 0.1, 0.9, 0.7, 0.9]],
    "heavy": [[0, 0, 0, 1, 1.5, 1]],
    "belt": [[0.2, 0, 0.2, 0.8, 0.8, 0.8]],
    "flak": [[0.1, 0, 0.1, 0.9, 1.3, 0.9]],
    "bofors": [[0.1, 0, 0.1, 0.9, 1.4, 0.9]],
    "radar": [[0.1, 0, 0.1, 0.9, 1.5, 0.9]],
    "rocket": [[0.1, 0, 0.1, 0.9, 0.95, 0.9]],
}
OWN_SHAPES = {"flak_36": [[0, 0, 0, 1, 1.5, 1]], "type_92_gun": SHAPES["small"]}
MESSAGES = {
    "gun_taken": "Someone is already at this gun.",
    "gun_wrong": "This gun fires %s.",
    "gun_full": "It is loaded already.",
    "gun_none": "You carry no %s.",
    "gun_loads": "You load for the gunner. They fire faster with you.",
    "leaflet_0": "A leaflet lands on you: \"Come over! We have warm soup.\"",
    "leaflet_1": "A leaflet lands on you: \"Your general sleeps in a real bed. Do you?\"",
    "leaflet_2": "A leaflet lands on you: \"This could have been a shell.\"",
    "leaflet_3": "A leaflet lands on you: \"Lost: one cat. Answers to Bertha.\"",
}

# What is on the screen at a gun, on its map and on the radar's.
HUD = {
    "gun_ready": "Ready", "gun_empty": "Not loaded", "no_shells": "No shells", "too_far": "Too far", "too_near": "Too near", "laid": "Laid on",
    "splash": "Splash", "wheel": "Wheel", "gun_fire": "Fire", "gun_load": "Load", "gun_shell": "Next shell", "gun_map": "Map and coordinates",
    "gun_high": "High arc", "gun_flat": "Flat arc", "gun_leave": "Leave", "gun_by_eye": "Aim by eye", "mark": "Mark target",
    "gun_zoom": "Zoom", "gun_reload": "Reload", "gun_loader": "Loader", "gun_rounds": "Next rounds",
}
SCREEN = {
    "lay": "Lay the gun", "by_eye": "Aim by eye", "arc_high": "High arc", "arc_flat": "Flat arc", "targets": "Targets",
    "no_targets": "Nothing in sight", "no_radar": "No radar near", "in_range": "In range", "too_far": "Too far", "too_near": "Too near",
    "map_hint": "Click the map to aim there. Wheel: zoom.", "scope_hint": "Click a target to mark it for the guns.",
    "enemy": "Enemy", "player": "Player", "friend": "Friend", "flyer": "Flyer", "shell": "Shell",
}
KEYS = {"map": "Gun: Map and Coordinates", "arc": "Gun: High or Flat Arc", "by_eye": "Gun: Aim by Eye"}


def lang():
    out = {f"message.{MOD}.{k}": v for k, v in MESSAGES.items()}
    for kind, all_ in (("hud", HUD), ("screen", SCREEN), ("key", KEYS)):
        out |= {f"{kind}.{MOD}.{k}": v for k, v in all_.items()}
    return out | {f"class.{MOD}.{k}": v for k, v in CLASSES.items()} | {f"itemGroup.{MOD}.artillery": "Trenchline: Artillery"}


def gear(shells):
    """The shells as gear.json has its things."""
    out = {}
    for name, s in shells.items():
        assert set(s) == {"name", "class", "fill", "count", "recipe"} | (set(s) & {"blast", "shrapnel", "cloud", "pierce", "canister"}), name
        note = {
            "he": "Explodes where it lands.",
            "ap": "Goes through three blocks of wall and all who stand behind them. Hardly explodes.",
            "canister": "A giant shotgun shell: sweeps all before the gun, 40 blocks far.",
            "star": "Opens over its target and hangs there on a parachute, and lights up the ground.",
            "leaflets": "Rains paper on the enemy. Hurts only their feelings.",
            "shrapnel": "Bursts in the air and throws steel balls down and forward.",
            "smoke": "Makes a wall of smoke where it lands.",
            "gas": "Lets out gas where it lands. Mind the wind.",
        }[s["fill"]].replace(" Mind the wind.", "")
        out[name] = {"name": s["name"], "note": f"For {CLASSES[s['class']].split(' ')[0] if s['class'] == 'small' else s['class']} guns. {note}".replace("mortar guns", "mortars").replace("heavy guns", "Big Bertha and the Paris Gun").replace("rocket guns", "the Nebelwerfer and the Katyusha").replace("bofors guns", "the Bofors gun"), "tab": "ammunition", "stack": STACKS.get(s["class"], 16), "count": s["count"], "recipe": s["recipe"]}
    return out


def rust(pieces, shells, shapes):
    f = lambda v: repr(float(v))
    kind = lambda k: k.title()
    out = [
        "//! Guns that stand on the ground and their shells, from weapons/artillery.json.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::engine::artillery::{Class, Load, Piece, Rapid, Shell};",
        "use crate::engine::cloud::Kind;",
        "",
        "pub static PIECES: &[Piece] = &[",
    ]
    for name, p in pieces.items():
        if p["class"] == "radar":
            continue
        height, muzzle = shapes[name][1:]
        low, high = p["elevation"]
        rapid = "None"
        if "belt" in p:
            assert {"every", "damage", "range", "spread", "heat_shots", "sight"} <= set(p), name
            up, back = p["sight"]
            rapid = f'Some(Rapid {{ belt: {p["belt"]}, every: {p["every"]}, damage: {f(p["damage"])}, range: {f(p["range"])}, spread: {f(p["spread"])}, heat: {f(round(1 / p["heat_shots"], 6))}, sight: [{f(up)}, {f(back)}] }})'
        out.append(
            f'    Piece {{ id: "{name}", class: Class::{kind(p["class"])}, low: {f(low)}, high: {f(high)}, turn: {f(p["turn"])}, '
            f'speed: {f(p.get("speed", 10))}, reload: {p["reload"]}, power: {f(p.get("power", 1))}, fuse: {str(p.get("fuse", False)).lower()}, salvo: {p.get("salvo", 1)}, height: {f(height / 10)}, muzzle: {f(muzzle / 10)}, rapid: {rapid} }},'
        )
    out += ["];", "", "pub static SHELLS: &[Shell] = &["]
    for name, s in shells.items():
        if "blast" in s:
            load = f"Load::Blast {{ damage: {f(s['blast'][0])}, radius: {f(s['blast'][1])} }}"
        elif "shrapnel" in s:
            load = f"Load::Shrapnel {{ damage: {f(s['shrapnel'][0])}, reach: {f(s['shrapnel'][1])} }}"
        elif "pierce" in s:
            load = f"Load::Pierce {{ damage: {f(s['pierce'][0])}, blocks: {f(s['pierce'][1])} }}"
        elif "canister" in s:
            load = f"Load::Canister {{ damage: {f(s['canister'][0])}, reach: {f(s['canister'][1])} }}"
        elif s["fill"] in ("star", "leaflets"):
            load = f"Load::{kind(s['fill'])}"
        else:
            load = f"Load::Cloud(Kind::{kind(s['cloud'])})"
        out.append(f'    Shell {{ id: "{name}", class: Class::{kind(s["class"])}, load: {load} }},')
    return "\n".join([*out, "];", ""])


SHOWN = {
    "firstperson_righthand": {"rotation": [5, 35, 0], "translation": [2, 3, -1], "scale": [0.3] * 3},
    "firstperson_lefthand": {"rotation": [5, 35, 0], "translation": [2, 3, -1], "scale": [0.3] * 3},
    "thirdperson_righthand": {"rotation": [60, 30, 0], "translation": [0, 3, 1], "scale": [0.3] * 3},
    "thirdperson_lefthand": {"rotation": [60, 30, 0], "translation": [0, 3, 1], "scale": [0.3] * 3},
    "ground": {"translation": [0, 4, 0], "scale": [0.3] * 3},
}


def write(root, write_json, pieces, shells, item_model, words):
    """The blocks, their items' models and the creative tab. The icons are the caller's."""
    assets, data = root / "assets" / MOD, root / "data" / MOD
    words |= lang()
    for name, p in pieces.items():
        words[f"block.{MOD}.{name}"] = p["name"]
        words[f"tooltip.{MOD}.{name}"] = p["note"]
        heavy = p["class"] == "heavy"
        block = {
            "template": "minecraft:iron_block",
            "properties": {"hardness": 5.0 if heavy else 3.0, "explosion_resistance": 1200.0 if heavy else 9.0, "sounds": "minecraft:iron_block", "requires_tool": False, "occludes": False},
            "shapes": {"default": OWN_SHAPES.get(name, SHAPES[p["class"]])},
        }
        write_json(data / f"horizon/block/{name}.json", block)
        # The block itself draws nothing: src/client/guns.rs does.
        write_json(assets / f"models/block/{name}.json", {"textures": {"particle": "minecraft:block/iron_block"}, "elements": []})
        write_json(assets / f"blockstates/{name}.json", {"variants": {"": {"model": f"{MOD}:block/{name}"}}})
        write_json(assets / f"models/item/{name}.json", item_model([f"placed_{name}/{k}" for k in ("carriage", "cradle", "barrel")], SHOWN))
        write_json(assets / f"models/item/{name}_icon.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}_icon"}})
        plain = lambda m: {"type": "minecraft:model", "model": f"{MOD}:item/{m}"}
        cases = [{"when": ["gui", "fixed", "on_shelf"], "model": plain(f"{name}_icon")}]
        write_json(assets / f"items/{name}.json", {"model": {"type": "minecraft:select", "property": "minecraft:display_context", "cases": cases, "fallback": plain(name)}})
        pool = {"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"{MOD}:{name}"}], "condition": {"type": "minecraft:survives_explosion"}}
        write_json(data / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": [pool]})
    write_json(data / "horizon/creative_tab/artillery.json", {"title": f"itemGroup.{MOD}.artillery", "icon": f"{MOD}:french_75", "items": [f"{MOD}:{n}" for n in [*pieces, *shells]]})
    path = root / "data/minecraft/tags/block/mineable/pickaxe.json"
    values = json.loads(path.read_text("utf-8"))["values"]
    write_json(path, {"values": values + [{"id": f"{MOD}:{n}", "required": False} for n in pieces]})
