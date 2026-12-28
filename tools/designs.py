"""What the flag editor offers: emblems to stamp, and flags to begin with. src/engine/design.rs has
the rules of a design: 80 by 40 points in the colours of the dyes, each in three shades."""

import numpy as np

import flags

LONG, SHORT = 80, 40
DYES = (0xF9FFFE, 0x9D9D97, 0x474F52, 0x1D1D21, 0x835432, 0xB02E26, 0xF9801D, 0xFED83D, 0x80C71F, 0x5E7C16, 0x169C9C, 0x3AB3DA, 0x3C44AA, 0x8932B8, 0xC74EBD, 0xF38BAA)
_dyes = np.array([[d >> 16, d >> 8 & 255, d & 255] for d in DYES], float)
PALETTE = np.stack([_dyes * 0.62, _dyes, _dyes + (255 - _dyes) * 0.4], 1).reshape(-1, 3).round()

# The left half; the right one mirrors it.
HALVES = {
    "star": ("Star", ".......# .......# ......## ......## ......## ######## .####### ..###### ...##### ....#### ...##### ...##### ..####.. ..###... .##..... ........"),
    "crown": ("Crown", "........ ........ #......# #......# ##....## ##....## ###..### ###..### ######## ######## ######## ######## ........ ######## ######## ........"),
    "eagle": ("Eagle", "#....... ##.....# ###...## ####..## #.###.## ##.##### ###.#### .####### ..###### ...##### ....#### ......## .....### ....#### ....#.## ........"),
    "skull": ("Skull", "........ ....#### ..###### .####### .####### .####### .##..### .#....## .#....## .##..##. ..#####. ...##### ....#### ....#.#. ....#.#. ........"),
    "heart": ("Heart", "........ ..###... .#####.. #######. ######## ######## ######## .####### .####### ..###### ...##### ....#### .....### ......## .......# ........"),
    "anchor": ("Anchor", "......## .....#.. .....#.. ......## .......# ....#### .......# .......# #......# ##.....# ###....# .##....# .###...# ..####.# ....#### ......##"),
    "shield": ("Shield", "........ ######## ######## ######## ######## ######## ######## ######## ######## .####### .####### ..###### ...##### ....#### ......## ........"),
    "tree": ("Tree", ".......# ......## .....### ....#### .....### ....#### ...##### ..###### ....#### ...##### ..###### .####### ######## ......## ......## ......##"),
    "creeper": ("Creeper", "........ ........ ..####.. ..####.. ..####.. ..####.. ......## ......## ....#### ....#### ....#### ....#### ....##.. ....##.. ........ ........"),
}
SWORDS = """
#..............#
##............##
.##..........##.
..##........##..
...##......##...
....##....##....
.....##..##.....
......####......
.......##.......
......####......
.#...##..##...#.
..#.##....##.#..
...##......##...
..###......###..
.##..#....#..##.
##............##"""


def emblems():
    y, x = np.mgrid[0:16, 0:16] - 7.5
    ax, ay, r = abs(x), abs(y), np.hypot(x, y)
    out = {}
    for name, (title, half) in HALVES.items():
        rows = np.array([[c == "#" for c in row] for row in half.split()])
        out[name] = (title, np.hstack([rows, rows[:, ::-1]]))
    a = np.arctan2(y, x)
    out["cross"] = ("Cross", (ax < 2) | (ay < 2))
    arm = lambda u, v: (v > 1) & (u < 1.3 + 3.6 * ((v - 1) / 6.5) ** 2)
    out["iron_cross"] = ("Iron Cross", arm(ax, ay) | arm(ay, ax) | (np.maximum(ax, ay) < 2))
    out["saltire"] = ("Saltire", abs(ax - ay) < 1.5)
    out["moon"] = ("Moon", (r < 7.6) & (np.hypot(x - 3.2, y) > 6))
    out["sun"] = ("Sun", (r < 4.2) | ((r > 5) & (r < 8.2) & (np.cos(a * 8) > 0.35)))
    out["swords"] = ("Crossed Swords", np.array([[c == "#" for c in row] for row in SWORDS.split()]))
    return out


def near(colour):
    """The place in the palette of what looks most like this."""
    r, g, b = (int(v) for v in colour)
    if g > r + 40 and g > b + 40:
        return dye("green")
    if r > 200 and g > 150 and b < 90:
        return dye("yellow")
    d = PALETTE - np.asarray(colour, float)
    return int((d**2 * (0.3, 0.59, 0.11)).sum(1).argmin())


def of_land(land):
    """One of the old flags, twice as wide as high. A point takes the colour that fills most of it."""
    was = flags.WIDE, flags.W
    flags.WIDE, flags.W = flags.TALL * 2, 2.0
    try:
        a = np.array(getattr(flags, land)().image.resize((LONG * 8, SHORT * 8), 0))
    finally:
        flags.WIDE, flags.W = was
    kinds, which = np.unique(a.reshape(-1, 3), axis=0, return_inverse=True)
    place = np.array([near(k) for k in kinds])[which].reshape(SHORT, 8, LONG, 8).transpose(0, 2, 1, 3).reshape(SHORT, LONG, 64)
    return np.array([[np.bincount(p).argmax() for p in row] for row in place])


def dye(name, shade=1):
    return "white light_gray gray black brown red orange yellow lime green cyan light_blue blue purple magenta pink".split().index(name) * 3 + shade


def ready():
    y, x = np.mgrid[0:SHORT, 0:LONG]
    plain = lambda c: np.full((SHORT, LONG), c)
    white, black, red, blue, yellow, green = (dye(n) for n in ("white", "black", "red", "blue", "yellow", "green"))
    out = {"plain": ("Plain", plain(white))}
    out["halves"] = ("Halves", np.where(y < 20, red, white))
    out["stripes"] = ("Stripes", np.where(y // 5 % 2, white, green))
    a = plain(blue)
    a[(abs(x - 27.5) < 6) | (abs(y - 19.5) < 6)], a[(abs(x - 27.5) < 3) | (abs(y - 19.5) < 3)] = white, red
    out["nordic"] = ("Nordic Cross", a)
    out["quarters"] = ("Quarters", np.where((x < 40) ^ (y < 20), black, yellow))
    out["checks"] = ("Checks", np.where((x // 10 + y // 10) % 2, black, white))
    a = plain(dye("green", 0))
    a[(x < 3) | (x > 76) | (y < 3) | (y > 36)] = yellow
    out["border"] = ("Border", a)
    turn = np.arctan2(y - 19.5, x - 39.5) / np.pi * 8
    a = np.where(np.floor(turn + 0.5).astype(int) % 2, red, yellow)
    a[np.hypot(x - 39.5, y - 19.5) < 9] = red
    out["rays"] = ("Rays", a)
    marks, a = emblems(), plain(black)
    skull = marks["skull"][1].repeat(2, 0).repeat(2, 1)
    a[4:36, 24:56][skull] = white
    out["pirate"] = ("Pirate", a)
    names = {"britain": "British", "france": "French", "free_france": "Free French", "russia": "Russian", "soviet_union": "Soviet", "united_states": "American", "italy": "Italian", "japan": "Japanese", "germany": "German Empire", "german_reich": "German Reich", "austria_hungary": "Austro-Hungarian"}
    return out | {k: (v, of_land(k)) for k, v in names.items()}


# On a tall flag these stay upright, and only what is behind them turns: x, y, x and y of each.
UPRIGHT = {"pirate": [(24, 4, 56, 36)], "free_france": [(29, 6, 51, 34)], "soviet_union": [(6, 2, 22, 20)], "italy": [(30, 8, 50, 31)], "austria_hungary": [(16, 8, 32, 31), (47, 8, 65, 31)], "german_reich": [(13, 11, 33, 28)]}


def tall(name, a):
    """The flag as it hangs. Its upper left corner stays where it is."""
    out = a.T.copy()
    for x0, y0, x1, y1 in UPRIGHT[name]:
        box = a[y0:y1, x0:x1]
        if name == "german_reich":
            cy, cx = np.argwhere(np.ones_like(box)).mean(0)
            y, x = np.mgrid[0 : y1 - y0, 0 : x1 - x0]
            on = np.hypot(x - cx, y - cy) < 7
        else:
            behind = a[y0:y1, x0 : x0 + 1]
            on = box != behind
            out[x0:x1, y0:y1] = behind.T
        top, left = round((x0 + x1 - y1 + y0) / 2), round((y0 + y1 - x1 + x0) / 2)
        out[top : top + y1 - y0, left : left + x1 - x0][on] = box[on]
    return out


def packed(a):
    out = []
    for p in np.asarray(a).ravel().tolist():
        if out and out[-1] == p and out[-2] < 255:
            out[-2] += 1
        else:
            out += [1, p]
    return out


def rust():
    out = ["//! The flag editor's emblems and the flags to begin with, from tools/designs.py.", "//! Written by tools/generate.py: do not edit.", "", "use crate::engine::design::{Emblem, Ready};", "", "pub static EMBLEMS: &[Emblem] = &["]
    for name, (_, a) in emblems().items():
        rows = [int("".join("01"[int(v)] for v in row), 2) for row in a]
        out.append(f'    Emblem {{ id: "{name}", rows: [{", ".join(f"0x{r:04X}" for r in rows)}] }},')
    out += ["];", "", "pub static READY: &[Ready] = &["]
    for name, (_, a) in ready().items():
        out.append(f'    Ready {{ id: "{name}", packed: &{packed(a)}, tall: &{packed(tall(name, a)) if name in UPRIGHT else []} }},')
    return "\n".join(out + ["];", ""])


def words(mod):
    return {f"emblem.{mod}.{k}": v[0] for k, v in emblems().items()} | {f"design.{mod}.{k}": v[0] for k, v in ready().items()}
