"""The second war's uniforms: headgear, and the raised parts of tunics, smocks, jackets and coats.

As in uniform.py a part lies as the game has it: +y is down, the front is -z, the right is -x.
Nobody wears a party's or a regime's sign: badges are plain bars and discs."""

from .gear import box, strap, worn
from .mesh import moved, turned
from .uniform import b, both, pair, slanted

# ---------------------------------------------------------------- headgear


def shell(steel, low, brim=0.0, front=0.0, neck=0.0):
    """A round-topped helmet: how low it comes, and how far it stands out all round, before and behind."""
    out = [box(steel, -4.7, low, -4.7, 4.7, 4.3, 4.7), box(steel, -3.8, 4.3, -3.8, 3.8, 5.3, 3.8)]
    if brim or front or neck:
        w = 4.7 + brim
        out.append(box(steel, -w, low - 0.1, -4.7 - max(brim, front), w, low + 0.45, 4.7 + max(brim, neck)))
    return out


def m1(steel):
    return shell(steel, 0.6, 0.3, 1.0, 0.5) + [strap()]


def turtle(steel):
    return shell(steel, 0.7, 0.9, 1.2, 1.2) + [strap()]


def pot(steel):
    return shell(steel, 0.3, 0.35, 0.7, 0.7) + [strap(), box("brass", -0.5, 2.4, -4.95, 0.5, 3.4, -4.6)]


def m40(steel):
    sides = [box(steel, *(sorted((s * 4.7, s * 5.5))[0], -1.6, -1.4, sorted((s * 4.7, s * 5.5))[1], 0.8, 5.5)) for s in (-1, 1)]
    return shell(steel, 0.5, 0.0, 1.2) + sides + [box(steel, -4.8, -1.6, 4.7, 4.8, 0.8, 5.5), strap()]


def rimless(steel):
    """What a paratrooper wears: no brim to catch the wind, and a harness that holds."""
    out = shell(steel, 0.4, 0.15)
    for s in (-1, 1):
        x0, x1 = sorted((s * 4.1, s * 4.4))
        out += [box("leather", x0, -4.0, -2.6, x1, 0.5, -1.9), box("leather", x0, -4.0, 1.6, x1, 0.5, 2.3), box("leather", x0, -4.2, -2.6, x1, -3.5, 2.3)]
    return out + [box("leather", -4.4, -4.4, -2.6, 4.4, -4.1, -1.6)]


def beret(cloth):
    return [
        box("black_leather", -4.45, 2.6, -4.45, 4.45, 3.4, 4.45),
        box(cloth, -4.9, 3.4, -4.9, 5.6, 4.9, 4.9),
        box(cloth, -3.6, 4.9, -4.0, 4.6, 5.5, 4.0),
        box(cloth, 4.4, 2.0, -3.0, 5.9, 4.0, 3.6),
        box("brass", -2.9, 3.2, -5.2, -1.7, 4.6, -4.8),
    ]


def side_cap(cloth, trim):
    return [
        box(cloth, -4.4, 2.6, -4.7, 4.4, 4.6, 4.7),
        box(trim, -4.55, 4.4, -4.85, 4.55, 4.8, 4.85),
        box(cloth, -2.6, 4.6, -4.4, 2.6, 5.9, 4.4),
        box(cloth, -0.9, 5.9, -4.1, 0.9, 6.5, 4.1),
        box("brass", -0.5, 3.1, -4.95, 0.5, 4.1, -4.6),
    ]


def goggles(y=3.0):
    lens = [box("steel", *sorted((s * 0.5, s * 3.2))[:1], y - 1.0, -5.5, sorted((s * 0.5, s * 3.2))[1], y + 1.0, -4.7) for s in (-1, 1)]
    lens += [box("glass", *sorted((s * 0.9, s * 2.8))[:1], y - 0.6, -5.7, sorted((s * 0.9, s * 2.8))[1], y + 0.6, -5.4) for s in (-1, 1)]
    return lens + [box("black_leather", -4.95, y - 0.4, -4.95, 4.95, y + 0.4, 4.95)]


def ears(material):
    out = []
    for s in (-1, 1):
        x0, x1 = sorted((s * 4.1, s * 5.1))
        out += [box(material, x0, -2.6, -2.0, x1, 1.6, 2.0), box("black_leather", *sorted((s * 5.0, s * 5.5))[:1], -1.6, -1.2, sorted((s * 5.0, s * 5.5))[1], 0.8, 1.2)]
    return out


def crash(leather):
    """A hard leather helmet with a pad round it, flaps for the ears, and goggles."""
    pad = [box("black_leather", -5.0, 1.2, -5.0, 5.0, 1.9, 5.0)]
    return shell(leather, 1.5) + pad + ears(leather) + goggles(3.2) + [box("black_leather", -0.5, 5.2, -3.9, 0.5, 5.7, 3.9)]


def padded(cloth):
    """Quilted ridges over the crown, front to back."""
    ridges = [box(cloth, x - 0.6, 4.2, -4.4, x + 0.6, 5.7 - abs(x) * 0.12, 4.4) for x in (-2.9, 0, 2.9)]
    brow = [box(cloth, x - 0.6, 1.4, -5.2, x + 0.6, 4.6, -4.5) for x in (-2.9, 0, 2.9)]
    return [box(cloth, -4.6, 1.2, -4.6, 4.6, 4.5, 4.6), box(cloth, -4.7, -2.4, 3.6, 4.7, 1.4, 4.9)] + ridges + brow + ears(cloth)


def ushanka(cloth):
    return [
        box(cloth, -4.4, 1.8, -4.4, 4.4, 5.6, 4.4),
        box("fur", -4.3, 1.8, -5.4, 4.3, 4.8, -4.4),
        *(box("fur", *sorted((s * 4.2, s * 5.2))[:1], -2.6, -1.8, sorted((s * 4.2, s * 5.2))[1], 4.4, 4.4) for s in (-1, 1)),
        box("fur", -4.6, -1.8, 4.2, 4.6, 4.4, 5.2),
        box("brass", -0.6, 2.7, -5.65, 0.6, 3.9, -5.3),
    ]


def knit(cloth):
    return [box(cloth, -4.6, 1.6, -4.6, 4.6, 4.9, 4.6), box(cloth, -4.85, 1.4, -4.85, 4.85, 2.9, 4.85), box(cloth, -3.2, 4.9, -3.2, 3.2, 5.7, 3.2)]


def cross(at_z, y, r=1.1, t=0.4):
    """A green cross on a white field. The red one is the Red Cross's own."""
    return [
        box("white", -r - 0.6, y - r - 0.5, at_z - 0.15, r + 0.6, y + r + 0.5, at_z + 0.3),
        box("signal_green", -r, y - t, at_z - 0.35, r, y + t, at_z),
        box("signal_green", -t, y - r, at_z - 0.35, t, y + r, at_z),
    ]


def hood(cloth):
    """A smock's hood, up: open before the face."""
    side = [box(cloth, *sorted((s * 4.1, s * 5.0))[:1], -4.4, -4.6, sorted((s * 4.1, s * 5.0))[1], 4.4, 4.6) for s in (-1, 1)]
    return side + [box(cloth, -5.0, 4.1, -4.9, 5.0, 5.1, 4.8), box(cloth, -5.0, -4.4, 4.1, 5.0, 4.4, 5.1), box(cloth, -3.6, 5.1, -3.0, 3.6, 5.7, 4.6), box(cloth, -4.6, 2.6, -5.0, 4.6, 4.4, -4.3)]


def cover(cloth):
    """A helmet under a cover of camouflage cloth, held by a band."""
    return m40(cloth) + [box("olive_drab", -4.85, 1.5, -4.85, 4.85, 2.1, 4.85)]


def field_cap(cloth):
    return [
        box(cloth, -4.5, 1.7, -4.5, 4.5, 5.3, 4.5), box(cloth, -4.75, 1.6, -3.6, 4.75, 3.6, 4.75),
        box(cloth, -3.9, 1.4, -6.6, 3.9, 1.9, -4.4), box("steel", -0.9, 2.4, -4.95, -0.4, 2.9, -4.4), box("steel", 0.4, 2.4, -4.95, 0.9, 2.9, -4.4),
    ]


def hat(name, kind, land, extra):
    from . import gear

    steel, cloth = land["steel"], land.get("legs", land["cloth"])
    metal = "gold" if kind == "general" else "brass"
    if kind == "ss_officer":
        return gear.cap(cloth, "black", "steel")
    if name == "cap":
        return gear.cap(cloth, "felt_red" if kind == "general" else "black", metal)
    if name == "kepi":
        return gear.kepi(cloth, "felt_red" if kind == "general" else cloth, metal)
    if name == "adrian":
        made = [gear.adrian(steel, "brass")]
        return made[0] + (worn(*cross(-5.0, 2.9)) if kind == "medic" else [])
    if name == "side_cap":
        c = land["tank"] if kind == "tank_crew" else cloth
        return worn(*side_cap(c, {"officer": "gold", "paratrooper": "beret_blue"}.get(kind, "steel")))
    parts = {
        "m1": lambda: m1(steel), "turtle": lambda: turtle(steel), "pot": lambda: pot(steel), "m40": lambda: m40(steel), "rimless": lambda: rimless(steel),
        "beret": lambda: beret(extra), "crash": lambda: crash("leather"), "padded": lambda: padded("tank_black" if land["name"] == "Soviet" else "leather"),
        "ushanka": lambda: ushanka(cloth), "knit": lambda: knit(cloth), "hood": lambda: hood(land["commando_cloth"]), "cover": lambda: cover("camo_peas"),
        "field_cap": lambda: field_cap(land["commando_cloth"]),
    }[name]()
    if kind == "medic":
        parts += cross({"m1": -4.85, "turtle": -4.85, "pot": -5.0}.get(name, -4.85), 2.6)
    if name == "m1" and kind == "commando":  # leaves in the net, and goggles
        parts += [box("foliage", x, y, z, x + 1.5, y + 0.9, z + 1.4) for x, y, z in ((-5.1, 2.6, -1.0), (3.7, 1.8, 1.4), (-2.4, 4.9, -2.6), (1.0, 4.9, 1.2), (-3.4, 2.9, 3.7))] + goggles(2.6)
    if name == "m1" and kind == "paratrooper":  # a dressing under the net, and a cup for the chin
        parts += [box("canvas", -1.6, 2.4, -5.3, 1.6, 4.2, -4.6), box("leather", -1.6, -4.6, -4.7, 1.6, -3.4, -4.1)]
    return worn(*parts)


# ---------------------------------------------------------------- what is worn on the chest

# Straps and belt, pouches, and what is on the back
KIT = {
    "britain": ("webbing", "webbing", "webbing"),
    "france": ("leather", "leather", "canvas"),
    "russia": ("leather", "canvas", "canvas"),
    "united_states": ("webbing", "webbing", "canvas"),
    "italy": ("leather", "leather", "canvas"),
    "germany": ("black_leather", "black_leather", "canvas"),
    "japan": ("leather", "leather", "canvas"),
}


def collar(cloth, high=False):
    top = -1.5 if high else -1.15
    return pair(cloth, 0.2 if high else 0.6, top, -3.45, 3.2, 0.4, -2.9) + b(cloth, -3.2, top, 2.9, 3.2, 0.5, 3.4)


def pockets(cloth, metal):
    out = pair(cloth, 1.2, 2.8, -3.35, 4.0, 5.8, -2.9) + pair(cloth, 1.1, 2.5, -3.5, 4.1, 3.4, -2.9)
    return out + pair(metal, 2.4, 3.0, -3.65, 2.85, 3.4, -3.4)


def belt(strap_, metal="brass"):
    return b(strap_, -5.3, 8.3, -3.4, 5.3, 9.5, 3.4) + b(metal, -0.8, 8.2, -3.6, 0.8, 9.6, -3.3)


def braces(strap_, x0=2.4, x1=3.2):
    return pair(strap_, x0, -1.3, -3.65, x1, 8.4, -2.9) + pair(strap_, x0, -1.4, -3.65, x1, -0.95, 3.3) + pair(strap_, x0, -1.3, 2.9, x1, 8.4, 3.3)


def skirt(cloth, low=4.0):
    return b(cloth, -3.2, -0.4, -3.2, 1.85, low, 3.2)


def pistol(hide="leather"):
    return b(hide, 1.9, 8.9, -4.5, 4.6, 12.4, -3.3) + b(hide, 1.8, 8.6, -4.7, 4.7, 10.0, -3.3)


def soldier(land, cloth):
    s, pouch, pack = KIT[land]
    body, arm, leg = collar(cloth, land in ("russia", "japan")) + belt(s), b(cloth, -4.25, 7.6, -3.25, 2.25, 8.9, 3.25), []
    if land == "britain":  # a short blouse, two large pouches, the small pack high on the back
        body += pair(cloth, 1.2, 1.6, -3.4, 4.0, 4.6, -2.9) + braces(s)
        body += pair(pouch, 1.1, 5.6, -4.8, 4.4, 9.9, -3.3) + pair(pouch, 1.0, 5.4, -5.0, 4.5, 6.8, -3.3)
        body += b(pack, -3.6, 0.2, 3.1, 3.6, 6.8, 5.5) + b(pack, -3.7, 0.0, 3.1, 3.7, 3.0, 5.7)
    elif land == "united_states":  # ten small pouches round the belt, a haversack with the spade on it
        body += pockets(cloth, "steel") + braces(s)
        for x in (1.0, 2.45, 3.9):
            body += pair(pouch, x, 7.7, -4.0, x + 1.3, 10.2, -3.3)
        body += b(pack, -3.0, 0.4, 3.1, 3.0, 8.0, 5.0) + b("olive", -0.9, 2.4, 5.0, 0.9, 5.4, 5.6) + b("wood", -0.35, 5.4, 5.0, 0.35, 9.4, 5.5)
        leg += skirt(cloth, 1.4)
    elif land == "russia":  # no pockets, a rolled coat over the shoulder, a round pouch for a drum
        body += pair("felt_red", 0.5, -1.3, -3.6, 2.0, -0.7, -3.3)
        for x0, x1, z0, z1 in ((-4.4, 3.9, -4.5, -2.9), (-4.4, 3.9, 2.9, 4.5)):
            body += slanted("russian", x0, -0.7, x1, 8.6, z0, z1, 2.0)
        body += b(pouch, 1.4, 8.0, -4.9, 4.4, 11.0, -3.3) + b("leather", -4.4, 8.0, -4.2, -1.8, 10.0, -3.3)
        leg += skirt(cloth, 2.6)
    elif land == "germany":  # three pouches a side, the ribbed tin for a gas mask, bread bag and bottle
        body += pockets(cloth, "steel") + braces(s)
        for x in (1.0, 2.45, 3.9):
            body += pair(pouch, x, 7.6, -4.3, x + 1.2, 10.3, -3.3)
        body += turned(b("helmet_grey", -3.4, 7.4, 3.3, 3.2, 9.6, 5.4) + b("steel", 3.2, 7.3, 3.2, 3.8, 9.7, 5.5), "z", -14, (0, -8.5, 0))
        body += b("canvas", -4.4, 9.6, 3.1, -1.4, 12.4, 4.4)
        leg += skirt(cloth)
    elif land == "japan":  # two leather boxes before and one behind, a flat pack
        body += pockets(cloth, "steel") + pair(pouch, 1.0, 7.6, -4.7, 3.9, 10.4, -3.3) + b(pouch, -2.0, 7.6, 3.3, 2.0, 10.4, 4.7)
        body += slanted("canvas", -4.0, -0.9, 4.2, 8.6, -3.42, -2.9, 0.8) + b(pack, -3.4, 0.3, 3.1, 3.4, 6.6, 5.0) + b("olive", -3.6, -0.6, 3.1, 3.6, 0.5, 5.2)
        leg += skirt(cloth, 2.8)
    else:  # Italy's and France's: straps, two pouches, a blanket round the pack
        body += pockets(cloth, "brass") + braces(s)
        body += pair(pouch, 1.0, 7.6, -4.5, 3.9, 10.2, -3.3) + b(pack, -3.4, 0.6, 3.1, 3.4, 7.0, 5.3)
        roll = "camo_patches" if land == "italy" else "khaki"
        body += b(roll, -4.2, -1.0, 3.1, 4.2, 0.8, 5.3)
        leg += skirt(cloth, 3.4)
    return body, arm, leg


def leader(land, kind, cloth):
    """An officer or a general: an open collar and a tie, but the Soviet and Japanese ones closed."""
    general = kind == "general"
    closed, hide = land in ("russia", "japan"), "black_leather" if land == "germany" else "leather"
    body = collar(cloth, closed) + pockets(cloth, "gold") + belt(cloth if land == "united_states" else hide, "gold")
    if closed:
        body += [f for y in (1.4, 3.6, 5.8) for f in b("gold", -0.3, y, -3.3, 0.3, y + 0.5, -2.9)]
    else:
        body += b("white", -0.75, -0.6, -3.15, 0.75, 2.2, -2.9) + b("black", -0.3, -0.5, -3.35, 0.3, 2.3, -3.1) + pair(cloth, 0.75, -0.4, -3.5, 1.9, 2.6, -2.9)
        body += [f for y in (3.4, 5.6) for f in b("gold", -0.3, y, -3.3, 0.3, y + 0.5, -2.9)]
    arm = b(cloth, -4.25, 7.6, -3.25, 2.25, 8.9, 3.25)
    if general:
        body += pair("felt_red", 0.9, -0.8, -3.75, 2.2, 0.3, -3.4) + pair("gold", 1.3, -0.5, -3.9, 1.8, 0.0, -3.7)
        for row in range(2):
            for i, m in enumerate(("navy", "felt_red", "white", "signal_green")):
                body += b(m, 1.35 + i * 0.66, 1.0 + row * 0.7, -3.6, 1.95 + i * 0.66, 1.6 + row * 0.7, -3.3)
        arm += b("gold", -4.0, -3.55, -1.6, 1.7, -2.95, 1.6) + b("gold", -4.35, 7.4, -3.35, 2.35, 7.8, 3.35)
    else:
        body += pair("gold", 1.0, -0.6, -3.7, 1.9, 0.0, -3.4) + pistol(hide)
        arm += b("gold", -3.9, -3.4, -0.7, 1.6, -2.95, 0.7)
        if land != "united_states":  # a strap from the right shoulder
            body += slanted(hide, -4.0, -0.9, 4.2, 8.6, -3.72, -2.9, 0.8) + slanted(hide, -4.0, -0.9, 4.2, 8.6, 2.9, 3.35, 0.8)
        if land == "japan":  # the end of the sword's knot, and its hanger
            body += b("gold", 4.4, 8.8, -1.0, 5.6, 10.6, 0.6)
    return body, arm, skirt(cloth)


def paratrooper(land, camo):
    s, pouch, _ = KIT[land]
    body = collar(camo) + b("steel", -0.25, 0.6, -3.2, 0.25, 7.8, -2.9) + pair(camo, 1.2, 3.6, -3.5, 4.1, 6.4, -2.9) + belt(s)
    # The harness: over the shoulders, across the chest, and a pack for the reserve
    body += braces("white", 2.7, 3.4) + b("white", -3.4, 2.2, -3.55, 3.4, 2.9, -2.9) + b("steel", -0.7, 1.9, -3.8, 0.7, 3.2, -3.4)
    body += b("canvas", -3.0, 6.4, -5.0, 3.0, 9.4, -3.3) + b("red", 2.0, 7.3, -5.2, 2.8, 8.2, -4.9)
    body += b("olive", -3.6, -0.2, 3.1, 3.6, 7.4, 5.4) + pair("white", 1.6, -0.2, 5.4, 2.2, 7.4, 5.6)
    arm = b(camo, -4.25, 7.2, -3.25, 2.25, 8.9, 3.25)
    leg = skirt(camo, 3.6) + b("canvas", -4.2, 3.4, -2.2, -2.9, 7.4, 2.2)
    return body, arm, leg


def tank_crew(land, cloth):
    """A short jacket that buttons across, with nothing to catch on a hatch."""
    body = pair(cloth, 0.5, -1.15, -3.5, 3.2, 1.9, -2.9) + b(cloth, -3.2, -1.2, 2.9, 3.2, 0.5, 3.4) + b("black_leather", -5.25, 9.0, -3.3, 5.25, 10.0, 3.3)
    body += [f for y in (3.0, 5.2, 7.4) for f in b("steel", 1.5, y, -3.25, 2.1, y + 0.55, -2.9)] + b(cloth, 1.0, 1.9, -3.2, 1.35, 9.0, -2.9)
    body += pistol("black_leather") + b("black_leather", -2.6, -0.8, -3.7, 2.6, -0.3, -3.0) + pair("black", 1.0, -1.0, -3.9, 2.1, -0.1, -3.4)
    return body, b(cloth, -4.3, 7.2, -3.3, 2.3, 8.8, 3.3), b("leather", -2.7, 5.0, -2.9, 2.5, 7.6, -2.2)


def medic(land, cloth):
    s, _, _ = KIT[land]
    body = collar(cloth) + pair(cloth, 1.2, 2.5, -3.4, 4.0, 5.4, -2.9) + belt(s) + braces(s)
    for x in (-1, 1):  # a bag on each hip, with the cross on its lid
        x0, x1 = sorted((x * 1.5, x * 5.2))
        m = x * 3.35
        body += b("canvas", x0, 8.6, -5.0, x1, 12.4, -3.3) + b("white", m - 1.2, 9.2, -5.15, m + 1.2, 11.8, -4.9)
        body += b("signal_green", m - 0.9, 10.2, -5.3, m + 0.9, 10.8, -5.1) + b("signal_green", m - 0.3, 9.6, -5.3, m + 0.3, 11.4, -5.1)
    body += b("canvas", -3.2, 1.0, 3.1, 3.2, 7.0, 5.0) + b("white", -1.9, 2.0, 4.9, 1.9, 5.8, 5.15) + b("signal_green", -1.4, 3.5, 5.1, 1.4, 4.3, 5.35) + b("signal_green", -0.4, 2.5, 5.1, 0.4, 5.3, 5.35)
    arm = b(cloth, -4.25, 7.6, -3.25, 2.25, 8.9, 3.25) + b("white", -4.3, 0.4, -3.3, 2.3, 3.8, 3.3)
    arm += b("signal_green", -4.5, 1.8, -1.2, -4.2, 2.4, 1.2) + b("signal_green", -4.5, 0.9, -0.3, -4.2, 3.3, 0.3)
    return body, arm, skirt(cloth, 2.6)


def winter(land, cloth):
    """A coat to the shins; or a white smock with its hood down."""
    s, pouch, _ = KIT[land]
    white = cloth == "white_cloth"
    body = belt(s) + pair(pouch, 1.2, 7.8, -4.3, 3.8, 10.2, -3.3)
    arm = b(cloth, -4.4, 6.6, -3.4, 2.4, 9.0, 3.4)
    if white:
        body += b(cloth, -3.6, -1.6, 2.6, 3.6, 2.4, 5.0) + pair(cloth, 1.6, -1.5, -3.6, 4.0, 0.6, 3.0) + b(cloth, -2.6, 4.4, -3.5, 2.6, 7.4, -2.9)
        body += pair("canvas", 0.4, 0.6, -3.5, 0.7, 3.2, -3.1)
    else:
        body += pair("fur", 0.4, -1.6, -3.9, 4.0, 0.9, -2.9) + b("fur", -4.0, -1.6, 2.9, 4.0, 1.0, 4.0) + pair("fur", 3.6, -1.6, -3.4, 4.4, 0.0, 3.4)
        body += [f for y in (1.6, 3.7, 5.8) for f in pair("brass", 1.3, y, -3.35, 1.9, y + 0.6, -2.9)]
        arm += b("fur", -4.6, 7.8, -3.6, 2.6, 9.2, 3.6)
    return body, arm, skirt(cloth, 5.2 if white else 8.4)


def commando(land, cloth):
    """Light kit for a raid: a rucksack, a rope with a toggle or a bandolier, a knife on the leg."""
    s, pouch, _ = KIT[land]
    body = collar(cloth) + b("steel", -0.25, 0.6, -3.2, 0.25, 7.8, -2.9) + belt(s) + braces(s)
    body += pair(pouch, 1.2, 7.4, -4.4, 3.6, 10.2, -3.3)
    if land in ("britain", "france"):  # the toggle rope
        body += slanted("canvas", -4.2, -0.8, 4.2, 7.6, -3.9, -2.9, 1.0) + slanted("canvas", -4.2, -0.8, 4.2, 7.6, 2.9, 3.6, 1.0) + b("wood", 0.4, 4.4, -4.5, 1.2, 7.2, -3.8)
    else:  # rounds across the chest
        body += slanted("canvas", -4.2, -0.8, 4.2, 7.6, -3.8, -2.9, 1.5)
        body += [f for i in range(4) for f in b("brass", -2.9 + i * 1.7, 0.6 + i * 1.7, -4.0, -2.3 + i * 1.7, 1.4 + i * 1.7, -3.7)]
    body += b("olive", -3.8, 0.6, 3.1, 3.8, 9.0, 5.8) + b("olive", -3.95, 0.4, 3.1, 3.95, 2.8, 6.0) + pair("olive_drab", 1.0, 4.8, 5.8, 3.2, 8.2, 6.6)
    arm = b(cloth, -4.25, 7.2, -3.25, 2.25, 8.9, 3.25)
    leg = skirt(cloth, 2.4) + b("black_leather", -3.4, 3.0, -0.6, -2.3, 7.6, 0.8) + b("steel", -3.6, 2.4, -0.7, -2.6, 3.0, 0.9) + b("wood_dark", -3.35, 0.8, -0.3, -2.6, 2.5, 0.5)
    return body, arm, leg


def sas(land, cloth):
    """For the desert: a scarf, goggles hung at the neck, a pistol on a long strap, bottles."""
    s, pouch, _ = KIT[land]
    body = pair("beret_sand", 0.0, -1.5, -3.9, 3.8, 0.7, -2.9) + b("beret_sand", -3.8, -1.5, 2.9, 3.8, 0.6, 3.9) + b("beret_sand", -1.4, 0.7, -3.7, 1.2, 2.8, -2.9)
    body += pair("steel", 0.4, 2.2, -4.2, 2.0, 3.5, -3.3) + pair("glass", 0.6, 2.45, -4.4, 1.8, 3.25, -4.1)
    body += pair(cloth, 1.3, 3.9, -3.35, 4.0, 6.6, -2.9) + belt(s) + pistol("webbing")
    body += b("canvas", -4.6, 8.4, -4.5, -1.8, 11.4, -3.3) + b("olive", -3.6, 1.2, 3.1, 3.6, 8.2, 5.4) + pair(s, 1.4, 1.1, 5.3, 2.0, 8.2, 5.6)
    body += b("beret_sand", -4.4, -0.2, 3.1, 4.4, 1.4, 5.2)
    arm = b(cloth, -4.35, 4.6, -3.35, 2.35, 6.2, 3.35)  # sleeves rolled up
    leg = b("webbing", -3.4, 1.4, -1.2, -2.3, 6.2, 1.4) + b("wood_dark", -3.3, 0.2, -0.4, -2.6, 1.6, 0.6)
    return body, arm, leg


def ss_soldier(cloth):
    """A smock of camouflage gathered at the waist, over the army's kit. No sign on it."""
    body, arm, leg = soldier("germany", cloth)
    body += pair("feldgrau", 0.6, -1.45, -3.6, 3.0, -0.5, -3.0) + pair("black", 1.0, -1.3, -3.75, 2.3, -0.6, -3.5) + pair("black", -0.0, 0.8, -3.2, 0.3, 3.4, -2.9)
    return body, arm, leg


def ss_officer(cloth):
    """An officer's tunic with black collar patches, and nothing on them."""
    body, arm, leg = leader("germany", "officer", cloth)
    return body + pair("black", 0.85, -0.75, -3.85, 2.05, 0.15, -3.5), arm + b("black", -4.35, 6.4, -3.35, 2.35, 6.9, 3.35), leg


def chest(land, kind, c, made):
    cloth = c["cloth"]
    body, arm, leg = {
        "soldier": lambda: soldier(land, cloth),
        "officer": lambda: leader(land, kind, c.get("legs", cloth)),
        "general": lambda: leader(land, kind, c.get("legs", cloth)),
        "paratrooper": lambda: paratrooper(land, c["camo"]),
        "tank_crew": lambda: tank_crew(land, c["tank"]),
        "medic": lambda: medic(land, cloth),
        "winter": lambda: winter(land, c["coat"]),
        "commando": lambda: commando(land, made),
        "sas": lambda: sas(land, made),
        "ss_soldier": lambda: ss_soldier(made),
        "ss_officer": lambda: ss_officer(made),
    }[kind]()
    return both({"body": body, "right_arm": arm} | ({"right_leg": leg} if leg else {}))
