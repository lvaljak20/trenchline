# Trenchline

A WW1 and WW2 weapons mod for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1.

**Status:** early setup. The mod loads and greets players. There are no weapons yet.

## What works now

One gun, the **Lee-Enfield SMLE** (Britain, 1907), with its rifle rounds. Both are in the Trenchline creative tab; recipes come with the Weapon Station.

| Control | Action |
|---|---|
| Attack (left mouse) | Fire. The bolt then works by itself. |
| Use, held (right mouse) | Aim down the sights |
| R | Reload. Clips of five go in while they fit, then single rounds. Fire to stop early. |

The rifle holds 10 rounds. Two body shots or one head shot kill an unarmoured player.

## Planned

- Pistols, rifles and automatic weapons from Britain, Germany, Russia/USSR, the USA, France, Italy and Japan
- A Weapon Station with a tab for each country
- Recipes that use only vanilla materials
- Helmets, uniforms, grenades and other soldier equipment

See [PLAN.md](PLAN.md) for the milestones.

## Compatibility

Trenchline runs only on Horizon. It does not work with Fabric, Forge, NeoForge or the vanilla Java client. In multiplayer, the server and every player need the mod.

## Building

You need [Rust](https://rustup.rs) and Horizon's mod tool:

```text
cargo install --locked --git https://github.com/horizon-rust/horizon --rev <commit> cargo-horizon-mod
cargo horizon-mod check
cargo horizon-mod build --wasm
```

Replace `<commit>` with the `sdk` value in `Cargo.toml`, so the tool matches the Horizon build the mod is made for.

The first command that needs it downloads the pinned Horizon SDK into `.horizon/`. The finished mod is `target/horizon-mod/trenchline.hmod`.

On Windows, keep the project in a short path such as `C:\dev\trenchline`. In a deeply nested folder the build fails with `LNK1104: cannot open file`.

To try it, copy that file into the game folder's `horizon-mods/` and add the line `mod.trenchline:true` to `horizon-mods.txt`.

Item files, models, textures, sounds, `src/weapons.rs` and `src/models.rs` are written by a script. After changing a file in `weapons/` or `tools/`, run:

```text
pip install pillow numpy scipy imageio-ffmpeg
python tools/generate.py
```

## Licence

[MIT](LICENSE). The sounds are cut from public domain (CC0) recordings of real rifles, listed in [tools/recordings](tools/recordings/README.md). Not affiliated with Mojang, Microsoft or the Horizon project.
