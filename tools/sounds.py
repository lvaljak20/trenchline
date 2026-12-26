"""The guns' sounds, made from noise and sine waves: nothing is recorded or copied."""

import subprocess

import imageio_ffmpeg
import numpy as np
from scipy.signal import butter, sosfilt

RATE = 44100


def seconds(n):
    return np.arange(int(n * RATE)) / RATE


def band(x, lo, hi):
    if lo:
        x = sosfilt(butter(2, lo, "highpass", fs=RATE, output="sos"), x)
    if hi:
        x = sosfilt(butter(2, hi, "lowpass", fs=RATE, output="sos"), x)
    return x


def mix(length, *layers):
    out = np.zeros(int(length * RATE))
    for at, x in layers:
        i = int(at * RATE)
        x = x[: max(0, len(out) - i)]
        out[i : i + len(x)] += x
    return out


def fire(rng):
    t = seconds(1.6)
    noise = lambda: rng.normal(0, 1, len(t))
    crack = band(noise(), 1800, 12000) * np.exp(-t / 0.011) * 1.5
    body = band(noise(), 180, 2600) * np.exp(-t / 0.055) * 2.6
    thump = np.sin(2 * np.pi * (48 * t + 6.0 * (1 - np.exp(-t / 0.03)))) * np.exp(-t / 0.10) * 1.7
    tail = band(noise(), 90, 900) * np.exp(-t / 0.36) * (1 - np.exp(-t / 0.03)) * 1.3
    x = crack + body + thump + tail
    # The shot coming back from the trees
    for delay, gain in ((0.13, 0.20), (0.24, 0.13), (0.41, 0.07)):
        echo = band(x, 120, 1300) * gain
        x[int(delay * RATE) :] += echo[: len(x) - int(delay * RATE)]
    return np.tanh(x * 1.1)


def click(rng, pitch, ring, gain=1.0, length=0.16):
    """Metal on metal: a tap of noise and a few tones that are not in tune with each other."""
    t = seconds(length)
    x = band(rng.normal(0, 1, len(t)), pitch * 0.5, min(pitch * 5, 15000)) * np.exp(-t / 0.004) * 1.2
    for k, g in ((1.0, 0.5), (1.71, 0.35), (2.63, 0.22), (4.1, 0.1)):
        x += np.sin(2 * np.pi * pitch * k * t + rng.uniform(0, 6)) * np.exp(-t / (ring / k)) * g
    return x * gain


def slide(rng, length, rising):
    t = seconds(length)
    u = t / length
    shape = np.sin(np.pi * u) ** 0.7 * (0.5 + 0.5 * (u if rising else 1 - u))
    return band(rng.normal(0, 1, len(t)), 1400, 7000) * shape * 0.20


def bolt_open(rng):
    return mix(
        0.36, (0.0, click(rng, 1250, 0.018, 0.8)), (0.05, slide(rng, 0.13, True)), (0.18, click(rng, 820, 0.030))
    )


def bolt_close(rng):
    return mix(
        0.38,
        (0.0, slide(rng, 0.13, False)),
        (0.13, click(rng, 960, 0.026)),
        (0.22, click(rng, 1500, 0.016, 0.8)),
    )


def clip(rng):
    rounds = [(0.36 + 0.055 * i, click(rng, 1900 + 130 * i, 0.012, 0.55, 0.07)) for i in range(5)]
    return mix(
        1.0,
        (0.10, click(rng, 1450, 0.02, 0.6)),
        (0.33, slide(rng, 0.30, True) * 1.6),
        *rounds,
        (0.68, click(rng, 700, 0.03, 0.8)),
    )


def one_round(rng):
    return mix(0.4, (0.05, slide(rng, 0.10, True)), (0.14, click(rng, 1700, 0.016, 0.8)))


def dry_fire(rng):
    return mix(0.2, (0.0, click(rng, 1650, 0.012, 0.9)), (0.018, click(rng, 900, 0.018, 0.4)))


def bolt(rng):
    """What others hear after a shot: the whole action."""
    return mix(0.95, (0.0, bolt_open(rng)), (0.42, bolt_close(rng)))


def save(path, x, peak):
    x = x / np.abs(x).max() * peak
    fade = min(len(x), int(0.02 * RATE))
    x[-fade:] *= np.linspace(1, 0, fade)
    path.parent.mkdir(parents=True, exist_ok=True)
    # One channel: Minecraft only places mono sounds in the world. bitexact keeps reruns identical.
    subprocess.run(
        [imageio_ffmpeg.get_ffmpeg_exe(), "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "1"]
        + ["-i", "-", "-c:a", "libvorbis", "-q:a", "5", "-serial_offset", "1", "-fflags", "+bitexact"]
        + ["-flags:a", "+bitexact", str(path)],
        input=(x * 32767).astype("<i2").tobytes(),
        check=True,
    )


def write(folder, guns):
    save(folder / "dry_fire.ogg", dry_fire(np.random.default_rng(1)), 0.5)
    for n, gun in enumerate(guns):
        for name, make, peak in (
            ("fire", fire, 0.95),
            ("bolt", bolt, 0.55),
            ("bolt_open", bolt_open, 0.55),
            ("bolt_close", bolt_close, 0.55),
            ("clip", clip, 0.55),
            ("round", one_round, 0.5),
        ):
            save(folder / gun / f"{name}.ogg", make(np.random.default_rng(100 + n)), peak)
