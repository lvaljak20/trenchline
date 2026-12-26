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


DRY_FIRE = (0.45, [[(0.0, "mosin_single", 25.465, 25.60, 1.0)]])
SOUNDS = {
    "lee_enfield": {
        "fire": (0.95, [[(0.0, "lee_enfield_shot", 0.0, 1.6, 1.0)]]),
        "bolt_open": (0.6, MOSIN_OPEN),
        "bolt_close": (0.6, MOSIN_CLOSE),
        # What others hear after a shot: the whole action
        "bolt": (0.6, [o + later(c, 0.30) for o, c in zip(MOSIN_OPEN, MOSIN_CLOSE)]),
        "clip": (
            0.6,
            [
                [
                    (0.38, "mosin_clip", 13.825, 14.10, 0.8),  # set on the charger bridge
                    (0.50, "k98_reload", 5.060, 5.62, 0.7),  # the rounds go down
                    (0.92, "mosin_clip", 16.280, 16.50, 1.0),
                ]
            ],
        ),
        "round": (
            0.5,
            [
                [(0.24, "mosin_single", 13.205, 13.42, 1.0)],
                [(0.24, "mosin_single", 16.400, 16.62, 1.0)],
            ],
        ),
    }
}


def files(gun, event):
    """The files of an event, below assets/trenchline/sounds, without their ending."""
    versions = SOUNDS[gun][event][1]
    return [f"gun/{gun}/{event}{n + 1 if len(versions) > 1 else ''}" for n in range(len(versions))]


def ffmpeg(*args, data=None):
    command = [imageio_ffmpeg.get_ffmpeg_exe(), "-y", "-loglevel", "error", *args]
    return subprocess.run(command, input=data, stdout=subprocess.PIPE, check=True).stdout


def load(name, known={}):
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
    for gun, events in SOUNDS.items():
        for event, (peak, versions) in events.items():
            for name, pieces in zip(files(gun, event), versions):
                save(folder / f"{name}.ogg", join(pieces), peak)
