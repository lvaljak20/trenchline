"""What engineers build: props that hold a tunnel up, and the decks of a bridge. What trench.py makes of them.

A block's front looks north. Lengths are in sixteenths of a block."""

MOD = "trenchline"
WOOD = "minecraft:oak_planks"
TURNED = "white_glazed_terracotta"

# name, template, hardness, blast resistance, sound
BLOCKS = {
    "tunnel_prop": ("Tunnel Prop", TURNED, 1.5, 8, WOOD),
    "bridge_deck": ("Bridge Deck", TURNED, 1.2, 4, WOOD),
}
POSTS = [[0, 0, 0.36, 0.14, 1, 0.64], [0.86, 0, 0.36, 1, 1, 0.64]]
SIDEWAYS = [[0.36, 0, 0, 0.64, 1, 0.14], [0.36, 0, 0.86, 0.64, 1, 1]]
BEAM, ACROSS = [0, 0.78, 0.34, 1, 1, 0.66], [0.34, 0.78, 0, 0.66, 1, 1]
SHAPES = {"tunnel_prop": POSTS, "bridge_deck": [[0, 0.8125, 0, 1, 1, 1]]}
OWN = {
    "tunnel_prop": {
        "state_properties": {"part": {"type": "enum", "values": ["posts", "beam"]}},
        "default_state": {"part": "posts"},
        "shapes": {
            "properties": ["facing", "part"],
            "values": {
                f"{f},{p}": (POSTS if f in ("north", "south") else SIDEWAYS) + ([BEAM if f in ("north", "south") else ACROSS] if p == "beam" else [])
                for f in ("north", "south", "east", "west")
                for p in ("posts", "beam")
            },
            "default": POSTS,
        },
    }
}
# One walks between the posts, though the gap is narrow.
WALKED_INTO = ("tunnel_prop",)
NOTES = {
    "tunnel_prop": "Holds the earth over a tunnel up, two blocks to each side, when shells hit above. One use sets them from the floor to the roof.",
    "bridge_deck": "Use it on the edge of a trench: it reaches across, up to 12 blocks. Sneak and use it with an empty hand to take the bridge up.",
}
LOOT, SHOWN = {}, {"tunnel_prop": "tunnel_prop_beam"}
KEYS = {}
RECIPES = {"tunnel_prop": (["PPP", "K K", "K K"], 4), "bridge_deck": (["PPP", "KTK"], 6)}


def textures(grain):
    return {}


def models(box, thing, tex):
    wood = {"all": "minecraft:block/stripped_spruce_log", "plank": "minecraft:block/spruce_planks", "steel": f"{MOD}:block/wire_steel", "particle": "minecraft:block/spruce_planks"}
    posts = [box(x, 0, 6, x + 2.2, 16, 10) for x in (0, 13.8)]
    beam = [box(x, 0, 6, x + 2.2, 12.6, 10) for x in (0, 13.8)]
    beam += [box(0, 12.6, 5.4, 16, 16, 10.6, "plank"), box(0, 15.2, 1, 16, 16, 5.4, "plank"), box(0, 15.2, 10.6, 16, 16, 15, "plank")]
    # A short brace in each corner, and the iron dogs that hold the beam.
    for x, angle in ((2.2, 45), (12.2, -45)):
        brace = box(x, 9.2, 7.2, x + 1.6, 13.8, 8.8)
        brace["rotation"] = {"origin": [x + 0.8, 11.5, 8], "axis": "z", "angle": -angle}
        beam.append(brace)
    beam += [box(x, 11.6, 5.2, x + 0.8, 14.4, 5.5, "steel") for x in (0.8, 14.4)]
    # Planks across the way, not all cut alike, on two bearers, with nails.
    deck = []
    for i in range(4):
        short = (0, 0.5, 0.2, 0.7)[i]
        deck.append(box(short, 14, i * 4 + 0.15, 16 - (0.7 - short), 16 - (i % 2) * 0.3, i * 4 + 3.85, "plank"))
        deck += [box(x, 16 - (i % 2) * 0.3, i * 4 + 1.7, x + 0.6, 16.15 - (i % 2) * 0.3, i * 4 + 2.3, "steel") for x in (2.7, 12.7)]
    deck += [box(x, 12, 0, x + 2, 14, 16) for x in (2, 12)]
    return {"tunnel_prop_posts": thing(posts, wood), "tunnel_prop_beam": thing(beam, wood), "bridge_deck": thing(deck, wood)}


def states(one, facing):
    turns = {"north": 0, "east": 90, "south": 180, "west": 270}
    look = lambda name, y: one(name, **({"y": y} if y else {}))
    return {
        "tunnel_prop": {"variants": {f"facing={f},part={p}": look(f"tunnel_prop_{p}", y) for f, y in turns.items() for p in ("posts", "beam")}},
        "bridge_deck": {"variants": {f"facing={f}": look("bridge_deck", y) for f, y in turns.items()}},
    }
