"""The attachments' models. A sight stands on y = 0; a muzzle or barrel part points to -z from
z = 0; a magazine hangs from y = 0 and runs back from z = 0.

What a lathe would make is round and smooth here, unlike the guns: a sight is close to the eye."""

from .parts import *

# The height of each sight's middle above its foot, for the line of sight.
HEIGHTS = {"reflector_sight": 1.50, "trench_scope": 1.30, "sniper_scope": 1.30, "rifle_scope": 1.30, "long_scope": 1.42, "vampir_scope": 1.50}
ROUND = 20
BLACK, STEEL, BRASS = "smooth_black", "smooth_steel", "smooth_brass"


def turning(material, profile, y=0.0, x=0.0, cap=(True, True), sides=ROUND):
    return lathe(material, profile, x=x, y=y, cap=cap, sides=sides)


def knob(material, r, x0, x1, y, z, sides=16):
    """A round knob on the side, its rim eased."""
    s, e = np.sign(x1 - x0), 0.04
    long = abs(x1 - x0)
    out = turned(turning(material, [(0, r), (long - e, r), (long, r - e)], sides=sides), "y", 90 * s)
    return moved(out, (x0, y, z))


def turret(y0, y1, r, z, cap="smooth_brass"):
    """A drum on top, with a milled rim and a coin's slot."""
    up = lambda faces: moved(turned(faces, "x", 90), (0, 0, z))
    out = up(turning(BLACK, [(-y1 + 0.10, r), (-y1 + 0.16, r + 0.04), (-y0 - 0.14, r + 0.04), (-y0 - 0.08, r * 0.8), (-y0, r * 0.8)], sides=18))
    out += up(turning(cap, [(-y1, r - 0.08), (-y1 + 0.03, r - 0.04), (-y1 + 0.10, r - 0.02)], sides=18))
    return out + mid("bore", 0.03, y1 - 0.01, y1 + 0.006, z - r * 0.6, z + r * 0.6)


def pipe(material, outside, r, y, sides=ROUND):
    """A tube open at both ends: the profile of its outside, and its bore's radius."""
    a, b = outside[0][0], outside[-1][0]
    skin = [(a - 0.002, r), *outside, (b + 0.002, r)]
    return turning(material, skin, y=y, cap=(False, False), sides=sides) + inside_out(turning("smooth_black", [(a, r), (b, r)], y=y, cap=(False, False), sides=sides))


def clamp(half, y1, z0, z1):
    """The foot of a sight: a block with sloping sides that grips the gun, and its cross bolts."""
    out = rings(BLACK, [[(-half, -0.14, z), (half, -0.14, z), (half, y1 * 0.45, z), (half * 0.72, y1, z), (-half * 0.72, y1, z), (-half, y1 * 0.45, z)] for z in (z0, z1)])
    for z in (z0 + 0.26, z1 - 0.26):
        out += knob(STEEL, 0.13, half, half + 0.13, 0.05, z, 12) + knob(STEEL, 0.11, -half, -half - 0.08, 0.05, z, 12)
    return out


def scope(length, r, front, y):
    a, b = -length / 2, length / 2
    back = front * 0.94
    body = [(a + 1.0, front), (a + 1.55, r), (b - 1.45, r), (b - 1.05, back)]
    out = turning(BLACK, body, y=y, cap=(False, False))
    out += pipe(BLACK, [(a, front - 0.05), (a + 0.05, front), (a + 0.12, front), (a + 0.15, front - 0.025), (a + 0.22, front - 0.025), (a + 0.25, front), (a + 1.0, front)], front - 0.07, y)
    out += pipe(BLACK, [(b - 1.05, back)] + [(b - 0.72 + k * 0.09 + d, back + e) for k in range(4) for d, e in ((0, 0), (0.02, 0.035), (0.06, 0.035), (0.08, 0))] + [(b - 0.04, back), (b, back - 0.05)], back - 0.08, y)
    # The lenses are domes, set in from the rims
    dome = lambda r_, z, s: turning("lens", sorted((z + s * h, r_ * k) for k, h in ((1.0, 0.0), (0.8, 0.05), (0.5, 0.09), (0.2, 0.105), (0.01, 0.11))), y=y, cap=(False, False))
    out += dome(front - 0.07, a + 0.24, -1) + dome(back - 0.08, b - 0.22, 1)
    out += turning(BRASS, [(a + 1.60, r), (a + 1.62, r + 0.025), (a + 1.70, r + 0.025), (a + 1.72, r)], y=y, cap=(False, False))
    # The turrets in the middle, on a thicker saddle
    out += turning(BLACK, [(-0.42, r), (-0.36, r + 0.07), (0.36, r + 0.07), (0.42, r)], y=y, cap=(False, False))
    out += turret(y + r, y + r + 0.42, 0.22, 0.0) + knob(BLACK, 0.20, r, r + 0.34, y, 0.0) + knob(BRASS, 0.15, r + 0.33, r + 0.38, y, 0.0)
    for z in (a * 0.46, b * 0.46):
        out += turning(STEEL, [(z - 0.24, r), (z - 0.22, r + 0.08), (z + 0.22, r + 0.08), (z + 0.24, r)], y=y, cap=(False, False))
        for s in (-1, 1):
            out += block(STEEL, (s * (r + 0.02), y - 0.07, z - 0.16), (s * (r + 0.17), y + 0.07, z + 0.16))
        out += rings(STEEL, [[(-0.16, 0.24, q), (0.16, 0.24, q), (0.16, y - r * 0.8, q), (-0.16, y - r * 0.8, q)] for q in (z - 0.18, z + 0.18)])
        out += clamp(0.30, 0.30, z - 0.36, z + 0.36)
    return out


def reflex():
    """A short round tube to look through, thin so that it hides little."""
    y = HEIGHTS["reflector_sight"]
    out = pipe(BLACK, [(-0.62, 1.00), (-0.57, 1.05), (-0.36, 1.05), (-0.31, 1.01), (0.31, 1.01), (0.36, 1.05), (0.50, 1.05), (0.55, 1.00)], 0.95, y, 40)
    out += turning(BRASS, [(-0.33, 1.012), (-0.32, 1.03), (-0.27, 1.03), (-0.26, 1.012)], y=y, cap=(False, False), sides=40)
    neck = lambda z: [(-0.30, 0.30, z), (0.30, 0.30, z), (0.42, 0.52, z), (-0.42, 0.52, z)]
    out += rings(BLACK, [neck(-0.40), neck(0.40)]) + clamp(0.42, 0.36, -0.95, 0.95)
    # The lamp's housing on the left, with its battery cap, and the knobs that set the mark
    out += turning(BLACK, [(-0.40, 0.20), (-0.36, 0.24), (0.36, 0.24), (0.40, 0.20)], x=-0.62, y=0.46, sides=16)
    out += turning(BRASS, [(0.40, 0.19), (0.50, 0.19), (0.53, 0.15)], x=-0.62, y=0.46, sides=16)
    out += turret(y + 0.98, y + 1.30, 0.17, 0.0) + knob(BLACK, 0.18, 0.99, 1.22, y, 0.0) + knob(BRASS, 0.13, 1.21, 1.26, y, 0.0)
    return out


def bayonet():
    """The pattern of 1907: a long blade with a groove, a guard, and wooden grips."""
    def section(z, top, edge, t):
        return [(-t, top, z), (t, top, z), (t, top - (top - edge) * 0.55, z), (0.004, edge, z), (-0.004, edge, z), (-t, top - (top - edge) * 0.55, z)]

    out = rings(STEEL, [section(*s) for s in ((-9.2, 0.02, -0.02, 0.01), (-8.9, 0.08, -0.12, 0.03), (-8.0, 0.13, -0.25, 0.055), (-6.5, 0.14, -0.31, 0.07), (-0.1, 0.14, -0.34, 0.08))])
    for s in (-1, 1):
        x = sorted((s * 0.074, s * 0.088))
        out += block(BLACK, (x[0], -0.02, -6.6), (x[1], 0.07, -0.5))
    guard = [(-0.16, -0.78), (0.04, -0.78), (0.06, -0.55), (0.06, 0.90), (0.0, 1.05), (-0.12, 1.05), (-0.18, 0.90), (-0.18, -0.55)]
    out += plate(STEEL, guard, 0.19)
    out += plate(STEEL, [(0.0, -0.36), (2.5, -0.36), (2.9, -0.52), (3.15, -0.46), (3.22, -0.1), (3.1, 0.15), (0.0, 0.15)], 0.13)
    grip = lambda z, w, k: [(-w, -0.42 * k, z), (w, -0.42 * k, z), (w * 1.25, -0.14, z), (w, 0.13 * k, z), (-w, 0.13 * k, z), (-w * 1.25, -0.14, z)]
    out += rings("wood", [grip(0.12, 0.17, 0.85), grip(0.3, 0.20, 1.0), grip(1.3, 0.21, 0.94), grip(2.2, 0.20, 1.05), grip(2.45, 0.16, 0.9)])
    return out + [f for z in (0.7, 1.85) for s in (-1, 1) for f in knob(BRASS, 0.09, s * 0.22, s * 0.275, -0.14, z, 12)]


def suppressor():
    """A long plain can: a milled collar at the gun, two grooves, and an eased front with its bore."""
    r = 0.60
    collar = [(0.32, 0.40), (0.30, 0.47)] + [(z, q) for k in range(5) for z, q in ((0.24 - k * 0.12, 0.50), (0.19 - k * 0.12, 0.54), (0.15 - k * 0.12, 0.50))][:]
    can = [(-5.55, 0.46), (-5.50, 0.53), (-5.40, r - 0.02), (-5.32, r), (-4.92, r), (-4.89, r - 0.035), (-4.80, r - 0.035), (-4.77, r)]
    can += [(-0.80, r), (-0.77, r - 0.035), (-0.68, r - 0.035), (-0.65, r), (-0.46, r), (-0.40, 0.50)]
    out = turning(BLACK, can, cap=(False, True)) + turning(STEEL, sorted(collar), cap=(False, True))
    out += turning(BLACK, [(-5.552, 0.17), (-5.55, 0.46)], cap=(False, False))
    out += inside_out(turning("bore", [(-5.552, 0.17), (-4.9, 0.17)], cap=(False, False)))
    return out + [f for f in turning("bore", [(-4.9, 0.17), (-4.89, 0.17)]) if f[2][2] < -0.9]


def trench_magazine():
    """A long steel box, bent a little forward, with pressed ribs and a sprung floor."""
    z = lambda y, at: at + 0.30 * (y / 5.0) ** 2 - 0.05
    rows = [0.1, -1.2, -2.5, -3.8, -5.1]
    ring = lambda y: [(x, y, z(y, d) + 0.02 * y) for x, d in ((-0.36, 0.0), (0.36, 0.0), (0.47, 0.14), (0.47, 3.26), (0.36, 3.4), (-0.36, 3.4), (-0.47, 3.26), (-0.47, 0.14))]
    out = rings(BLACK, [ring(y) for y in rows])
    for s in (-1, 1):
        for d in (0.7, 1.55, 2.4):
            for y0, y1 in zip(rows[1:-1], rows[2:]):
                y0, y1 = (y0 + 0.4 if y0 == rows[1] else y0), (y1 + 0.3 if y1 == rows[-1] else y1)
                at = lambda y, e, x: (s * x, y, z(y, d) + 0.02 * y + e)
                out += rings(BLACK, [[at(y, 0.0, 0.46), at(y, 0.07, 0.53), at(y, 0.25, 0.53), at(y, 0.32, 0.46)] for y in (y0, y1)])
    low = z(-5.1, 0) - 0.10
    out += [f for f in rings(STEEL, [[(-0.44 - e, y, low - 0.06 - e), (0.44 + e, y, low - 0.06 - e), (0.44 + e, y, low + 3.56 + e), (-0.44 - e, y, low + 3.56 + e)] for y, e in ((-5.06, 0.05), (-5.24, 0.05), (-5.32, 0.0))])]
    return out + knob_down(low + 1.75)


def knob_down(z):
    return moved(turned(turning(BRASS, [(0, 0.16), (0.05, 0.16), (0.08, 0.12)], sides=14), "x", 90), (0, -5.31, z))


def grenade_cup():
    """A short wide cup clamped over the muzzle, open in front."""
    out = pipe(STEEL, [(-3.0, 0.92), (-2.95, 1.0), (-2.7, 1.0), (-2.65, 0.94), (-0.7, 0.94)], 0.78, 0.0)
    out += turning(STEEL, [(-0.72, 0.94), (-0.3, 0.55), (0.9, 0.55)], cap=(False, True))
    return out + turning(BLACK, [(0.2, 0.6), (0.24, 0.66), (0.6, 0.66), (0.64, 0.6)]) + knob(BRASS, 0.16, 0.5, 0.95, 0.0, 0.42)


def oval(z, y, w, h, x=0.0, power=2.6, sides=ROUND):
    """A rounded cross-section, between an ellipse and a box."""
    a = np.linspace(0, 2 * np.pi, sides, endpoint=False)
    r = lambda v: np.sign(v) * np.abs(v) ** (2 / power)
    return [(float(x + w * r(np.cos(t))), float(y + h * r(np.sin(t))), z) for t in a]


def flash_hider():
    """A funnel that opens to the front, with a collar that clamps it to the barrel."""
    out = pipe(BLACK, [(-2.70, 0.76), (-2.62, 0.80), (-2.50, 0.78), (-0.35, 0.42), (-0.25, 0.40)], 0.36, 0.0)
    out += inside_out(turning("bore", [(-2.705, 0.72), (-0.6, 0.30)], cap=(False, False)))
    return out + pipe(STEEL, [(-0.30, 0.44), (-0.25, 0.50), (0.45, 0.50), (0.50, 0.44)], 0.30, 0.0) + knob(BRASS, 0.12, 0.42, 0.62, 0.0, 0.1, 12)


def drum(r, z0, z1, neck, sides=32):
    """A flat drum with its axis along the gun, below a short neck that goes into the well."""
    y, m = -neck - r + 0.25, (z0 + z1) / 2
    out = turning(BLACK, [(z0, r - 0.16), (z0 + 0.08, r), (z1 - 0.08, r), (z1, r - 0.16)], y=y, sides=sides)
    for k in (0.80, 0.42):  # pressed rings, and the key that winds it
        out += turning(BLACK, [(z0 - 0.06, r * k - 0.07), (z0 - 0.06, r * k), (z0 + 0.02, r * k + 0.05)], y=y, sides=sides)
    out += turning(STEEL, [(z0 - 0.16, 0.26), (z0 - 0.12, 0.32), (z0, 0.32)], y=y) + mid(STEEL, 0.09, y - 0.62, y + 0.62, z0 - 0.26, z0 - 0.12)
    for k in (0.12, 0.88):
        out += turning(STEEL, [(z0 + (z1 - z0) * k - 0.05, r), (z0 + (z1 - z0) * k, r + 0.04), (z0 + (z1 - z0) * k + 0.05, r)], y=y, cap=(False, False), sides=sides)
    return out + rings(BLACK, [[(-0.36, at, m - 0.72), (0.36, at, m - 0.72), (0.36, at, m + 0.72), (-0.36, at, m + 0.72)] for at in (0.25, -neck - 0.5)])


def upright_turning(material, profile, z=0.0, cap=(True, True), sides=ROUND):
    """Turned about a line that stands up: the profile is of heights, from the lowest."""
    return moved(turned(turning(material, [(-y, r) for y, r in reversed(profile)], cap=cap, sides=sides), "x", 90), (0, 0, z))


def hanger(half=0.42, z0=-0.5, z1=0.5):
    out = rings(BLACK, [[(-half, 0.42, z), (half, 0.42, z), (half * 0.8, -0.16, z), (-half * 0.8, -0.16, z)] for z in (z0, z1)])
    return out + knob(STEEL, 0.12, half * 0.9, half + 0.14, 0.12, (z0 + z1) / 2, 12)


def foregrip():
    grooves = [(-0.55 - k * 0.42 + d, 0.46 + e) for k in range(4) for d, e in ((0.0, 0.0), (-0.06, -0.05), (-0.12, -0.05), (-0.18, 0.0))]
    side = [(-0.12, 0.40), (-0.30, 0.46), *grooves, (-2.45, 0.50), (-2.62, 0.46), (-2.68, 0.36)]
    return hanger() + upright_turning("smooth_wood", side[::-1]) + upright_turning(BRASS, [(-2.74, 0.12), (-2.70, 0.20), (-2.66, 0.20)], sides=14)


def bipod_legs():
    """Folded forward below the barrel. The hand turns the whole of it down to stand on."""
    out = hanger(0.40, -0.3, 0.3) + knob(STEEL, 0.20, 0.36, 0.60, -0.36, 0.0) + knob(STEEL, 0.20, -0.36, -0.60, -0.36, 0.0)
    for s in (-1, 1):
        leg = lambda z0, z1, r: rings(BLACK if r > 0.1 else STEEL, [oval(z, -0.36, r, r, s * (0.42 + 0.11 * -z), 2.0, 12) for z in (z0, z1)])
        out += leg(-3.4, -0.1, 0.14) + leg(-5.4, -3.3, 0.095)
        out += rings(STEEL, [oval(z, -0.36, 0.19, 0.19, s * (0.42 + 0.11 * 3.4), 2.0, 12) for z in (-3.6, -3.3)])
        out += rings(BLACK, [oval(z, -0.36, w, 0.10, s * 1.02, 2.6, 12) for z, w in ((-5.62, 0.30), (-5.36, 0.34))])
    return out


def lamp():
    """A torch in two clips: a tube, a wide head with its glass, and a switch."""
    y = -0.62
    out = hanger(0.36, -0.9, -0.5) + hanger(0.36, 0.9, 1.3)
    body = [(-1.35, 0.44), (-1.20, 0.42), (1.95, 0.42), (2.00, 0.46), (2.30, 0.46), (2.38, 0.38)]
    out += turning(BLACK, body, y=y, cap=(False, True))
    for z in (-0.7, 1.1):
        out += turning(STEEL, [(z - 0.22, 0.42), (z - 0.20, 0.48), (z + 0.20, 0.48), (z + 0.22, 0.42)], y=y, cap=(False, False))
    out += pipe(BLACK, [(-2.30, 0.60), (-2.24, 0.66), (-1.75, 0.66), (-1.35, 0.44)], 0.56, y)
    out += turning(BRASS, [(-2.10, 0.665), (-2.08, 0.69), (-2.00, 0.69), (-1.98, 0.665)], y=y, cap=(False, False))
    out += turning("smooth_brass", [(-2.12, 0.56), (-1.9, 0.12)], y=y, cap=(False, False))
    out += turning("white", [(-2.14, 0.01), (-2.13, 0.40), (-2.12, 0.56)], y=y, cap=(True, False))
    return out + knob(BRASS, 0.14, 0.40, 0.56, y, 0.2, 12)


def butt_boot():
    """Leather drawn over the butt, laced on its right side."""
    out = rings("smooth_leather", [oval(z, 0.0, w, h, power=3.4, sides=28) for z, w, h in ((-1.55, 0.88, 1.84), (-1.45, 0.92, 1.92), (0.35, 0.92, 1.96), (0.62, 0.86, 1.88), (0.74, 0.68, 1.66))])
    out += rings(BLACK, [oval(z, 0.0, w, h, power=3.4, sides=28) for z, w, h in ((-1.32, 0.935, 1.945), (-1.20, 0.935, 1.945))])
    for k in range(4):
        y = -1.1 + k * 0.72
        for s in (-1, 1):
            out += sweep("canvas", [(0.92, y - 0.24 * s, -0.95), (0.98, y, -0.55), (0.92, y + 0.24 * s, -0.15)], 0.045)
        out += knob(BRASS, 0.07, 0.90, 0.96, y - 0.24, -0.95, 10) + knob(BRASS, 0.07, 0.90, 0.96, y - 0.24, -0.15, 10)
    return out


def cheek_rest():
    """A padded saddle over the comb of the stock, with two straps round it."""
    def saddle(z, w, top, low):
        half = [(w * np.cos(t), low + (top - low) * np.sin(t) ** 0.75) for t in np.linspace(0, np.pi, 17)]
        return [(float(x), float(y), z) for x, y in half]

    top = lambda z: 1.90 - 0.055 * (z + 2)
    out = rings("smooth_leather", [saddle(z, w, top(z) + h, 0.25) for z, w, h in ((-6.4, 0.74, 0.02), (-6.2, 0.86, 0.22), (-5.6, 0.94, 0.36), (-2.4, 1.00, 0.36), (-1.8, 0.98, 0.22), (-1.6, 0.88, 0.05))])
    for z in (-5.3, -2.7):
        # Drawn tight: the stock's middle and half its height here
        y, h = (float(np.interp(z, (-5.2, -0.6), v)) for v in ((0.84, 0.04), (1.26, 1.80)))
        out += rings(BLACK, [oval(z + d, y + 0.18, 1.02, h + 0.24, power=3.2, sides=28) for d in (-0.15, 0.15)])
        out += block(BRASS, (1.00, y - 0.25, z - 0.24), (1.08, y + 0.25, z + 0.24))
    return out


def shoulder_stock():
    """A board that hooks on the back of a pistol's grip."""
    out = rings(STEEL, [oval(z, y, 0.34, h, power=4) for z, y, h in ((-0.55, 0.0, 0.66), (0.10, 0.02, 0.62), (0.75, 0.05, 0.52))])
    shape = ((0.55, 0.05, 0.30, 0.46), (1.6, 0.16, 0.34, 0.50), (4.0, 0.20, 0.38, 0.62), (7.0, -0.05, 0.42, 1.00), (10.0, -0.42, 0.46, 1.42), (12.4, -0.72, 0.46, 1.66), (12.7, -0.74, 0.40, 1.60))
    out += rings("smooth_wood", [oval(z, y, w, h, power=3.0, sides=24) for z, y, w, h in shape])
    out += rings(STEEL, [oval(z, -0.74, w, h, power=3.0, sides=24) for z, w, h in ((12.66, 0.45, 1.66), (12.84, 0.45, 1.66), (12.92, 0.38, 1.58))])
    return out + knob(BRASS, 0.17, 0.30, 0.44, 0.05, 0.2, 14)


def krummlauf():
    """The bent barrel of 1944: a clamp, the bend, and the box with its prisms on top."""
    out = pipe(STEEL, [(-0.5, 0.48), (-0.4, 0.56), (0.7, 0.56), (0.8, 0.48)], 0.30, 0.0) + knob(BRASS, 0.14, 0.52, 0.76, 0.0, 0.3, 12)
    way = [(0.0, 0.0, -0.3), (0.0, 0.0, -1.4), (0.12, 0.0, -2.2), (0.42, 0.0, -3.1), (0.92, 0.0, -4.1), (1.50, 0.0, -5.1), (2.08, 0.0, -6.1)]
    a = np.radians(30)
    cut = lambda p, t, r: [(p[0] + r * np.cos(k) * np.cos(t), p[1] + r * np.sin(k), p[2] + r * np.cos(k) * np.sin(t)) for k in np.linspace(0, 2 * np.pi, 16, endpoint=False)]
    turn = [0.0, 0.0, a * 0.35, a * 0.75, a, a, a]
    out += rings(BLACK, [cut(p, t, 0.34) for p, t in zip(way, turn)][::-1])
    for i in (4, 5):
        out += rings(STEEL, [cut([way[i][k] + d * (way[i + 1][k] - way[i][k]) for k in range(3)], a, 0.42) for d in (0.55, 0.35)])
    end = [way[-1][0] + 0.004 * np.sin(a), 0.0, way[-1][2] - 0.004 * np.cos(a)]
    out += rings("bore", [cut(end, a, 0.18), cut(way[-1], a, 0.18)])
    # The periscope: two small boxes joined by a tube, the front one turned with the barrel
    out += block(BLACK, (-0.42, 0.55, -1.3), (0.42, 1.75, -0.3)) + block("lens", (-0.28, 0.85, -0.32), (0.28, 1.5, -0.27)) + block(STEEL, (-0.12, 0.3, -1.0), (0.12, 0.6, -0.6))
    front = moved(turned(block(BLACK, (-0.42, 0.55, -0.5), (0.42, 1.75, 0.5)) + block("lens", (-0.28, 0.85, -0.54), (0.28, 1.5, -0.48)), "y", -30), (0.25, 0.0, -2.0))
    return out + front


def cutts():
    """Slots across the top, through which the gas blows upwards."""
    out = pipe(STEEL, [(-2.3, 0.44), (-2.24, 0.52), (-0.2, 0.52), (-0.1, 0.46), (0.5, 0.46)], 0.22, 0.0)
    return out + [f for z in (-2.0, -1.55, -1.10, -0.65) for f in block("bore", (-0.36, 0.30, z), (0.36, 0.53, z + 0.22))] + knob(BRASS, 0.1, 0.44, 0.56, 0.0, 0.2, 12)


def maxim_silencer():
    """Hiram Percy Maxim's: its can hangs below the bore, so that the sights stay clear."""
    y = -0.22
    out = turning(BLACK, [(-4.90, 0.56), (-4.82, 0.66), (-0.40, 0.66), (-0.32, 0.56)], y=y) + pipe(STEEL, [(-0.4, 0.40), (0.4, 0.40), (0.5, 0.36)], 0.24, 0.0)
    out += [f for z in (-4.4, -0.9) for f in turning(BRASS, [(z, 0.66), (z + 0.03, 0.69), (z + 0.17, 0.69), (z + 0.2, 0.66)], y=y, cap=(False, False))]
    return out + turning("bore", [(-4.91, 0.17), (-4.899, 0.17)])


def pritchard():
    """A cruciform French blade in a gunmetal hilt that clips under the barrel."""
    blade = lambda z, r: [(r * np.cos(k) * (1.0 if i % 2 == 0 else 0.42), -0.05 + r * np.sin(k) * (1.0 if i % 2 == 0 else 0.42), z) for i, k in enumerate(np.linspace(0, 2 * np.pi, 8, endpoint=False))]
    out = rings(STEEL, [blade(-5.6, 0.02), blade(-4.9, 0.11), blade(-0.6, 0.20)])
    out += rings(BRASS, [oval(z, -0.05, w, h, power=3.4) for z, w, h in ((-0.75, 0.26, 0.34), (-0.6, 0.34, 0.46), (1.2, 0.34, 0.46), (3.0, 0.26, 0.34), (3.2, 0.18, 0.26))])
    out += block(BRASS, (-0.14, -0.95, -0.55), (0.14, 0.45, -0.25)) + knob(STEEL, 0.13, 0.32, 0.46, -0.05, 1.6, 12)
    return moved(out, (0, 0.34, 0))


def wire_cutter():
    """Two horns that lead the wire into the jaws under the muzzle."""
    out = block(BLACK, (-0.30, -0.24, -0.9), (0.30, 0.10, 1.4)) + knob(BRASS, 0.17, 0.30, 0.44, -0.07, 0.5, 14) + knob(BRASS, 0.17, -0.30, -0.44, -0.07, 0.5, 14)
    for s in (-1, 1):
        out += sweep(STEEL, [(s * 0.24, -0.07, -0.5), (s * 0.20, -0.07, -1.5), (s * 0.42, -0.07, -2.4), (s * 1.00, -0.07, -3.3), (s * 1.12, -0.07, -3.8)], [0.17, 0.15, 0.13, 0.11, 0.07])
    return out + rings(BLACK, [oval(z, 0.35, 0.52, 0.52, power=2.2) for z in (0.7, 1.2)])


def vampir():
    """The tube that sees infrared, and the lamp above it that shines it."""
    y = HEIGHTS["vampir_scope"]
    out = scope(6.6, 0.42, 0.66, y)
    up = y + 2.15
    out += turning(BLACK, [(-1.30, 1.22), (-1.24, 1.32), (-0.90, 1.32), (-0.55, 1.05), (0.25, 0.70), (0.80, 0.62), (0.90, 0.50)], y=up, sides=28)
    out += turning("lens", [(-1.36, 0.70), (-1.33, 1.05), (-1.29, 1.18)], y=up, sides=28) + turning(STEEL, [(-1.34, 1.24), (-1.32, 1.30), (-1.22, 1.36), (-1.12, 1.36), (-1.10, 1.30)], y=up, cap=(False, False), sides=28)
    out += block(STEEL, (-0.22, y + 0.35, -0.75), (0.22, up - 0.8, 0.15)) + sweep(BLACK, [(0.0, up, 0.85), (0.0, up - 0.3, 1.7), (0.5, y + 0.6, 2.1), (0.75, y - 0.6, 2.2)], 0.12)
    return out


def periscope_stock():
    """A wooden frame behind the rifle: its lower glass is for the eye, its upper looks along the sights."""
    out = block("smooth_wood", (-0.95, -6.6, -2.4), (0.95, 6.8, -0.5)) + block(BLACK, (-1.05, 6.7, -2.5), (1.05, 7.0, -0.4)) + block(BLACK, (-1.05, -6.9, -2.5), (1.05, -6.5, -0.4))
    out += block("lens", (-0.65, 4.9, -2.45), (0.65, 6.3, -2.39)) + block("lens", (-0.65, -6.0, -0.52), (0.65, -4.6, -0.45))
    out += [f for y in (-3.4, 0.2, 3.6) for f in block(STEEL, (-1.02, y, -2.47), (1.02, y + 0.4, -0.43))]
    # The second butt, lower down, for the shoulder in the trench
    out += rings("smooth_wood", [oval(z, y, w, h, power=3.0) for z, y, w, h in ((-0.6, -4.0, 0.40, 0.55), (1.6, -4.4, 0.42, 0.9), (3.6, -4.8, 0.46, 1.5))]) + rings(STEEL, [oval(z, -4.8, 0.45, 1.5, power=3.0) for z in (3.58, 3.8)])
    return out + sweep(STEEL, [(0, -2.9, -2.4), (0, -2.6, -5.0), (0, -1.0, -8.0)], 0.12)


MODELS = {
    "krummlauf": krummlauf(),
    "cutts_compensator": cutts(),
    "maxim_silencer": maxim_silencer(),
    "pritchard_bayonet": pritchard(),
    "wire_cutter": wire_cutter(),
    "vampir_scope": vampir(),
    "periscope_stock": periscope_stock(),
    "grenade_cup": grenade_cup(),
    "reflector_sight": reflex(),
    "trench_scope": scope(5.0, 0.27, 0.43, 1.30),
    "sniper_scope": scope(8.8, 0.26, 0.50, 1.30),
    "rifle_scope": scope(6.4, 0.27, 0.44, 1.30),
    "long_scope": scope(10.4, 0.29, 0.62, 1.42),
    "flash_hider": flash_hider(),
    "drum_magazine": drum(2.15, -0.30, 1.75, 0.55),
    "snail_drum": drum(1.70, -0.10, 1.35, 0.95),
    "foregrip": foregrip(),
    "bipod": bipod_legs(),
    "barrel_lamp": lamp(),
    "butt_boot": butt_boot(),
    "cheek_rest": cheek_rest(),
    "shoulder_stock": shoulder_stock(),
    "bayonet": bayonet(),
    "suppressor": suppressor(),
    "trench_magazine": trench_magazine(),
}
