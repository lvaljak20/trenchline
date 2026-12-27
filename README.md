# Trenchline

A WW1 and WW2 weapons mod for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1.

**Status:** early setup. The mod loads and greets players. There are no weapons yet.

![The fourteen guns](docs/guns.png)

## What works now

Fourteen guns of the First World War, all made from vanilla materials:

| Country | Guns |
|---|---|
| Britain | Lee-Enfield, Webley Mk VI, Lewis |
| Germany | Gewehr 98, Luger P08, MP 18 |
| Russia | Mosin-Nagant M1891, Nagant M1895 |
| United States | M1903 Springfield, M1911, M1897 trench gun |
| France | Lebel M1886 |
| Italy | Carcano M1891 |
| Austria-Hungary | Mannlicher M1895 |

- **Weapon Station:** makes guns, ammunition and attachments, with a tab for each country.
- **Attachment Bench:** hold a gun and use the bench to fit a reflector sight, a 2x or 5x scope, a bayonet, a trench magazine or a suppressor. Not every part fits every gun.

| Control | Action |
|---|---|
| Attack (left mouse) | Fire. Hold it for the automatic guns. |
| Use, held (right mouse) | Aim down the sights |
| R | Reload. Fire to stop early. |
| V | Thrust with a fitted bayonet |

## Planned

Grenades and gas, helmets and uniforms, the guns of the Second World War, and heavy weapons. See [PLAN.md](PLAN.md) and the full list in [docs/ARSENAL.md](docs/ARSENAL.md).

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

Item files, models, textures, sounds, `src/weapons.rs`, `src/attachments.rs`, `src/recipes.rs` and `src/meshes.bin` are written by a script. After changing a file in `weapons/` or `tools/`, run:

```text
pip install pillow numpy scipy imageio-ffmpeg
python tools/generate.py
```

## Licence

[MIT](LICENSE). The sounds are cut from public domain (CC0) recordings of real rifles, listed in [tools/recordings](tools/recordings/README.md). Not affiliated with Mojang, Microsoft or the Horizon project.
