"""The guns' sounds, cut from the recordings of real rifles in tools/recordings."""

import subprocess
from pathlib import Path

import imageio_ffmpeg
import numpy as np
from scipy.signal import butter, sosfilt

RATE = 44100
RECORDINGS = Path(__file__).parent / "recordings"

# A sound is its loudest peak and its pieces: when each starts, the recording it is from, the
# seconds cut from it and how loud it is against the others. The times follow src/engine/anim.rs.
# With more than one version of a sound, the game picks one each time.
MOSIN_OPEN = [
    [(0.00, "mosin_bolt", 1.895, 2.10, 0.8), (0.13, "mosin_bolt", 2.205, 2.50, 1.0)],
    [(0.00, "mosin_bolt", 0.115, 0.34, 0.8), (0.13, "mosin_bolt", 0.395, 0.70, 1.0)],
]
MOSIN_CLOSE = [
    [(0.00, "mosin_bolt", 2.495, 2.75, 0.8), (0.18, "mosin_bolt", 2.840, 3.08, 1.0)],
    [(0.00, "mosin_bolt", 0.810, 1.08, 0.8), (0.18, "mosin_bolt", 1.150, 1.52, 1.0)],
]


def later(pieces, seconds):
    return [(at + seconds, *rest) for at, *rest in pieces]


PING = "ping"  # not a recording: `ring` makes it
DRY_FIRE = (0.45, [[(0.0, "mosin_single", 25.465, 25.60, 1.0)]])
CLIP = [
    [
        (0.38, "mosin_clip", 13.825, 14.10, 0.8),  # set on the charger bridge
        (0.50, "k98_reload", 5.060, 5.62, 0.7),  # the rounds go down
        (0.92, "mosin_clip", 16.280, 16.50, 1.0),
    ]
]
ROUND = [
    [(0.24, "mosin_single", 13.205, 13.42, 1.0)],
    [(0.24, "mosin_single", 16.400, 16.62, 1.0)],
]
# A magazine out and a new one in, then the slide let go. No free recording of these guns was at
# hand, so they are made of the rifles' clicks.
MAGAZINE = [[(0.10, "mosin_single", 13.205, 13.42, 0.6), (0.72, "mosin_clip", 16.280, 16.50, 1.0)]]
SLIDE = [[(0.05, "mosin_bolt", 0.810, 1.08, 0.7), (0.18, "mosin_bolt", 1.150, 1.52, 1.0)]]
CLICK = [[(0.05, "mosin_clip", 13.825, 14.10, 1.0)]]

# Each family of sounds: its loudest peak, its versions and how a shot is changed (`shape`).
SHOT = [[(0.0, "lee_enfield_shot", 0.0, 1.6, 1.0)]]
SOUNDS = {
    "fire_rifle": (0.95, SHOT),
    # The other guns' shots are the rifle's: higher or lower, and shorter for a lesser charge.
    "fire_pistol": (0.85, SHOT, {"speed": 1.35, "fade": 0.10, "low": 180}),
    "fire_smg": (0.80, SHOT, {"speed": 1.28, "fade": 0.06, "low": 160}),
    "fire_mg": (0.90, SHOT, {"speed": 1.08, "fade": 0.09, "low": 90}),
    "fire_shotgun": (0.98, SHOT, {"speed": 0.78, "fade": 0.30, "low": 40}),
    "fire_cannon": (1.0, SHOT, {"speed": 0.46, "fade": 0.55, "low": 28, "high": 5000}),
    "fire_mortar": (0.9, SHOT, {"speed": 0.62, "fade": 0.14, "low": 45, "high": 1600}),
    "fire_quiet": (0.55, SHOT, {"speed": 1.5, "fade": 0.05, "low": 250, "high": 1800}),
    "bolt_bolt_open": (0.6, MOSIN_OPEN),
    "bolt_bolt_close": (0.6, MOSIN_CLOSE),
    # What others hear after a shot: the whole action
    "bolt_bolt": (0.6, [o + later(c, 0.30) for o, c in zip(MOSIN_OPEN, MOSIN_CLOSE)]),
    "bolt_clip": (0.6, CLIP),
    "bolt_round": (0.5, ROUND),
    "slide_bolt_open": (0.4, CLICK),
    "slide_bolt_close": (0.55, SLIDE),
    "slide_bolt": (0.4, CLICK),
    "slide_clip": (0.55, MAGAZINE),
    "slide_round": (0.5, ROUND),
    "revolver_bolt_open": (0.45, CLICK),
    "revolver_bolt_close": (0.5, CLICK),
    "revolver_bolt": (0.4, CLICK),
    "revolver_clip": (0.5, MAGAZINE),
    "revolver_round": (0.5, ROUND),
    "ping": (0.5, [[(0.0, "mosin_single", 13.205, 13.42, 0.25), (0.02, PING, 0.0, 0.7, 1.0)]]),
}


def files(name):
    """The files of a family, below assets/trenchline/sounds, without their ending."""
    versions = SOUNDS[name][1]
    return [f"gun/{name}{n + 1 if len(versions) > 1 else ''}" for n in range(len(versions))]


def shape(x, speed=1.0, fade=None, low=None, high=None):
    """Plays a shot faster or slower, cuts its tail and leaves out what is below `low` or above `high`."""
    x = np.interp(np.arange(0, len(x) - 1, speed), np.arange(len(x)), x)
    if low:
        x = sosfilt(butter(2, low, "highpass", fs=RATE, output="sos"), x)
    if high:
        x = sosfilt(butter(3, high, "lowpass", fs=RATE, output="sos"), x)
    if fade:
        after = np.arange(len(x)) / RATE - np.abs(x).argmax() / RATE - 0.02
        x = x * np.exp(-np.clip(after, 0, None) / fade)
        loud = np.flatnonzero(np.abs(x) > 0.001 * np.abs(x).max())
        x = x[: loud[-1] + 1]
    return x


def ffmpeg(*args, data=None):
    command = [imageio_ffmpeg.get_ffmpeg_exe(), "-y", "-loglevel", "error", *args]
    return subprocess.run(command, input=data, stdout=subprocess.PIPE, check=True).stdout


def ring():
    """A thin steel clip that springs into the air: a few high notes that die away."""
    t = np.arange(int(0.75 * RATE)) / RATE
    notes = ((3150, 1.0, 9), (4270, 0.55, 12), (6890, 0.40, 18), (9400, 0.18, 26))
    return sum(loud * np.sin(2 * np.pi * hz * t) * np.exp(-t * fade) for hz, loud, fade in notes)


def load(name, known={}):
    if name == PING:
        return ring()
    if name not in known:
        out = ffmpeg("-i", str(RECORDINGS / f"{name}.ogg"), "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-")
        # Below this there is only the rumble of the room.
        known[name] = sosfilt(butter(2, 70, "highpass", fs=RATE, output="sos"), np.frombuffer(out, "<f4"))
    return known[name]


def cut(name, start, end):
    """A piece with its peak at 1 and its ends faded, so they do not click."""
    x = load(name)[int(start * RATE) : int(end * RATE)].copy()
    x /= np.abs(x).max()
    rise, fall = int(0.002 * RATE), min(len(x) // 2, int(0.06 * RATE))
    x[:rise] *= np.linspace(0, 1, rise)
    x[-fall:] *= np.linspace(1, 0, fall) ** 2
    return x


def join(pieces):
    cuts = [(int(at * RATE), cut(name, start, end) * gain) for at, name, start, end, gain in pieces]
    out = np.zeros(max(at + len(x) for at, x in cuts))
    for at, x in cuts:
        out[at : at + len(x)] += x
    return out


def save(path, x, peak):
    x = x / np.abs(x).max() * peak
    path.parent.mkdir(parents=True, exist_ok=True)
    # One channel: Minecraft only places mono sounds in the world. bitexact keeps reruns identical.
    ffmpeg(
        *["-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-c:a", "libvorbis", "-q:a", "6"],
        *["-serial_offset", "1", "-fflags", "+bitexact", "-flags:a", "+bitexact", str(path)],
        data=(x * 32767).astype("<i2").tobytes(),
    )


def write(folder):
    """Writes every sound below `folder`, the mod's sounds folder."""
    peak, versions = DRY_FIRE
    save(folder / "gun/dry_fire.ogg", join(versions[0]), peak)
    for name, (peak, versions, *change) in SOUNDS.items():
        for path, pieces in zip(files(name), versions):
            save(folder / f"{path}.ogg", shape(join(pieces), **(change[0] if change else {})), peak)
