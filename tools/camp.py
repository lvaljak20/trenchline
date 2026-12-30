"""The field hospital and what makes a trench a home: what trench.py makes of their blocks.

A block's front looks north. Lengths are in sixteenths of a block."""

import numpy as np

MOD = "trenchline"
WOOD, METAL, CLOTH = "minecraft:oak_planks", "minecraft:iron_block", "minecraft:white_wool"
TURNED = "white_glazed_terracotta"

# name, template, hardness, blast resistance, sound
BLOCKS = {
    "operating_table": ("Operating Table", TURNED, 1.5, 4, METAL),
    "medicine_cabinet": ("Medicine Cabinet", "barrel", 1.5, 4, WOOD),
    "hospital_screen": ("Hospital Screen", TURNED, 0.5, 1, CLOTH),
    "trench_stove": ("Trench Stove", "campfire", 2.0, 5, METAL),
    "field_post": ("Field Post", TURNED, 1.5, 4, WOOD),
    "rat_trap": ("Rat Trap", TURNED, 0.3, 1, WOOD),
    "rat_trap_shut": ("Rat Trap", TURNED, 0.3, 1, WOOD),
}
TRAP = [[0.3, 0, 0.15, 0.7, 0.1, 0.85]]
SCREEN, SIDEWAYS = [[0, 0, 0.4, 1, 1, 0.6]], [[0.4, 0, 0, 0.6, 1, 1]]
SHAPES = {
    "operating_table": [[0, 0, 0.06, 1, 1, 0.94]],
    "hospital_screen": SCREEN,
    "trench_stove": [[0.12, 0, 0.12, 0.88, 0.47, 0.88]],
    "field_post": [[0.12, 0, 0.2, 0.88, 0.95, 0.8]],
    "rat_trap": TRAP,
    "rat_trap_shut": TRAP,
}
turned = lambda a, b: {"shapes": {"properties": ["facing"], "values": {"north": a, "south": a, "east": b, "west": b}, "default": a}}
OWN = {"hospital_screen": turned(SCREEN, SIDEWAYS), "operating_table": turned([[0, 0, 0.06, 1, 1, 0.94]], [[0.06, 0, 0, 0.94, 1, 1]])}
WALKED_INTO = ("rat_trap", "rat_trap_shut")
NOTES = {
    "operating_table": "Use it to be made whole: full health, and nothing bad left in the blood. It takes a bandage from you or a cabinet near by. Bring friends to it on a Stretcher.",
    "medicine_cabinet": "Put bandages in it. Whoever is hurt within 5 blocks heals slowly, and operations use what is in it.",
    "hospital_screen": "Cloth on a frame, to put between the beds.",
    "trench_stove": "Use raw food on it to cook up to four at once. A Mess Tin of Stew gets hot on it.",
    "field_post": "Use it once a day for a letter from home. Use a signed book with a friend's name as its title to send it to them, with what is in your other hand.",
    "rat_trap": "Set it where the rats run. Use it to empty it and set it again.",
}
LOOT, SHOWN = {"rat_trap_shut": "rat_trap"}, {}
KEYS = {"e": "minecraft:green_dye", "f": "#minecraft:coals", "h": "minecraft:lapis_lazuli"}
RECIPES = {
    "operating_table": (["www", "III", "N N"], 1),
    "medicine_cabinet": (["PPP", "eHe", "PPP"], 1),
    "hospital_screen": (["KwK", "KwK"], 3),
    "trench_stove": (["N N", "IfI", "III"], 1),
    "field_post": (["PPP", "aha", "PPP"], 1),
    "rat_trap": (["NTN", "YYY"], 2),
}


def textures(grain):
    white = grain("enamel", (224, 224, 216), 0.025)
    linen = grain("linen", (226, 222, 208), 0.04)
    linen[:, ::5] *= 0.95
    door = grain("cabinet", (222, 222, 212), 0.02)
    door[[0, 15]] *= 0.72
    door[:, [0, 15]] *= 0.72
    door[:, 7:9] *= 0.86
    green = (52, 138, 78)
    door[4:12, 6:10], door[6:10, 4:12] = green, green
    drum = grain("drum", (86, 82, 78), 0.1)
    for y in (3, 11):
        drum[y] *= 1.3
    holes = np.random.default_rng(12)
    for x in range(1, 16, 4):
        for y in (6, 8, 13):
            drum[y, x : x + 2] = (255, 150 + holes.integers(0, 60), 50)
    coals = grain("coals", (70, 44, 36), 0.2)
    for x, y in holes.integers(0, 16, (70, 2)):
        coals[y, x] = ((255, 176, 66), (240, 104, 34), (196, 60, 24))[(x + y) % 3]
    front = grain("postbox", (52, 72, 112), 0.05)
    front[[0, 15]] *= 0.7
    front[:, [0, 15]] *= 0.7
    front[3:5, 4:12] = (20, 22, 30)
    front[7:13, 3:13] = (222, 212, 184)  # an envelope
    for i in range(5):
        front[7 + min(i, 3), [3 + i, 12 - i]] = (150, 134, 104)
    front[8:10, 10:12] = (180, 52, 44)
    blanket = grain("blanket", (118, 112, 100), 0.07)
    blanket[2:4] = blanket[12:14] = (74, 88, 66)
    return {
        "enamel": white, "linen": linen, "cabinet_front": door, "stove_drum": drum, "coals": coals, "post_front": front,
        "post_side": grain("postside", (52, 72, 112), 0.05), "rat_fur": grain("fur", (92, 82, 74), 0.09), "rat_skin": grain("skin", (204, 150, 144), 0.05),
        "blanket": blanket, "patient_skin": grain("patientskin", (190, 140, 112), 0.03), "patient_robe": grain("robe", (98, 70, 56), 0.06), "signal": grain("iris", (60, 130, 70), 0.02),
        "rat_eye": grain("eye", (18, 14, 16), 0.0), "cheese": grain("cheese", (232, 190, 80), 0.05),
    }


def whole(b, face, name):
    b["faces"][face] = {"texture": f"#{name}", "uv": [0, 0, 16, 16]}
    return b


def models(box, thing, tex):
    m = {}
    steel = tex(all="bare_steel", particle="enamel", white="enamel", linen="linen", dark="dark_steel", wood="timber")
    legs = [box(x, 0, z, x + 1.2, 13, z + 1.2) for x in (1.4, 13.4) for z in (2, 12.8)]
    m["operating_table"] = thing([
        *legs, box(1.6, 4, 2.2, 14.4, 4.8, 13.8), box(0, 13, 1, 16, 14.2, 15, "white"), box(0.6, 14.2, 1.8, 15.4, 15.6, 14.2, "linen"), box(0.9, 15.6, 3.4, 4.4, 16, 12.6, "linen"),
        # A tray below, with bottles and a bowl.
        box(3, 4.8, 4, 6.6, 6, 7.6, "white"), box(8, 4.8, 4.4, 9.4, 8, 5.8, "white"), box(10, 4.8, 5, 11.2, 7.2, 6.2, "dark"), box(8.4, 4.8, 9, 12.8, 5.2, 11.6, "dark"),
    ], steel)
    # It fills its whole block, as the game hides what is behind it.
    cabinet = whole(box(0, 1.5, 0, 16, 16, 16, "white"), "north", "front")
    handles = [box(x, 6.6, -0.5, x + 0.7, 9.6, 0) for x in (6.5, 8.8)]
    m["medicine_cabinet"] = thing([box(0, 0, 0, 16, 1.5, 16, "dark"), cabinet, *handles], steel | tex(front="cabinet_front"))
    m["hospital_screen"] = thing([
        *(box(x, 0, 7.4, x + 0.9, 16, 8.6) for x in (0, 15.1)), box(0.9, 14.8, 7.5, 15.1, 15.6, 8.5), box(0.9, 1.8, 7.5, 15.1, 2.6, 8.5), box(0.9, 2.6, 7.8, 15.1, 14.8, 8.2, "linen"),
        *(box(x, 0, 5, x + 0.9, 0.8, 11) for x in (0, 15.1)), *(box(x, 14.4, 7.6, x + 0.5, 15.8, 8.4, "dark") for x in (3, 6, 9.5, 12.5)),
    ], steel)
    iron = tex(all="stove_drum", particle="stove_drum", coals="coals", dark="dark_steel", steel="wire_steel")
    drum = [box(2.4, 1, 3.4, 13.6, 6.2, 12.6), box(3.4, 1, 2.4, 12.6, 6.2, 13.6)]
    feet = [box(x, 0, z, x + 1.4, 1, z + 1.4, "dark") for x in (3.6, 11) for z in (3.6, 11)]
    grill = [box(2.2, 6.9, z, 13.8, 7.2, z + 0.4, "steel") for z in (3.4, 5.2, 7, 8.8, 10.6, 12.2)] + [box(x, 6.7, 2.2, x + 0.5, 6.95, 13.8, "steel") for x in (3, 7.75, 12.5)]
    cold = {"coals": f"{MOD}:block/dark_steel"}
    m["trench_stove"] = thing([*drum, box(3.2, 6.2, 3.2, 12.8, 6.3, 12.8, "coals"), *feet, *grill], iron)
    m["trench_stove_off"] = thing([*drum, box(3.2, 6.2, 3.2, 12.8, 6.3, 12.8, "coals"), *feet, *grill], iron | cold)
    post = tex(all="post_side", particle="post_side", front="post_front", wood="timber", paper="linen", brass="brass")
    body = whole(box(2, 3, 4, 14, 14, 12), "north", "front")
    m["field_post"] = thing([body, box(1.4, 14, 3.4, 14.6, 15, 12.6), box(3, 15, 5, 13, 15.6, 11), box(6.6, 0, 6.6, 9.4, 3, 9.4, "wood"), box(4, 0, 5, 12, 0.8, 11, "wood"), box(5, 11.2, 3.1, 9.6, 11.6, 5, "paper"), box(12.6, 7.4, 3.7, 13.2, 8.6, 4, "brass")], post)
    trap = tex(all="timber", particle="timber", steel="wire_steel", bait="cheese", fur="rat_fur", skin="rat_skin")
    board = box(5, 0, 2.6, 11, 0.8, 13.4)
    bow = lambda z: [box(5.6, 0.8, z, 6.1, 1.2, z + 4.4, "steel"), box(9.9, 0.8, z, 10.4, 1.2, z + 4.4, "steel"), box(5.6, 0.8, z + (0 if z < 6 else 4), 10.4, 1.2, z + (0.4 if z < 6 else 4.4), "steel")]
    spring = box(5.6, 0.8, 7.6, 10.4, 1.7, 8.4, "steel")
    m["rat_trap"] = thing([board, *bow(8.4), spring, box(7.2, 0.8, 4.6, 8.8, 1.8, 6.2, "bait")], trap)
    m["rat_trap_shut"] = thing([board, *bow(3.4), spring, box(6.8, 0.8, 4.4, 9.2, 2.5, 8.6, "fur"), box(7.3, 0.8, 2.4, 8.7, 2, 4.4, "fur"), box(7.8, 0.9, 8.6, 8.2, 1.2, 13.8, "skin")], trap)
    # Pictures in the air, not blocks: a rat, and the stretcher when someone lies on it.
    fur = tex(all="rat_fur", particle="rat_fur", skin="rat_skin", eye="rat_eye")
    m["rat"] = thing([
        box(6.6, 8.5, 6, 9.4, 11, 11), box(6.9, 8.6, 10.4, 9.1, 10.8, 11.8), box(7, 8.7, 11.4, 9, 10.4, 13.6), box(7.5, 8.8, 13.6, 8.5, 9.7, 14.6), box(7.8, 9.1, 14.6, 8.2, 9.5, 14.8, "skin"),
        box(6.5, 10, 11.6, 7.4, 11.2, 11.9, "skin"), box(8.6, 10, 11.6, 9.5, 11.2, 11.9, "skin"), box(6.95, 9.6, 12.7, 7.05, 10, 13.1, "eye"), box(8.95, 9.6, 12.7, 9.05, 10, 13.1, "eye"),
        box(7.7, 8.6, 1, 8.3, 9.1, 6.2, "skin"), *(box(x, 8, z, x + 0.6, 8.7, z + 1, "skin") for x in (6.8, 8.6) for z in (6.8, 10.2)),
    ], fur)
    litter = tex(all="timber", particle="canvas", canvas="canvas", strap="timber", linen="linen")
    m["stretcher_open"] = thing([
        *(box(x, 6.2, -10, x + 1, 7.2, 26) for x in (3, 12)), box(3.4, 7.2, -5, 12.6, 7.6, 21, "canvas"), *(box(x, 5.8, -5, x + 1.3, 7.4, 21, "canvas") for x in (2.85, 11.85)),
        box(4, 7.6, -4.6, 12, 8.4, -0.6, "linen"), *(box(4, 6.3, z, 12, 6.9, z + 1) for z in (-4, 19)), *(box(x, 3.4, z, x + 0.7, 6.2, z + 0.7) for x in (3.1, 12.2) for z in (-3.8, 19.2)),
    ], litter)
    # A villager on it, on their back under a blanket.
    patient = litter | tex(blanket="blanket", skin="patient_skin", robe="patient_robe", brow="timber", eye="linen", iris="signal", sole="dark_steel")
    m["stretcher_patient"] = m["stretcher_open"] | {"textures": patient, "elements": m["stretcher_open"]["elements"] + [
        box(4.7, 8.2, -6.4, 11.3, 14.4, 1.8, "skin"), box(7.2, 14.4, -1.8, 8.8, 16, 1, "skin"), box(5.4, 14.4, -3.3, 10.6, 14.6, -2.7, "brow"),
        *(box(x, 14.4, -2.6, x + 1.4, 14.5, -1.9, "eye") for x in (5.5, 9.1)), *(box(x, 14.4, -2.6, x + 0.7, 14.55, -1.9, "iris") for x in (6.2, 9.1)),
        box(4.2, 7.6, 1.8, 11.8, 12.4, 6, "robe"), box(3.9, 12.2, 3.4, 12.1, 14, 6.2, "robe"), box(3.6, 7.6, 6, 12.4, 13, 14, "blanket"), box(3.8, 7.6, 14, 12.2, 12, 21, "blanket"),
        *(box(x, 7.6, 21, x + 3, 12.4, 23, "sole") for x in (4.5, 8.5)),
    ]}
    return m


def states(one, facing):
    turns = {"north": 0, "east": 90, "south": 180, "west": 270}
    look = lambda name, y: one(name, **({"y": y} if y else {}))
    s = {n: facing(n) for n in ("operating_table", "hospital_screen", "field_post", "rat_trap", "rat_trap_shut")}
    s["medicine_cabinet"] = {"variants": facing("medicine_cabinet")["variants"] | {f"facing={d}": one("medicine_cabinet") for d in ("up", "down")}}
    s["trench_stove"] = {"variants": {f"facing={f},lit={lit}": look("trench_stove" if lit == "true" else "trench_stove_off", y) for f, y in turns.items() for lit in ("true", "false")}}
    return s


def recipes(write_json, data):
    for kind, ticks in (("campfire_cooking", 400), ("smoking", 100), ("smelting", 200)):
        write_json(data / f"recipe/trench_stew_{kind}.json", {"type": f"minecraft:{kind}", "category": "food", "ingredient": f"{MOD}:cold_stew", "result": {"id": f"{MOD}:trench_stew"}, "experience": 0.35, "cookingtime": ticks})


# What the air shows but no slot holds: item models of blocks above.
PICTURES = ("rat", "stretcher_open", "stretcher_patient")

# Letters from home: who writes, what is in the parcel and how many, and the words. One a day.
LETTERS = [
    ("Mother", "minecraft:cookie", 8, "My dear,\n\nI baked on Sunday and thought of you, so half of it is in this parcel. Share it with the others.\n\nThe cat sleeps on your bed and will not be moved.\n\nKeep your feet dry.\n\nMother"),
    ("Father", "minecraft:coal", 6, "The roof held through the storm. I fixed the gate at last, so you have nothing left to tease me with.\n\nWe are proud of you, though I am not good at writing it.\n\nSome coal, for your stove.\n\nFather"),
    ("Rose", "minecraft:white_wool", 2, "I have learned to knit! These were meant to be socks. They are something, and they are warm.\n\nWrite soon, and tell me about the rats. I do not believe a word of it.\n\nYour sister Rose"),
    ("Grandfather", "minecraft:sweet_berries", 10, "Berries from the hill behind the mill. The birds got the rest.\n\nIn my day we slept standing up. You will tell your own grandchildren that one day, and they will not believe you either.\n\nGrandfather"),
    ("A Friend", "minecraft:paper", 6, "You owe me a letter, so here is paper and no excuse.\n\nThe band played on Saturday without you. It was much quieter, and much worse.\n\nCome home and spoil it again."),
    ("Aunt May", "minecraft:honey_bottle", 2, "For your throat, in all that damp. Two spoons before bed, if you have a bed.\n\nThe bees had a good year. So shall we all, when this is over.\n\nAunt May"),
    ("The School", "minecraft:apple", 6, "Dear Soldier,\n\nOur class collected apples. We drew lots who may write, and I won.\n\nIs it true that you have a pigeon? What is its name?\n\nTommy, aged 8"),
    ("Mother", "minecraft:bread", 4, "My dear,\n\nYour last letter came with mud on it. I have kept it as it is.\n\nThe bread will be hard when you get it. Dip it in your tea, as you always did when I was not looking.\n\nMother"),
    ("The Baker", "minecraft:pumpkin_pie", 2, "The whole street put in for this: flour from the mill, eggs from next door.\n\nYour place at the counter is still yours.\n\nDo not sit on the parcel."),
    ("Rose", "minecraft:poppy", 3, "These grew by the road, where nobody planted anything.\n\nI pressed some for you, but they looked sad, so I send them as they are.\n\nIt is quiet here. I hope it is quiet where you are.\n\nRose"),
    ("Father", "minecraft:string", 8, "A man can mend most things with string. Boots, tents, tempers.\n\nThe dog waits at the gate at five, as if you still came home from work.\n\nSo do I, some days.\n\nFather"),
    ("Uncle George", "minecraft:potato", 8, "Biggest I ever grew. I would have sent the prize one, but your aunt cooked it.\n\nPut them in the coals until they are black, then wait. The waiting is the hard part.\n\nGeorge"),
]
