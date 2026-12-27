"""Paints the uniforms: what the game wraps round a player's body, arms and legs, and the icons.

A picture is 64 by 32 pixels, as vanilla's armour has it. The legs lie at (0, 16), the body at
(16, 16) and the arms at (40, 16); each is a top row of 4 pixels, then the sides 12 pixels tall."""

import numpy as np
from PIL import Image

from bake import MATERIALS, camouflage

BRASS, LEATHER, RED, BLACK = (214, 172, 78), (98, 62, 38), (166, 36, 34), (38, 36, 38)
WEBBING = (150, 138, 104)


def colour(name):
    return np.array(MATERIALS[name][0], float)


class Sheet:
    def __init__(self, seed, material=None):
        self.a = np.zeros((32, 64, 4))
        self.rng = np.random.default_rng(seed)
        self.camo = None
        if material and isinstance(MATERIALS[material][1], tuple):
            self.camo, self.base = camouflage(material, 32, 64, 3), colour(material)

    def fill(self, x, y, w, h, c, rough=0.05):
        """A patch of cloth. Folds make it uneven; the lower pixels are a little darker."""
        c = np.asarray(c, float)
        tone = 1 + self.rng.choice([-1.0, 0.0, 0.0, 0.7], (h, w)) * rough
        tone *= np.linspace(1.04, 0.92, h)[:, None] if h > 3 else 1
        if self.camo is not None and np.ptp(c / self.base) < 0.01:  # the cloth itself, darker or lighter
            c = c * self.camo[y : y + h, x : x + w]
        self.a[y : y + h, x : x + w, :3] = np.clip(c * tone[..., None], 0, 255)
        self.a[y : y + h, x : x + w, 3] = 255

    def dot(self, x, y, c):
        self.a[y, x] = (*np.clip(c, 0, 255), 255)

    def image(self):
        return Image.fromarray(self.a.astype(np.uint8))


def tunic(cloth, rank, seed):
    s, c = Sheet(seed, cloth), colour(cloth)
    dark, gold = c * 0.72, rank == "general"
    # Body: top, right, front, left, back
    s.fill(20, 16, 8, 4, c * 1.05)
    s.fill(16, 20, 24, 12, c)
    s.fill(20, 20, 8, 1, dark)
    s.fill(32, 20, 8, 1, dark)
    s.fill(16, 31, 24, 1, dark)
    front = 20
    for y in range(21, 32):  # the edge where it buttons
        s.dot(front + 4, y, dark)
    for x in (front + 1, front + 5):  # breast and side pockets
        s.fill(x, 23, 2, 1, dark)
        s.fill(x, 29, 2, 1, dark)
    double = cloth == "horizon_blue" and rank == "soldier"
    for y in range(22, 31, 2):
        for x in ((front + 2, front + 5) if double else (front + 3,)):
            s.dot(x, y, BRASS)
    if rank == "soldier":
        strap = {"feldgrau": BLACK, "horizon_blue": LEATHER, "pike_grey": LEATHER, "italian": c * 0.8, "russian": LEATHER}.get(cloth, WEBBING)
        strap = np.array(strap, float)
        s.fill(16, 28, 24, 1, strap)
        for x in (front + 1, front + 6):
            s.fill(x, 20, 1, 8, strap)
        for x in (33, 38):
            s.fill(x, 20, 1, 8, strap)
        for x in (front, front + 5):  # pouches
            s.fill(x, 27, 3, 2, strap * 0.85)
            s.dot(x + 1, 28, BRASS)
        s.dot(front + 3, 28, BRASS)
    else:
        s.fill(16, 28, 24, 1, LEATHER)
        s.dot(front + 3, 28, BRASS)
        s.dot(front + 4, 28, BRASS)
        if rank == "officer":  # a strap over the right shoulder
            for i in range(8):
                s.dot(front + min(7, i), 20 + i, LEATHER)
                s.dot(39 - min(7, i), 20 + i, LEATHER)
        for x in (front + 2, front + 5):  # collar patches
            s.dot(x, 20, RED if gold else np.array(BRASS) * 0.9)
        if gold:
            for x in (front + 2, front + 5):
                s.dot(x, 21, BRASS)
            for i, r in enumerate(((60, 80, 160), (190, 40, 40), (230, 230, 220))):  # ribbons
                s.dot(front + 5 + min(i, 2), 22, r)
            for y in range(23, 28):  # the edge of the front is red
                s.dot(front + 4, y, RED)
        s.fill(20, 17, 2, 2, BRASS if gold else c * 1.25)
        s.fill(26, 17, 2, 2, BRASS if gold else c * 1.25)
    # Arms: the hand stays bare
    s.fill(44, 16, 4, 4, c * 1.05)
    s.fill(40, 20, 16, 10, c)
    s.fill(40, 28, 16, 2, dark)
    if rank == "officer":
        s.fill(40, 27, 16, 1, np.array(BRASS) * 0.9)
    if gold:
        s.fill(44, 16, 4, 3, BRASS)
        s.fill(40, 28, 16, 2, RED)
        s.fill(40, 27, 16, 1, BRASS)
    return s.image()


def trousers(cloth, rank, seed):
    s, c = Sheet(seed, cloth), colour(cloth) * 0.94
    s.fill(16, 27, 24, 5, c)
    s.fill(16, 27, 24, 1, LEATHER)
    s.fill(4, 16, 4, 4, c)
    s.fill(0, 20, 16, 12, c)
    s.fill(4, 26, 4, 1, c * 0.8)
    if rank == "officer":  # breeches, wider and lighter at the thigh
        s.fill(0, 21, 4, 4, c * 1.12)
    if rank == "general":
        s.fill(1, 20, 2, 12, RED, 0.02)
        s.fill(0, 21, 1, 11, c * 1.05)
    return s.image()


def boots(kind, cloth, seed):
    """Puttees over ankle boots, or boots to the knee."""
    s = Sheet(seed)
    top, leather = {"puttees": (24, LEATHER), "gaiters": (26, LEATHER), "jackboots": (25, BLACK), "riding": (24, (78, 44, 26))}[kind]
    leather = np.array(leather, float)
    s.fill(0, top, 16, 32 - top, leather)
    if kind == "puttees":
        wrap = colour(cloth) * 1.06
        for i, y in enumerate(range(24, 29)):
            s.fill(0, y, 16, 1, wrap * (0.86 if i % 2 else 1.0))
    else:
        s.fill(0, top, 16, 1, leather * 1.35)
    s.fill(0, 31, 16, 1, leather * 0.6)
    s.fill(8, 16, 4, 4, leather * 0.6)
    return s.image()


KINDS = {"paratrooper", "tank_crew", "medic", "winter", "commando", "sas", "ss_soldier"}


def jacket(cloth, kind, seed):
    """The second war's special clothes: plain, as what matters on them is raised."""
    s, c = Sheet(seed, cloth), colour(cloth)
    dark = c * 0.74
    s.fill(20, 16, 8, 4, c * 1.05)
    s.fill(16, 20, 24, 12, c)
    s.fill(16, 31, 24, 1, dark)
    s.fill(24, 21, 1, 10, dark)
    s.fill(44, 16, 4, 4, c * 1.05)
    s.fill(40, 20, 16, 10, c)
    s.fill(40, 29, 16, 1, dark)
    if kind == "medic":
        s.fill(40, 21, 16, 3, (222, 220, 212), 0.02)
    return s.image()


def ghillie(part, seed, main, dark, light):
    """Strips of a terrain's colours all over."""
    s = Sheet(seed)
    places = {"chest": [(16, 20, 24, 12), (20, 16, 8, 4), (40, 20, 16, 11), (44, 16, 4, 4)], "legs": [(16, 27, 24, 5), (0, 20, 16, 11), (4, 16, 4, 4)]}[part]
    tones = np.array([colour(main), colour(dark), colour(light), colour(main) * 1.1, colour(dark) * 0.85])
    for x0, y0, w, h in places:
        for x in range(x0, x0 + w):
            y = y0
            while y < y0 + h:
                c = tones[s.rng.choice(5, p=[0.32, 0.28, 0.16, 0.12, 0.12])]
                long = s.rng.integers(1, 4)
                for i in range(min(long, y0 + h - y)):
                    s.dot(x, y + i, c * (1.12 - 0.12 * i))
                y += long
        # Its lower edge hangs in rags.
        if h > 6:
            s.a[y0 + h - 1, x0 : x0 + w, 3] = s.rng.choice([0, 255], w)
    return s.image()


# ---------------------------------------------------------------- icons

SHAPES = {
    "chest": """
................
...##......##...
..####....####..
.#####+##+#####.
.######++######.
.######++######.
.###.##++##.###.
.###.##++##.###.
.###.##++##.###.
.###.##++##.###.
.---.##++##.---.
.....======.....
.....##++##.....
.....######.....
.....######.....
................""",
    "legs": """
................
................
....========....
....########....
....########....
....########....
....###..###....
....###..###....
....###..###....
....###..###....
....###..###....
....###..###....
....###..###....
....###..###....
................
................""",
    "feet": """
................
................
................
................
...###....###...
...###....###...
...###....###...
...###....###...
...###....###...
..-###....###-..
.--###....###--.
.-----....-----.
.-----....-----.
................
................
................""",
}


def icon(slot, sheet, rank, cloth=None):
    """The piece as it lies in a slot, in the colours of its picture."""
    a = np.array(sheet).astype(float)
    # Where the colours are taken from: the front of the body, or of a leg
    x0, y0, w = {"chest": (44, 21, 4), "legs": (0, 20, 8), "feet": (4, 24, 4)}[slot]
    cloth_name, cloth = cloth, a[y0 : y0 + 7]
    cloth = np.median(cloth[:, x0 : x0 + w][cloth[:, x0 : x0 + w, 3] > 0][:, :3], 0)
    rows = SHAPES[slot].strip().split("\n")
    out = np.zeros((16, 16, 4), np.uint8)
    gold = rank == "general"
    camo = cloth_ = None
    if cloth_name and isinstance(MATERIALS[cloth_name][1], tuple):
        camo, cloth_ = camouflage(cloth_name, 16, 16, 3), colour(cloth_name)
    for y, row in enumerate(rows):
        for x, k in enumerate(row):
            if k == ".":
                continue
            c = cloth * (1.1 if (x + 2 * y) % 5 else 1.0)
            if camo is not None:
                c = cloth_ * camo[y, x]
            if k == "+":
                c = np.array(BRASS) if y % 2 and x == 7 else (np.array(RED, float) if gold and x == 8 else cloth * 0.75)
            if k == "=":
                c = np.array(LEATHER, float)
            if k == "-":
                c = (np.array(RED, float) if gold else cloth * 0.75) if slot == "chest" else np.array(a[30, 5, :3])
            if slot == "chest" and rank != "soldier" and y == 2 and k == "#":
                c = np.array(BRASS) * (1.0 if gold else 0.85)
            if slot == "chest" and rank == "officer" and y - 3 == x - 4 and 3 <= y <= 9:
                c = np.array(LEATHER, float)
            if slot == "chest" and rank == "medic" and k != "." and (x < 4 or x > 11) and 5 <= y <= 8:
                c = np.array((58, 140, 62) if y in (6, 7) and x in (2, 13) else (226, 224, 216), float)
            if slot == "chest" and rank == "paratrooper" and x in (5, 10) and k in "#+":
                c = np.array((214, 212, 204), float)
            if slot == "chest" and rank == "winter" and y <= 3:
                c = np.array((236, 240, 240) if cloth_name == "white_cloth" else (112, 100, 90), float)
            if slot == "chest" and rank == "tank_crew" and k == "+":
                c = np.array((150, 154, 160), float) if y % 2 and x == 8 else cloth * 0.8
            if slot == "legs" and gold and x in (4, 11) and y > 2:
                c = np.array(RED, float)
            if slot == "feet" and k == "#":
                c = np.array(a[24 + (y - 4) % 5, 5, :3]) if a[24, 5, 3] else np.array(a[27, 5, :3])
            out[y, x] = (*np.clip(c, 0, 255), 255)
    return out


def ghillie_icon(slot, sheet):
    a = np.array(sheet)
    x0, y0 = {"chest": (16, 20), "legs": (0, 20)}[slot]
    out = np.zeros((16, 16, 4), np.uint8)
    for y, row in enumerate(SHAPES[slot].strip().split("\n")):
        for x, k in enumerate(row):
            if k != ".":
                out[y, x] = (*a[y0 + y % 10, x0 + x, :3], 255)
    return out


def lenses():
    """What the wearer of a gas mask sees: two round eyepieces, black round them."""
    w, h = 256, 128
    y, x = np.mgrid[0:h, 0:w]
    u, v = (x - w / 2 + 0.5) / (w / 2), (y - h / 2 + 0.5) / (h / 2)
    r = np.minimum(np.hypot((u - 0.36) / 0.66, v / 0.98), np.hypot((u + 0.36) / 0.66, v / 0.98))
    alpha = np.clip((r - 0.93) / 0.07, 0, 1) * 0.97
    alpha = np.maximum(alpha, np.clip((r - 0.7) / 0.3, 0, 1) * 0.35)
    out = np.zeros((h, w, 4), np.uint8)
    out[..., :3] = (12, 13, 12)
    out[..., 3] = (alpha * 255).astype(np.uint8)
    return Image.fromarray(out)
