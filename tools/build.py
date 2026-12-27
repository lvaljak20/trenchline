"""Builds the mod and makes sure the code in it is this folder's.

`cargo horizon-mod build` without `--wasm` packs whatever mod.wasm is lying about, however old.

    python tools/build.py
"""

import json
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PACKED = ROOT / "target/horizon-mod/trenchline.hmod"


def main():
    if subprocess.run(["cargo", "horizon-mod", "build", "--wasm"], cwd=ROOT).returncode:
        sys.exit("The build failed.")
    wasm = zipfile.ZipFile(PACKED).read("mod.wasm")
    newest = max(p.stat().st_mtime for p in (ROOT / "src").rglob("*") if p.is_file())
    if (ROOT / "mod.wasm").stat().st_mtime < newest or wasm != (ROOT / "mod.wasm").read_bytes():
        sys.exit("The mod holds old code.")
    models = (ROOT / "assets/trenchline/models/item").glob("*.json")
    loaders = {m["loader"] for m in map(json.loads, (p.read_text("utf8") for p in models)) if "loader" in m}
    weapons = [json.loads(p.read_text("utf8")) for p in (ROOT / "weapons").glob("*.json")]
    guns = [w["id"] for w in weapons if "magazine" in w]
    missing = [name for name in [*loaders, *guns] if name.encode() not in wasm]
    if missing or not guns:
        sys.exit(f"The code does not know {missing or 'any gun'}.")
    print(f"{PACKED}: its code is new and knows all {len(guns)} guns.")


if __name__ == "__main__":
    main()
