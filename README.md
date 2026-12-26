# Trenchline

A WW1 and WW2 weapons mod for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1.

**Status:** early setup. The mod loads and greets players. There are no weapons yet.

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

## Licence

[MIT](LICENSE). Not affiliated with Mojang, Microsoft or the Horizon project.
