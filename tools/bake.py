"""Paints the models: a shade for each face and a grid of pixels over the whole gun.

Each material has a tile for each shade, a picture of 128 by 32 pixels. A face takes its pixels from
where it lies on the gun, so they line up from one part to the next, as if the gun had been cut from
one block. The light is painted in here because the game's own would leave the sides too dark.
"""

import functools
import hashlib
import os
from pathlib import Path

import numpy as np
from PIL import Image

COLUMNS, ROWS = 4, 96
WIDE, TALL = 128, 32
SIZE = (COLUMNS * WIDE, ROWS * TALL)
# Pixels to a model unit, and what is at a tile's upper left corner.
DENSITY = 3.0
CORNER = (-22.0, 4.8)
# The same for what is worn, which is larger all round and has bigger pixels.
WORN = {"density": 1.5, "corner": (-22.0, 11.0)}
# On a uniform. The game lights it with the cloth beneath it, so only the corners are darkened here.
UNIFORM = {"density": 1.5, "corner": (-22.0, 5.0), "lit": False}
# On artillery, which is drawn larger: its pixels are about as big as a block's.
PLACED = {"density": 1.4, "corner": (-34.0, 10.5)}
# How bright the shades are, from a face in shadow to one lit from above.
SHADES = (0.62, 0.80, 1.0, 1.22)

MATERIALS = {
    "wood": ((112, 75, 48), "wood"),
    "wood_dark": ((86, 57, 38), "wood"),
    "wood_red": ((108, 62, 42), "wood"),
    "wood_light": ((146, 107, 68), "wood"),
    "steel": ((132, 136, 142), "metal"),
    "blued": ((66, 71, 82), "metal"),
    "black": ((36, 37, 41), "metal"),
    "brass": ((198, 154, 68), "metal"),
    "copper": ((182, 106, 66), "metal"),
    "grip": ((92, 58, 37), "dark wood"),
    "red": ((156, 40, 33), "plain"),
    "glass": ((112, 160, 184), "plain"),
    "bore": ((15, 15, 17), "plain"),
    # Cloth and gear. New ones go at the end, or the others' pixels would change.
    "khaki": ((134, 116, 78), "cloth"),
    "horizon_blue": ((122, 146, 172), "cloth"),
    "russian": ((126, 120, 82), "cloth"),
    "olive": ((108, 98, 66), "cloth"),
    "italian": ((118, 128, 108), "cloth"),
    "feldgrau": ((92, 104, 92), "cloth"),
    "pike_grey": ((124, 136, 150), "cloth"),
    "felt_red": ((164, 36, 34), "cloth"),
    "navy": ((40, 48, 78), "cloth"),
    "leather": ((104, 66, 40), "plain"),
    "helmet_green": ((86, 90, 66), "metal"),
    "helmet_grey": ((84, 92, 84), "metal"),
    "helmet_blue": ((92, 112, 136), "metal"),
    "fur": ((98, 92, 88), "fur"),
    "foliage": ((86, 104, 52), "fur"),
    "foliage_dark": ((58, 74, 38), "fur"),
    "straw": ((156, 138, 82), "fur"),
    "canvas": ((152, 138, 104), "cloth"),
    "white": ((222, 220, 212), "plain"),
    "signal_green": ((58, 140, 62), "plain"),
    "chlorine": ((186, 200, 62), "plain"),
    "mustard": ((176, 132, 48), "plain"),
    "flame": ((206, 104, 36), "plain"),
    "sand": ((208, 186, 134), "fur"),
    "sand_dark": ((168, 140, 92), "fur"),
    "snow": ((230, 236, 240), "fur"),
    "snow_dark": ((192, 204, 214), "fur"),
    "snow_grey": ((146, 152, 156), "fur"),
    "rust": ((158, 86, 40), "fur"),
    "autumn_brown": ((104, 72, 42), "fur"),
    "ochre": ((188, 142, 56), "fur"),
    "jungle": ((48, 100, 40), "fur"),
    "jungle_dark": ((30, 62, 34), "fur"),
    "jungle_light": ((92, 146, 52), "fur"),
    "webbing": ((150, 138, 104), "cloth"),
    "black_leather": ((42, 39, 40), "plain"),
    "riding_leather": ((82, 47, 28), "plain"),
    "gold": ((218, 172, 72), "metal"),
    "white_cloth": ((216, 220, 220), "cloth"),
    "ski_wood": ((178, 128, 72), "plain"),
    "pigeon": ((132, 140, 156), "plain"),
    "pigeon_dark": ((78, 84, 100), "plain"),
    "gun_blue": ((104, 122, 136), "metal"),
    "gun_khaki": ((104, 106, 72), "metal"),
    "gun_grey": ((94, 104, 98), "metal"),
    # Machined parts, which look smooth and round: sights and what goes on a barrel.
    "smooth_black": ((58, 61, 68), "smooth"),
    "smooth_steel": ((138, 143, 150), "smooth"),
    "smooth_brass": ((192, 148, 66), "smooth"),
    "lens": ((66, 84, 150), "smooth"),
    "ski_dark": ((92, 40, 32), "plain"),
    # The second war's cloths, and its camouflage: a grain of the other colours in it
    "battledress": ((108, 88, 58), "cloth"),
    "french_khaki": ((130, 104, 66), "cloth"),
    "soviet_khaki": ((140, 130, 84), "cloth"),
    "japan_khaki": ((152, 130, 78), "cloth"),
    "field_tan": ((146, 134, 98), "cloth"),
    "olive_drab": ((92, 86, 56), "cloth"),
    "olive_steel": ((80, 82, 54), "metal"),
    "tank_black": ((48, 48, 52), "cloth"),
    "tank_blue": ((62, 72, 92), "cloth"),
    "maroon": ((112, 34, 44), "cloth"),
    "beret_red": ((150, 34, 38), "cloth"),
    "beret_blue": ((86, 128, 172), "cloth"),
    "camo_brush": ((140, 126, 84), ((92, 100, 56), (104, 66, 44))),
    "camo_blots": ((112, 122, 74), ((62, 54, 38), (62, 54, 38))),
    "camo_splinter": ((158, 144, 106), ((84, 100, 62), (108, 74, 48))),
    "beret_green": ((48, 84, 58), "cloth"),
    "beret_sand": ((190, 164, 116), "cloth"),
    "camo_peas": ((124, 116, 72), ((66, 84, 48), (92, 62, 40))),
    "camo_patches": ((160, 138, 90), ((86, 108, 62), (126, 78, 48))),
    "smooth_wood": ((112, 72, 44), "smooth"),
    "smooth_leather": ((112, 70, 42), "smooth"),
    "fire": ((255, 214, 110), "plain"),
    # Grey, for what the game colours: tools/cuts.py
    "dye_cloth": ((205, 205, 205), "cloth"),
    "dye_steel": ((205, 205, 205), "metal"),
    "dye_camo": ((205, 205, 205), ((128, 128, 128), (84, 84, 84))),
}
ORDER = list(MATERIALS)


def unit(v):
    n = np.linalg.norm(v, axis=-1, keepdims=True)
    return v / np.where(n < 1e-9, 1, n)


WOODS, METALS = ("wood", "wood_dark", "wood_red", "wood_light", "grip"), ("blued", "black")
# What a finish makes of a gun's materials: a colour, or the colours of a camouflage. Bright and small
# parts keep theirs.
PAINT = {
    "forest_paint": [(84, 92, 54), (52, 62, 38), (94, 70, 46)],
    "desert_paint": [(186, 160, 110), (150, 118, 78), (206, 188, 146)],
    "snow_paint": [(222, 226, 228), (166, 174, 180), (240, 243, 244)],
}
FINISHES = {
    "walnut_stain": {k: (70, 42, 27) for k in WOODS},
    "birch_wood": {k: (188, 152, 102) for k in WOODS},
    "bright_steel": {"blued": (172, 176, 182), "black": (104, 108, 114), "steel": (190, 194, 198)},
    "field_grey": {"blued": (82, 88, 78), "black": (52, 56, 50), "steel": (104, 110, 102)},
} | {name: {k: colours for k in (*WOODS, *METALS)} for name, colours in PAINT.items()}


@functools.lru_cache(None)
def finished(name):
    """`texture`, with a finish on the guns' materials: the same tiles in other colours."""
    out = np.array(texture()).astype(float)
    for material, colour in FINISHES[name].items():
        index = ORDER.index(material)
        base = np.array(MATERIALS[material][0], float)
        tone = np.ones((TALL, WIDE, 3)) * (colour[0] if isinstance(colour, list) else colour)
        if isinstance(colour, list):  # slanting blots, a few pixels large
            rng = np.random.default_rng(index + len(name))
            y, x = np.mgrid[0:TALL, 0:WIDE]
            for other in colour[1:]:
                for cy, cx in rng.uniform((0, 0), (TALL, WIDE), (TALL * WIDE // 90, 2)):
                    r = rng.uniform(1.8, 4.2)
                    tone[np.hypot((x - cx) * 0.55 + (y - cy) * 0.35, y - cy) + np.sin(x + cy) * 0.4 < r] = other
            if material == "black":
                tone = tone * 0.72
        for shade in range(len(SHADES)):
            place = index * len(SHADES) + shade
            x, y = place % COLUMNS * WIDE, place // COLUMNS * TALL
            tile = out[y : y + TALL, x : x + WIDE, :3]
            tile[:] = np.clip(tile / base * tone, 0, 255)
    return Image.fromarray(out.astype(np.uint8))


@functools.lru_cache(None)
def marked(materials):
    """`texture`, with the tiles of these materials in a colour that nothing has."""
    out = np.array(texture())
    for material in materials:
        for shade in range(len(SHADES)):
            place = ORDER.index(material) * len(SHADES) + shade
            x, y = place % COLUMNS * WIDE, place // COLUMNS * TALL
            out[y : y + TALL, x : x + WIDE, :3] = (255, 0, 255)
    return Image.fromarray(out)


def camouflage(name, tall, wide, size=5):
    """A pattern of a camouflage's colours, as multiples of its first: large blots, or splinters."""
    base, others = MATERIALS[name]
    rng = np.random.default_rng(1944 + ORDER.index(name))
    y, x = np.mgrid[0:tall, 0:wide]
    out = np.ones((tall, wide, 3))
    for colour in others:
        spots = rng.uniform((-size, -size), (tall + size, wide + size), (max(2, tall * wide // (size * size * 3)), 2))
        for cy, cx in spots:
            r, lean = rng.uniform(0.35, 0.75) * size, rng.uniform(-0.8, 0.8)
            if name == "camo_splinter":
                hit = abs(x - cx + lean * (y - cy)) + abs(y - cy) * rng.uniform(0.5, 1.5) < r
            else:
                hit = np.hypot((x - cx + lean * (y - cy)) * 0.75, y - cy) + np.sin(x * 1.3 + cy) * 0.5 < r * 0.9
            out[hit] = np.array(colour) / base
    return out


@functools.lru_cache(None)
def texture():
    """Every material's tiles. Not to be changed: it is made once."""
    rng = np.random.default_rng(1914)
    out = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    out[..., 3] = 255
    for index, (base, grain) in enumerate(MATERIALS.values()):
        if grain == "wood":  # long, calm boards of nearly one colour, with a few thin dark lines of grain
            tone = np.zeros((TALL, WIDE))
            for row in tone:
                x = 0
                while x < WIDE:
                    long = rng.integers(10, 30)
                    row[x : x + long] = rng.choice([-0.035, 0.0, 0.03])
                    x += long
                for x in rng.integers(0, WIDE, 3):
                    row[x : x + rng.integers(3, 9)] = -0.11
        elif grain == "metal":  # mostly plain, with worn and dull spots
            tone = rng.choice([-0.04, 0.0, 0.03, 0.09], (TALL, WIDE), p=[0.16, 0.62, 0.18, 0.04])
        elif grain == "dark wood":  # short, faint streaks, for something as small as a grip
            tone = rng.choice([-0.06, 0.0, 0.05], (TALL, WIDE // 2), p=[0.3, 0.45, 0.25]).repeat(2, 1)
        elif grain == "cloth":  # a weave
            tone = rng.choice([-0.06, 0.0, 0.05], (TALL, WIDE), p=[0.25, 0.5, 0.25])
        elif isinstance(grain, tuple):
            tone = rng.choice([-0.05, 0.0, 0.04], (TALL, WIDE))
        elif grain == "fur":  # tufts, two pixels tall
            tone = rng.choice([-0.22, -0.08, 0.06, 0.18], (TALL // 2, WIDE), p=[0.2, 0.3, 0.3, 0.2]).repeat(2, 0)
        else:
            tone = rng.choice([-0.04, 0.0, 0.04], (TALL, WIDE))
        if grain == "smooth":  # no pixels, but every light there is, from left to right
            light = np.linspace(0, 1, WIDE)[:, None]
            colour = np.array(base) * (0.22 + 1.25 * light) + 190 * np.clip(light - 0.72, 0, 1) ** 1.2
            tile = np.broadcast_to(np.clip(colour, 0, 255), (TALL, WIDE, 3))
        for shade, light in enumerate(SHADES):
            place = index * len(SHADES) + shade
            x, y = place % COLUMNS * WIDE, place // COLUMNS * TALL
            # Shadows lean to blue and light to yellow, a little.
            warm = 1 + np.array([0.05, 0.0, -0.06]) * (light - 0.9)
            if grain == "smooth":
                out[y : y + TALL, x : x + WIDE, :3] = tile
                continue
            colours = np.array(base) * (camouflage(ORDER[index], TALL, WIDE) if isinstance(grain, tuple) else 1.0)
            out[y : y + TALL, x : x + WIDE, :3] = np.clip(colours * warm * light * (1 + tone[..., None]), 0, 255)
    return Image.fromarray(out)


# The game draws nothing with an entity's texture larger than this, and says so nowhere.
LARGEST = (1024, 512)


def sheet(models, entity=True, whole=None):
    """A texture of only the tiles that these models use, and the models with their places in it.
    One for items alone may be larger than an entity's."""
    tiles = lambda uv: (uv.mean(1) * SIZE // (WIDE, TALL)).astype(int) @ (1, COLUMNS)
    used = np.unique(np.concatenate([tiles(uv) for parts in models.values() for _, uv in parts.values()]))
    wide = LARGEST[0] // WIDE
    size = np.array([LARGEST[0], TALL * 2 ** int(np.ceil(np.log2(np.ceil(len(used) / wide))))])
    if entity and size[1] > LARGEST[1]:
        raise SystemExit(f"{len(used)} tiles do not fit a texture of {LARGEST}: use fewer materials")
    corner = lambda tile, columns: np.stack([tile % columns * WIDE, tile // columns * TALL], -1)
    whole, out = whole or texture(), Image.new("RGBA", tuple(int(n) for n in size))
    for place, tile in enumerate(used):
        x, y = (int(n) for n in corner(tile, COLUMNS))
        out.paste(whole.crop((x, y, x + WIDE, y + TALL)), tuple(int(n) for n in corner(place, wide)))

    def moved(pts, uv):
        old = tiles(uv)
        by = corner(np.searchsorted(used, old), wide) - corner(old, COLUMNS)
        return pts, (uv * SIZE + by[:, None]) / size

    return out, {name: {k: moved(*part) for k, part in parts.items()} for name, parts in models.items()}


# ---------------------------------------------------------------- light

CELL = 0.11


class Solid:
    """Where the model is, in small cells, to find what shades what."""

    def __init__(self, faces):
        pts = []
        for _, q, _ in faces:
            n = int(np.clip(max(np.linalg.norm(q[1] - q[0]), np.linalg.norm(q[2] - q[1]), np.linalg.norm(q[3] - q[0])) / (CELL * 0.7), 1, 140)) + 1
            t = np.linspace(0, 1, n)
            u, v = np.meshgrid(t, t)
            u, v = u.ravel()[:, None], v.ravel()[:, None]
            pts.append((1 - v) * ((1 - u) * q[0] + u * q[1]) + v * ((1 - u) * q[3] + u * q[2]))
        pts = np.concatenate(pts)
        self.low = pts.min(0) - CELL
        cells = ((pts - self.low) / CELL).astype(int)
        self.grid = np.zeros(cells.max(0) + 2, bool)
        self.grid[tuple(cells.T)] = True

    def at(self, p):
        c = ((p - self.low) / CELL).astype(int)
        inside = ((c >= 0) & (c < self.grid.shape)).all(-1)
        c = np.where(inside[..., None], c, 0)
        return self.grid[c[..., 0], c[..., 1], c[..., 2]] & inside


def rays(n=44):
    i = np.arange(n) + 0.5
    phi, z = np.pi * (1 + 5**0.5) * i, 1 - 2 * i / n
    r = np.sqrt(1 - z * z)
    return np.stack([r * np.cos(phi), r * np.sin(phi), z], -1)


def open_sky(solid, p, n):
    """How much of what a surface sees is not blocked near by, 0 to 1."""
    d = rays()
    out = np.zeros(len(p))
    steps = np.arange(0.24, 1.7, CELL * 1.1)
    for a in range(0, len(p), 1500):
        q, k = p[a : a + 1500], n[a : a + 1500]
        cos = k @ d.T
        weight = np.clip(cos - 0.12, 0, None)
        blocked = np.zeros(cos.shape)
        for s in steps:
            hit = solid.at(q[:, None] + k[:, None] * 0.13 + d[None] * s)
            blocked = np.maximum(blocked, hit * (1 - s / 2.0))
        out[a : a + 1500] = 1 - (blocked * weight).sum(1) / weight.sum(1)
    return out


def shades(normals, sky):
    """Lit from above, the ends darker than the sides: a shade for each face."""
    _, y, z = normals.T
    light = np.select([y > 0.8, y > 0.2, y < -0.5, np.abs(z) > 0.7], [3, 2, 0, 1], 2 - (y < -0.2))
    return np.clip(light - (sky < 0.55), 0, 3).astype(int)


SMOOTH = [i for i, (_, grain) in enumerate(MATERIALS.values()) if grain == "smooth"]
GLINT = np.array([0.36, 0.93, 0.0])


def glow(mats, pts, nrm, sky):
    """The light on smooth materials at each corner, 0 to 1. Faces that meet at a shallow angle share
    the light where they do, so that a tube of many sides looks round."""
    out = np.zeros(pts.shape[:2])
    meet = {}
    which = np.flatnonzero(np.isin(mats, SMOOTH))
    key = lambda f, c: (mats[f], *np.round(pts[f, c] * 500).astype(int))
    for f in which:
        for c in range(4):
            meet.setdefault(key(f, c), set()).add(f)
    for f in which:
        for c in range(4):
            near = [g for g in meet[key(f, c)] if nrm[g] @ nrm[f] > 0.7]
            n, seen = unit(nrm[near].sum(0)), sky[near].mean()
            light = 0.12 + 0.40 * (n[1] * 0.5 + 0.5) + 0.14 * abs(n[0]) + 0.36 * max(0, n @ GLINT) ** 16
            out[f, c] = light * (0.55 + 0.45 * seen)
    return out


CACHE = Path(__file__).parent.parent / "target/baked"


def bake(faces, around=(), density=DENSITY, corner=CORNER, lit=True):
    """As `worked_out`, or as it was worked out before from the very same faces by this same file."""
    key = hashlib.sha256(Path(__file__).read_bytes())
    key.update(repr((density, corner, lit, len(faces), [m for m, _, _ in [*faces, *around]])).encode())
    for _, q, n in [*faces, *around]:
        key.update(np.asarray(q, float).tobytes() + np.asarray(n, float).tobytes())
    path = CACHE / f"{key.hexdigest()}.npz"
    if path.exists():
        with np.load(path) as old:
            return old["pts"], old["uv"]
    pts, uv = worked_out(faces, around, density, corner, lit)
    CACHE.mkdir(parents=True, exist_ok=True)
    part = path.with_suffix(f".{os.getpid()}.npz")
    np.savez(part, pts=pts, uv=uv)
    os.replace(part, path)
    return pts, uv


def worked_out(faces, around, density, corner, lit):
    """The faces with a place in the texture for each corner: (corners, uv), uv from 0 to 1."""
    mats = np.array([ORDER.index(m) for m, _, _ in faces])
    pts = np.stack([q for _, q, _ in faces])
    nrm = unit(np.stack([n for _, _, n in faces]))
    # Corners go round so that the front is outward, which is the side the game draws.
    facing = np.cross(pts[:, 1] - pts[:, 0], pts[:, 2] - pts[:, 0]) + np.cross(pts[:, 2] - pts[:, 0], pts[:, 3] - pts[:, 0])
    wrong = (facing * nrm).sum(-1) < 0
    # A triangle's last corner is said twice, and must stay last.
    triangle = np.linalg.norm(pts[:, 3] - pts[:, 2], axis=-1) < 1e-9
    for flip, order in ((wrong & ~triangle, [0, 3, 2, 1]), (wrong & triangle, [1, 0, 2, 3])):
        pts[flip] = pts[flip][:, order]
    sky = open_sky(Solid(list(faces) + list(around)), pts.mean(1), nrm)
    shade = shades(nrm, sky) if lit else 2 - (sky < 0.5)
    smooth = np.isin(mats, SMOOTH)
    shade[smooth] = 0
    tile = mats * len(SHADES) + shade
    # Seen from the side the grid runs along z and y; from above along z and x; from the ends along x and y.
    x, y, z = pts[..., 0], pts[..., 1], pts[..., 2]
    ax, ay, az = np.abs(nrm).T[..., None]
    end = (az > ax) & (az > ay)
    across = np.where(end, x, z)
    down = np.where((ay >= ax) & ~end, x, y)
    u = np.clip((across - corner[0]) * density, 0.02, WIDE - 0.02)
    v = np.clip((corner[1] - down) * density, 0.02, TALL - 0.02)
    # A face in the line between two rows of pixels would flicker between them.
    thin = (v.max(1) - v.min(1)) < 0.05
    v[thin] = np.floor(v[thin][:, :1]) + 0.5
    u[smooth] = np.clip(glow(mats, pts, nrm, sky)[smooth] * WIDE, 1, WIDE - 1)
    v[smooth] = TALL / 2 + 0.5
    uv = np.stack([(tile[:, None] % COLUMNS * WIDE + u) / SIZE[0], (tile[:, None] // COLUMNS * TALL + v) / SIZE[1]], -1)
    return pts, uv


# ---------------------------------------------------------------- pictures


@functools.lru_cache(None)
def looks(of):
    """What tells one whole texture from another. Those are kept, so the place of each is its own."""
    whole = next(t for t in (texture(), marked(("dye_cloth", "dye_camo", "dye_steel")), *map(finished, FINISHES)) if id(t) == of)
    return hashlib.sha256(whole.tobytes()).hexdigest()


def picture(meshes, turn, size, scale=None, middle=None, margin=1.0, textures=None):
    """As `drawn`, or as it was drawn before from the very same meshes by this same file."""
    key = hashlib.sha256(Path(__file__).read_bytes())
    key.update(repr((size, scale, None if middle is None else [float(v) for v in middle], margin, len(meshes))).encode())
    key.update("".join(looks(id(t)) for t in textures or [texture()]).encode())
    for a in (turn, *(a for m in meshes for a in m)):
        a = np.ascontiguousarray(a)
        key.update(repr((a.shape, a.dtype.str)).encode() + a.tobytes())
    path = CACHE / f"{key.hexdigest()}.png.npz"
    if path.exists():
        with np.load(path) as old:
            return old["img"]
    img = drawn(meshes, turn, size, scale, middle, margin, textures)
    CACHE.mkdir(parents=True, exist_ok=True)
    part = path.with_suffix(f".{os.getpid()}.npz")
    np.savez_compressed(part, img=img)
    os.replace(part, path)
    return img


def drawn(meshes, turn, size, scale=None, middle=None, margin=1.0, textures=None):
    """Draws baked meshes flat, seen along -z after `turn`. Returns RGBA, or one after the other for
    each of `textures`."""
    tex = np.concatenate([np.array(t) for t in textures], -1) if textures else np.array(texture())
    w, h = size
    pts = np.concatenate([p for p, _ in meshes]) @ turn.T
    uvs = np.concatenate([t for _, t in meshes]) * [SIZE[0], SIZE[1]]
    lo, hi = pts.reshape(-1, 3).min(0), pts.reshape(-1, 3).max(0)
    if scale is None:
        scale = min((w - 2 * margin) / (hi - lo)[0], (h - 2 * margin) / (hi - lo)[1])
    if middle is None:
        middle = (lo + hi) / 2
    xy = (pts[..., :2] - middle[:2]) * scale * [1, -1] + [w / 2, h / 2]
    img, depth = np.zeros((h, w, tex.shape[-1]), np.uint8), np.full((h, w), -np.inf)
    for q, z, t in zip(xy, pts[..., 2], uvs):
        for tri in ((0, 1, 2), (0, 2, 3)):
            a, b, c = q[list(tri)]
            area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
            if area >= -1e-9:  # its back, as y runs down here
                continue
            x0, y0 = np.floor(q[list(tri)].min(0) - 0.5).astype(int).clip(0)
            x1, y1 = np.ceil(q[list(tri)].max(0) + 0.5).astype(int)
            x1, y1 = min(x1, w), min(y1, h)
            if x1 <= x0 or y1 <= y0:
                continue
            Y, X = np.mgrid[y0:y1, x0:x1] + 0.5
            wb = ((X - a[0]) * (c[1] - a[1]) - (Y - a[1]) * (c[0] - a[0])) / area
            wc = ((b[0] - a[0]) * (Y - a[1]) - (b[1] - a[1]) * (X - a[0])) / area
            wa = 1 - wb - wc
            Z = wa * z[tri[0]] + wb * z[tri[1]] + wc * z[tri[2]]
            near = depth[y0:y1, x0:x1]
            ok = (wa >= -1e-6) & (wb >= -1e-6) & (wc >= -1e-6) & (Z > near)
            if not ok.any():
                continue
            near[ok] = Z[ok]
            uv = wa[ok][:, None] * t[tri[0]] + wb[ok][:, None] * t[tri[1]] + wc[ok][:, None] * t[tri[2]]
            img[y0:y1, x0:x1][ok] = tex[uv[:, 1].astype(int), uv[:, 0].astype(int)]
    return img


def turned(yaw, pitch, roll=0.0):
    a, b, c = np.radians([yaw, pitch, roll])
    y = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    x = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    z = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    return z @ x @ y
