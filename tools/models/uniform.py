"""The raised parts of the uniforms, worn over the cloth that tools/cloth.py paints.

A part lies as the game has it: +y is down from the part's own joint, the front is -z and the
wearer's right is -x. The cloth stands a pixel out from the body, whose front is then at z = -3.

    body  x -5..5,  y -1..13, z -3..3        arm  x -4..2 (right), y -3..11
    leg   x -3..3,  y -1..13                 The left arm and leg mirror the right ones."""

import numpy as np

from .mesh import block, lathe, moved, plate, sweep, turned  # noqa: F401
from .parts import *

LEFT = {"right_arm": "left_arm", "right_leg": "left_leg"}


def b(material, x0, y0, z0, x1, y1, z1):
    # Built upright, for the painter; src/client/worn.rs turns it back.
    return block(material, (-x0, -y0, z0), (-x1, -y1, z1))


def pair(material, x0, y0, z0, x1, y1, z1):
    """The same on both sides of the middle."""
    return b(material, x0, y0, z0, x1, y1, z1) + b(material, -x1, y0, z0, -x0, y1, z1)


def slanted(material, x0, y0, x1, y1, z0, z1, wide):
    """A strap across the chest or the back from one point to another."""
    long, a = np.hypot(x1 - x0, y1 - y0), np.degrees(np.arctan2(y1 - y0, x1 - x0))
    bar = block(material, (0, -wide / 2, z0), (long, wide / 2, z1))
    # Turned in the game's own frame, then stood upright.
    bar = moved(turned(bar, "z", a), (x0, y0, 0))
    return turned(bar, "z", 180)


def mirrored(faces):
    m = np.array([-1.0, 1.0, 1.0])
    return [(mat, q * m, n * m) for mat, q, n in faces]


# Where the cloth, or the body where there may be none, hides what is inside. Upright, as `b` builds.
CORE = {"body": ((-5, -13, -3), (5, 1, 3)), "right_arm": ((-2, -8.5, -3), (4, 3, 3)), "right_leg": ((-2, -12, -2), (2, 0, 2))}


def seen(part, faces):
    """Leaves out the sides of blocks that lie in the body or in another block: they only cost."""
    boxes, i = [CORE[part]], 0
    while i + 6 <= len(faces):
        pts = np.concatenate([q for _, q, _ in faces[i : i + 6]])
        if len(np.unique(pts.round(4), axis=0)) == 8 and all(np.abs(n).max() > 0.9999 for _, _, n in faces[i : i + 6]):
            boxes.append((pts.min(0), pts.max(0)))
            i += 6
        else:
            i += 1

    # Just before each face: if that is inside one block all over, nothing sees it.
    at = np.stack([q + np.asarray(n, float) * 0.02 for _, q, n in faces])
    at += (at.mean(1, keepdims=True) - at) * 0.002
    low, high = (np.array(side, float)[:, None, None] for side in zip(*boxes))
    hidden = ((at > low - 1e-6) & (at < high + 1e-6)).all((2, 3)).any(0)
    return [f for f, gone in zip(faces, hidden) if not gone]


def both(parts, core=True):
    if core:
        parts = {k: seen(k, v) for k, v in parts.items()}
    return parts | {LEFT[k]: mirrored(v) for k, v in parts.items() if k in LEFT}


# What each country's soldier carries: belt and straps, pouches, pack, blanket roll
KIT = {
    "britain": ("webbing", "webbing", "webbing", "khaki"),
    "france": ("leather", "leather", "horizon_blue", "canvas"),
    "russia": ("leather", "leather", "canvas", "russian"),
    "united_states": ("webbing", "webbing", "olive", "olive"),
    "italy": ("italian", "italian", "canvas", "italian"),
    "germany": ("black_leather", "leather", "fur", "feldgrau"),
    "austria_hungary": ("leather", "leather", "leather", "pike_grey"),
    "mountain": ("leather", "leather", "canvas", "pike_grey"),
}


def tunic(land, rank, cloth):
    general, officer = rank == "general", rank == "officer"
    metal = "gold" if rank != "soldier" else "brass"
    strap, pouch, pack, roll = KIT[land]
    # Collar, breast pockets with flaps, buttons
    body = pair(cloth, 0.35, -1.15, -3.45, 3.3, 0.55, -2.9) + b(cloth, -3.3, -1.25, 2.9, 3.3, 0.6, 3.45)
    body += pair(cloth, 1.3, 3.0, -3.3, 4.0, 6.0, -2.9) + pair(cloth, 1.15, 2.6, -3.5, 4.15, 3.7, -2.9)
    body += [f for x in (-2.65, 2.65) for f in b(metal, x - 0.25, 3.25, -3.65, x + 0.25, 3.7, -3.4)]
    double = land == "france" and rank == "soldier"
    for y in (1.4, 3.4, 5.4, 7.2):
        body += pair(metal, 0.45, y, -3.35, 1.0, y + 0.55, -2.9) if double else b(metal, -0.3, y, -3.35, 0.3, y + 0.55, -2.9)
    belt = strap if rank == "soldier" else "leather"
    body += b(belt, -5.3, 8.3, -3.4, 5.3, 9.6, 3.4) + b(metal, -0.85, 8.15, -3.65, 0.85, 9.75, -3.3)
    arm = b(cloth, -4.3, 7.4, -3.3, 2.3, 9.3, 3.3)
    leg = b(cloth, -3.3, -0.4, -3.3, 1.85, 4.3, 3.3)  # the coat's skirt, a half on each leg
    leg += b(cloth, -2.6, 0.6, -3.55, 0.6, 1.7, -3.2)

    if rank == "soldier":
        for x0, x1 in ((2.35, 3.25),):  # straps over the shoulders
            body += pair(strap, x0, -1.2, -3.7, x1, 8.5, -2.9) + pair(strap, x0, -1.4, -3.7, x1, -0.95, 3.35)
            body += pair(strap, x0, -1.2, 2.9, x1, 8.5, 3.35)
        body += pair(pouch, 1.2, 7.5, -4.4, 2.9, 10.1, -3.3) + pair(pouch, 3.1, 7.5, -4.4, 4.8, 10.1, -3.3)
        body += pair(pouch, 1.1, 7.35, -4.6, 3.0, 8.3, -3.3) + pair(pouch, 3.0, 7.35, -4.6, 4.9, 8.3, -3.3)
        # Pack with a flap and two buckles, the blanket rolled on top, bottle and spade at the belt
        body += b(pack, -3.4, 0.6, 3.1, 3.4, 7.2, 5.5) + b(pack, -3.55, 0.45, 3.1, 3.55, 3.6, 5.75)
        body += pair(strap, 1.5, 0.5, 5.6, 2.1, 6.6, 5.95) + pair("steel", 1.4, 4.0, 5.7, 2.2, 4.7, 6.1)
        body += b(roll, -4.6, -1.6, 3.1, 4.6, 0.55, 5.3) + pair(strap, 1.45, -1.75, 3.0, 2.15, 0.7, 5.45)
        body += b("canvas", -4.4, 9.2, 3.1, -1.6, 12.2, 4.6) + b("steel", -3.4, 8.7, 3.4, -2.6, 9.3, 4.2)
        body += b("leather", 1.2, 9.0, 3.1, 4.2, 11.4, 4.0) + b("wood", 2.35, 7.9, 3.2, 3.05, 9.2, 3.9)
        arm += b(cloth, -3.7, -3.4, -1.2, 1.6, -2.9, 1.2) + b(metal, 0.7, -3.6, -0.3, 1.3, -3.3, 0.3)
    else:
        patch = "felt_red" if general else metal
        body += pair(patch, 0.7, -0.85, -3.65, 2.3, 0.25, -3.3)
        if general:
            body += pair("gold", 1.1, -0.6, -3.8, 1.9, 0.0, -3.5)
            # Red lapels, ribbons, a star and a gold cord from the shoulder
            body += pair("felt_red", 0.45, 0.6, -3.25, 1.05, 7.8, -2.9)
            for i, m in enumerate(("navy", "felt_red", "white", "signal_green")):
                body += b(m, 1.5 + i * 0.62, 1.6, -3.4, 2.06 + i * 0.62, 2.3, -2.9)
            body += b("gold", 2.2, 6.1, -3.75, 3.5, 7.4, -3.3) + turned(b("gold", 2.2, 6.1, -3.7, 3.5, 7.4, -3.25), "z", 45, (-2.85, -6.75, 0))
            for path in ([(-4.6, -0.9), (-4.3, 2.2), (-3.0, 3.6), (-0.9, 2.4)], [(-4.4, -0.9), (-3.8, 1.3), (-2.4, 2.4), (-0.8, 2.0)]):
                body += sweep("gold", [(-x, -y, -3.65) for x, y in path], 0.16)
            body += b("gold", -5.35, 8.45, -3.45, 5.35, 8.75, 3.45) + b("gold", -5.35, 9.15, -3.45, 5.35, 9.45, 3.45)
            arm += b("felt_red", -4.4, 7.7, -3.4, 2.4, 9.35, 3.4) + b("gold", -4.5, 7.4, -3.5, 2.5, 7.8, 3.5)
            arm += b("gold", -4.1, -3.6, -1.7, 1.7, -2.9, 1.7)
            arm += [f for z in (-1.5, -0.75, 0.0, 0.75, 1.5) for f in b("gold", -4.45, -3.4, z - 0.25, -4.0, -1.6, z + 0.25)]
        else:
            # A strap from the right shoulder to the belt, a pistol in its holster, a map case
            body += slanted("leather", -4.0, -0.9, 4.2, 8.6, -3.42, -2.9, 0.95) + slanted("leather", -4.0, -0.9, 4.2, 8.6, 2.9, 3.35, 0.95)
            body += b("leather", -4.5, -1.35, -3.3, -3.5, -0.95, 3.3)
            body += b("leather", 1.9, 8.9, -4.6, 4.7, 12.6, -3.3) + b("leather", 1.75, 8.6, -4.8, 4.85, 10.1, -3.3) + b("brass", 3.0, 9.6, -5.0, 3.6, 10.2, -4.7)
            body += b("leather", -4.4, 9.5, 3.2, -1.2, 12.8, 4.3) + b("leather", -4.55, 9.3, 3.2, -1.05, 10.9, 4.5)
            arm += b(cloth, -3.9, -3.45, -1.3, 1.6, -2.9, 1.3) + b("gold", -3.9, -3.6, -0.35, 1.6, -3.3, 0.35) + b("gold", -4.4, 7.7, -3.4, 2.4, 8.1, 3.4)
    return both({"body": body, "right_arm": arm, "right_leg": leg})


def trousers(rank, cloth):
    leg = b(cloth, -2.75, 5.6, -2.8, 2.6, 7.6, -2.3)  # the knee
    if rank == "soldier":
        leg += b(cloth, -2.95, 2.6, -1.5, -2.3, 5.4, 1.5) + b(cloth, -3.1, 2.4, -1.6, -2.3, 3.3, 1.6)
    else:  # breeches
        leg += b(cloth, -3.6, 1.0, -1.9, -2.3, 5.6, 1.9) + b(cloth, -4.0, 2.0, -1.5, -2.3, 4.6, 1.5)
    if rank == "general":
        leg += b("felt_red", -4.15, 1.9, -0.95, -2.3, 4.7, -0.25) + b("felt_red", -4.15, 1.9, 0.25, -2.3, 4.7, 0.95)
        leg += b("felt_red", -3.75, 0.9, -0.95, -2.3, 5.7, -0.25) + b("felt_red", -3.75, 0.9, 0.25, -2.3, 5.7, 0.95)
    return both({"right_leg": leg})


def boots(kind, cloth):
    hide = {"puttees": "leather", "gaiters": "leather", "jackboots": "black_leather", "riding": "riding_leather"}[kind]
    leg = b("black", -3.2, 12.45, -4.3, 3.2, 13.15, -0.6) + b("black", -3.2, 12.2, 0.9, 3.2, 13.15, 3.3)
    leg += b(hide, -3.1, 11.0, -4.2, 3.1, 12.5, -2.8) + b(hide, -2.8, 10.3, -3.6, 2.8, 11.2, -2.8)
    if kind == "puttees":
        for i in range(4):  # wound a little askew
            leg += b(cloth, -3.18 - 0.08 * (i % 2), 4.2 + i * 1.45, -3.18 - 0.08 * (i % 2), 3.18, 5.1 + i * 1.45, 3.18)
        leg += b("leather", -0.9, 9.9, -3.3, 0.9, 10.3, -2.9)
    elif kind == "gaiters":  # short, of webbing, with two straps
        leg += b(cloth, -3.2, 6.6, -3.2, 3.2, 10.4, 3.2)
        leg += [f for y in (7.4, 9.0) for f in b("leather", -3.35, y, -3.35, 3.35, y + 0.55, 3.35) + b("brass", -3.6, y - 0.1, -0.5, -3.3, y + 0.65, 0.5)]
    else:
        leg += b(hide, -3.3, 3.6, -3.3, 3.3, 4.6, 3.3)
        leg += b(hide, -3.25, 9.0, -3.25, 3.25, 9.6, 3.25)
        if kind == "riding":
            leg += b("steel", -3.4, 10.6, 2.9, 3.4, 11.1, 3.5) + b("gold", -0.3, 10.5, 3.4, 0.3, 11.2, 4.5)
    return both({"right_leg": leg})


def skis():
    """A long ski under each foot, its tip bent up, and the binding that holds the boot."""
    leg = b("ski_wood", -1.7, 11.5, -14.0, 1.7, 12.1, 11.0) + b("ski_dark", -0.35, 11.35, -13.5, 0.35, 11.6, -4.6) + b("ski_dark", -0.35, 11.35, 4.4, 0.35, 11.6, 10.5)
    leg += b("ski_wood", -1.6, 11.0, -15.8, 1.6, 11.7, -13.8) + b("ski_wood", -1.4, 10.1, -17.2, 1.4, 11.2, -15.5) + b("ski_wood", -1.0, 8.9, -18.0, 1.0, 10.3, -17.0)
    leg += b("ski_dark", -1.75, 11.45, -11.5, 1.75, 12.15, -10.3) + b("ski_dark", -1.75, 11.45, 8.2, 1.75, 12.15, 9.4)  # painted bands
    leg += b("steel", -2.3, 10.2, -3.6, -1.75, 11.9, -1.4) + b("steel", 1.75, 10.2, -3.6, 2.3, 11.9, -1.4)
    leg += b("black_leather", -2.4, 9.9, -3.4, 2.4, 10.4, -2.0)  # over the toes
    leg += b("steel", -1.5, 10.7, 2.9, 1.5, 11.6, 3.5) + b("black_leather", -2.4, 10.1, 2.5, 2.4, 10.7, 3.3)
    return both({"right_leg": leg}, core=False)


def rags(seed, box, count, colours, low):
    """Strips hanging all round a part. `low` is where the last of them end."""
    rng = np.random.default_rng(seed)
    x0, y0, x1, y1 = box
    out = []
    for i in range(count):
        side = i % 4
        along = rng.uniform(-2.7, 2.7) if side < 2 else rng.uniform(x0 + 0.3, x1 - 0.3)
        y, long, out_by = rng.uniform(y0, y1), rng.uniform(2.0, 4.2), rng.uniform(0.35, 1.0)
        wide, end = rng.uniform(0.35, 0.7), 0.0
        end = min(y + long, low)
        m = colours[rng.choice(3, p=[0.45, 0.3, 0.25])]
        if side == 0:
            out += b(m, x0 - out_by, y, along - wide, x0 + 0.1, end, along + wide)
        elif side == 1:
            out += b(m, x1 - 0.1, y, along - wide, x1 + out_by, end, along + wide)
        elif side == 2:
            out += b(m, along - wide, y, -3 - out_by, along + wide, end, -2.9)
        else:
            out += b(m, along - wide, y, 2.9, along + wide, end, 3 + out_by)
    return out


def ghillie(slot, colours):
    if slot == "chest":
        shoulders = rags(3, (-4, -2.9, 2, -1.5), 8, colours, 3)
        return {
            "body": rags(1, (-5, -0.6, 5, 10.5), 44, colours, 14.2),
            "right_arm": rags(2, (-4, -2.4, 2, 7.0), 20, colours, 10.4) + shoulders + b(colours[0], -4.3, -3.6, -2.2, 1.8, -2.9, 2.2),
            "left_arm": mirrored(rags(4, (-4, -2.4, 2, 7.0), 20, colours, 10.4) + shoulders) + mirrored(b(colours[1], -4.3, -3.6, -2.2, 1.8, -2.9, 2.2)),
        }
    return {"right_leg": rags(5, (-2.6, 0.4, 2.0, 8.6), 22, colours, 12.2), "left_leg": mirrored(rags(6, (-2.6, 0.4, 2.0, 8.6), 22, colours, 12.2))}
