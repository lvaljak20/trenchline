"""Pieces the guns share: stocks, bolts, sights, trigger guards. Shapes come from mesh.py.

Each gun's file has PARTS, the shapes of each moving part, and GEOMETRY, where the hands and the
attachments go. The parts are `body`; `bolt`, which moves with the action; `clip` and `round`, seen
only while they are loaded; and `magazine`, which comes out to be changed.
"""

from .mesh import *  # noqa: F401,F403

SIGHT_LINE = 1.5


def across(material, r, x0, x1, y, z):
    """A round bar from side to side: a pin, a screw's head, a knob."""
    return moved(turned(tube(material, r, x0, x1), "y", 90), (0, y, z))


def upright(material, r, y0, y1, x, z):
    return moved(turned(tube(material, r, -y1, -y0), "x", 90), (x, 0, z))


def screw(y, z, half, r=0.13):
    out = across("steel", r, -half - 0.03, half + 0.03, y, z)
    return out + [f for s in (-1, 1) for f in block("bore", (s * half, y - 0.02, z - r * 0.8), (s * (half + 0.035), y + 0.02, z + r * 0.8))]


def loop(material, at, w, h):
    """A sling's loop, hanging under the wood."""
    x, y, z = at
    low, t = y - 2 * h, 0.07
    out = block(material, (x - w, low, z - t), (x + w, low + 2 * t, z + t))
    for s in (-1, 1):
        out += block(material, (x + s * w, low, z - t), (x + s * (w - 2 * t), y + 0.1, z + t))
    return out


def blade(front, top=SIGHT_LINE, base=0.3, ears=False, material="blued"):
    """The front sight, with ears beside it to guard it."""
    out = plate(material, [(front - 0.55, base), (front + 0.75, base), (front + 0.35, top - 0.5), (front - 0.3, top - 0.5)], 0.22)
    out += plate("black", [(front - 0.14, top - 0.55), (front + 0.24, top - 0.55), (front + 0.10, top), (front - 0.10, top)], 0.065)
    if ears:
        for s in (-1, 1):
            shape = [(front - 0.45, base), (front + 0.6, base), (front + 0.45, top + 0.1), (front + 0.1, top + 0.28), (front - 0.3, top + 0.1)]
            out += plate(material, shape, 0.05, x=s * 0.52)
        out += mid(material, 0.55, base - 0.05, base + 0.2, front - 0.45, front + 0.6)
    return out


def irons(front, rear, top=SIGHT_LINE, base=0.3, ears=False, material="blued", leaf=2.6):
    """A blade in front and a notch behind, both ending at the line of sight."""
    out = blade(front, top, base, ears, material)
    # The rear sight's bed, its long leaf with a slide on it, and the notch
    out += plate(material, [(rear - leaf, base), (rear + 0.5, base), (rear + 0.5, top - 0.62), (rear - leaf + 0.5, top - 0.95)], 0.40)
    out += plate("steel", [(rear - leaf + 0.3, top - 0.95), (rear + 0.45, top - 0.62), (rear + 0.45, top - 0.44), (rear - leaf + 0.3, top - 0.80)], 0.30)
    out += mid(material, 0.46, top - 0.88, top - 0.62, rear - 1.1, rear - 0.7)
    out += mid("black", 0.42, top - 0.50, top - 0.22, rear + 0.05, rear + 0.27)
    for s in (-1, 1):
        out += block("black", (s * 0.12, top - 0.24, rear + 0.05), (s * 0.42, top, rear + 0.27))
    return out


def aperture(z, base, top=SIGHT_LINE, material="blued"):
    """A rear sight to look through: a small square hole in a plate, on a block, with wings beside it."""
    hole, out_ = 0.19, 0.36
    a, b = z, z + 0.16
    out = mid(material, 0.40, base, top - out_, z - 0.5, z + 0.4)
    out += mid("black", out_, top - out_, top - hole, a, b) + mid("black", out_, top + hole, top + out_, a, b)
    for s in (-1, 1):
        out += block("black", (s * hole, top - hole, a), (s * out_, top + hole, b))
        out += plate(material, [(z - 0.45, base), (z + 0.35, base), (z + 0.30, top + 0.2), (z - 0.20, top + 0.2)], 0.05, x=s * 0.44)
    return out


def curved(material, z0, z1, top, bottom, half, bend=0.0, lean=0.0, parts=5):
    """A magazine's box from `top` to `bottom`; it leans, and bends more the further it is from the gun."""
    at = lambda t: lean * t + bend * t * t
    ts = np.linspace(0, 1, parts)
    ys = top + (bottom - top) * ts
    front = [(z0 + at(t), y) for t, y in zip(ts, ys)]
    back = [(z1 + at(t), y) for t, y in zip(ts, ys)]
    return plate(material, front + back[::-1], half)


def ribs(material, z0, z1, top, bottom, half, bend=0.0, lean=0.0, count=2):
    """Pressed ribs along the sides of a `curved` magazine."""
    out, wide = [], z1 - z0
    for k in range(count):
        z = z0 + wide * (k + 1) / (count + 1)
        for s in (-1, 1):
            out += moved(curved(material, z - 0.09, z + 0.09, top, bottom, 0.03, bend, lean), (s * (half + 0.03), 0, 0))
    return out


def guard(z0, z1, top, low, material="blued"):
    """A trigger guard from z0 to z1 that hangs down to `low`."""
    path = [(0, top, z0), (0, low + 0.25, z0 + 0.05), (0, low, z0 + 0.45), (0, low, z1 - 0.5), (0, top, z1)]
    m = (z0 + z1) / 2 + 0.2
    pull = sweep("steel", [(0, top + 0.05, m), (0, (top + low) / 2, m + 0.12), (0, low + 0.25, m - 0.10)], [0.10, 0.09, 0.07], flat=1.6)
    return sweep(material, path, 0.075, flat=2.4) + pull


def handle(material, z, top, low, half=0.34, lean=1.3, wide=1.35):
    """A pistol grip, raked back."""
    y = top + (low - top) * 0.45
    return plate(material, [(z, top), (z + wide, top), (z + wide + lean * 0.35, y), (z + wide + lean, low + 0.15), (z + wide + lean - 0.15, low), (z + lean, low), (z + lean * 0.42, y)], half)


def dots(z0, z1, step, r, x, y=0.0, hole=0.16):
    """Holes along both sides of a jacket."""
    return [f for z in np.arange(z0, z1, step) for s in (-1, 1) for f in block("bore", (s * (x - 0.01), y - hole, z), (s * (x + 0.012), y + hole, z + r))]


def bipod(z, y, long, spread=0.7):
    """Folded back under the barrel."""
    out = mid("blued", 0.55, y - 0.15, y + 0.35, z - 0.25, z + 0.25)
    for s in (-1, 1):
        out += sweep("blued", [(s * 0.45, y, z), (s * spread, y - 0.35, z + 1.4), (s * spread, y - 0.45, z + long)], 0.12)
        out += block("steel", (s * (spread - 0.22), y - 0.68, z + long - 0.1), (s * (spread + 0.22), y - 0.25, z + long + 0.12))
    return out


def trigger(z=6.3, top=-1.5, material="blued"):
    out = sweep(
        material,
        [(0, top, z - 1.75), (0, top - 0.42, z - 1.45), (0, top - 0.86, z - 0.8), (0, top - 1.0, z + 0.1), (0, top - 0.78, z + 1.0), (0, top - 0.2, z + 1.5)],
        0.075, flat=2.6,
    )
    blade = [(0, top + 0.2, z - 0.05), (0, top - 0.25, z + 0.10), (0, top - 0.62, z + 0.02), (0, top - 0.84, z - 0.2)]
    return out + sweep("steel", blade, [0.10, 0.09, 0.075, 0.06], flat=1.5)


def stock(wood, front, grip=False, plate_material="steel", slim=1.0, from_z=None, socket=False):
    """The wood from its front end to the butt, in one piece, with its butt plate and swivel."""
    k = slim
    st = [
        (front, -0.42, 0.50 * k, 0.40),
        (front + 0.35, -0.46, 0.66 * k, 0.56),
        (front + 1.2, -0.50, 0.72 * k, 0.62),
        (-5.5, -0.58, 0.79 * k, 0.71),
        (0.0, -0.66, 0.85 * k, 0.79),
        (4.8, -0.74, 0.86 * k, 0.82),
        (7.0, -0.90, 0.78 * k, 0.78),
        (8.5, -1.16, 0.64, 0.66),
        (10.0, -1.50, 0.66, 0.84),
        (12.6, -2.12, 0.74, 1.26),
        (17.2, -2.92, 0.80, 1.80),
        (17.55, -2.96, 0.78, 1.78),
    ]
    if grip:
        st[7] = (8.5, -1.30, 0.66, 0.82)
        st[8] = (9.7, -1.72, 0.67, 1.16)
        st.insert(9, (10.9, -1.82, 0.70, 1.08))
    st = st[:3] + [p for p in st[3:] if p[0] > front + 1.8]
    if from_z is not None:
        z, y, w, h = from_z
        st = [(z, y, w, h), *[p for p in st[3:] if p[0] > z + 0.8]]
    out = loft(wood, st)
    out += loft(plate_material, [(17.5, -2.96, 0.80, 1.81), (17.62, -2.96, 0.82, 1.83), (17.80, -2.96, 0.78, 1.78)])
    out += loop("blued", (0, -4.15, 14.6), 0.36, 0.30)
    if socket:
        out += loft("blued", [(7.0, -0.92, 0.84, 0.86), (7.12, -0.92, 0.88, 0.90), (8.0, -1.08, 0.80, 0.84), (8.12, -1.10, 0.74, 0.78)])
    return out


def handguard(wood, z0, z1, half=0.60, y=0.16, h=0.52):
    """The wood over the barrel."""
    return loft(wood, [(z0, y, half * 0.9, h * 0.86), (z0 + 0.3, y, half, h), (z1 - 0.3, y, half * 1.05, h), (z1, y, half * 0.95, h * 0.88)])


def band(z, y0=-1.28, y1=0.76, half=0.85, length=0.55, material="blued"):
    y, h = (y0 + y1) / 2, (y1 - y0) / 2
    b = 0.05
    st = [(z, y, half - b, h - b), (z + b, y, half, h), (z + length - b, y, half, h), (z + length, y, half - b, h - b)]
    return loft(material, st)


def barrel(front, back=0.9, r0=0.29, r1=0.47, material="blued", bore=0.12):
    """Tapered, and open at the muzzle."""
    out = hollow(material, r0 + 0.02, bore, front, front + 0.5)
    return out + lathe(material, [(front + 0.5, r0), (-4.0, r0 + 0.05), (-1.4, r1 - 0.06), (back, r1)], cap=(False, True))


def receiver(material="steel", back=7.0, clip=True):
    """The ring round the chamber, the rails beside the bolt and the bridge behind it."""
    out = lathe(material, [(0.55, 0.50), (0.75, 0.70), (0.95, 0.74), (2.3, 0.74), (2.42, 0.66)], y=0.02)
    out += loft(material, [(2.2, -0.36, 0.70, 0.42), (back, -0.36, 0.70, 0.42)])
    out += block(material, (-0.74, -0.30, 2.2), (-0.50, 0.42, back))
    out += block(material, (0.50, -0.30, 2.2), (0.74, 0.24, back - 1.0))
    out += lathe(material, [(5.0, 0.62), (5.1, 0.70), (5.9, 0.70), (6.0, 0.62)], y=0.02)
    if clip:
        for s in (-1, 1):
            out += block("blued", (s * 0.28, 0.55, 4.75), (s * 0.62, 1.02, 5.15))
    out += loft("blued", [(back - 0.6, -0.40, 0.62, 0.50), (back + 0.9, -0.55, 0.44, 0.40), (back + 1.7, -0.62, 0.26, 0.24)])
    return out


def bolt(handle="straight", material="steel", y=0.10):
    out = lathe(
        material,
        [(2.35, 0.34), (2.45, 0.40), (6.75, 0.40), (6.85, 0.45), (7.55, 0.45), (7.7, 0.32), (8.2, 0.25), (8.3, 0.29), (8.6, 0.29), (8.7, 0.24)],
        y=y,
    )
    out += plate(material, [(6.9, y + 0.30), (7.5, y + 0.30), (7.7, y + 0.62), (7.15, y + 0.66)], 0.10)
    out += block("blued", (0.30, 0.0, 2.9), (0.46, 0.30, 5.2))
    if handle == "straight":
        path = [(0.25, 0.22, 6.5), (0.9, 0.30, 6.5), (1.6, 0.39, 6.5), (2.1, 0.45, 6.5)]
        out += sweep(material, path, [0.24, 0.19, 0.15, 0.15]) + ball(material, 0.34, STRAIGHT_KNOB)
    else:
        path = [(0.25, 0.20, 6.5), (0.75, 0.22, 6.52), (1.12, 0.0, 6.54), (1.28, -0.38, 6.55), (1.32, -0.6, 6.55)]
        out += sweep(material, path, [0.24, 0.20, 0.17, 0.15, 0.15]) + ball(material, 0.33, BENT_KNOB)
    return out


def cartridge(x, y, z=4.8, r=0.17, long=1.9, bullet=0.8, tip="copper"):
    """A round whose base is at z."""
    f = z - long
    case = [(f, r * 0.72), (f + long * 0.14, r * 0.74), (f + long * 0.24, r * 0.95), (z - 0.12, r), (z - 0.08, r * 0.84), (z - 0.05, r), (z, r)]
    point = [(f - bullet, 0.01), (f - bullet * 0.8, r * 0.30), (f - bullet * 0.4, r * 0.62), (f + 0.02, r * 0.70)]
    return lathe("brass", case, x=x, y=y) + lathe(tip, point, x=x, y=y, cap=(False, False))


def rounds(count):
    """Rounds on a clip, and a round alone. Their foot is at y = 0."""
    clip = [f for i in range(count) for f in cartridge(0, 0.42 * i + 0.17)]
    clip += plate("steel", [(4.62, -0.05), (4.92, -0.05), (4.92, 0.42 * count), (4.62, 0.42 * count)], 0.20)
    return clip, cartridge(0, 0.17)


def cylinder(axis, r, count, z0=-0.6, z1=1.2):
    """A revolver's, with the bases of its rounds behind."""
    out = lathe("blued", [(z0, r), (z1, r)], y=axis)
    for i in range(count):
        t = 2 * np.pi * i / count + np.pi / 2
        x, y = r * 0.62 * np.cos(t), axis + r * 0.62 * np.sin(t)
        out += tube("brass", r * 0.21, z1 - 0.05, z1 + 0.06, x=x, y=y)
        out += tube("bore", r * 0.18, z0 - 0.02, z0 + 0.1, x=x, y=y)
        # A groove between two chambers
        t += np.pi / count
        groove = block("black", (-0.09, r - 0.10, z0 + 0.05), (0.09, r + 0.02, z0 + 0.9))
        out += moved(turned(groove, "z", np.degrees(t) - 90), (0, axis, 0))
    return out


STRAIGHT_KNOB = (2.15, 0.45, 6.5)
BENT_KNOB = (1.3, -0.75, 6.55)

RIFLE = {
    "sight_line": SIGHT_LINE,
    "knob": BENT_KNOB,
    "grip": (0.15, -1.5, 8.6),
    "fore": (-0.1, -1.35, -4.2),
    "travel": 3.0,
    "lift": 62.0,
    "axis": 0.0,
    "hip": (0.19, -0.19, -0.46),
    "eye": -0.36,
    "feed": "top",
    "load_at": (0.0, 0.0, 4.2),
    "load_dir": (0.0, 1.0, 0.0),
    "rack_left": False,
    # How far to the right the sights stand.
    "side": 0.0,
    # Where attachments go: the foot of a sight, the bayonet's lug and the magazine well.
    "rail": (0.95, 1.6),
    "lug": -1.0,
    "well": (-1.2, 1.7),
    # What hangs below the barrel, and the middle of the butt.
    "under": (-1.30, -4.2),
    "butt": (-2.96, 17.8),
    # Where the empty cases leave, and how fast; the depth a pan turns at; the hinge of a barrel that
    # tips down, with its degrees; and the joints of a toggle. See Geometry in src/engine/spec.rs.
    "port": (0.45, 0.45, 3.2),
    "throws": (62.0, 46.0, 14.0),
    "pan": None,
    "breaks": None,
    "toggle": None,
    # A lever under the grip: the height and depth of its joint, and the degrees it swings down.
    "lever": None,
}
PISTOL = RIFLE | {
    "sight_line": 0.95,
    "knob": (-0.55, 0.45, 1.4),
    "grip": (0.12, -2.0, 1.7),
    "fore": (-0.30, -2.5, 1.5),
    "travel": 1.5,
    "lift": 0.0,
    "hip": (0.14, -0.14, -0.42),
    "eye": -0.40,
    "feed": "magazine",
    "load_at": (-0.1, -4.2, 2.1),
    "load_dir": (0.0, -1.0, 0.25),
    "rack_left": True,
    "rail": (0.72, -0.2),
    "port": (0.30, 0.50, 0.2),
    "throws": (46.0, 52.0, 18.0),
}

LONG = {
    "thirdperson_righthand": {"rotation": [0, 0, 0], "translation": [0, 2.2, -1.6], "scale": [0.85, 0.85, 0.85]},
    "firstperson_righthand": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.5, 0.5, 0.5]},
}
SHORT = {
    "thirdperson_righthand": {"rotation": [0, 0, 0], "translation": [0, 3.6, 1.6], "scale": [0.85, 0.85, 0.85]},
    "firstperson_righthand": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.5, 0.5, 0.5]},
}
for display in (LONG, SHORT):
    for hand in ("thirdperson", "firstperson"):
        display[f"{hand}_lefthand"] = display[f"{hand}_righthand"]
