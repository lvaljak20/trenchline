"""Sounds made from nothing: no recording of them was needed."""

import hashlib
from pathlib import Path

import numpy as np
from scipy.signal import butter, sosfilt

import tunes
from sounds import RATE, save


def seconds(n):
    return np.arange(int(n * RATE)) / RATE


def noise(n, low, high, seed=1):
    x = np.random.default_rng(seed).standard_normal(int(n * RATE))
    return sosfilt(butter(3, (low, high), "bandpass", fs=RATE, output="sos"), x)


def ends(x, rise=0.02, fall=0.08):
    a, b = int(rise * RATE), int(fall * RATE)
    x = x.copy()
    x[:a] *= np.linspace(0, 1, a)
    x[-b:] *= np.linspace(1, 0, b)
    return x


def whistle():
    """An officer's whistle: two tones that beat, a pea that rattles, and breath."""
    t = seconds(1.5)
    pea = 1 + 0.45 * np.sign(np.sin(2 * np.pi * 34 * t)) * (0.6 + 0.4 * np.sin(2 * np.pi * 3 * t))
    turn = 2 * np.pi * np.cumsum(2650 + 60 * np.sin(2 * np.pi * 34 * t) + 40 * np.exp(-t * 9)) / RATE
    x = (np.sin(turn) + 0.7 * np.sin(turn * 1.045) + 0.18 * np.sin(2 * turn)) * pea
    return ends(x + 1.3 * noise(1.5, 2000, 6000), 0.03, 0.16)


def canopy():
    """Silk that fills with air."""
    t = seconds(1.1)
    flap = sum(np.exp(-((t - at) ** 2) / 0.0012) * loud for at, loud in ((0.1, 0.35), (0.2, 0.5), (0.33, 1.0), (0.5, 0.3), (0.65, 0.2)))
    return ends(noise(1.1, 90, 1600) * (flap + 0.12 * np.exp(-t * 2)), 0.02, 0.2)


def siren():
    """A hand-cranked siren: two howls that climb, hold and sink. It can follow itself."""
    n = 8.0
    t = seconds(n)
    climb = 0.5 - 0.5 * np.cos(2 * np.pi * t / n)
    turn = 2 * np.pi * np.cumsum(250 + 330 * climb**0.7) / RATE
    howl = lambda k: sum(np.sin(turn * k * h) / h**1.3 for h in range(1, 7))
    return ends((howl(1) + 0.6 * howl(1.2)) * (0.25 + climb) + 0.2 * noise(n, 300, 1500), 0.05, 0.05)


def bell():
    """A shell case struck four times in a hurry."""
    t, x = seconds(2.6), np.zeros(int(2.6 * RATE))
    for i in range(4):
        at = int(i * 0.24 * RATE)
        s = t[: len(t) - at]
        ring = sum(loud * np.sin(2 * np.pi * f * s) * np.exp(-s * fade) for f, loud, fade in ((742, 1, 2.2), (1410, 0.7, 3.2), (2230, 0.5, 5), (3480, 0.35, 9), (5120, 0.2, 16)))
        x[at:] += ring * (1 - np.exp(-s * 900)) * (0.8 + 0.1 * (i % 2))
    return ends(x, 0.001, 0.3)


def morse(text, tone=640, dit=0.062):
    """Dots and dashes through a headphone. A stroke is `-`, a letter ends with a space."""
    parts = []
    for one in text:
        n = {".": 1, "-": 3, " ": 2}[one]
        t = seconds(n * dit)
        beep = np.sin(2 * np.pi * tone * t) + 0.25 * np.sin(4 * np.pi * tone * t)
        parts += [ends(beep, 0.004, 0.006) if one != " " else np.zeros(len(t)), np.zeros(int(dit * RATE))]
    x = np.concatenate(parts)
    return x + 0.05 * noise(len(x) / RATE + 0.01, 500, 2600)[: len(x)]


def ring():
    """A field telephone's crank bell, twice."""
    t = seconds(0.7)
    strikes = 0.6 + 0.4 * np.sign(np.sin(2 * np.pi * 19 * t))
    one = ends((np.sin(2 * np.pi * 1870 * t) + 0.7 * np.sin(2 * np.pi * 2310 * t) + 0.3 * np.sin(2 * np.pi * 4650 * t)) * strikes, 0.01, 0.12)
    return np.concatenate([one, np.zeros(int(0.3 * RATE)), one])


def incoming():
    """A shell on its way down."""
    n = 2.3
    t = seconds(n)
    turn = 2 * np.pi * np.cumsum(1750 - 1050 * (t / n) ** 1.6) / RATE
    grows = 0.12 + 0.88 * (t / n) ** 2
    return ends((np.sin(turn) + 0.3 * np.sin(2 * turn) + 0.7 * noise(n, 600, 3000)) * grows, 0.1, 0.05)


def tuned(key):
    """A tune through the small loudspeaker of an old set, with its crackle."""
    x = tunes.play(key)
    x = x / np.abs(x).max()
    x = sosfilt(butter(2, (260, 3600), "bandpass", fs=RATE, output="sos"), np.tanh(1.7 * x))
    r = np.random.default_rng(len(key))
    pops = np.zeros(len(x))
    pops[r.integers(0, len(x), len(x) // RATE * 5)] = r.uniform(-0.5, 0.5, len(x) // RATE * 5)
    hiss = noise(len(x) / RATE + 0.01, 700, 3500, 5)[: len(x)]
    return ends(x + 0.03 * hiss + 0.5 * sosfilt(butter(1, 3000, fs=RATE, output="sos"), pops), 0.3, 0.4)


def harmonica(key):
    x = tunes.play(key, tunes.alone(key))
    x = sosfilt(butter(2, (220, 5200), "bandpass", fs=RATE, output="sos"), np.tanh(1.2 * x / np.abs(x).max()))
    return ends(x + 0.012 * noise(len(x) / RATE + 0.01, 900, 4000, 8)[: len(x)], 0.02, 0.3)


def crack(k):
    """A bullet faster than sound goes past: a dry snap, then the air closing behind it."""
    n = 0.42
    t = seconds(n)
    snap = noise(n, 1400, 9000, 20 + k) * np.exp(-t * 210)
    snap[: int(0.0006 * RATE)] += np.sign(0.5 - k % 2) * 6
    whip = noise(n, 500, 3200, 40 + k) * np.exp(-t * (17 + 3 * k)) * (1 - np.exp(-t * 160))
    fall = np.sin(2 * np.pi * np.cumsum(1500 * np.exp(-t * (6 + k)) + 260) / RATE) * np.exp(-t * 20)
    return ends(3.2 * snap + 0.5 * whip + 0.16 * fall, 0.0004, 0.06)


def far_blast():
    """A shell that bursts a long way off: no edge to it, only the roll."""
    n = 2.6
    t = seconds(n)
    roll = noise(n, 28, 190, 61) * (1 - np.exp(-t * 26)) * np.exp(-t * 1.9)
    echo = noise(n, 40, 320, 62) * np.exp(-((t - 0.75) ** 2) / 0.12) * 0.35
    return ends(roll + echo, 0.01, 0.5)


def ears():
    """What ears hear after a blast near by."""
    n = 4.2
    t = seconds(n)
    tone = np.sin(2 * np.pi * 4150 * t) + 0.45 * np.sin(2 * np.pi * 5230 * t) + 0.3 * np.sin(2 * np.pi * 4171 * t)
    return ends(tone * np.exp(-t * 0.9), 0.02, 0.9)


SOUNDS = {
    "blast/far": (0.8, far_blast), "blast/ring": (0.3, ears),
    **{f"gun/crack_{k}": (0.85, lambda k=k: crack(k)) for k in range(3)},
    "radio/morse": (0.4, lambda: morse("- .-.. --")), "radio/ring": (0.6, ring), "radio/incoming": (0.8, incoming),
} | {f"radio/{k}": (0.6, lambda k=k: tuned(k)) for k in tunes.TUNES} | {f"harmonica/{k}": (0.5, lambda k=k: harmonica(k)) for k in tunes.HARMONICA} | {"base/siren": (0.7, siren), "base/bell": (0.8, bell), "kit/whistle": (0.6, whistle), "kit/canopy": (0.7, canopy)}


def write(folder):
    """Makes them all, unless they are there already from these same files."""
    here = Path(__file__).parent
    made_by = hashlib.sha256(b"".join((here / n).read_bytes() for n in ("synth.py", "tunes.py", "sounds.py"))).hexdigest()
    stamp = here.parent / "target/baked/synth.txt"
    if stamp.exists() and stamp.read_text() == made_by and all((folder / f"{name}.ogg").exists() for name in SOUNDS):
        return
    for name, (peak, make) in SOUNDS.items():
        save(folder / f"{name}.ogg", make(), peak)
    stamp.parent.mkdir(parents=True, exist_ok=True)
    stamp.write_text(made_by)
