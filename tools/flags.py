"""Draws the flags, large and then made small, so that their lines keep their real widths.

The cloth is 96 by 64 pixels: 3 to 2, which every flag here is drawn in. A length is in parts of
the flag's height, from its upper left corner at the pole."""

import numpy as np
from PIL import Image, ImageDraw

WIDE, TALL = 96, 64
FINE = 12  # how much larger it is drawn
H = TALL * FINE
W = 1.5

WHITE, BLACK, GOLD = (240, 238, 232), (24, 23, 25), (232, 182, 50)


class Cloth:
    def __init__(self, colour):
        self.image = Image.new("RGB", (WIDE * FINE, H), colour)
        self.d = ImageDraw.Draw(self.image)

    def box(self, x0, y0, x1, y1, c):
        self.d.rectangle([x0 * H, y0 * H, x1 * H - 1, y1 * H - 1], fill=c)

    def poly(self, points, c):
        self.d.polygon([(x * H, y * H) for x, y in points], fill=c)

    def disc(self, x, y, r, c):
        self.d.ellipse([(x - r) * H, (y - r) * H, (x + r) * H, (y + r) * H], fill=c)

    def line(self, points, wide, c):
        self.d.line([(x * H, y * H) for x, y in points], fill=c, width=max(1, round(wide * H)), joint="curve")
        for x, y in (points[0], points[-1]):
            self.disc(x, y, wide / 2, c)

    def star(self, x, y, r, c, inner=0.382):
        turn = [(-np.pi / 2 + i * np.pi / 5, r if i % 2 == 0 else r * inner) for i in range(10)]
        self.poly([(x + s * np.cos(a), y + s * np.sin(a)) for a, s in turn], c)

    def bars(self, colours, across=False):
        n = len(colours)
        for i, c in enumerate(colours):
            self.box(*((i * W / n, 0, (i + 1) * W / n, 1) if across else (0, i / n, W, (i + 1) / n)), c)


def britain():
    blue, red = (18, 32, 100), (200, 24, 44)
    y, x = np.mgrid[0:H, 0 : WIDE * FINE]
    u, v = (x + 0.5) / H - W / 2, 0.5 - (y + 0.5) / H
    long = np.hypot(W, 1)
    a = np.empty((H, WIDE * FINE, 3))
    a[:] = blue
    for slope in (1, -1):
        off = (v * W - slope * u) / long  # how far above the diagonal
        a[np.abs(off) < 0.1] = WHITE
    for along in ((-W, 1), (W, 1), (W, -1), (-W, -1)):
        # Saint Patrick's red lies on the anticlockwise side of each arm's middle.
        off = (v * along[0] - u * along[1]) / long
        a[(u * along[0] + v * along[1] > 0) & (off > 0) & (off < 1 / 15)] = red
    a[(np.abs(u) < 1 / 6) | (np.abs(v) < 1 / 6)] = WHITE
    a[(np.abs(u) < 0.1) | (np.abs(v) < 0.1)] = red
    f = Cloth(blue)
    f.image = Image.fromarray(a.astype(np.uint8))
    return f


def france():
    f = Cloth(WHITE)
    f.bars([(20, 38, 100), WHITE, (214, 32, 50)], across=True)
    return f


def free_france():
    f, red, m = france(), (196, 24, 42), W / 2
    f.box(m - 0.028, 0.2, m + 0.028, 0.82, red)
    f.box(m - 0.1, 0.32, m + 0.1, 0.376, red)
    f.box(m - 0.16, 0.47, m + 0.16, 0.526, red)
    return f


def russia():
    f = Cloth(WHITE)
    f.bars([WHITE, (22, 60, 156), (204, 40, 36)])
    return f


def united_states():
    """Forty-eight stars, as from 1912 to 1959."""
    f, red, blue = Cloth(WHITE), (178, 30, 50), (40, 42, 92)
    for i in range(0, 13, 2):
        f.box(0, i / 13, W, (i + 1) / 13, red)
    wide, tall = 0.7, 7 / 13
    f.box(0, 0, wide, tall, blue)
    for row in range(6):
        for n in range(8):
            f.star((n + 0.5) * wide / 8, (row + 0.5) * tall / 6, 0.036, WHITE, 0.45)
    return f


def shield(x, y, r):
    """The outline of a shield about (x, y), r half its width."""
    curve = [(np.cos(a), 0.35 + 0.95 * np.sin(a)) for a in np.linspace(0, np.pi, 24)]
    return [(x + r * u, y + r * v) for u, v in [(-1, -1), (1, -1), *curve]]


def crown(f, x, y, r):
    f.box(x - r, y - r * 0.28, x + r, y, GOLD)
    for u in (-0.8, -0.4, 0, 0.4, 0.8):
        f.line([(x + u * r * 1.1, y - r * 0.2), (x + u * r * 0.7, y - r * (1.0 - u * u * 0.4))], r * 0.2, GOLD)
    f.box(x - r * 0.5, y - r * 0.62, x + r * 0.5, y - r * 0.28, (190, 32, 40))
    f.disc(x, y - r * 1.12, r * 0.2, GOLD)


def italy():
    """The kingdom's, with the arms of Savoy."""
    f, red = Cloth(WHITE), (200, 36, 48)
    f.bars([(0, 132, 70), WHITE, red], across=True)
    x, y = W / 2, 0.52
    f.poly(shield(x, y, 0.165), (24, 62, 150))
    f.poly(shield(x, y, 0.132), red)
    f.box(x - 0.03, y - 0.132, x + 0.03, y + 0.168, WHITE)
    f.box(x - 0.132, y - 0.045, x + 0.132, y + 0.015, WHITE)
    crown(f, x, 0.35, 0.1)
    return f


def germany():
    """The empire's."""
    f = Cloth(WHITE)
    f.bars([BLACK, WHITE, (208, 24, 36)])
    return f


def austria_hungary():
    """The ensign of 1869: Austria's half red below, Hungary's green, and the arms of both."""
    f, red, green = Cloth(WHITE), (204, 28, 44), (30, 112, 66)
    f.bars([red, WHITE, red])
    f.box(W / 2, 2 / 3, W, 1, green)
    for x, own in ((W * 0.3, True), (W * 0.7, False)):
        y = 0.51
        f.poly(shield(x, y, 0.15), GOLD)
        f.poly(shield(x, y, 0.136), red)
        if own:
            f.box(x - 0.136, y - 0.045, x + 0.136, y + 0.035, WHITE)
        else:
            for i in range(4):
                f.box(x - 0.136, y - 0.136 + i * 0.076, x, y - 0.098 + i * 0.076, WHITE)
            f.line([(x + 0.068, y - 0.1), (x + 0.068, y + 0.09)], 0.022, WHITE)
            f.line([(x + 0.03, y - 0.055), (x + 0.106, y - 0.055)], 0.02, WHITE)
            f.line([(x + 0.018, y - 0.005), (x + 0.118, y - 0.005)], 0.02, WHITE)
        crown(f, x, 0.345, 0.1)
    return f


def soviet_union():
    red, gold = (204, 12, 18), (255, 206, 30)
    f, x, y = Cloth(red), 0.36, 0.3
    # The sickle: a moon open to the upper left, its handle at the lower left
    f.disc(x + 0.005, y - 0.005, 0.125, gold)
    f.disc(x - 0.022, y - 0.025, 0.112, red)
    f.poly([(x - 0.16, y - 0.16), (x + 0.0, y - 0.16), (x - 0.04, y - 0.02), (x - 0.16, y + 0.06)], red)
    f.line([(x - 0.075, y + 0.085), (x - 0.125, y + 0.135)], 0.034, gold)
    # The hammer over it
    f.line([(x - 0.06, y - 0.05), (x + 0.115, y + 0.125)], 0.034, gold)
    f.poly([(x - 0.125, y - 0.035), (x - 0.05, y - 0.11), (x - 0.005, y - 0.065), (x - 0.08, y + 0.01)], gold)
    f.star(x, 0.115, 0.06, gold)
    f.star(x, 0.115, 0.03, red)
    return f


def japan():
    f = Cloth(WHITE)
    f.disc(W / 2, 0.5, 0.3, (188, 8, 42))
    return f


def iron_cross(f, x, y, r, c):
    """Four arms that widen outward, their sides hollow."""
    curve = [(0.17 + 0.3 * t**2.2, 0.17 + 0.83 * t) for t in np.linspace(0, 1, 9)]
    arm = [(-u, -v) for u, v in reversed(curve)] + [(u, -v) for u, v in curve]
    for turn in range(4):
        s, k = [(0, 1), (1, 0), (0, -1), (-1, 0)][turn]
        f.poly([(x + r * (u * k - v * s), y + r * (u * s + v * k)) for u, v in arm], c)
    f.box(x - 0.18 * r, y - 0.18 * r, x + 0.18 * r, y + 0.18 * r, c)


def eagle(f, x, y, r):
    """The empire's eagle, its wings spread, looking to the pole."""
    red = (206, 20, 30)
    at = lambda points: [(x + u * r, y + v * r) for u, v in points]
    for s in (-1, 1):
        f.poly(at([(s * 0.1, -0.3), (s * 0.34, -0.42), (s * 0.5, -0.72), (s * 0.66, -0.62), (s * 0.6, -0.28), (s * 0.4, 0.0), (s * 0.12, 0.1)]), BLACK)
        for tip, root in (((0.8, -0.52), (0.56, -0.55)), ((0.86, -0.3), (0.52, -0.42)), ((0.84, -0.08), (0.48, -0.28)), ((0.74, 0.12), (0.42, -0.16)), ((0.6, 0.27), (0.34, -0.08)), ((0.43, 0.36), (0.26, -0.02))):
            f.line(at([(s * root[0], root[1]), (s * tip[0], tip[1])]), 0.085 * r, BLACK)
        f.line(at([(s * 0.12, 0.3), (s * 0.36, 0.46)]), 0.1 * r, BLACK)
        for u, v in ((0.62, 0.42), (0.6, 0.56), (0.46, 0.64)):
            f.line(at([(s * 0.38, 0.47), (s * u, v)]), 0.06 * r, red)
        f.line(at([(0, 0.4), (s * 0.13, 0.68), (s * 0.3, 0.8)]), 0.075 * r, BLACK)
    f.poly(at([(-0.17, -0.34), (0.17, -0.34), (0.22, 0.05), (0.1, 0.42), (0, 0.5), (-0.1, 0.42), (-0.22, 0.05)]), BLACK)
    f.line(at([(0, 0.4), (0, 0.88)]), 0.12 * r, BLACK)
    f.line(at([(0.02, -0.3), (0.02, -0.62)]), 0.2 * r, BLACK)
    f.disc(x - 0.01 * r, y - 0.68 * r, 0.13 * r, BLACK)
    f.poly(at([(-0.1, -0.78), (-0.33, -0.66), (-0.3, -0.58), (-0.1, -0.62)]), red)
    f.disc(x - 0.03 * r, y - 0.71 * r, 0.03 * r, WHITE)


def german_reich():
    """The war flag of 1938 in its lay-out, but with the old empire's eagle where its party's sign was."""
    f, m = Cloth((205, 16, 26)), 0.56
    layers = ((0.112, 0.3, WHITE), (0.09, 0.278, BLACK), (0.072, 0.26, WHITE), (0.046, 0, BLACK))
    for half, ring, c in layers:
        f.box(m - half, 0, m + half, 1, c)
        f.box(0, 0.5 - half, W, 0.5 + half, c)
        if ring:
            f.disc(m, 0.5, ring, c)
    f.disc(m, 0.5, 0.246, BLACK)
    f.disc(m, 0.5, 0.23, WHITE)
    eagle(f, m, 0.505, 0.215)
    for r, c in ((0.128, WHITE), (0.108, BLACK)):
        iron_cross(f, 0.19, 0.19, r, c)
    return f


def draw(land):
    """The cloth in colours of 0 to 255, with a little of its weave."""
    small = globals()[land]().image.resize((WIDE, TALL), Image.LANCZOS)
    weave = np.random.default_rng(sum(map(ord, land))).choice([-0.025, 0, 0.02], (TALL, WIDE, 1))
    return np.clip(np.array(small, float) * (1 + weave), 0, 255)
