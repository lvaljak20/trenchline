"""The attachments' models. A sight stands on y = 0; a muzzle or barrel part points to -z from
z = 0; a magazine hangs from y = 0 and runs back from z = 0.

What a lathe would make is round and smooth here, unlike the guns: a sight is close to the eye."""

from .parts import *

# The height of each sight's middle above its foot, for the line of sight.
HEIGHTS = {"reflector_sight": 1.50, "trench_scope": 1.30, "sniper_scope": 1.30}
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


MODELS = {
    "grenade_cup": grenade_cup(),
    "reflector_sight": reflex(),
    "trench_scope": scope(5.0, 0.27, 0.43, 1.30),
    "sniper_scope": scope(8.8, 0.26, 0.50, 1.30),
    "bayonet": bayonet(),
    "suppressor": suppressor(),
    "trench_magazine": trench_magazine(),
}
