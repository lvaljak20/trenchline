"""The radio set's music: tunes that belong to everyone, played by instruments made from nothing.

A tune is a list of `note:beats`, a rest is `-`, and `h` stands for B. Its chords go one to a bar.
"""

import numpy as np

from sounds import RATE

STEPS = {"c": 0, "d": 2, "e": 4, "f": 5, "g": 7, "a": 9, "h": 11}

# name: (title, beats a minute, beats a bar, beats before the first bar, instrument, backing, tune, chords)
TUNES = {
    "silent_night": (
        "Silent Night (1818)", 88, 3, 0, "strings", "waltz",
        "g4:1.5 a4:.5 g4:1 e4:3 g4:1.5 a4:.5 g4:1 e4:3 d5:2 d5:1 h4:3 c5:2 c5:1 g4:3 "
        "a4:2 a4:1 c5:1.5 h4:.5 a4:1 g4:1.5 a4:.5 g4:1 e4:3 a4:2 a4:1 c5:1.5 h4:.5 a4:1 g4:1.5 a4:.5 g4:1 e4:3 "
        "d5:2 d5:1 f5:1.5 d5:.5 h4:1 c5:3 e5:3 c5:1 g4:1 e4:1 g4:1.5 f4:.5 d4:1 c4:3 -:3",
        "C C C C G G C C F F C C F F C C G G C C C G C C",
    ),
    "auld_lang_syne": (
        "Auld Lang Syne (1788)", 92, 4, 1, "horn", "march",
        "c4:1 f4:1.5 f4:.5 f4:1 a4:1 g4:1.5 f4:.5 g4:1 a4:1 f4:1.5 f4:.5 a4:1 c5:1 d5:3 d5:1 "
        "c5:1.5 a4:.5 a4:1 f4:1 g4:1.5 f4:.5 g4:1 a4:1 f4:1.5 d4:.5 d4:1 c4:1 f4:3 d5:1 "
        "c5:1.5 a4:.5 a4:1 f4:1 g4:1.5 f4:.5 g4:1 d5:1 c5:1.5 a4:.5 a4:1 c5:1 d5:3 d5:1 "
        "c5:1.5 a4:.5 a4:1 f4:1 g4:1.5 f4:.5 g4:1 a4:1 f4:1.5 d4:.5 d4:1 c4:1 f4:3 -:1",
        "F C F B F C B F F C F B F C B F",
    ),
    "blue_danube": (
        "The Blue Danube (1866)", 160, 3, 1, "strings", "waltz",
        "c4:1 c4:1 e4:1 g4:1 g4:2 g5:1 g5:2 e5:1 e5:2 c4:1 c4:1 e4:1 g4:1 g4:2 g5:1 g5:2 f5:1 f5:2 h3:1 "
        "h3:1 d4:1 a4:1 a4:2 a5:1 a5:2 f5:1 f5:2 h3:1 h3:1 d4:1 a4:1 a4:2 a5:1 a5:2 e5:1 e5:2 c4:1 "
        "c4:1 e4:1 g4:1 c5:2 c6:1 c6:2 g5:1 g5:2 c4:1 c4:1 e4:1 g4:1 c5:2 c6:1 c6:2 a5:1 a5:2 d4:1 "
        "d4:1 f4:1 a4:1 a4:5 f#4:1 g4:5 e5:1 c5:3 e4:2 e4:1 d4:2 a4:1 g4:2 c4:1 c4:2 -:1",
        "C C C C C C G G G G G G G G C C C C C C C C F F F F D C C C C G G C",
    ),
    "ode_to_joy": (
        "Ode to Joy (1824)", 112, 4, 0, "horn", "march",
        "e4:1 e4:1 f4:1 g4:1 g4:1 f4:1 e4:1 d4:1 c4:1 c4:1 d4:1 e4:1 e4:1.5 d4:.5 d4:2 "
        "e4:1 e4:1 f4:1 g4:1 g4:1 f4:1 e4:1 d4:1 c4:1 c4:1 d4:1 e4:1 d4:1.5 c4:.5 c4:2 "
        "d4:1 d4:1 e4:1 c4:1 d4:1 e4:.5 f4:.5 e4:1 c4:1 d4:1 e4:.5 f4:.5 e4:1 d4:1 c4:1 d4:1 g3:2 "
        "e4:1 e4:1 f4:1 g4:1 g4:1 f4:1 e4:1 d4:1 c4:1 c4:1 d4:1 e4:1 d4:1.5 c4:.5 c4:2",
        "C G C G C G C C G G G G C G C C",
    ),
    "fur_elise": (
        "Für Elise (1810)", 138, 3, 1, "piano", "broken",
        " ".join(["e5:.5 d#5:.5 e5:.5 d#5:.5 e5:.5 h4:.5 d5:.5 c5:.5 a4:1 -:.5 c4:.5 e4:.5 a4:.5 h4:1 -:.5 e4:.5 g#4:.5 h4:.5 c5:1 -:.5 e4:.5 "
                  "e5:.5 d#5:.5 e5:.5 d#5:.5 e5:.5 h4:.5 d5:.5 c5:.5 a4:1 -:.5 c4:.5 e4:.5 a4:.5 h4:1 -:.5 e4:.5 c5:.5 h4:.5 a4:2"] * 2) + " -:1",
        "- a E a - a E a - a E a - a E a",
    ),
    "greensleeves": (
        "Greensleeves (1580)", 132, 3, 1, "horn", "waltz",
        "a4:1 c5:2 d5:1 e5:1.5 f5:.5 e5:1 d5:2 h4:1 g4:1.5 a4:.5 h4:1 c5:2 a4:1 a4:1.5 g#4:.5 a4:1 h4:2 g#4:1 e4:2 a4:1 "
        "c5:2 d5:1 e5:1.5 f5:.5 e5:1 d5:2 h4:1 g4:1.5 a4:.5 h4:1 c5:1.5 h4:.5 a4:1 g#4:1.5 f#4:.5 g#4:1 a4:3 a4:3 "
        "g5:3 g5:1.5 f#5:.5 e5:1 d5:2 h4:1 g4:1.5 a4:.5 h4:1 c5:2 a4:1 a4:1.5 g#4:.5 a4:1 h4:2 g#4:1 e4:3 "
        "g5:3 g5:1.5 f#5:.5 e5:1 d5:2 h4:1 g4:1.5 a4:.5 h4:1 c5:1.5 h4:.5 a4:1 g#4:1.5 f#4:.5 g#4:1 a4:3 a4:3",
        "a a G G a a E E a a G G a E a a C C G G a a E E C C G G a E a a",
    ),
    "marseillaise": (
        "La Marseillaise (1792)", 112, 4, 1, "horn", "march",
        " ".join(["g4:.25 g4:.5 g4:.25 c5:1 c5:1 d5:1 d5:1 g5:1.5 e5:.5 c5:.75 c5:.25 e5:.75 c5:.25 a4:1 f5:2 d5:.75 h4:.25 c5:2 -:1 c5:.75 d5:.25 "
                  "e5:1 e5:1 e5:1 f5:.75 e5:.25 e5:1 d5:1 -:1 d5:.75 e5:.25 f5:1 f5:1 f5:1 g5:.75 f5:.25 e5:3"] * 2) + " -:1",
        "C C F C C G G C C C F C C G G C",
    ),
}


# What a harmonica plays: tunes of the radio, without the band, and one of its own.
TUNES_ALONE = {
    "oh_susanna": (
        "Oh! Susanna (1848)", 104, 2, 0.5, "reed", "breath",
        "c4:.25 d4:.25 e4:.5 g4:.5 g4:.75 a4:.25 g4:.5 e4:.5 c4:.75 d4:.25 e4:.5 e4:.5 d4:.5 c4:.5 d4:1.5 c4:.25 d4:.25 "
        "e4:.5 g4:.5 g4:.75 a4:.25 g4:.5 e4:.5 c4:.75 d4:.25 e4:.5 e4:.5 d4:.5 d4:.5 c4:2 "
        "f4:1 f4:1 a4:.5 a4:1 a4:.5 g4:.5 g4:.5 e4:.5 c4:.5 d4:1.5 c4:.25 d4:.25 "
        "e4:.5 g4:.5 g4:.75 a4:.25 g4:.5 e4:.5 c4:.75 d4:.25 e4:.5 e4:.5 d4:.5 d4:.5 c4:2",
        "C C C G C C G C F F C G C C G C",
    ),
}
HARMONICA = ("oh_susanna", "auld_lang_syne", "silent_night", "greensleeves")


def alone(key):
    """A tune as the harmonica has it."""
    return TUNES_ALONE.get(key) or (*TUNES[key][:4], "reed", "breath", *TUNES[key][6:])


def pitch(name):
    semis = STEPS[name[0]] + (1 if "#" in name else 0) + 12 * (int(name[-1]) + 1)
    return 440 * 2 ** ((semis - 69) / 12)


def voice(kind, f, n):
    """A note of `n` samples."""
    t = np.arange(n) / RATE
    if kind == "reed":
        # Two reeds a little apart, that swell as the hand opens.
        shape = np.minimum(1, t / 0.035) * np.minimum(1, (n / RATE - t) / 0.05) * (1 + 0.22 * np.sin(2 * np.pi * 5.2 * t) * np.minimum(1, t / 0.3))
        return shape * sum(np.sin(2 * np.pi * f * h * d * t + h) * (1.0 if h % 2 else 0.55) / h**0.85 for h in range(1, 10) for d in (1.0, 1.0035)) * 0.4
    if kind == "piano":
        return sum(np.sin(2 * np.pi * f * h * t * (1 + 0.0004 * h * h)) * np.exp(-t * (2.2 + 1.3 * h)) / h**1.2 for h in range(1, 7)) * np.minimum(1, t / 0.004)
    sway = 1 + (0.005 if kind == "strings" else 0.002) * np.sin(2 * np.pi * 5.4 * t) * np.minimum(1, t / 0.25)
    turn = 2 * np.pi * f * np.cumsum(sway) / RATE
    rise, last = (0.06, 0.09) if kind == "strings" else (0.03, 0.06)
    shape = np.minimum(1, t / rise) * np.minimum(1, (n / RATE - t) / last)
    if kind == "strings":
        return shape * sum(np.sin(turn * h + h) / h * (1 + 0.25 * np.sin(turn * h * 1.003)) for h in range(1, 10)) * 0.7
    bright = 0.55 + 0.45 * np.exp(-t * 3)
    return shape * sum(np.sin(turn * h) * bright ** (h - 1) / h**0.8 for h in range(1, 8)) * 0.6


def chord(name):
    root = STEPS[{"b": "a"}.get(name.lower(), name.lower())] + (1 if name == "B" else 0)
    third = 3 if name.islower() else 4
    return [root, root + third, root + 7]


def note(semis):
    return 440 * 2 ** ((semis - 69) / 12)


def play(key, of=None):
    """The tune's sound, before it goes through a radio."""
    _, tempo, bar, before, kind, backing, tune, chords = of or TUNES[key]
    beat = 60 / tempo
    notes = [(n, float(b)) for n, b in (one.split(":") for one in tune.split())]
    length = sum(b for _, b in notes) * beat
    x = np.zeros(int((length + 1.2) * RATE))

    def add(kind, f, at, beats, loud):
        a, sound = int(at * RATE), voice(kind, f, int(beats * beat * RATE))
        b = min(len(x), a + len(sound))
        x[a:b] += sound[: b - a] * loud

    at = 0.0
    for name, beats in notes:
        if name != "-":
            add(kind, pitch(name), at, beats * (1.0 if kind == "strings" else 0.94), 1.0)
            if kind not in ("piano", "reed"):
                add(kind, pitch(name) / 2, at, beats * 0.94, 0.3)
        at += beats * beat
    r = np.random.default_rng(3)
    for i, name in enumerate(chords.split()):
        start = (before + i * bar) * beat
        if name == "-" or start >= length - beat / 2:
            continue
        tones = chord(name)
        if backing == "breath":  # the holes beside the tune sound along
            for semis in tones[:2]:
                add("reed", note(semis + 60), start, min(bar, 2) * 0.8, 0.13)
            continue
        if backing == "broken":
            for k, semis in enumerate((tones[0], tones[2], tones[0] + 12)):
                add("piano", note(semis + 36), start + k * beat / 2, 2, 0.5)
            continue
        add("horn", note(tones[0] + 36), start, 0.9, 0.55)
        off = range(1, bar) if backing == "waltz" else (1, 3)
        for k in off:
            for semis in tones:
                add("strings", note(semis + 48), start + k * beat, 0.45, 0.16)
        if backing == "march":
            add("horn", note(tones[2] + 24 + (12 if tones[2] < 7 else 0)), start + 2 * beat, 0.9, 0.45)
            for k in (0, 1, 1.5, 2, 3, 3.25, 3.5, 3.75):
                a, n = int((start + k * beat) * RATE), int(0.07 * RATE)
                if a + n < len(x):
                    x[a : a + n] += r.standard_normal(n) * np.exp(-np.arange(n) / RATE * 55) * (0.32 if k in (1, 3) else 0.18)
    return x


def ticks(key, of=None):
    _, tempo, _, _, _, _, tune, _ = of or TUNES[key]
    return int((sum(float(one.split(":")[1]) for one in tune.split()) * 60 / tempo + 1.2) * 20)


def bars(key):
    """How many beats too many or too few the tune has for its chords."""
    _, _, bar, before, _, _, tune, chords = TUNES[key]
    return sum(float(one.split(":")[1]) for one in tune.split()) - before - bar * len(chords.split())
