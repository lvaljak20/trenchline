"""Guns and mortars that stand on the ground, and their shells.

A unit is a tenth of a block. The origin is what the barrel tilts about, HEIGHT units above the
ground; the muzzle points to -z. The parts are `carriage`, which only turns; `barrel`, which also
tilts and recoils; `cradle`, which tilts but does not recoil; `flash`, which is seen
for a moment when the gun fires; and a mortar's `bipod`, whose origin is the collar that holds it to
the barrel.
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
            if m == "blued":  # where the tyre and the wood meet, nothing is seen
                out.append(face(m, [at(a, outer, x - h), at(b, outer, x - h), at(b, outer, x + h), at(a, outer, x + h)], way))
            else:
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


def flash(muzzle, r=2.2):
    """The fire before the muzzle, seen for a moment."""
    star = lathe("fire", [(-muzzle - 2.6 * r, 0.04), (-muzzle - 1.3 * r, 0.5 * r), (-muzzle - 0.1, 0.16)], sides=6)
    return star + [f for a in (0, 60, 120) for f in turned(block("fire", (-1.15 * r, -0.12, -muzzle - 0.9 * r), (1.15 * r, 0.12, -muzzle - 0.5 * r)), "z", a)]


def belt_gun(paint, jacket, back, ribbed=0, muzzle_cone=True):
    """What the water-cooled guns share: a jacket full of water, the box behind it and two handles."""
    long, r = jacket
    end = long + (1.5 if muzzle_cone else 0.8)
    if ribbed:
        steps = np.linspace(-long, -1.7, ribbed * 2 + 1)
        profile = [p for i in range(ribbed * 2) for p in ((steps[i], r if i % 2 else r * 0.86), (steps[i + 1] - 1e-3, r if i % 2 else r * 0.86))]
    else:
        profile = [(-long, r * 0.92), (-long + 0.25, r), (-1.7, r)]
    gun = lathe(paint, profile, cap=(True, True))
    if muzzle_cone:
        gun += lathe("blued", [(-end, 0.78), (-long - 0.7, 0.5), (-long, 0.5)], cap=(True, False))
    else:
        gun += lathe("blued", [(-end, 0.42), (-long, 0.42)], cap=(True, False))
    gun += tube("bore", 0.24, -end - 0.02, -end + 0.1)
    gun += tube("brass", 0.32, -long + 0.7, -long + 1.3, y=r + 0.1) + block("steel", (-0.18, -r - 0.5, -long + 0.8), (0.18, -r * 0.8, -long + 1.2))
    # The box with the lock, its lid and the feed
    gun += block(paint, (-0.8, -1.35, -1.7), (0.8, 0.85, back)) + block("blued", (-0.72, 0.85, -1.4), (0.72, 1.1, back - 0.6))
    gun += block("steel", (-1.05, -0.05, -0.5), (1.05, 0.6, 0.9)) + block("blued", (0.8, -0.7, 1.4), (1.0, 0.3, 3.0))
    gun += sweep("steel", [(0.95, -0.2, 2.6), (1.35, 0.3, 1.9), (1.35, 1.0, 1.7)], 0.16)
    # Sights: a post in front and a leaf behind
    gun += block("blued", (-0.1, 1.1, -1.2), (0.1, 1.75, -1.0)) + block("blued", (-0.45, 1.1, back - 1.6), (0.45, 1.3, back - 0.9))
    gun += [f for q in (-0.36, 0.22) for f in block("blued", (q, 1.3, back - 1.3), (q + 0.14, 1.9, back - 1.15))]
    # Two upright handles, and the trigger between them
    gun += block("steel", (-1.0, 0.35, back), (1.0, 0.65, back + 0.9)) + block("steel", (-1.0, -1.25, back), (1.0, -0.95, back + 0.9))
    gun += [f for q in (-1, 1) for f in block("wood_dark", (q * 0.85 - 0.22, -0.95, back + 0.45), (q * 0.85 + 0.22, 0.35, back + 0.9))]
    gun += block("brass", (-0.25, -0.35, back), (0.25, 0.15, back + 0.35))
    return gun, end


def belt(box_y, side_=1, box_z=-0.9):
    """The cloth belt from the gun down into its box."""
    x = side_
    hang = [(x * 0.9, 0.3), (x * 1.7, 0.35), (x * 2.3, -0.3), (x * 2.5, box_y + 1.4)]
    out = []
    for (x0, y0), (x1, y1) in zip(hang, hang[1:]):
        n = max(1, int(np.hypot(x1 - x0, y1 - y0) / 0.42))
        for i in range(n):
            t = (i + 0.5) / n
            cx, cy = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            out += block("brass", (cx - 0.13, cy - 0.13, -0.55), (cx + 0.13, cy + 0.13, 0.35)) + block("copper", (cx - 0.09, cy - 0.09, -0.95), (cx + 0.09, cy + 0.09, -0.55))
            out += block("canvas", (cx - 0.2, cy - 0.17, -0.3), (cx + 0.2, cy + 0.17, 0.2))
    box = block("wood_dark", (min(x * 1.7, x * 3.3), box_y - 1.3, box_z - 0.9), (max(x * 1.7, x * 3.3), box_y + 1.1, box_z + 2.7))
    for z in (box_z - 0.95, box_z + 2.5):
        box += block("steel", (min(x * 1.65, x * 3.35), box_y - 0.2, z), (max(x * 1.65, x * 3.35), box_y + 0.2, z + 0.25))
    return out + box


def feet(material, spots, g, half=0.55):
    return [f for x, z in spots for f in block(material, (x - half, g, z - half), (x + half, g + 0.3, z + half))]


def vickers():
    """The British gun: a ribbed jacket on a tripod, and a can that catches the steam."""
    g, p = -7.0, "gun_khaki"
    gun, end = belt_gun(p, (9.0, 1.05), 4.6, ribbed=9)
    spots = [(-4.6, -5.0), (4.6, -5.0), (0, 8.4)]
    legs = [f for x, z in spots for f in sweep(p, [(x * 0.1, -2.7, z * 0.06), (x, g + 0.3, z)], 0.36)] + feet("steel", spots, g)
    legs += upright("steel", 0.8, -3.6, -1.5, 0, 0) + side(p, 0.95, -2.0, 0.3, -0.5, 0.5, 0.14) + handwheel("steel", -1.6, -2.6, 2.4, 0.6)
    legs += sweep("steel", [(0, -2.9, 0.6), (0, -1.5, 3.2)], 0.2)
    can = block(p, (-3.6, g, -8.6), (-1.6, g + 2.6, -7.2)) + tube("steel", 0.3, -8.2, -7.6, y=g + 2.8, x=-2.6)
    hose = sweep("black", [(-0.2, -1.2, -8.0), (-1.2, -4.2, -8.2), (-2.6, g + 2.7, -7.9)], 0.2)
    return {"carriage": legs + can + hose, "cradle": belt(-1.9), "barrel": gun, "flash": flash(end)}


def mg_08():
    """The German gun on its sledge, which four men carried like a stretcher."""
    g, p = -6.0, "gun_grey"
    gun, end = belt_gun(p, (8.8, 1.2), 4.4, muzzle_cone=True)
    gun += [f for z in (-8.0, -2.6) for f in lathe("steel", [(z, 1.28), (z + 0.35, 1.28)])]
    runner = [(-6.6, g + 1.9), (-7.2, g + 1.5), (-5.6, g), (6.8, g), (7.2, g + 0.7), (-5.0, g + 0.7)]
    sled = [f for s in (-1, 1) for f in plate(p, runner, 0.28, x=s * 2.7)]
    sled += [f for z in (-4.6, 0.6, 6.2) for f in block(p, (-2.6, g + 0.3, z), (2.6, g + 0.75, z + 0.5))]
    sled += [f for s in (-1, 1) for a, b in (((s * 2.6, g + 0.6, -4.4), (s * 0.9, -1.7, -0.4)), ((s * 2.6, g + 0.6, 6.2), (s * 0.9, -1.7, 0.6))) for f in sweep(p, [a, b], 0.3)]
    sled += block(p, (-1.3, -2.1, -1.0), (1.3, -1.6, 1.4)) + side(p, 1.05, -1.8, 0.3, -0.5, 0.5, 0.14) + handwheel("steel", 1.7, -2.6, 2.6, 0.7)
    sled += block("canvas", (-1.6, g + 0.75, 4.6), (1.6, g + 1.2, 6.4)) + sweep("steel", [(0, g + 0.8, 3.4), (0, -1.5, 3.0)], 0.22)
    return {"carriage": sled, "cradle": belt(-1.7), "barrel": gun, "flash": flash(end)}


def maxim_1910():
    """The Russian gun on its small wheeled carriage, behind a shield."""
    g, p = -5.8, "helmet_green"
    gun, end = belt_gun(p, (8.6, 1.15), 4.4, ribbed=7, muzzle_cone=False)
    cart = wheels(3.7, g + 2.1, 2.1, half=0.35, paint=p, spokes=4, n=12)
    cart += block(p, (-1.5, g + 1.6, -1.8), (1.5, g + 2.5, 2.0)) + upright(p, 1.4, g + 2.4, -1.9, 0, 0) + side(p, 1.05, -2.0, 0.3, -0.5, 0.5, 0.14)
    # The handle it is pulled by is its tail
    cart += [f for s in (-1, 1) for f in sweep(p, [(s * 1.2, g + 2.0, 1.4), (s * 1.0, g + 0.6, 8.4), (s * 1.0, g + 0.3, 10.2)], 0.28)] + across("wood_dark", 0.32, -1.3, 1.3, g + 0.35, 10.2)
    cart += block("steel", (-0.6, g, 8.6), (0.6, g + 0.8, 9.2))
    cart += side(p, 2.35, -2.9, 2.6, -2.9, -2.65, 1.15) + block(p, (-1.25, -2.9, -2.9), (1.25, -1.5, -2.65)) + block(p, (-1.25, 1.9, -2.9), (-0.45, 2.6, -2.65)) + block(p, (0.45, 1.9, -2.9), (1.25, 2.6, -2.65))
    cart += [f for x in (-3.2, -1.6, 1.4, 3.0) for y in (-2.5, 2.1) for f in block("steel", (x - 0.12, y, -3.0), (x + 0.12, y + 0.24, -2.9))]
    return {"carriage": cart, "cradle": belt(-1.6), "barrel": gun, "flash": flash(end)}


def flak_38():
    """The German 2 cm gun against aircraft: a long thin barrel that points nearly straight up."""
    g, p, h = -10.5, "gun_grey", 10.5
    long = 21.0
    gun = lathe("blued", [(-long, 0.62), (-long + 2.4, 0.62), (-long + 2.5, 0.4), (-8.0, 0.52), (-7.8, 0.8), (-3.0, 0.8)], cap=(True, True))
    gun += tube("bore", 0.32, -long - 0.02, -long + 0.1) + [f for z in (-long + 0.5, -long + 1.3) for f in block("bore", (-0.66, -0.2, z), (0.66, 0.2, z + 0.4))]
    gun += block(p, (-1.0, -1.2, -3.2), (1.0, 1.1, 6.6)) + block("steel", (-0.7, 1.1, -2.0), (0.7, 1.4, 5.6)) + block("blued", (-0.6, -0.7, 6.6), (0.6, 0.6, 7.6))
    # The curved box of twenty shells goes in from the left
    gun += block("blued", (-4.2, -0.5, 0.2), (-1.0, 0.5, 2.3)) + block("steel", (-4.4, -0.6, 0.1), (-4.1, 0.6, 2.4))
    gun += block(p, (1.0, -0.9, -1.2), (2.0, 0.6, 3.0))
    ring = lambda z, r: [f for q in (r, r * 0.5) for f in sweep("steel", [(q * np.cos(a), 2.7 + q * np.sin(a), z) for a in np.linspace(0, 2 * np.pi, 13)], 0.07)]
    gun += ring(-3.0, 1.1) + block("steel", (-0.05, 1.6, -3.05), (0.05, 3.8, -2.95)) + block("steel", (-1.1, 2.65, -3.05), (1.1, 2.75, -2.95)) + block("steel", (-0.1, 1.4, 4.0), (0.1, 2.75, 4.2))
    cradle = across("steel", 0.8, -2.6, 2.6, 0, 0) + side(p, 1.35, -2.2, -1.2, -2.6, 4.6, 0.25)
    cradle += [f for s in (-1, 1) for f in plate(p, [(3.4 * np.cos(a), 3.4 * np.sin(a)) for a in np.linspace(np.pi, 2 * np.pi, 9)], 0.2, x=s * 1.8)]
    # Three feet, the turning ring, two cheeks and the gunner's seat
    spots = [(0, -11.0), (-9.4, 6.4), (9.4, 6.4)]
    base = [f for x, z in spots for f in sweep(p, [(0, g + 1.5, 0), (x, g + 0.7, z)], 0.75)] + feet("steel", spots, g, 1.2)
    base += [f for x, z in spots for f in upright("steel", 0.3, g + 0.3, g + 2.4, x, z)]
    base += upright(p, 4.0, g + 1.2, g + 2.2, 0, 0) + upright("steel", 3.0, g + 2.2, g + 2.7, 0, 0) + block(p, (-3.4, g + 2.7, -2.6), (3.4, g + 3.5, 4.0))
    base += [f for s in (-1, 1) for f in plate(p, [(-2.4, g + 3.5), (3.0, g + 3.5), (1.1, 1.1), (-1.1, 1.1)], 0.28, x=s * 2.5)]
    base += block(p, (-0.5, g + 3.0, 4.0), (0.5, g + 3.6, 10.0)) + upright("steel", 0.35, g + 3.5, g + 5.0, 0, 9.2) + block("wood_dark", (-1.7, g + 5.0, 8.0), (1.7, g + 5.4, 10.6)) + block("wood_dark", (-1.6, g + 5.4, 10.3), (1.6, g + 8.0, 10.6))
    base += handwheel("steel", -3.6, -2.6, 4.4, 1.0) + handwheel("steel", 3.6, -2.6, 4.4, 1.0) + side("steel", 1.6, g + 2.6, g + 2.9, 5.6, 7.6, 0.5)
    base += side(p, 4.6, -4.8, 4.4, -4.0, -3.7, 2.7) + block(p, (-1.95, -4.8, -4.0), (1.95, -2.6, -3.7))
    base += [f for x in (-6.8, -2.4, 2.4, 6.8) for y in (-4.4, 3.9) for f in block("steel", (x - 0.15, y, -4.1), (x + 0.15, y + 0.3, -4.0))]
    return {"carriage": base, "cradle": cradle, "barrel": gun, "flash": flash(long, 2.8)}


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
    "vickers": (vickers, 7.0, 10.5),
    "mg_08": (mg_08, 6.0, 10.3),
    "maxim_1910": (maxim_1910, 5.8, 9.4),
    "flak_38": (flak_38, 10.5, 21.0),
    "radar": (radar, 17.0, 0.0),
}


# ---------------------------------------------------------------- shells, in pixels of an item

FILLS = {"ap": ("blued", "white"), "star": ("white", "red"), "canister": ("steel", "black"), "leaflets": ("canvas", "signal_green"), "he": ("mustard", "black"), "shrapnel": ("steel", "red"), "smoke": ("helmet_green", "white"), "gas": ("signal_green", "white")}


def stand(shape):
    return turned(shape, "x", 90)


def shell(kind, fill):
    body, band = FILLS[fill]
    # Along -z, the tip at the low end; `stand` puts the tip up.
    if kind == "small":
        return stand(lathe("brass", [(0.2, 0.85), (3.4, 0.85), (3.6, 1.0), (4.0, 1.0)]) + lathe(body, [(-3.0, 0.25), (-1.6, 0.65), (0.2, 0.78)]))
    if kind == "bofors":
        return stand(lathe("brass", [(-0.4, 0.95), (4.8, 1.05), (4.9, 1.22), (5.3, 1.22)]) + lathe("copper", [(-0.9, 0.92), (-0.4, 0.92)]) + lathe("red", [(-2.2, 0.88), (-1.7, 0.88)]) + lathe(body, [(-4.6, 0.4), (-3.2, 0.72), (-0.9, 0.86)]) + lathe("brass", [(-5.4, 0.15), (-4.6, 0.38)]))
    if kind == "flak":
        return stand(lathe("brass", [(-0.6, 0.75), (4.4, 0.85), (4.5, 0.98), (4.9, 0.98)]) + lathe("copper", [(-1.1, 0.72), (-0.6, 0.72)]) + lathe(band, [(-2.0, 0.7), (-1.6, 0.7)]) + lathe(body, [(-4.4, 0.2), (-2.8, 0.6), (-1.1, 0.68)]))
    if kind == "field":
        return stand(lathe("brass", [(-0.4, 1.15), (4.6, 1.2), (4.7, 1.4), (5.1, 1.4)]) + lathe("copper", [(-0.9, 1.15), (-0.4, 1.15)]) + lathe(band, [(-1.9, 1.08), (-1.5, 1.08)]) + lathe(body, [(-4.6, 0.55), (-3.0, 0.95), (-0.9, 1.05)]) + lathe("brass", [(-5.4, 0.2), (-4.6, 0.5)]))
    if kind == "rocket":
        tail = lathe("steel", [(3.4, 1.0), (4.6, 1.15)]) + [f for a in range(0, 360, 60) for f in turned(tube("bore", 0.22, 4.6, 4.75, y=0.7), "z", a)]
        return stand(lathe(body, [(-4.8, 0.2), (-3.6, 0.8), (-2.2, 1.05), (3.4, 1.05)]) + lathe(band, [(-1.6, 1.12), (-1.0, 1.12)]) + tail)
    if kind == "mortar":
        return stand(lathe(body, [(-3.0, 1.5), (3.0, 1.5)]) + lathe(band, [(-1.4, 1.6), (-0.8, 1.6)]) + lathe("brass", [(-4.2, 0.35), (-3.6, 0.75), (-3.0, 0.8)]) + lathe("steel", [(3.0, 0.75), (4.8, 0.75)]))
    return stand(lathe(body, [(-4.4, 0.9), (-2.4, 1.9), (0.0, 2.3), (5.6, 2.3)]) + lathe(band, [(0.6, 2.42), (1.3, 2.42)]) + lathe("copper", [(4.0, 2.45), (4.7, 2.45)]) + lathe("brass", [(-5.6, 0.3), (-4.4, 0.8)]))


from . import ww2_guns  # noqa: E402  It is made of the shapes above, and adds to PIECES.
