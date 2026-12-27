"""Sounds made from nothing: no recording of them was needed."""

import numpy as np
from scipy.signal import butter, sosfilt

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


SOUNDS = {"kit/whistle": (0.6, whistle), "kit/canopy": (0.7, canopy)}


def write(folder):
    for name, (peak, make) in SOUNDS.items():
        save(folder / f"{name}.ogg", make(), peak)
