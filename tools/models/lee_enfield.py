"""The Lee-Enfield SMLE No. 1 Mk III, 1907: the British rifle of the First World War.

Boxes in model units, about 3 cm each. The bore is at x = 0, y = 0; +x is right, +y is up and the
muzzle points to -z. A box may be tipped by `pitch` degrees about the x axis through `pivot`.
"""


def box(material, lo, hi, pitch=0, pivot=None):
    b = {"material": material, "from": list(lo), "to": list(hi)}
    if pitch:
        b["pitch"], b["pivot"] = pitch, list(pivot)
    return b


def mid(material, half, y0, y1, z0, z1, **turn):
    """A box centred left to right."""
    return box(material, (-half, y0, z0), (half, y1, z1), **turn)


SIGHT_LINE = 1.8

PARTS = {
    "body": [
        # Butt and wrist
        mid("wood", 0.70, -1.75, -0.35, 6.9, 11.2, pitch=9, pivot=(0, -0.5, 7)),
        mid("wood", 0.76, -2.75, -1.02, 10.6, 12.6, pitch=5, pivot=(0, -1.0, 10.6)),
        mid("wood", 0.80, -3.45, -1.18, 12.5, 14.3, pitch=5, pivot=(0, -1.0, 12.5)),
        mid("wood", 0.85, -4.55, -1.32, 14.0, 17.5),
        mid("brass", 0.87, -4.60, -1.27, 17.5, 17.95),
        box("brass", (0.84, -3.2, 15.0), (0.90, -2.4, 15.8)),
        # Receiver, open on top for the bolt
        mid("steel", 0.78, -0.55, 0.10, 1.4, 7.1),
        box("steel", (-0.78, 0.10, 1.4), (-0.45, 0.85, 7.1)),
        box("steel", (0.45, 0.10, 1.4), (0.78, 0.62, 5.3)),
        mid("steel_dark", 0.80, -1.25, 0.10, 6.7, 7.6),
        # Charger bridge, where the clip goes in
        box("steel_dark", (-0.86, 0.85, 4.5), (-0.30, 1.28, 5.1)),
        box("steel_dark", (0.30, 0.62, 4.5), (0.86, 1.28, 5.1)),
        # Magazine and trigger
        mid("steel_dark", 0.55, -3.20, -1.20, 1.7, 5.0),
        mid("steel_dark", 0.22, -2.25, -2.05, 5.0, 7.7),
        mid("steel_dark", 0.22, -2.25, -1.20, 7.5, 7.7),
        mid("steel", 0.12, -1.95, -1.15, 6.2, 6.45),
        # Fore-end and handguard: the SMLE is wooden to the muzzle
        mid("wood", 0.88, -1.30, -0.05, -14.4, 1.9),
        mid("wood", 0.78, -1.25, -0.40, 1.4, 6.9),
        mid("wood_dark", 0.72, -0.05, 0.85, -14.4, -2.9),
        mid("wood_dark", 0.72, -0.05, 0.85, -0.3, 1.4),
        mid("steel_dark", 0.93, -1.36, 0.91, -8.5, -7.9),
        # Nose cap, muzzle and bayonet boss
        mid("steel_dark", 0.93, -1.40, 0.92, -15.6, -14.4),
        mid("steel_dark", 0.28, -1.95, -1.25, -16.0, -15.0),
        mid("black", 0.32, -0.32, 0.32, -16.0, -15.6),
        # Front sight between its ears
        box("steel_dark", (-0.72, 0.92, -15.5), (-0.50, 2.15, -14.7)),
        box("steel_dark", (0.50, 0.92, -15.5), (0.72, 2.15, -14.7)),
        mid("black", 0.08, 0.92, SIGHT_LINE, -15.2, -15.0),
        # Rear sight: base, leaf and notch
        mid("steel", 0.58, 0.30, 1.15, -2.9, -0.3),
        mid("steel_dark", 0.46, 1.15, 1.38, -2.7, -0.5),
        box("black", (-0.52, 1.38, -0.75), (-0.15, SIGHT_LINE, -0.55)),
        box("black", (0.15, 1.38, -0.75), (0.52, SIGHT_LINE, -0.55)),
        mid("black", 0.15, 1.38, 1.56, -0.75, -0.55),
    ],
    # Slides back and its handle lifts, about the bore line
    "bolt": [
        mid("steel", 0.42, 0.11, 0.92, 1.9, 6.9),
        mid("steel_dark", 0.27, 0.27, 0.78, 6.9, 8.3),
        box("steel", (0.40, 0.25, 6.3), (1.30, 0.60, 6.8)),
        box("steel", (1.05, -0.55, 6.3), (1.40, 0.45, 6.8)),
        box("steel", (0.95, -1.05, 6.15), (1.65, -0.45, 6.95)),
    ],
    # Five rounds, seen only while they are loaded. Its foot is at y = 0
    "clip": [
        b
        for i in range(5)
        for b in (
            mid("brass", 0.17, 0.42 * i, 0.42 * i + 0.34, 2.9, 4.8),
            mid("copper", 0.10, 0.42 * i + 0.07, 0.42 * i + 0.27, 2.1, 2.9),
        )
    ]
    + [mid("steel_dark", 0.22, -0.06, 2.12, 4.7, 4.95)],
    "round": [
        mid("brass", 0.17, 0.0, 0.34, 2.9, 4.8),
        mid("copper", 0.10, 0.07, 0.27, 2.1, 2.9),
    ],
}

THIRD = {"rotation": [0, 0, 0], "translation": [0, 2.2, -1.6], "scale": [0.85, 0.85, 0.85]}
FIRST = {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.5, 0.5, 0.5]}
DISPLAY = {
    "thirdperson_righthand": THIRD,
    "thirdperson_lefthand": THIRD,
    "firstperson_righthand": FIRST,
    "firstperson_lefthand": FIRST,
}
