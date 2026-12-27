"""Guns and mortars that stand on the ground, and their shells.

A unit is a tenth of a block. The origin is what the barrel tilts about, HEIGHT units above the
ground; the muzzle points to -z. The parts are `carriage`, which only turns; `barrel`, which also
tilts and recoils; `cradle`, which tilts but does not recoil; and a mortar's `bipod`, whose origin
is the collar that holds it to the barrel.
"""

from .parts import *


def side(material, x, y0, y1, z0, z1, half):
    """The same block on the left and on the right."""
    return [f for s in (-1, 1) for f in block(material, (s * x - half, y0, z0), (s * x + half, y1, z1))]


def wheel(x, y, r, half=0.45, paint="wood", spokes=6, n=12):
    """A spoked wheel with an iron tyre."""
    out = []
    at = lambda a, rr, xx: (xx, y + rr * np.sin(a), rr * np.cos(a))
    for outer, inner, m, h in ((r, r - 0.35, "blued", half), (r - 0.35, r - 1.15, paint, half * 0.85)):
        for i in range(n):
            a, b = 2 * np.pi * i / n, 2 * np.pi * (i + 1) / n
            mean = (a + b) / 2
            way = np.array([0, np.sin(mean), np.cos(mean)])
            out.append(face(m, [at(a, outer, x - h), at(b, outer, x - h), at(b, outer, x + h), at(a, outer, x + h)], way))
            out.append(face(m, [at(a, inner, x - h), at(b, inner, x - h), at(b, inner, x + h), at(a, inner, x + h)], -way))
            for s in (-1, 1):
                out.append(face(m, [at(a, outer, x + s * h), at(b, outer, x + s * h), at(b, inner, x + s * h), at(a, inner, x + s * h)], (s, 0, 0)))
    long = r - 1.0
    for i in range(spokes):
        spoke = block(paint, (x - 0.22, y - long, -0.28), (x + 0.22, y + long, 0.28))
        out += turned(spoke, "x", 180 * i / spokes, (0, y, 0))
    return out + across("steel", 0.95, x - 0.75, x + 0.75, y, 0) + across("brass", 0.45, x - 0.95, x + 0.95, y, 0)


def wheels(track, y, r, **kw):
    return wheel(-track, y, r, **kw) + wheel(track, y, r, **kw) + across("steel", 0.42, -track, track, y, 0)


def shield(paint, wide, low, high, z, gap, notch=None, lean=0.0):
    """An armour plate with a gap for the barrel and a hinged top."""
    out = side(paint, (wide + gap) / 2, low, high, z, z + 0.3, (wide - gap) / 2)
    out += block(paint, (-gap, low, z), (gap, -2.6, z + 0.3))
    if notch:
        out += block(paint, (-gap, notch, z), (gap, high, z + 0.3))
    out += turned(block(paint, (-wide, high, z), (wide, high + 1.6, z + 0.3)), "x", -25 + lean, (0, high, z))
    # A look-out for the layer, and rivets
    out += block("bore", (-wide + 1.0, high - 2.0, z - 0.03), (-wide + 2.4, high - 1.2, z))
    return out + [f for s in (-1, 1) for y in (low + 0.8, (low + high) / 2, high - 0.7) for f in block("steel", (s * (gap + 0.4) - 0.15, y, z - 0.12), (s * (gap + 0.4) + 0.15, y + 0.3, z))]


def breech(paint, r, z, block_material="steel"):
    """The square ring behind the barrel, its lever and the dark of the chamber."""
    out = block(paint, (-r * 1.25, -r * 1.25, z), (r * 1.25, r * 1.25, z + 2.6))
    out += tube(block_material, r * 0.85, z + 2.6, z + 3.0)
    return out + sweep(block_material, [(r * 0.5, 0, z + 3.0), (r * 1.7, 0.2, z + 3.1), (r * 1.9, -0.9, z + 3.1)], 0.16)


def seats(x, y, z):
    return side("wood_dark", x, y, y + 0.3, z, z + 1.6, 0.85) + side("steel", x, y - 1.6, y, z + 0.6, z + 0.9, 0.15)


def spade(y, z, wide):
    return block("steel", (-wide, y - 0.5, z), (wide, y + 1.8, z + 0.4))


def handwheel(paint, x, y, z, r=1.0):
    ring = [(x, y + r * np.sin(a), z + r * np.cos(a)) for a in np.linspace(0, 2 * np.pi, 9)]
    return sweep(paint, ring, 0.13) + block(paint, (x - 0.1, y - r, z - 0.1), (x + 0.1, y + r, z + 0.1)) + across("steel", 0.16, min(0, x), max(0, x), y, z)


def field_gun(paint, h, r, track, barrel, recoil, trail, plate_size, wheel_paint=None):
    """What the field guns share. `barrel` is a profile of (z, radius), muzzle first."""
    ground = -h
    axle = ground + r
    long, bore = barrel[0]
    fat = barrel[-1][1]
    end = barrel[-1][0]
    tube_ = lathe(paint, barrel, cap=(False, True)) + inside_out(lathe("bore", [(long, bore), (long + 1.6, bore * 0.6)], cap=(False, True)))
    tube_ += lathe(paint, [(long, bore * 0.62), (long + 1e-3, bore)], cap=(False, False))
    tube_ += breech(paint, fat, end)
    below = recoil == "below"
    y = -(fat + 1.0) if below else fat + 0.8
    cradle = block(paint, (-0.85, y - 0.75, long * 0.62), (0.85, y + 0.75, end + 1.4))
    cradle += tube("steel", 0.55, long * 0.62 - 0.5, long * 0.62, y=y)
    if not below:  # the cradle under it, and the rope round the recuperator
        cradle += block(paint, (-0.8, -fat - 1.0, long * 0.5), (0.8, -fat * 0.8, end + 1.0))
        cradle += [f for z in np.arange(long * 0.58, end, 1.1) for f in block("canvas", (-0.92, y - 0.82, z), (0.92, y + 0.82, z + 0.5))]
    cradle += across(paint, 0.7, -2.3, 2.3, 0, 0)
    if trail == "box":
        back = [(-2.2, axle + 1.6), (1.5, axle + 1.6), (6.5, axle - 0.2), (21.5, ground + 1.9), (21.5, ground + 0.5), (6.5, axle - 2.4), (-2.2, axle - 1.0)]
        frame = [f for s in (-1, 1) for f in plate(paint, back, 0.25, x=s * 1.75)]
        frame += block(paint, (-1.6, ground + 0.7, 14.0), (1.6, ground + 1.9, 21.3)) + across("steel", 0.3, -1.9, 1.9, axle - 0.8, 7.5)
    else:  # one thick pole
        frame = sweep(paint, [(0, axle, -1.0), (0, axle - 0.6, 6.0), (0, ground + 1.1, 21.0)], 0.95)
        frame += side(paint, 1.75, axle - 1.0, axle + 1.6, -2.0, 2.2, 0.25)
    frame += side(paint, 1.95, axle + 0.6, 0.7, -1.1, 1.3, 0.3)
    frame += spade(ground, 21.2, 2.2) + block("steel", (-0.3, ground + 1.8, 20.0), (0.3, ground + 2.6, 22.4))
    frame += side("steel", 1.2, ground + 2.2, ground + 2.5, 17.0, 19.0, 0.12)
    wide, high = plate_size
    frame += shield(paint, wide, axle - 1.6, high, -2.6, fat + 1.0, notch=fat + 2.7) + seats(3.4, axle + 0.6, 3.6)
    frame += wheels(track, axle, r, paint=wheel_paint or paint) + handwheel("steel", -2.7, -1.6, 2.6)
    return {"carriage": frame, "cradle": cradle, "barrel": tube_}


def french_75():
    return field_gun("gun_blue", 9.4, 6.6, 7.4, [(-19.5, 1.0), (-18.6, 1.0), (-18.5, 0.8), (-6.0, 0.95), (-5.8, 1.2), (3.6, 1.3)], "below", "box", (5.9, 4.6))


def qf_18_pounder():
    return field_gun("gun_khaki", 9.6, 7.0, 7.6, [(-18.5, 1.05), (-17.8, 1.05), (-17.6, 0.85), (-7.0, 1.0), (-6.8, 1.25), (3.4, 1.35)], "above", "pole", (6.2, 5.0))


def fk_96():
    return field_gun("gun_grey", 9.2, 6.8, 7.4, [(-14.5, 1.1), (-13.6, 1.1), (-13.4, 0.9), (-5.0, 1.05), (-4.8, 1.3), (3.4, 1.4)], "below", "box", (6.0, 5.2), "wood_dark")


def putilov_1902():
    return field_gun("gun_khaki", 9.6, 6.7, 7.2, [(-21.0, 1.1), (-20.2, 1.1), (-20.0, 0.82), (-9.0, 0.95), (-8.8, 1.2), (3.4, 1.3)], "below", "box", (5.6, 5.4), "helmet_green")


def skoda_m15():
    """A light gun that mules carried over the Alps in seven loads."""
    parts = field_gun("gun_grey", 7.4, 4.6, 5.0, [(-10.0, 1.05), (-9.2, 1.05), (-9.0, 0.88), (-3.0, 1.0), (-2.8, 1.25), (2.6, 1.3)], "below", "box", (4.6, 5.6), "wood_dark")
    # Its trail is short.
    parts["carriage"] = [(m, np.where(q[:, 2:] > 5, 5 + (q[:, 2:] - 5) * 0.66, q[:, 2:]) * [0, 0, 1] + q * [1, 1, 0], n) for m, q, n in parts["carriage"]]
    return parts


def infantry_37():
    """The French 37 mm: a tiny gun on a tripod, for one machine-gun nest at a time."""
    g, p = -5.6, "gun_blue"
    barrel = lathe(p, [(-11.5, 0.72), (-10.7, 0.72), (-10.6, 0.5), (-3.0, 0.6), (-2.8, 0.85), (2.4, 0.9)], cap=(False, True))
    barrel += lathe(p, [(-11.5, 0.42), (-11.499, 0.72)], cap=(False, False)) + inside_out(lathe("bore", [(-11.5, 0.42), (-10.4, 0.3)], cap=(False, True)))
    barrel += breech("steel", 0.85, 2.2)
    cradle = block(p, (-0.6, -1.7, -6.0), (0.6, -0.75, 2.8)) + across(p, 0.45, -1.4, 1.4, 0, 0) + block("brass", (-1.6, 0.5, 0.2), (-1.0, 1.1, 2.6))
    legs = [f for s in (-1, 1) for f in sweep(p, [(s * 0.6, -2.0, 0.8), (s * 4.2, g + 0.3, 8.6)], 0.32)] + sweep(p, [(0, -2.0, -0.6), (0, g + 0.3, -6.5)], 0.32)
    legs += [f for x, z in ((-4.2, 8.6), (4.2, 8.6), (0, -6.5)) for f in block("steel", (x - 0.7, g, z - 0.5), (x + 0.7, g + 0.35, z + 0.5))]
    legs += upright("steel", 0.8, -3.2, -1.9, 0, 0.2) + side(p, 1.2, -2.2, 0.6, -0.7, 0.8, 0.2) + block(p, (-1.4, -2.4, -0.7), (1.4, -1.9, 0.8))
    legs += shield(p, 3.6, -3.6, 2.6, -2.2, 1.3, notch=1.8) + handwheel("steel", -1.9, -1.4, 1.6, 0.7)
    return {"carriage": legs, "cradle": cradle, "barrel": barrel}


COLLAR, LEG = 8.6, 9.6  # where the Stokes mortar's bipod holds it, and the bipod's length


def stokes():
    """The British trench mortar: a tube, a plate and two legs."""
    p = "gun_khaki"
    tube_ = lathe(p, [(-13.5, 1.0), (-12.6, 1.0), (-12.5, 0.85), (0.2, 0.9), (0.6, 0.6), (1.0, 0.5)], cap=(False, True))
    tube_ += lathe(p, [(-13.5, 0.7), (-13.499, 1.0)], cap=(False, False)) + inside_out(lathe("bore", [(-13.5, 0.7), (-11.6, 0.6)], cap=(False, True)))
    tube_ += lathe("steel", [(-COLLAR - 0.5, 1.15), (-COLLAR + 0.5, 1.15)]) + lathe("steel", [(-1.6, 1.0), (-0.6, 1.0)])
    plate_ = block("steel", (-3.0, -0.9, -2.6), (3.0, -0.45, 2.6)) + block("steel", (-0.8, -0.5, -0.8), (0.8, 0.2, 0.9))
    plate_ += side("steel", 2.4, -0.45, -0.2, -2.4, 2.4, 0.2) + [f for z in (-2.4, 2.2) for f in block("steel", (-2.6, -0.45, z), (2.6, -0.2, z + 0.2))]
    plate_ += block("steel", (-0.8, -1.4, 1.6), (0.8, -0.8, 2.0))
    legs = [f for s in (-1, 1) for f in sweep(p, [(s * 0.5, -0.9, 0), (s * 3.4, -LEG, 0)], 0.28)]
    legs += [f for s in (-1, 1) for f in block("steel", (s * 3.4 - 0.5, -LEG, -0.4), (s * 3.4 + 0.5, -LEG + 0.4, 0.4))]
    legs += block(p, (-2.2, -6.0, -0.15), (2.2, -5.6, 0.15)) + block("steel", (-0.9, -1.7, -0.5), (0.9, -0.7, 0.5)) + handwheel("steel", 1.8, -1.3, 0, 0.7)
    return {"carriage": plate_, "barrel": tube_, "bipod": legs}


def minenwerfer():
    """The German 7.58 cm: a stubby rifled mortar between two recoil cylinders."""
    g, p = -4.6, "gun_grey"
    barrel = lathe(p, [(-8.6, 1.5), (-7.6, 1.5), (-7.5, 1.3), (1.6, 1.45), (2.2, 1.0)], cap=(False, True))
    barrel += lathe(p, [(-8.6, 1.0), (-8.599, 1.5)], cap=(False, False)) + inside_out(lathe("bore", [(-8.6, 1.0), (-6.6, 0.9)], cap=(False, True)))
    barrel += block("steel", (-2.6, 0.9, -6.6), (2.6, 1.7, -5.6))
    cradle = [f for s in (-1, 1) for f in tube(p, 0.8, -7.0, 1.2, x=s * 2.35)] + [f for s in (-1, 1) for f in tube("steel", 0.4, -7.9, -7.0, x=s * 2.35)]
    cradle += block(p, (-2.6, -1.9, -1.2), (2.6, -1.4, 1.2)) + across("steel", 0.6, -3.4, 3.4, 0, 0)
    bed = block("wood_dark", (-5.0, g, -5.4), (5.0, g + 0.7, 5.4)) + [f for x in (-3.4, 0, 3.4) for f in block("steel", (x - 0.2, g + 0.7, -5.2), (x + 0.2, g + 0.8, 5.2))]
    bed += moved(turned(tube("steel", 4.0, 0, 0.5), "x", -90), (0, g + 0.8, 0))
    bed += [f for s in (-1, 1) for f in plate(p, [(-3.4, g + 1.2), (3.6, g + 1.2), (1.2, 0.9), (-1.2, 0.9)], 0.25, x=s * 3.5)]
    bed += handwheel("steel", -4.4, -2.0, 1.4, 1.0) + handwheel("steel", 4.4, -2.0, -0.8, 0.8)
    bed += wheel(-6.0, g + 2.7, 2.7, 0.35, "wood_dark", 4, 10) + wheel(6.0, g + 2.7, 2.7, 0.35, "wood_dark", 4, 10) + across("steel", 0.3, -6.0, 6.0, g + 2.7, 0)
    return {"carriage": bed, "cradle": cradle, "barrel": barrel}


def big_bertha():
    """The 42 cm siege howitzer, drawn at two fifths of its size: it is still the largest thing here."""
    h, p = 14.0, "gun_grey"
    g, axle = -h, -h + 9.2
    barrel = lathe(p, [(-24.0, 2.7), (-22.8, 2.7), (-22.6, 2.4), (-9.0, 2.7), (-8.7, 3.2), (4.0, 3.4)], cap=(False, True))
    barrel += lathe(p, [(-24.0, 1.8), (-23.999, 2.7)], cap=(False, False)) + inside_out(lathe("bore", [(-24.0, 1.8), (-20.5, 1.6)], cap=(False, True)))
    barrel += breech(p, 3.3, 4.0)
    cradle = [f for x, y in ((-1.7, 4.3), (1.7, 4.3)) for f in tube(p, 1.1, -13.0, 5.0, y=y, x=x)] + [f for x in (-1.7, 1.7) for f in tube("steel", 0.6, -14.2, -13.0, y=4.3, x=x)]
    cradle += block(p, (-2.4, -4.6, -11.0), (2.4, -2.9, 5.0)) + across(p, 1.4, -5.0, 5.0, 0, 0)
    cradle += side("steel", 3.5, -0.8, 0.8, -1.4, 1.4, 0.5) + [f for z in (-10.0, 1.8) for f in side("steel", 2.9, -3.4, 4.6, z, z + 0.9, 0.3)]
    cheek = [(-5.0, axle - 3.2), (-5.0, axle + 1.0), (-1.9, 1.7), (1.9, 1.7), (7.0, axle + 1.8), (28.0, g + 3.6), (28.0, g + 0.4), (10.0, axle - 4.4)]
    frame = [f for s in (-1, 1) for f in plate(p, cheek, 0.4, x=s * 4.6)]
    frame += [f for z in (10.0, 16.0, 22.0, 26.5) for f in block(p, (-4.4, g + 1.0 + max(0, (22 - z) * 0.12), z), (4.4, g + 3.2 + max(0, (22 - z) * 0.12), z + 1.0))]
    frame += block("wood_dark", (-4.2, g + 2.6, 12.0), (4.2, g + 3.1, 27.0)) + spade(g, 27.6, 6.0)
    frame += wheels(8.6, axle, 9.2, half=1.0, paint=p, spokes=6, n=16)
    # Broad feet round the wheels, to stand on mud
    for s in (-1, 1):
        for i in range(10):
            foot = block("blued", (s * 8.6 - 1.7, axle - 10.0, -1.9), (s * 8.6 + 1.7, axle - 9.3, 1.9))
            foot = turned(foot, "x", 36 * i, (0, axle, 0))
            frame += foot
    frame += shield(p, 8.2, axle + 3.0, 7.4, -6.2, 4.6, notch=6.6)
    # The crane that lifts the shell, and the ladder to the breech
    frame += upright("steel", 0.4, g + 3.0, 6.0, 5.6, 12.0) + sweep("steel", [(5.6, 6.0, 12.0), (5.6, 7.4, 11.2), (1.5, 7.6, 9.0)], 0.35) + upright("black", 0.12, 4.0, 7.4, 1.5, 9.0)
    frame += handwheel("steel", -5.9, -3.0, 5.0, 1.6) + side("wood_dark", 6.3, axle - 0.6, axle - 0.1, 8.0, 15.0, 1.4)
    return {"carriage": frame, "cradle": cradle, "barrel": barrel}


def radar():
    """A set like the German Wuerzburg: a dish on a turning cabin. The dish is the `barrel`."""
    g, p = -17.0, "gun_grey"
    base = [f for a in (45, 135, 225, 315) for f in turned(sweep("steel", [(0, g + 4.0, 0), (0, g + 0.4, -7.6)], 0.4), "y", a)]
    base += [f for a in (45, 135, 225, 315) for f in turned(block("steel", (-0.9, g, -8.4), (0.9, g + 0.4, -6.8)), "y", a)]
    base += upright("steel", 1.2, g + 3.0, -1.5, 0, 0) + block(p, (-2.6, g + 4.0, -2.2), (2.6, g + 9.4, 2.4))
    # The operator's screen, its hood and the knobs under it
    base += turned(tube("bore", 1.5, 2.4, 2.7, y=g + 7.4), "y", 180) + turned(lathe("steel", [(2.2, 1.9), (3.0, 1.9)], y=g + 7.4, cap=(False, False)), "y", 180)
    base += [f for x in (-1.6, 0, 1.6) for f in tube("brass", 0.3, -2.7, -2.2, y=g + 5.0, x=x)]
    base += block("steel", (2.6, g + 5.0, -1.4), (3.0, g + 8.4, 1.4)) + sweep("black", [(-2.7, g + 5.0, 1.0), (-4.2, g + 1.4, 1.6), (-4.0, g + 0.3, 5.0)], 0.2)
    bowl = [(-4.2, 9.0), (-2.8, 7.2), (-1.6, 5.2), (-0.7, 3.0), (0.0, 1.0)]
    dish = lathe(p, bowl, cap=(False, True), sides=16) + inside_out(lathe("steel", [(z - 0.15, r - 0.05) for z, r in bowl], cap=(False, True), sides=16))
    dish += [f for a in range(0, 360, 45) for f in turned(sweep(p, [(0, 1.0, 0.8), (0, 5.2, -0.9), (0, 8.6, -3.5)], 0.3), "z", a)]
    dish += tube("steel", 0.35, -6.8, 0.0) + block("copper", (-1.9, -0.25, -7.0), (1.9, 0.25, -6.5))
    dish = moved(turned(dish, "x", 10), (0, 1.2, -2.6))
    dish += upright("steel", 1.0, -1.6, 1.2, 0, 0) + block(p, (-1.4, -0.4, -2.4), (1.4, 2.6, 1.6)) + block("steel", (-2.0, 0.2, 1.6), (2.0, 2.2, 3.4))
    return {"carriage": base, "barrel": dish}


# Each piece's shapes, how high its pivot is, and how far its muzzle is from there.
PIECES = {
    "french_75": (french_75, 9.4, 19.5),
    "qf_18_pounder": (qf_18_pounder, 9.6, 18.5),
    "putilov_1902": (putilov_1902, 9.6, 21.0),
    "fk_96": (fk_96, 9.2, 14.5),
    "skoda_m15": (skoda_m15, 7.4, 10.0),
    "infantry_37": (infantry_37, 5.6, 11.5),
    "stokes_mortar": (stokes, 0.9, 13.5),
    "minenwerfer": (minenwerfer, 4.6, 8.6),
    "big_bertha": (big_bertha, 14.0, 24.0),
    "radar": (radar, 17.0, 0.0),
}


# ---------------------------------------------------------------- shells, in pixels of an item

FILLS = {"he": ("mustard", "black"), "shrapnel": ("steel", "red"), "smoke": ("helmet_green", "white"), "gas": ("signal_green", "white")}


def stand(shape):
    return turned(shape, "x", 90)


def shell(kind, fill):
    body, band = FILLS[fill]
    # Along -z, the tip at the low end; `stand` puts the tip up.
    if kind == "small":
        return stand(lathe("brass", [(0.2, 0.85), (3.4, 0.85), (3.6, 1.0), (4.0, 1.0)]) + lathe(body, [(-3.0, 0.25), (-1.6, 0.65), (0.2, 0.78)]))
    if kind == "field":
        return stand(lathe("brass", [(-0.4, 1.15), (4.6, 1.2), (4.7, 1.4), (5.1, 1.4)]) + lathe("copper", [(-0.9, 1.15), (-0.4, 1.15)]) + lathe(band, [(-1.9, 1.08), (-1.5, 1.08)]) + lathe(body, [(-4.6, 0.55), (-3.0, 0.95), (-0.9, 1.05)]) + lathe("brass", [(-5.4, 0.2), (-4.6, 0.5)]))
    if kind == "mortar":
        return stand(lathe(body, [(-3.0, 1.5), (3.0, 1.5)]) + lathe(band, [(-1.4, 1.6), (-0.8, 1.6)]) + lathe("brass", [(-4.2, 0.35), (-3.6, 0.75), (-3.0, 0.8)]) + lathe("steel", [(3.0, 0.75), (4.8, 0.75)]))
    return stand(lathe(body, [(-4.4, 0.9), (-2.4, 1.9), (0.0, 2.3), (5.6, 2.3)]) + lathe(band, [(0.6, 2.42), (1.3, 2.42)]) + lathe("copper", [(4.0, 2.45), (4.7, 2.45)]) + lathe("brass", [(-5.6, 0.3), (-4.4, 0.8)]))
