# Trenchline

A WW1 and WW2 weapons mod for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1.

**Status:** early setup. The mod loads and greets players. There are no weapons yet.

![The guns of the First World War](docs/guns.png)

![The guns of the Second World War](docs/guns_ww2.png)

## How to install

1. Install Minecraft: Java Edition 26.4.1 with the official launcher and start it once. You need a Microsoft account that owns the game.
2. Download the Horizon launcher from [playhorizon.dev](https://playhorizon.dev). In it, install the newest version, choose **Prepare**, sign in and press **Play** once. Then close the game.
3. Download `trenchline.hmod` from the [latest release](https://github.com/lvaljak20/trenchline/releases/latest).
4. Open the game folder. On Windows, press Win+R and enter `%APPDATA%\horizon`. If you play a separate instance, open its folder inside `instances` there. The right folder is the one with `options.txt` in it.
5. Put `trenchline.hmod` in the `horizon-mods` folder. Make that folder if it is not there.
6. Open `horizon-mods.txt`, beside `options.txt`, and add this line. Make the file if it is not there. Without the line the mod stays off.

   ```
   mod.trenchline:true
   ```
7. Start the game. Trenchline should be in the list under **Mods** on the title screen. In creative, its items have their own tabs. In survival, craft a Weapon Station first.

To play together, everyone needs the same version of Trenchline, and so does the server.

## What works now

Fourteen guns of the First World War, all made from vanilla materials:

| Country | First World War | Second World War |
|---|---|
| Britain | Lee-Enfield, Webley Mk VI, Lewis | Lee-Enfield No. 4, Sten Mk II, Bren |
| Germany | Gewehr 98, Luger P08, MP 18 | Karabiner 98k, Walther P38, MP 40, StG 44, MG 42 |
| Russia / USSR | Mosin-Nagant M1891, Nagant M1895 | Mosin-Nagant M91/30, Tokarev TT-33, PPSh-41, SVT-40, DP-27 |
| United States | M1903 Springfield, M1911, M1897 trench gun | M1 Garand, M1 Carbine, M1A1 Thompson |
| France | Lebel M1886 | |
| Italy | Carcano M1891 | |
| Austria-Hungary | Mannlicher M1895 | |
| Japan | | Arisaka Type 38, Nambu Type 14 |

- **Mechanisms like the real ones:** empty cases fly out of the side they really did. The Garand throws out its clip with a ping, the Carcano and Mannlicher drop theirs, pistols and Mausers stay open after the last round, submachine guns wait with the bolt back, the Luger's toggle folds up and the Webley breaks open.
- **Weapon Station:** makes guns, ammunition and attachments, with a tab for each country.
- **Attachment Bench:** hold a gun and use the bench to fit a reflector sight, a 2x or 5x scope, a bayonet, a trench magazine or a suppressor. Not every part fits every gun.

- **Grenades:** six explosive ones, smoke and fire, and tear gas, chlorine, phosgene and mustard gas. Gas sinks into trenches. A gas mask stops it while its filter lasts.
- **Flares:** a white flare lights the ground, and red and green ones are signals.
- **Uniforms:** soldier, officer and general for each of the seven countries. Packs, pouches, belts, collars and coat skirts are 3D and move with the body. Ranks differ in looks only.
- **Trench blocks:** sandbags (block, slab and wall), barbed wire, wire and wattle fences, knife rests, trench boards, corrugated iron, duckboards, trench ladders and ammo crates. Wire and knife rests slow and cut whatever walks into them.
- **Flags** of the seven countries, and flagpoles to raise them on. Use one flag on another to replace it.
- **Messenger pigeons:** use a pigeon on a Pigeon Loft to give it a home. Let it go with a letter or map in your other hand and it flies there. It can be shot down.
- **Horse armor** for each country, and a gas mask for horses.
- **Skis:** put them down on snow with the use button and use them again to get on. Forward pushes, looking or left and right steer, back brakes and sneak gets off. A ski pole in each hand makes you faster, downhill is faster still, and you can shoot from them. Hit them to pick them up.
- **Artillery:** nine guns and mortars that stand on the ground, from the French 75 and the Stokes mortar to Big Bertha. They fire high explosive, shrapnel, smoke and gas shells.
  - Place a gun and use it with an empty hand to take hold of it. The barrel follows your look.
  - Attack fires, use loads a shell you carry, and sneaking lets go.
  - The line above the hotbar shows the barrel's angle and how far it will shoot.
  - A second player who loads for you makes it faster.
- **Ghillie suits:** woodland, desert, snow, autumn and jungle. Mobs notice the wearer from less far away.

![Grenades, flares and headgear](docs/gear.png)

![Uniforms and ghillie suits, front and back](docs/uniforms.png)

![Artillery](docs/artillery.png)

![Trench blocks, flags, pigeons and horse armor](docs/field.png)

![A skier with two poles going downhill](docs/skis.png)

Grenades do not break blocks. To change that, set `explosions_break_blocks = true` in `config/trenchline-server.toml`.

| Control | Action |
|---|---|
| Attack (left mouse) | Fire. Hold it for the automatic guns. |
| Use, held (right mouse) | Aim down the sights |
| R | Reload. Fire to stop early. |
| V | Thrust with a fitted bayonet |
| Attack, with a grenade | Hold to cook it, let go to throw. Use instead of attack throws it a short way. |
| Attack, with the flare pistol | Fire a flare, from the other hand first |

## Planned

The guns of the Second World War, and heavy weapons. See [PLAN.md](PLAN.md) and the full list in [docs/ARSENAL.md](docs/ARSENAL.md).

## Compatibility

Trenchline runs only on Horizon. It does not work with Fabric, Forge, NeoForge or the vanilla Java client. In multiplayer, the server and every player need the mod.

## Building

You need [Rust](https://rustup.rs) and Horizon's mod tool:

```text
cargo install --locked --git https://github.com/horizon-rust/horizon --rev <commit> cargo-horizon-mod
cargo horizon-mod check
python tools/build.py
```

Replace `<commit>` with the `sdk` value in `Cargo.toml`, so the tool matches the Horizon build the mod is made for.

The first command that needs it downloads the pinned Horizon SDK into `.horizon/`. The finished mod is `target/horizon-mod/trenchline.hmod`.

On Windows, keep the project in a short path such as `C:\dev\trenchline`. In a deeply nested folder the build fails with `LNK1104: cannot open file`.

To try it, copy that file into the game folder's `horizon-mods/` and add the line `mod.trenchline:true` to `horizon-mods.txt`.

Item files, models, textures, sounds, `src/weapons.rs`, `src/attachments.rs`, `src/recipes.rs`, `src/grenades.rs` and `src/meshes.bin` are written by a script. After changing a file in `weapons/` or `tools/`, run:

```text
pip install pillow numpy scipy imageio-ffmpeg
python tools/generate.py
```

## Licence

[MIT](LICENSE). The sounds are cut from public domain (CC0) recordings of real rifles, listed in [tools/recordings](tools/recordings/README.md). Not affiliated with Mojang, Microsoft or the Horizon project.
