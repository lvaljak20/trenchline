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


PIECES |= {
    "flak_36": (flak_36, 14.0, 31.5),
    "pak_40": (pak_40, 8.6, 27.0),
    "qf_25_pounder": (twenty_five_pounder, 9.6, 18.0),
    "m2a1_howitzer": (m2a1_howitzer, 9.4, 14.0),
    "zis_3": (zis_3, 8.8, 22.5),
    "nebelwerfer": (nebelwerfer, 7.0, 8.4),
    "m2_mortar": (m2_mortar, 0.9, 10.6),
    "type_92_gun": (type_92, 5.6, 6.6),
}
