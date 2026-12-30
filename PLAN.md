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
| Vehicles | A separate mod, later | Tanks and planes are a project of their own. They will be an addon that works together with Trenchline. |

## Gameplay

**Shooting:** hip fire and iron sights, recoil, spread, reloads, bolt action, semi-auto and full-auto. The server decides hits, ammo and damage, so clients cannot fake them.

**Weapon Station:** a block made at a normal crafting table. Its screen has faction tabs, a list of items, the cost, and a Craft button.

**Recipes:** vanilla items only (iron, copper, planks, leather, wool, paper, gunpowder, redstone and similar), with no custom ingots or gun parts.

**Ammo:** three shared types, so players do not need one per gun: pistol rounds (also used by submachine guns), rifle rounds (also used by machine guns) and shotgun shells. Rockets and flare cartridges come with the weapons that use them.

## Weapons

94 guns of both wars. The station has a tab for each kind of weapon, and each gun says where it is from. The full list, with attachments, grenades, gas, flares and uniforms, is in [docs/ARSENAL.md](docs/ARSENAL.md).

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
| Bolt-Action and Lever-Action Rifle | 96 blocks | 224 blocks | 70% | Lee-Enfield, Gewehr 98, Winchester M1895 |
| Anti-Tank Rifle | 120 blocks | 256 blocks | 80% | Boys, PTRD-41, Lahti L-39 |

## Attachments and equipment

- Seven attachment slots: sight, muzzle, barrel, magazine, under the barrel, stock and finish. Real parts of the period, on any gun they fit, each with a downside. Fitted at an Attachment Bench.
- Sniper scopes fill the screen, as the vanilla spyglass does. A picture inside the lens needs a native mod.
- Grenades, gas and masks, flares, helmets and uniforms. Whether explosions break blocks is a server setting, on by default since 28 December 2026.

## Milestones

Each one ends with something playable.

1. **Setup (done).** Tools, project, GitHub repo and automatic checks. *Done when an empty mod loads in Horizon 26.4.1.*
2. **One complete gun.** The Lee-Enfield: model, aiming, firing, recoil, bolt, reload, sound and damage. *Done when it works in single player and between two players, and we have confirmed WebAssembly is fast enough.*
3. **Weapon Station (built, being tested).** Block, screen, recipes and ammunition.
4. **Attachments on the Lee-Enfield (built, being tested).** Reflector sight, 2x and 5x scopes, bayonet, trench magazine, suppressor and the Attachment Bench.
5. **WW1 Core guns and v0.1 (built, being tested).** The other 13, balanced, with a GitHub download.
6. **Grenades, gas and flares (built, not tested in the game).** Still to come: sticky bombs, rifle grenades, mines, dynamite, and spotting and trip flares.
7. **WW1 helmets and uniforms (built, not tested in the game).** Soldier, officer and general for seven countries, and ghillie suits for five kinds of terrain, with raised 3D parts.
8. **Trench life (built, not tested in the game).** Trench blocks, flags, messenger pigeons, horse armour, and skis that are placed on the snow and ridden.
9. **Artillery (built, not tested in the game).** Five field and mountain guns, an infantry gun, two mortars and a siege howitzer, with ten shells.
10. **WW2 Core guns (built, being tested).** 18 guns, with Japan as a new country and the ping of the Garand's clip.
11. **Mines and traps (built, tested by script in the game, not yet by a player).** Anti-personnel, jumping and heavy mines, trip wire, dynamite and satchel charges, sticky bomb, Molotov, rifle grenades, bear trap, spikes, gas mine, mine detector and wire cutters.
12. **WW2 uniforms (built, tested by script in the game, not yet by a player).** Soldier, officer and general for seven countries, with paratrooper, tank crew, medic and winter versions, and flags.
13. **Accessories (built, tested by script in the game, not yet by a player).** Ammo pouches, backpack, binoculars, periscope, whistle, bandage, medkit, morphine, melee weapons, parachute, canteen, rations, tea, medals and dog tags.
14. **Racks and base blocks (built, tested by script in the game, not yet by a player).** Weapon racks, uniform stand, ammo shelf, refilling ammo crate, camouflage net, field bed, map table, lantern, searchlight, siren, gas bell, firestep, bunker slit, tank traps, more wire and shooting targets.
15. **Radio (built, tested by script in the game, not yet by a player).** Backpack radio, field telephone, calls for artillery, smoke and supplies, and a music set.
16. **Better guns (built, tested by script in the game, not yet by a player).** Inspecting, new attachments, special rounds, finishes, near misses, hit marker, prone and overheating.
17. **Heavy weapons (built, tested by script in the game, not yet by a player).** Vickers, MG 08 and Maxim on their mounts, the Flak 38, the Bazooka, PIAT and Panzerfaust, and a flamethrower with a tank on the back. Artillery now shows where its shells land, and is aimed by map, coordinates, radar or marked targets.
18. **The rest of the guns (built, tested by script in the game, not yet by a player).** 58 more, among them 20 rare guns, four anti-tank rifles and two silent guns, and seven odd but real attachments.
19. **Extras (built, partly tested).** Suppression, helmet on a stick, mud, wind, and saving a wounded friend. Saving needs a test with two players.
20. **Gunpowder and more artillery (built, tested by script in the game, not yet by a player).** Nitre Bed, Powder Mill and Shell Press, new models for the two benches, eight WW2 guns, four new shells, a second player as loader, and a shell crate. Maybe later: Bofors, Paris Gun, Katyusha and a barrage.
21. **Blasts, marks and calls (built, tested by script in the game, not yet by a player).** Craters by the strength of the weapon, protected blocks, better blasts, a crosshair and marks for binoculars, calls on marks, rings and warnings for what comes, and star, gas and heavy shells by radio.
22. **Your own flag and uniform (built, tested by script in the game, not yet by a player).** A flag editor, a uniform of any cut and colour with your flag on its sleeves, one horse armor to dye, station tabs by kind of weapon, and fixes: crouch key, taking guns off a rack, the Flak's seat, how others see a pistol held, an open Nitre Bed that takes anything that rots, and camouflage nets that hang on posts and walls.
23. **Marks of battle (built, tested by a player).** Rubble of broken walls, cracked bricks, trees that shells bring down, and a Pioneer Hammer that rebuilds what explosions broke.
24. **Guns that answer the radio (built, tested by script in the game, not yet by a player).** Placed guns turn, load from their crates and fire when an observer calls; the first round misses, the arrow keys correct it, and all of them fire together or creep forward.
25. **Engineers (built, tested by script in the game, not yet by a player).** A spade that digs a piece of trench or tunnel, wire off a roll, bridges over trenches, props against earth that shells bring down, and a Geophone that hears digging.
26. **Night, fire and weather (built, tested by script in the game, not yet by a player).** Tracers that glow in each country's colour and bounce, real fire from flamethrowers, Molotovs and incendiary shells, muzzle flashes that give you away, glowing flares, a searchlight that blinds, and mist.
27. **Fire selector, giants, field hospital and trench life (built, tested by script in the game, not yet by a player).** Single shots or automatic on 20 guns; the Bofors, Katyusha and Paris Gun; stretcher, operating table, medicine cabinet and Medic's Bag; stove, letters, harmonica and rats; and a key that opens doors while aiming.
28. **Vehicles,** as a separate mod that works together with Trenchline. Not started.
29. **Submission to the Horizon registry.**

### Ideas, not decided

1. **Enemy soldiers.** Patrols from the seven countries in our uniforms, with cover, rifles and grenades. An officer leads them; without the officer they fall apart.
2. **Trenches in the world.** Old battlefields with dugouts, craters, wire and loot, some still held.
3. **Capture the flag post.** Raise your country's flag to claim an area and hold it against waves or players. Builds on the flags.
4. **Christmas truce.** On 25 December enemy soldiers throw snowballs. Needs the enemy soldiers.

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
│   └── weapons.rs, attachments.rs, recipes.rs, grenades.rs, meshes.bin   written by tools/generate.py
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
