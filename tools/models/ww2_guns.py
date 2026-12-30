"""The guns of the second war that stand on the ground: rubber tyres, split trails, muzzle brakes.

The units and the parts are those of artillery.py, whose shapes these are made of.
"""

from .artillery import *


def disc(material, r, x0, x1, y, z=0.0):
    return moved(turned(lathe(material, [(x0, r), (x1, r)], sides=14), "y", 90), (0, y, z))


def tyre(x, y, r, half=0.8, paint="gun_grey", z=0.0):
    """A disc wheel with a rubber tyre."""
    out = disc("black", r, x - half, x + half, y, z) + disc(paint, r * 0.64, x - half - 0.08, x + half + 0.08, y, z)
    out += across("steel", r * 0.24, x - half - 0.3, x + half + 0.3, y, z)
    for a in range(0, 360, 60):
        at = (y + r * 0.44 * np.sin(np.radians(a)), z + r * 0.44 * np.cos(np.radians(a)))
        out += across("bore", 0.3, x - half - 0.12, x + half + 0.12, *at)
    return out


def tyres(track, y, r, **kw):
    return tyre(-track, y, r, **kw) + tyre(track, y, r, **kw) + across("steel", 0.5, -track, track, y, kw.get("z", 0.0))


def tube_of(paint, profile, r, brake=None):
    """A barrel with its bore, and a brake at the muzzle: `double` has two chambers, `slot` one."""
    long = profile[0][0]
    out = lathe(paint, profile, cap=(False, True)) + inside_out(lathe("bore", [(long, r), (long + 1.6, r * 0.7)], cap=(False, True)))
    out += lathe(paint, [(long, r), (long + 1e-3, profile[0][1])], cap=(False, False))
    wide = profile[0][1]
    for z in {"double": (0.7, 2.1), "slot": (0.8,)}.get(brake, ()):
        out += side("bore", wide * 0.86, -wide * 0.45, wide * 0.45, long + z, long + z + 0.8, wide * 0.16)
    return out


def trails(paint, axle, ground, long, spread, thick=0.6, start=1.6):
    """Two legs, spread apart, with a spade at the end of each."""
    out = []
    for s in (-1, 1):
        out += sweep(paint, [(s * start, axle, 1.0), (s * (start + spread) / 2 * 1.02, (axle + ground) / 2 + 0.6, long * 0.5), (s * spread, ground + 0.9, long)], thick)
        out += block("steel", (s * spread - 1.3, ground - 0.4, long - 0.2), (s * spread + 1.3, ground + 2.0, long + 0.25))
        out += block("steel", (s * spread - 0.2, ground + 1.6, long - 2.6), (s * spread + 0.2, ground + 2.3, long - 0.8))
    return out


def plates(paint, wide, low, high, z, gap, lean=12, notch=2.0):
    """A shield of two plates one behind the other, whose wings are bent back."""
    out = []
    for back, k in ((0.0, 1.0), (0.7, 0.94)):
        w = wide * k
        for s in (-1, 1):
            inner, bend = min(s * gap, s * w * 0.62), max(s * gap, s * w * 0.62)
            out += block(paint, (inner, low, z + back), (bend, high * k, z + back + 0.22))
            wing = block(paint, (min(0, s * w * 0.38), low + 0.6, 0), (max(0, s * w * 0.38), high * k - 0.7, 0.22))
            out += moved(turned(wing, "y", -s * 28), (s * w * 0.62, 0, z + back))
        out += block(paint, (-gap, notch, z + back), (gap, high * k, z + back + 0.22))
        out += block(paint, (-gap, low, z + back), (gap, -notch * 0.9, z + back + 0.22))
    out += [f for s in (-1, 1) for y in (low + 0.7, high - 1.2) for f in block("steel", (s * w * 0.5 - 0.15, y, z - 0.1), (s * w * 0.5 + 0.15, y + 0.3, z))]
    return out + block("bore", (-w * 0.56, high - 1.9, z - 0.04), (-w * 0.56 + 1.3, high - 1.2, z))


def slide(paint, r, front, back, above=False):
    """The trough that the barrel slides in, with the cylinders that catch it."""
    y = -(r + 0.75)
    out = block(paint, (-0.95, y - 0.6, front), (0.95, y + 0.55, back)) + across(paint, 0.75, -2.0, 2.0, 0, 0)
    if above:
        out += tube(paint, 0.62, front * 0.8, back - 0.6, y=r + 0.65) + tube("steel", 0.4, front * 0.8 - 0.5, front * 0.8, y=r + 0.65)
    return out + tube("steel", 0.45, front - 0.4, front, y=y)


def pak_40():
    """Low and wide, to hide behind a hedge: its shell flies nearly level."""
    p, g, r = "gun_grey", -8.6, 4.2
    axle = g + r
    barrel = tube_of(p, [(-27.0, 1.05), (-24.2, 1.05), (-24.1, 0.72), (-8.0, 0.88), (-7.8, 1.15), (3.0, 1.25)], 0.55, "double")
    barrel += breech(p, 1.25, 3.0)
    frame = trails(p, axle, g, 21.0, 7.4) + plates(p, 7.6, axle - 1.8, 4.4, -2.8, 1.5)
    frame += tyres(6.6, axle, r, half=0.7, paint=p) + side(p, 1.75, axle - 0.6, 0.7, -1.2, 1.2, 0.3) + block(p, (-1.9, axle - 0.8, -1.6), (1.9, axle + 0.5, 1.8))
    frame += handwheel("steel", -2.5, -1.4, 2.8, 0.9) + handwheel("steel", 2.5, -1.8, 2.2, 0.7)
    return {"carriage": frame, "cradle": slide(p, 1.2, -10.5, 3.6), "barrel": barrel}


def zis_3():
    """Light enough for its crew to push."""
    p, g, r = "helmet_green", -8.8, 4.6
    axle = g + r
    barrel = tube_of(p, [(-22.5, 1.0), (-20.4, 1.0), (-20.3, 0.68), (-7.0, 0.82), (-6.8, 1.05), (3.0, 1.15)], 0.52, "slot")
    barrel += breech(p, 1.2, 3.0)
    frame = trails(p, axle, g, 20.0, 6.2, 0.52) + plates(p, 6.0, axle - 1.4, 5.6, -2.6, 1.4, notch=2.6)
    frame += tyres(6.0, axle, r, half=0.65, paint=p) + side(p, 1.7, axle - 0.6, 0.7, -1.1, 1.1, 0.28) + block(p, (-1.8, axle - 0.7, -1.4), (1.8, axle + 0.5, 1.6))
    frame += handwheel("steel", -2.4, -1.4, 2.8, 0.9)
    return {"carriage": frame, "cradle": slide(p, 1.1, -11.0, 3.4, above=True), "barrel": barrel}


def twenty_five_pounder():
    """It stands on a round platform, and turns on it with one hand."""
    p, g, r = "gun_khaki", -9.6, 5.0
    axle = g + r + 0.6
    barrel = tube_of(p, [(-18.0, 1.15), (-15.8, 1.15), (-15.7, 0.8), (-7.0, 0.95), (-6.8, 1.3), (3.2, 1.4)], 0.62, "double")
    barrel += breech(p, 1.35, 3.2)
    # A humped box trail, and the wheel of the platform under it
    back = [(-1.8, axle + 1.4), (2.0, axle + 1.8), (8.0, axle + 1.0), (19.0, g + 2.6), (19.0, g + 0.8), (9.0, axle - 1.6), (3.0, axle - 1.4), (-1.8, axle - 1.0)]
    frame = [f for s in (-1, 1) for f in plate(p, back, 0.28, x=s * 1.9)]
    frame += block(p, (-1.7, g + 1.0, 14.0), (1.7, g + 2.4, 18.8)) + spade(g + 0.2, 18.9, 2.0) + across("steel", 0.3, -2.0, 2.0, axle - 0.4, 8.0)
    frame += plates(p, 6.4, axle - 1.2, 4.6, -2.7, 1.7, notch=2.4) + side(p, 2.0, axle + 0.4, 0.7, -1.2, 1.2, 0.3)
    frame += tyres(6.8, axle, r, half=0.75, paint=p) + seats(3.6, axle + 0.8, 3.8) + handwheel("steel", -2.8, -1.4, 2.8)
    ring = [(9.4 * np.sin(a), g + 0.35, 9.4 * np.cos(a)) for a in np.linspace(0, 2 * np.pi, 17)]
    frame += sweep("steel", ring, 0.4) + [f for a in (0, 45, 90, 135) for f in turned(block("steel", (-9.2, g + 0.1, -0.35), (9.2, g + 0.5, 0.35)), "y", a)]
    return {"carriage": frame, "cradle": slide(p, 1.35, -9.0, 3.8), "barrel": barrel}


def m2a1_howitzer():
    """Short and thick, with one cylinder over the barrel and one under it."""
    p, g, r = "olive_steel", -9.4, 4.8
    axle = g + r
    barrel = tube_of(p, [(-14.0, 1.35), (-13.2, 1.35), (-13.1, 1.12), (-5.0, 1.25), (-4.8, 1.55), (3.0, 1.65)], 0.82)
    barrel += breech(p, 1.6, 3.0)
    frame = trails(p, axle, g, 21.0, 7.8, 0.68, 1.9) + tyres(7.0, axle, r, half=0.85, paint=p)
    for s in (-1, 1):  # two plates, with a top that leans back
        low = block(p, (min(s * 2.0, s * 6.0), axle - 1.4, -2.9), (max(s * 2.0, s * 6.0), 3.6, -2.65))
        top = turned(block(p, (min(s * 2.4, s * 5.6), 3.5, -2.9), (max(s * 2.4, s * 5.6), 5.4, -2.65)), "x", 22, (0, 3.6, -2.8))
        frame += low + top
    frame += side(p, 2.1, axle - 0.6, 0.8, -1.3, 1.3, 0.32) + block(p, (-2.3, axle - 0.8, -1.8), (2.3, axle + 0.6, 1.9))
    frame += handwheel("steel", -3.0, -1.6, 2.6, 1.0) + handwheel("steel", 3.0, -1.6, 2.6, 1.0)
    cradle = slide(p, 1.6, -9.6, 4.0, above=True) + block(p, (-0.7, 1.4, -8.6), (0.7, 3.0, -8.0)) + block(p, (-0.7, 1.4, 1.4), (0.7, 3.0, 2.0))
    return {"carriage": frame, "cradle": cradle, "barrel": barrel}


def flak_36():
    """The Eighty-Eight on its cross: a long barrel that points from the horizon to the sky."""
    p, g = "gun_grey", -14.0
    barrel = tube_of(p, [(-31.5, 1.15), (-30.5, 1.15), (-30.4, 0.86), (-20.0, 1.0), (-19.8, 1.2), (-8.0, 1.3), (-7.8, 1.6), (4.0, 1.75)], 0.62)
    barrel += breech(p, 1.75, 4.0) + block("steel", (-1.2, -2.4, 7.0), (1.2, -1.9, 10.0))
    cradle = slide(p, 1.7, -13.0, 5.0, above=True) + across(p, 1.3, -3.0, 3.0, 0, 0)
    cradle += [f for s in (-1, 1) for f in tube(p, 0.55, -6.0, 7.0, x=s * 2.2, y=-1.6)]
    # A cross of four girders with jacks at the ends, and the pedestal
    frame = block(p, (-1.5, g + 1.2, -20.0), (1.5, g + 3.0, 20.0))
    frame += [f for s in (-1, 1) for f in turned(block(p, (min(s * 1.4, s * 14.0), g + 1.3, -1.1), (max(s * 1.4, s * 14.0), g + 2.7, 1.1)), "z", 0)]
    jacks = [(0, -19.0), (0, 19.0), (-13.2, 0), (13.2, 0)]
    frame += feet("steel", jacks, g, 1.5) + [f for x, z in jacks for f in upright("steel", 0.5, g + 0.3, g + 4.0, x, z)]
    frame += lathe_up(p, [(g + 2.8, 4.4), (g + 4.6, 3.6), (g + 8.6, 2.6)]) + upright("steel", 3.4, g + 8.4, g + 9.0, 0, 0)
    frame += [f for s in (-1, 1) for f in plate(p, [(-2.8, g + 9.0), (3.4, g + 9.0), (1.5, 1.6), (-1.5, 1.6)], 0.35, x=s * 3.0)]
    # The shield, and the layers' seats and wheels
    frame += side(p, 5.2, -4.4, 6.4, -4.4, -4.1, 2.8) + block(p, (-2.4, -4.4, -4.4), (2.4, -2.6, -4.1))
    frame += [f for s in (-1, 1) for f in moved(turned(block(p, (min(0, s * 3.4), -3.8, 0), (max(0, s * 3.4), 5.4, 0.3)), "y", -s * 40), (s * 8.0, 0, -4.4))]
    frame += [f for x in (-7.0, -3.2, 3.2, 7.0) for y in (-3.8, 5.6) for f in block("steel", (x - 0.18, y, -4.5), (x + 0.18, y + 0.36, -4.4))]
    frame += side("steel", 4.8, g + 6.4, g + 6.8, 2.0, 5.2, 1.0) + side("wood_dark", 4.8, g + 6.8, g + 7.2, 3.4, 5.4, 1.0) + side(p, 4.8, g + 7.2, g + 9.4, 5.1, 5.4, 0.9)
    frame += handwheel("steel", -4.8, -3.0, 2.4, 1.2) + handwheel("steel", 4.8, -3.0, 2.4, 1.2) + block("blued", (3.4, -1.6, -1.4), (5.2, 0.6, 0.8))
    return {"carriage": frame, "cradle": cradle, "barrel": barrel}


def lathe_up(material, profile):
    """A shape turned about the upright line. `profile` is of (height, radius), the lowest first."""
    return turned(lathe(material, [(-y, r) for y, r in reversed(profile)]), "x", 90)


NEST = [(1.55 * np.cos(a), 1.55 * np.sin(a)) for a in np.radians(range(30, 390, 60))]


def nebelwerfer():
    """Six tubes round nothing, on the carriage of a small gun. All six rockets go, one by one."""
    p, g, r = "gun_grey", -7.0, 3.6
    axle = g + r
    tubes = []
    for x, y in NEST:
        tubes += lathe(p, [(-8.4, 0.72), (4.4, 0.72)], x=x, y=y, cap=(False, True)) + inside_out(lathe("bore", [(-8.4, 0.6), (-1.0, 0.58)], x=x, y=y, cap=(False, True)))
        tubes += lathe(p, [(-8.4, 0.6), (-8.399, 0.72)], x=x, y=y, cap=(False, False)) + tube("bore", 0.5, 4.4, 4.45, x=x, y=y)
    ring = lambda z: [f for a, b in zip(NEST, NEST[1:] + NEST[:1]) for f in sweep("steel", [(a[0] * 1.5, a[1] * 1.5, z), (b[0] * 1.5, b[1] * 1.5, z)], 0.17)]
    tubes += [f for z in (-7.4, -2.4, 3.2) for f in ring(z)]
    cradle = across(p, 0.6, -2.9, 2.9, 0, 0) + block(p, (-2.3, -2.9, -2.0), (2.3, -2.45, 2.6))
    frame = trails(p, axle, g, 13.0, 4.8, 0.42, 1.8) + tyres(4.6, axle, r, half=0.65, paint=p)
    frame += side(p, 2.75, axle - 0.5, 0.7, -0.9, 0.9, 0.25) + block(p, (-2.6, axle - 0.6, -1.0), (2.6, axle + 0.3, 1.2))
    frame += sweep("steel", [(0, axle, -0.6), (0, g + 0.3, -6.0)], 0.35) + block("steel", (-1.0, g, -6.8), (1.0, g + 0.35, -5.4))
    frame += block("blued", (-3.7, 0.2, -0.8), (-3.1, 1.9, 0.4)) + handwheel("steel", -3.8, -1.6, 1.4, 0.8)
    return {"carriage": frame, "cradle": cradle, "barrel": tubes}


def m2_mortar():
    """The American 60 mm: one soldier carries all of it."""
    p = "olive_steel"
    tube_ = tube_of(p, [(-10.6, 0.74), (-10.0, 0.74), (-9.9, 0.62), (0.2, 0.66), (0.6, 0.45), (0.9, 0.4)], 0.5)
    tube_ += lathe("steel", [(-COLLAR - 0.45, 0.9), (-COLLAR + 0.45, 0.9)]) + block("blued", (0.7, -0.3, -COLLAR - 0.3), (1.6, 0.9, -COLLAR + 0.3))
    plate_ = block("steel", (-2.3, -0.8, -2.0), (2.3, -0.4, 2.2)) + block("steel", (-0.6, -0.45, -0.7), (0.6, 0.15, 0.7)) + side("steel", 1.8, -0.4, -0.2, -1.8, 2.0, 0.18)
    legs = [f for s in (-1, 1) for f in sweep(p, [(s * 0.4, -0.7, 0), (s * 2.8, -LEG, 0)], 0.22)] + [f for s in (-1, 1) for f in block("steel", (s * 2.8 - 0.4, -LEG, -0.35), (s * 2.8 + 0.4, -LEG + 0.35, 0.35))]
    legs += block(p, (-1.7, -5.6, -0.12), (1.7, -5.25, 0.12)) + block("steel", (-0.7, -1.4, -0.4), (0.7, -0.55, 0.4)) + handwheel("steel", 1.4, -1.0, 0, 0.6)
    return {"carriage": plate_, "barrel": tube_, "bipod": legs}


def type_92():
    """A tiny gun on two wooden wheels: ten soldiers drag it wherever they go."""
    p, g, r = "gun_khaki", -5.6, 3.4
    axle = g + r
    barrel = tube_of(p, [(-6.6, 0.95), (-6.0, 0.95), (-5.9, 0.78), (-1.4, 0.88), (-1.2, 1.1), (2.6, 1.15)], 0.6)
    barrel += breech(p, 1.05, 2.6)
    frame = trails(p, axle, g, 11.0, 3.4, 0.38, 1.4) + across("steel", 0.35, -3.4, 3.4, axle, 0)
    for s in (-1, 1):  # discs of iron with holes in them
        frame += disc("steel", r, s * 3.4 - 0.35, s * 3.4 + 0.35, axle) + disc(p, r * 0.84, s * 3.4 - 0.42, s * 3.4 + 0.42, axle) + across("steel", 0.7, s * 3.4 - 0.7, s * 3.4 + 0.7, axle, 0)
        frame += [f for a in range(0, 360, 60) for f in across("bore", 0.55, s * 3.4 - 0.45, s * 3.4 + 0.45, axle + 2.0 * np.sin(np.radians(a)), 2.0 * np.cos(np.radians(a)))]
    frame += side(p, 1.55, axle - 0.5, 0.6, -0.9, 0.9, 0.22) + block(p, (-1.5, axle - 0.5, -0.9), (1.5, axle + 0.3, 1.1))
    frame += plates(p, 3.4, axle - 0.8, 3.0, -1.9, 1.3, notch=1.7) + handwheel("steel", -2.2, -1.0, 1.6, 0.7)
    return {"carriage": frame, "cradle": slide(p, 1.1, -4.6, 3.0), "barrel": barrel}


def bofors():
    """The Swedish 4 cm gun: a spring round the barrel, a clip from above, two seats and a cross of a
    platform."""
    p, g, long = "gun_khaki", -12.0, 27.0
    gun = lathe("blued", [(-long, 1.25), (-long + 2.6, 0.62), (-long + 2.7, 0.55), (-13.0, 0.72)], cap=(False, True))
    gun += lathe("blued", [(-long, 0.95), (-long + 1e-3, 1.25)], cap=(False, False)) + inside_out(lathe("bore", [(-long, 0.95), (-long + 2.4, 0.4)], cap=(False, True)))
    coils = np.linspace(-13.0, -5.0, 17)
    gun += lathe("steel", [q for i, (a, b) in enumerate(zip(coils, coils[1:])) for q in ((a, 1.15 if i % 2 else 0.85), (b - 1e-3, 1.15 if i % 2 else 0.85))]) + lathe(p, [(-13.5, 1.3), (-13.0, 1.3)])
    gun += block(p, (-1.5, -1.6, -5.0), (1.5, 1.5, 6.0)) + block("steel", (-1.1, -1.1, 6.0), (1.1, 1.0, 7.0)) + block("blued", (1.5, -0.8, -1.0), (1.9, 0.6, 4.2))
    # The rack over the breech, and a clip of four shells in it
    gun += side("steel", 1.0, 1.5, 5.4, 0.4, 0.8, 0.14) + side("steel", 1.0, 1.5, 5.4, 4.4, 4.8, 0.14) + block("blued", (-1.3, 1.5, 0.2), (1.3, 2.1, 5.0))
    for i in range(4):
        y = 2.7 + 0.85 * i
        gun += tube("brass", 0.4, 0.9, 4.6, y=y) + lathe("mustard", [(-1.4, 0.12), (-0.2, 0.32), (0.9, 0.36)], y=y)
    cradle = across("steel", 1.0, -3.6, 3.6, 0, 0) + block(p, (-1.3, -2.6, -6.5), (1.3, -1.6, 4.5))
    cradle += [f for s in (-1, 1) for f in plate(p, [(4.2 * np.cos(a), 4.2 * np.sin(a)) for a in np.linspace(np.pi, 2 * np.pi, 9)], 0.22, x=s * 2.2)]
    # A ring sight on each side
    for x in (-4.6, 4.6):
        for q in (1.2, 0.6):
            cradle += sweep("steel", [(x + q * np.cos(a), 2.6 + q * np.sin(a), -2.6) for a in np.linspace(0, 2 * np.pi, 13)], 0.08)
        cradle += block("steel", (x - 0.1, 0.0, -2.7), (x + 0.1, 3.8, -2.5)) + block("steel", (x - 1.2, 2.5, -2.68), (x + 1.2, 2.7, -2.52)) + block("steel", (x - 0.12, 0.0, 1.6), (x + 0.12, 2.7, 1.8))
    cradle += across("steel", 0.25, -4.6, 4.6, 0.1, -1.0)
    spots = [(0, -14.0), (0, 14.0), (-10.0, 0), (10.0, 0)]
    base = [f for x, z in spots for f in sweep(p, [(0, g + 1.7, 0), (x, g + 1.5, z)], 0.85)] + feet("steel", spots, g, 1.5)
    base += [f for x, z in spots for f in upright("steel", 0.35, g + 0.3, g + 3.2, x, z)]
    base += upright(p, 5.0, g + 1.0, g + 2.4, 0, 0) + upright("steel", 3.8, g + 2.4, g + 2.9, 0, 0) + block(p, (-6.4, g + 2.9, -2.6), (6.4, g + 3.5, 6.4))
    base += [f for s in (-1, 1) for f in plate(p, [(-3.0, g + 3.5), (3.6, g + 3.5), (1.4, 1.4), (-1.4, 1.4)], 0.32, x=s * 3.2)]
    for x in (-5.0, 5.0):
        base += upright("steel", 0.35, g + 3.5, g + 5.6, x, 4.6) + block("wood_dark", (x - 1.3, g + 5.6, 3.4), (x + 1.3, g + 6.0, 5.8)) + block("wood_dark", (x - 1.2, g + 6.0, 5.5), (x + 1.2, g + 8.4, 5.8))
        base += moved(handwheel("steel", 0.0, 0.0, 0.0, 1.1), (x, -3.4, 0.6)) + block(p, (x - 0.3, g + 3.5, 0.4), (x + 0.3, -3.4, 0.9))
        base += block("steel", (x - 0.9, g + 3.5, -1.6), (x + 0.9, g + 3.8, -0.2))
    # The board on which the loader stands, and clips that wait
    base += block("wood_dark", (-3.6, g + 3.5, 6.0), (3.6, g + 3.9, 10.0)) + side(p, 3.0, g + 2.6, g + 3.5, 6.4, 9.6, 0.2)
    base += [f for i in range(4) for f in upright("brass", 0.4, g + 3.9, g + 6.6, -2.4 + 0.9 * i, 9.0)]
    base += plates(p, 6.6, -5.4, 3.6, -5.0, 2.0, notch=3.0)
    return {"carriage": base, "cradle": cradle, "barrel": gun, "flash": flash(long, 3.4)}


RAILS = 8


def katyusha():
    """The Soviet rails on a frame that stands on the ground: a rocket over and one under each of the
    eight. What still lies on them is seen."""
    p, g = "helmet_green", -10.0
    xs = [(i - (RAILS - 1) / 2) * 1.75 for i in range(RAILS)]
    rails, out = [], {}
    for x in xs:
        rails += block("steel", (x - 0.16, -0.7, -17.0), (x + 0.16, 0.7, 11.0))
        rails += block("steel", (x - 0.4, 0.5, -17.0), (x + 0.4, 0.75, 11.0)) + block("steel", (x - 0.4, -0.75, -17.0), (x + 0.4, -0.5, 11.0))
    wide = xs[-1] + 0.6
    for z in (-13.0, -5.0, 3.0, 9.0):
        rails += block(p, (-wide, -0.35, z), (wide, 0.35, z + 0.6))
    # In turn from the left and from the right, so that the salvo empties it from the middle
    for n in range(2 * RAILS):
        k = n // 2
        x, y = xs[RAILS - 1 - k // 2 if k % 2 else k // 2], 1.45 if n % 2 == 0 else -1.45
        rocket = lathe("olive_steel", [(-6.4, 0.1), (-5.0, 0.5), (-3.6, 0.68), (0.4, 0.68), (0.6, 0.5), (7.6, 0.5)], x=x, y=y) + lathe("red", [(-3.5, 0.72), (-3.1, 0.72)], x=x, y=y)
        rocket += block("steel", (x - 1.0, y - 0.06, 5.6), (x + 1.0, y + 0.06, 8.0)) + block("steel", (x - 0.06, y - 0.7, 5.6), (x + 0.06, y + 0.7, 8.0)) + tube("bore", 0.35, 7.6, 7.65, x=x, y=y)
        out[f"load_{n}"] = rocket
    cradle = across(p, 0.8, -wide, wide, -2.8, 0) + side(p, 4.0, -3.2, -0.3, -9.0, 8.0, 0.35) + block(p, (-4.0, -3.1, -6.0), (4.0, -2.6, -5.2)) + block(p, (-4.0, -3.1, 5.6), (4.0, -2.6, 6.4))
    # A low frame of beams with feet, the turning ring and the screw that lifts the rails
    frame = side(p, 4.8, g + 0.5, g + 1.7, -11.0, 13.0, 0.6) + [f for z in (-10.5, -0.6, 11.4) for f in block(p, (-4.8, g + 0.6, z), (4.8, g + 1.6, z + 1.2))]
    frame += feet("steel", [(x, z) for x in (-7.2, 7.2) for z in (-9.9, 12.0)], g, 1.3) + [f for z in (-9.9, 12.0) for f in across(p, 0.45, -7.2, 7.2, g + 1.1, z)] + [f for x in (-7.2, 7.2) for z in (-9.9, 12.0) for f in upright("steel", 0.35, g + 0.3, g + 3.0, x, z)]
    frame += upright(p, 3.6, g + 1.7, g + 2.7, 0, 0) + upright("steel", 2.8, g + 2.7, g + 3.2, 0, 0) + block(p, (-3.6, g + 3.2, -2.4), (3.6, g + 4.0, 3.0))
    frame += [f for s in (-1, 1) for f in plate(p, [(-2.2, g + 4.0), (2.6, g + 4.0), (0.9, -2.0), (-0.9, -2.0)], 0.3, x=s * 3.2)]
    frame += sweep("steel", [(0, g + 4.0, -1.6), (0, -3.0, -4.6)], 0.4) + handwheel("steel", -4.4, g + 5.0, 1.4, 1.1) + block("blued", (4.0, g + 4.0, 0.4), (5.4, g + 6.2, 2.2)) + sweep("black", [(4.7, g + 4.0, 1.2), (6.0, g + 0.6, 5.0), (8.4, g + 0.3, 9.0)], 0.18)
    return {"carriage": frame, "cradle": cradle, "barrel": rails} | out


def paris_gun():
    """The gun that shelled Paris from 120 km away. Its barrel was so long that a truss held it
    straight."""
    p, g, long = "gun_grey", -17.0, 64.0
    barrel = tube_of(p, [(-long, 0.85), (-long + 1.0, 0.85), (-long + 1.1, 0.68), (-38.0, 0.8), (-37.9, 1.25), (-18.0, 1.6), (-17.9, 2.3), (6.0, 2.7)], 0.45)
    barrel += breech(p, 2.7, 6.0)
    # The truss: masts on the barrel and stays from its breech over them to the muzzle
    masts = [(-50.0, 2.6), (-38.5, 4.2), (-27.0, 4.6), (-16.0, 3.6)]
    for x in (-0.5, 0.5):
        barrel += sweep("steel", [(x, 0.8, -60.0)] + [(x, y, z) for z, y in masts] + [(x, 2.6, -6.0)], 0.2)
    for z, y in masts:
        barrel += block(p, (-0.75, 0.4, z - 0.3), (0.75, y + 0.3, z + 0.3)) + lathe("steel", [(z - 0.7, 1.75 if z > -30 else 1.35), (z + 0.7, 1.75 if z > -30 else 1.35)])
    for (a, h), (b, _) in zip(masts, masts[1:]):
        barrel += sweep("steel", [(0, h, a), (0, 0.8, b)], 0.13)
    cradle = block(p, (-2.7, -4.6, -14.0), (2.7, -2.4, 7.0)) + across(p, 1.6, -5.6, 5.6, 0, 0) + side("steel", 3.1, -4.2, 2.4, -1.6, 1.6, 0.4)
    cradle += [f for x in (-1.7, 1.7) for f in tube(p, 0.95, -15.0, 5.0, y=3.6, x=x)] + [f for x in (-1.7, 1.7) for f in tube("steel", 0.5, -16.4, -15.0, y=3.6, x=x)] + [f for z in (-12.0, 2.6) for f in side("steel", 2.9, -3.0, 4.2, z, z + 0.9, 0.3)]
    # A railway mount on its turntable: two long girders on a ring of rollers
    girder = [(-20.0, g + 4.4), (-17.0, g + 8.0), (-3.4, -1.0), (-2.2, 2.0), (2.2, 2.0), (3.4, -1.0), (22.0, g + 8.0), (26.0, g + 4.4), (26.0, g + 2.4), (-20.0, g + 2.4)]
    frame = [f for s in (-1, 1) for f in plate(p, girder, 0.5, x=s * 5.0)]
    frame += [f for z in (-18.0, -11.0, 9.0, 16.0, 23.0) for f in block(p, (-4.6, g + 2.6, z), (4.6, g + 4.2, z + 1.2))]
    frame += upright("steel", 9.0, g, g + 0.9, 0, 0) + upright(p, 7.6, g + 0.9, g + 2.0, 0, 0)
    frame += [f for a in range(0, 360, 30) for f in turned(tube("blued", 0.7, 7.4, 8.8, y=g + 1.6), "y", a)]
    for z in (-16.0, 21.0):  # the bogies that it came on
        for dz in (-3.0, 0.0, 3.0):
            for s in (-1, 1):
                frame += disc("blued", 1.6, s * 5.8 - 0.35, s * 5.8 + 0.35, g + 1.6, z + dz)
            frame += across("steel", 0.3, -5.8, 5.8, g + 1.6, z + dz)
        frame += block("steel", (-6.0, g, z - 6.0), (-5.6, g + 0.3, z + 6.0)) + block("steel", (5.6, g, z - 6.0), (6.0, g + 0.3, z + 6.0))
    # The deck behind the breech with its rail, the crane and the ladder
    frame += block("wood_dark", (-5.8, g + 8.0, 9.0), (5.8, g + 8.5, 22.0)) + [f for x in (-5.6, 5.6) for z in (9.4, 15.4, 21.4) for f in upright("steel", 0.18, g + 8.5, g + 12.0, x, z)]
    frame += [f for x in (-5.6, 5.6) for f in block("steel", (x - 0.15, g + 11.8, 9.4), (x + 0.15, g + 12.1, 21.4))]
    frame += upright("steel", 0.45, g + 8.5, 2.4, 4.6, 12.0) + sweep("steel", [(4.6, 2.4, 12.0), (3.4, 3.8, 11.4), (0.6, 4.0, 10.8)], 0.32) + upright("black", 0.12, 0.6, 3.9, 0.6, 10.8)
    frame += side("steel", 1.0, g + 0.2, g + 8.4, 22.0, 22.3, 0.12) + [f for y in range(1, 9) for f in across("steel", 0.12, -1.0, 1.0, g + y, 22.15)]
    frame += handwheel("steel", -6.6, -5.0, 3.0, 1.5) + handwheel("steel", 6.6, -5.0, 3.0, 1.5)
    return {"carriage": frame, "cradle": cradle, "barrel": barrel}


PIECES |= {
    "bofors": (bofors, 12.0, 27.0),
    "katyusha": (katyusha, 10.0, 17.0),
    "paris_gun": (paris_gun, 17.0, 64.0),
    "flak_36": (flak_36, 14.0, 31.5),
    "pak_40": (pak_40, 8.6, 27.0),
    "qf_25_pounder": (twenty_five_pounder, 9.6, 18.0),
    "m2a1_howitzer": (m2a1_howitzer, 9.4, 14.0),
    "zis_3": (zis_3, 8.8, 22.5),
    "nebelwerfer": (nebelwerfer, 7.0, 8.4),
    "m2_mortar": (m2_mortar, 0.9, 10.6),
    "type_92_gun": (type_92, 5.6, 6.6),
}
