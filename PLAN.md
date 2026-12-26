# Trenchline (working name): project plan

A WW1 and WW2 weapons mod for Horizon (Minecraft 26.4.1). Simple, chunky guns in the spirit of MrCrayfish's Gun Mod, sorted by country, with Flan's-style soldier equipment. Everything is crafted from vanilla materials at a custom station.

## Key decisions

| Topic | Decision | Why |
|---|---|---|
| Platform | Horizon only | Horizon is a Rust rewrite of the game. Fabric, Forge and NeoForge mods do not run on it, so a Java version would be a second codebase. |
| Language | Rust, using Horizon's mod API | It is the only way to add behaviour such as shooting, aiming and reloading. |
| Format | WebAssembly mod | Sandboxed, and players need no compiler. The same source can be built as a native mod if performance requires it. |
| Code and art | All original | MrCrayfish's repo has no clear licence for the mod itself. Flan's README forbids releasing its source without permission. We borrow ideas, not files. |
| Licence | MIT | Accepted by the Horizon mod registry, which also requires public source. |
| Vehicles | Out of scope | Tanks and planes are a project of their own. |

## Gameplay

**Shooting:** hip fire and iron sights, recoil, spread, reloads, bolt action, semi-auto and full-auto. The server decides hits, ammo and damage, so clients cannot fake them.

**Weapon Station:** a block made at a normal crafting table. Its screen has country tabs, a list of items, the cost, and a Craft button.

**Recipes:** vanilla items only (iron, copper, planks, leather, wool, paper, gunpowder, redstone and similar), with no custom ingots or gun parts.

**Ammo:** three shared types, so players do not need one per gun: pistol rounds (also used by submachine guns), rifle rounds (also used by machine guns) and shotgun shells.

## Weapons

| Country | WW1 | WW2 |
|---|---|---|
| Britain | **Webley Mk VI**, **Lee-Enfield SMLE**, Lewis gun | Sten, Lee-Enfield No. 4, Bren |
| Germany | **Luger P08**, **Gewehr 98**, MP 18 | Kar98k, MP 40, StG 44, MG 42 |
| Russia / USSR | **Nagant M1895**, **Mosin-Nagant M1891** | TT-33, PPSh-41, SVT-40, DP-27 |
| USA | M1911, M1903 Springfield, M1897 trench gun | M1 Garand, Thompson, BAR |
| France | Lebel 1886, Chauchat | MAS-36 |
| Italy | Carcano M1891 | Beretta M1934, Beretta Model 38 |
| Japan | Arisaka Type 38 | Type 99, Nambu Type 14, Type 100 |

**Bold** = the six guns in the first release.

### Categories

A gun's category sets its range. Damage is full up to the effective range, then falls evenly until the bullet disappears at the maximum range. One gun can differ from its category in its own file. The numbers are in `weapons/categories.json`.

| Category | Effective range | Maximum range | Damage left at maximum | Examples |
|---|---|---|---|---|
| Shotgun | 10 blocks | 32 blocks | 20% | M1897 |
| Pistol | 16 blocks | 64 blocks | 40% | Webley, Luger, M1911 |
| Submachine Gun | 28 blocks | 80 blocks | 40% | MP 18, Sten, Thompson |
| Assault Rifle | 48 blocks | 128 blocks | 50% | StG 44 |
| Semi-Automatic Rifle | 64 blocks | 160 blocks | 60% | M1 Garand, SVT-40 |
| Machine Gun | 80 blocks | 192 blocks | 60% | Lewis, Bren, MG 42 |
| Bolt-Action Rifle | 96 blocks | 224 blocks | 70% | Lee-Enfield, Gewehr 98, Mosin-Nagant |

## Equipment

- Helmets and uniforms by country (Brodie, Stahlhelm, Adrian, M1, Soviet SSh-40)
- Grenades: Mills bomb, stick grenade, F1, smoke
- Gas mask, medkit, binoculars, parachute
- Attachments: scope and bayonet

## Milestones

Each one ends with something playable.

1. **Setup (done).** Tools, project, GitHub repo and automatic checks. *Done when an empty mod loads in Horizon 26.4.1.*
2. **One complete gun.** The Lee-Enfield: model, aiming, firing, recoil, bolt, reload, sound and damage. *Done when it works in single player and between two players, and we have confirmed WebAssembly is fast enough.*
3. **Weapon Station.** Block, screen, recipes and ammo.
4. **v0.1 release.** The six bold guns, balanced, with a GitHub download.
5. **Automatic weapons and WW2.** Submachine guns, machine guns, semi-auto rifles, then the USA.
6. **Equipment.** Helmets and uniforms first, then grenades, then the other gear.
7. **Remaining countries and attachments,** then submission to the Horizon registry.

## Repository layout

```text
trenchline/
├── horizon-mod.toml      mod id, version, description
├── Cargo.toml            pinned Horizon build
├── src/
│   ├── lib.rs            connects the mod to the game
│   ├── engine/           gun rules with no game code, so they are easy to test
│   ├── server.rs         hits, ammo, reloads
│   ├── client/           aiming, recoil, gun drawing
│   ├── net.rs            messages between client and server
│   └── weapons.rs, models.rs   written by tools/generate.py
├── weapons/              one data file per gun: damage, fire rate, recoil
├── tools/                generates models, textures, sounds and item files
├── assets/  data/        textures, models, sounds, tags
└── .github/workflows/    tests and mod checks on every push
```

Adding a gun should mean one data file, one model and its sounds, with no new code.

## Risks

- **Horizon changes daily.** We pin one build and update on purpose. The move from 26.3 to 26.4.1 broke native mods across the registry.
- **WebAssembly speed is unproven for guns.** The gun mods I checked on Horizon are native. Milestone 2 tests this before we build more content on it.
- **Art and sound are the largest job.** I can generate blocky models from scripts and cut sounds from public domain recordings. Blockbench models by hand would look better and can replace them later.
- **Multiplayer:** the server and every player need the mod. Vanilla Java clients cannot join.

## Setup checklist (milestone 1)

- [x] Install Rust, with the WebAssembly target
- [x] Install `cargo-horizon-mod`
- [x] Install GitHub CLI; you sign in yourself
- [x] Install Minecraft Java 26.4.1 (play it once) and the Horizon launcher
- [x] Create the project and first commit
- [x] Create the GitHub repo and push
- [x] Load the empty mod in the game
