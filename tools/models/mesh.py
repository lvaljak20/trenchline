"""Blocky shapes for the guns' models: flat faces and hard edges, in a real gun's proportions.

Lengths are in model units, about 3 cm each. The bore is at x = 0, y = 0; +x is right, +y is up and
the muzzle points to -z. A shape is a list of faces; a face is a material, four corners (the last
two the same for a triangle) and the way it faces.
"""

import numpy as np

UP = np.array([0.0, 1.0, 0.0])
# From this radius on a round thing has eight sides; a thinner one is square.
FAT = 0.75


def unit(v):
    v = np.asarray(v, float)
    n = np.linalg.norm(v, axis=-1, keepdims=True)
    return v / np.where(n < 1e-9, 1, n)


def face(material, pts, normal):
    return (material, np.asarray(pts, float), unit(normal))


def turned(faces, axis="x", degrees=0.0, pivot=(0, 0, 0)):
    a = np.radians(degrees)
    c, s = np.cos(a), np.sin(a)
    m = {
        "x": np.array([[1, 0, 0], [0, c, -s], [0, s, c]]),
        "y": np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]]),
        "z": np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]]),
    }[axis]
    p = np.array(pivot, float)
    return [(mat, (q - p) @ m.T + p, n @ m.T) for mat, q, n in faces]


def moved(faces, by):
    return [(mat, q + np.array(by, float), n) for mat, q, n in faces]


def inside_out(faces):
    return [(mat, q, -n) for mat, q, n in faces]


def rings(material, loops, closed=True, cap=(True, True)):
    """Joins loops of points into a skin."""
    loops = np.asarray(loops, float)
    count, n = loops.shape[:2]
    out = []
    for k in range(count - 1):
        middle = (loops[k].mean(0) + loops[k + 1].mean(0)) / 2
        for i in range(n if closed else n - 1):
            j = (i + 1) % n
            pts = [loops[k, i], loops[k, j], loops[k + 1, j], loops[k + 1, i]]
            normal = np.cross(pts[2] - pts[0], pts[3] - pts[1])
            if np.linalg.norm(normal) < 1e-9:
                continue
            if normal @ (np.mean(pts, 0) - middle) < 0:
                normal = -normal
            out.append(face(material, pts, normal))
    for end, loop, other in ((cap[0], loops[0], loops[1]), (cap[1], loops[-1], loops[-2])):
        if end:
            normal = unit(sum(np.cross(loop[i], loop[(i + 1) % n]) for i in range(n)))
            if normal @ (loop.mean(0) - other.mean(0)) < 0:
                normal = -normal
            out += [face(material, [loop[0], *(loop[min(i + d, n - 1)] for d in (1, 2, 3))], normal) for i in range(0, n - 2, 2)]
    return out


# ---------------------------------------------------------------- shapes


def around(r, sides):
    """The corners of a square or an octagon that looks as thick as a circle, flat side up."""
    a = np.arange(sides) / sides * 2 * np.pi + np.pi / sides
    r = r * {4: 1.27, 8: 1.05}.get(sides, 1.0)
    return r * np.cos(a), r * np.sin(a)


def lathe(material, profile, x=0.0, y=0.0, cap=(True, True), sides=None):
    """A profile of (z, radius) turned about a line along z. With many `sides` it looks round."""
    sides = sides or (8 if max(r for _, r in profile) >= FAT else 4)
    loops = []
    for z, r in profile:
        px, py = around(r, sides)
        loops.append(np.stack([x + px, y + py, np.full(sides, z)], -1))
    return rings(material, loops, cap=cap)


def tube(material, r, z0, z1, y=0.0, x=0.0):
    return lathe(material, [(z0, r), (z1, r)], x=x, y=y)


def hollow(material, r, bore, z0, z1, depth=1.2, y=0.0):
    """A tube with an open front end, dark inside."""
    out = lathe(material, [(z0, bore), (z0 + 1e-3, r), (z1, r)], y=y, cap=(False, True))
    return out + inside_out(lathe("bore", [(z0, bore), (z0 + depth, bore)], y=y, cap=(False, False))) + [
        (m, q, -n) for m, q, n in tube("bore", bore, z0 + depth, z0 + depth + 0.01, y=y) if n[2] > 0.9
    ]


def loft(material, stations, cap=(True, True)):
    """A stock: boards of (z, middle y, half width, half height) joined by straight cuts."""
    loops = []
    for z, y, w, h in stations:
        # Two edges nearer than this are one, or slivers would show.
        if loops and z - loops[-1][0][2] < 0.12:
            continue
        loops.append([(-w, y - h, z), (w, y - h, z), (w, y + h, z), (-w, y + h, z)])
    return rings(material, loops, cap=cap)


def block(material, lo, hi):
    lo, hi = np.minimum(lo, hi).astype(float), np.maximum(lo, hi).astype(float)
    out = []
    for axis in range(3):
        u, v = (axis + 1) % 3, (axis + 2) % 3
        for side, at in ((-1, lo), (1, hi)):
            pts = np.array([at] * 4)
            for i, (pu, pv) in enumerate(((lo, lo), (hi, lo), (hi, hi), (lo, hi))):
                pts[i][u], pts[i][v] = pu[u], pv[v]
            out.append(face(material, pts, np.eye(3)[axis] * side))
    return out


def mid(material, half, y0, y1, z0, z1):
    """A block centred left to right."""
    return block(material, (-half, y0, z0), (half, y1, z1))


def triangles(poly):
    """Cuts a flat polygon into triangles by its ears."""
    idx = list(range(len(poly)))
    cross = lambda a, b, c: (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    area = sum(poly[i - 1][0] * poly[i][1] - poly[i][0] * poly[i - 1][1] for i in range(len(poly)))
    if area < 0:
        idx.reverse()
    out = []
    while len(idx) > 3:
        best = None
        for j in range(len(idx)):
            a, b, c = idx[j - 1], idx[j], idx[(j + 1) % len(idx)]
            if cross(poly[a], poly[b], poly[c]) <= 1e-12:
                continue
            others = (poly[k] for k in idx if k not in (a, b, c))
            if any(
                cross(poly[a], poly[b], p) >= -1e-12 and cross(poly[b], poly[c], p) >= -1e-12 and cross(poly[c], poly[a], p) >= -1e-12
                for p in others
            ):
                continue
            best = j
            break
        if best is None:
            best = 0  # only slivers are left
        out.append((idx[best - 1], idx[best], idx[(best + 1) % len(idx)]))
        idx.pop(best)
    return out + [tuple(idx)]


def plate(material, outline, half, x=0.0):
    """A shape cut from a plate: an outline of (z, y) points, `half` thick to each side of x."""
    line = np.array(outline, float)
    n = len(line)
    if sum(line[i - 1][0] * line[i][1] - line[i][0] * line[i - 1][1] for i in range(n)) < 0:
        line = line[::-1]
    at = lambda p, xx: np.array([xx, p[1], p[0]])
    faces = []
    for i in range(n):
        p, q = line[i], line[(i + 1) % n]
        pts = [at(p, x - half), at(q, x - half), at(q, x + half), at(p, x + half)]
        faces.append(face(material, pts, (0, -(q - p)[0], (q - p)[1])))
    for a, b, c in triangles(line):
        for s in (-1, 1):
            faces.append(face(material, [at(line[k], x + s * half) for k in (a, b, c, c)], (s, 0, 0)))
    return faces


def sweep(material, path, r, flat=1.0):
    """A square bar bent along a path of points. `flat` makes it wider (over 1) or narrower across
    x. `r` may be a list, one for each point. A path that ends where it began is a ring."""
    p = np.asarray(path, float)
    rs = np.broadcast_to(np.asarray(r, float), (len(p),))
    ring = np.allclose(p[0], p[-1])
    d = unit(np.gradient(p, axis=0))
    if ring:
        d[0] = d[-1] = unit(p[1] - p[-2])
    side = np.array([1.0, 0, 0]) if abs(d[0][0]) < 0.8 else UP
    loops = []
    for q, t, k in zip(p, d, rs):
        side = unit(side - t * (side @ t))
        other = np.cross(t, side)
        loops.append([q + k * (flat * a * side + b * other) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
    return rings(material, loops, cap=(not ring, not ring))


def ball(material, r, at):
    r, at = r * 0.85, np.array(at, float)
    return block(material, at - r, at + r)
