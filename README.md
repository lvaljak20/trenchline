# Trenchline

A WW1 and WW2 weapons mod for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1.

**Status:** playable and still growing. 94 guns, attachments, grenades, gas, mines, artillery, mounted guns, rocket launchers, uniforms and trench blocks work. The [latest release](https://github.com/lvaljak20/trenchline/releases/latest) can be older than what is described here.

![The guns of the First World War](docs/guns.png)

![The guns of the Second World War](docs/guns_ww2.png)

![The rare guns](docs/guns_rare.png)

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

Ninety-four guns of both world wars, all made from vanilla materials:

| Country | First World War | Second World War |
|---|---|---|
| Britain | Lee-Enfield, P14 Enfield, Webley Mk VI, Lewis | Lee-Enfield No. 4, Enfield No. 2, Hi-Power, Sten Mk II, Bren, PIAT, Boys, Welrod, De Lisle |
| Germany | Gewehr 98, Karabiner 98a, Luger P08, Artillery Luger, Mauser C96, MP 18, MG 08/15, Tankgewehr M1918 | Karabiner 98k, Gewehr 43, Walther P38, MP 40, StG 44, FG 42, MG 42, Panzerfaust |
| Russia / USSR | Mosin-Nagant M1891, Winchester M1895, Nagant M1895, Fedorov Avtomat | Mosin-Nagant M91/30, Tokarev TT-33, PPSh-41, PPS-43, SVT-40, DP-27, PTRD-41 |
| United States | M1903 Springfield, M1917 Enfield, M1911, M1897 trench gun, M1918 BAR | M1 Garand, M1 Carbine, M1912 shotgun, M1A1 Thompson, M3 Grease Gun, M1919A6, M1A1 Bazooka, M2 Flamethrower |
| France | Lebel M1886, Berthier M1907/15, Modèle 1892, RSC M1917, Chauchat | MAS-36, MAS-38, FM 24/29 |
| Italy | Carcano M1891, Beretta M1915, Beretta M1918 | Carcano M91/38, Beretta M1934, Beretta Model 38 |
| Austria-Hungary | Mannlicher M1895, Steyr M1912 | |
| Japan | Arisaka Type 38 | Arisaka Type 99, Nambu Type 14, Type 100, Type 96 |

**Rare guns** come from countries that have nothing else here, or were hardly ever made, and each says where it is from: Madsen (Denmark), Mondragón (Mexico), Huot (Canada), Hellriegel (Austria-Hungary), Villar Perosa and Cei-Rigotti (Italy), Ottoman Mauser, Hanyang 88 and the .45 Shanxi Type 17 (China), Owen (Australia), Charlton (New Zealand), ZB vz. 26 and ZK-383 (Czechoslovakia), Danuvia 43M (Hungary), Orița (Romania), Vis and Błyskawica (Poland), Ljungman (Sweden), Suomi and the 20 mm Lahti L-39 (Finland).

- **Field Manual:** a book in the game, made of a book and an iron nugget at a crafting table. It tells how everything works, with the keys as you have set them, and shows every recipe. Search it by name, and click a picture to see how that thing is made.
- **Anti-tank rifles:** their bullets go through armour and through several enemies in a row. They kick very hard, so crouch or lie down to fire them.
- **Silent guns:** the Welrod and the De Lisle have their silencer built in.
- **Mechanisms like the real ones:** empty cases fly out of the side they really did. The Garand throws out its clip with a ping, the Carcano and Mannlicher drop theirs, pistols and Mausers stay open after the last round, submachine guns wait with the bolt back, the Luger's toggle folds up and the Webley breaks open.
- **Weapon Station:** makes guns, ammunition and attachments, with a tab for each kind of weapon. It is two blocks wide, and the gun you last worked on lies on it.
- **Gunpowder of your own,** in three more blocks. Hoppers can fill and empty them all.
  - **Nitre Bed:** put in any four things that rot, such as plants, leaves, rotten flesh or bone meal, and pour a bucket of water on it or keep water near. It grows 12 saltpetre in a Minecraft day: white crystals that you pick by hand.
  - **Powder Mill:** 3 saltpetre and 1 charcoal make 2 gunpowder, or 4 with 1 sulfur. Turn the crank by hand or give it redstone. Keep fire and bullets away from it, or it blows up.
  - **Shell Press:** makes ammunition in bulk: five times as much for four times the cost. Sneak and use it to choose what hoppers make.
- **Attachment Bench:** hold a gun and use the bench. Not every part fits every gun, and most have a downside.
  - **Sights:** reflector sight, and scopes of 2x, 4x, 5x and 8x.
  - **Muzzle and barrel:** suppressor, flash hider, grenade cup and bayonet.
  - **Magazines:** trench magazine, a drum for the Thompson and StG 44, and a snail drum for the Luger.
  - **Under the barrel:** foregrip, lamp, and a bipod that steadies you when you crouch or lie still.
  - **Stock:** padded butt, cheek rest, and a shoulder stock for pistols.
  - **Finishes:** two woods, bright steel, field grey, and forest, desert and snow camouflage. They change only the looks.
  - **Oddities, all of them real:**
    - The Krummlauf bends the StG 44's barrel by 30 degrees, and its periscope lets you aim round a corner.
    - The Periscope Stock lets you shoot over the trench with your head down.
    - The Vampir scope sees in the dark while you wear its battery (H).
    - The Wire Cutter under the muzzle cuts barbed wire and cobwebs with the bayonet key.
    - There are also the Pritchard bayonet for the Webley, the Cutts Compensator for the Thompson and the Maxim Silencer.
- **Special rounds** for rifle and pistol ammunition. Tracers glow and bounce off hard ground, in the colours each country used: green for Russia, red for Britain and the United States, pale yellow for Germany. Piercing rounds go through a body or a thin wooden wall, and incendiary ones set the target on fire, and sometimes wood too. Piercing and incendiary rounds do a little less damage than ordinary ones.
- **Lying down:** steadier and harder to hit, but you only crawl.
- **Fire selector:** 20 guns that really had one, such as the StG 44, BAR, Thompson and Bren, switch between single shots and automatic. Single shots go straighter.
- **Machine guns overheat** if you hold the trigger too long. Short bursts keep them cool.
- **Near misses:** a bullet that passes close to you cracks. Under heavy fire your view shakes and darkens.
- **Helmet on a stick:** set it on the edge of the trench. When someone shoots at it, those beside it learn from where and how far.
- **Weather:** rain turns bare earth to mud that slows you, so lay duckboards. It also washes gas away and puts burning fuel out sooner. Mist lies over the land on some mornings and nights, and monsters see less far in it too. The wind carries gas and smoke, and your binoculars show where it blows.
- **Wounded friends:** in multiplayer, a player who would die lies wounded for 30 seconds while another player is within 64 blocks. Use morphine or a medkit on them to get them up again.
- **Field hospital:** a Stretcher carries a wounded friend, a villager or a small animal behind you, and time stands still for the wounded on it. An Operating Table gives back full health, and a Medicine Cabinet with bandages in it slowly heals whoever is near. With a Medic's Bag your bandages save the wounded too.

![Guns with attachments and finishes](docs/attachments.png)

- **Grenades:** explosive ones, a sticky bomb, a rifle grenade, a Molotov cocktail, smoke and fire, and tear gas, chlorine, phosgene and mustard gas. Gas sinks into trenches. A gas mask stops it while its filter lasts.
- **Fire:** Molotovs, incendiary shells and flamethrowers set the world alight with real fire. The fuel burns on any ground for a while. Houses, trees and grass go on burning after it, so think before you throw.
- **Flares:** a white flare drifts down slowly and lights the ground, and red and green ones are signals.
- **Night fighting:** muzzle flashes are seen from far away, and monsters come for whoever fired in the dark. A Flash Hider or a silenced gun gives you away less. Searchlights throw a long beam and blind whoever looks into it.
- **Mines and traps:** four kinds of mine, trip wires that set off a grenade, flare or bell, bear traps, spikes, dynamite and satchel charges with a blasting machine, a mine detector and wire cutters.
- **Your own uniform:** there is one uniform, and you decide what it looks like. The Uniforms tab of the Weapon Station has 24 hats, 12 jackets, three kinds of trousers, four kinds of boots and a horse armor.
  - **Colours:** each piece can have any of the 16 dyes, or one of eight cloths such as khaki, field grey or horizon blue, which take no dye. At a crafting table dyes can be mixed, as for leather armor, and a cauldron washes them out.
  - **Your flag** goes on both sleeves: one that you painted and carry, or a ready one.
  - **Ready outfits:** 20 to start from, such as British 1916, Paratrooper or Medic. A figure shows how it looks.
  - Packs, pouches, collars and coat skirts are 3D and move with the body. The cuts differ in looks only.
  - The countries' uniforms from before still work, but are no longer made.
- **Gear:** ammo pouch, backpack, binoculars, periscope, parachute, dog tag and medals go in slots beside the inventory. There are also a whistle, bandage, medkit, morphine, canteen, rations, tea, and clubs, knives and swords.
- **Racks and base blocks:** gun, rifle and pistol racks, helmet and uniform stands, an ammo shelf, field bed, map table, lantern, searchlight, siren, gas bell, firestep, bunker concrete and slit, tank traps, more wire, shooting targets and camouflage nets.
  - **Dry bunkers:** rain and snow stop at the mod's roofs and walls. Horizon itself lets rain fall through the blocks of all mods, so near them Trenchline draws the rain. For the game's own rules it still rains there: a fire under such a roof goes out, for example.
  - **Camouflage nets** lie on what you put them on, hang down the side of a block, wall or fence post, or hang under a ceiling. Use a net on a net to go on with it the way you look: from one post to the next, or down to the ground.
- **Binoculars:** the crosshair has a scale, and turns red with a name and distance on anyone alive. Attack marks what you look at, and a mark on a mob or player goes with them. The wheel changes between enemy, attack here and defend here, and R removes your marks. Your side sees them too.
- **Radio:** carry a field radio to call for artillery, smoke, supplies, a star shell, gas or one heavy shell for bunkers. Pick a marked target from its list or call on where you look. With the radio on you, G calls straight from the binoculars, and sneak with the wheel changes what is called. You can also place telephones, or put down a radio set that plays music.
- **Your own guns by radio:** every artillery gun or mortar you placed or worked answers your radio, and your team's. Put shell crates beside them, look at a target through binoculars, pick an order with sneak and the wheel, and press G. *One round* falls a little off. Correct it with the arrow keys, 5 blocks a press or 1 while sneaking: left, right, add (further away) and drop (nearer). The next round follows at once. When it hits, call *Fire for effect* for three rounds from every gun, or *Creeping barrage* for four that walk forward. *Cease fire* stops them.
  - **See it coming:** a ring with a countdown shows your side where it lands. Whoever is too near is warned, and so is the caller.
- **Fights leave marks:** broken walls fall into heaps of stone, brick or timber rubble that you can climb, hide behind and shovel up. Stone, deepslate and nether bricks around a blast crack. A shell that cuts a tree's trunk brings it down, away from the blast and onto whoever stands there, and leaves a splintered stump. Trees near by lose bark and leaves.
- **Pioneer Hammer:** hold it to see the outline of everything explosions broke within 12 blocks, and hold use on a gap to put the blocks back as they stood. Each one costs the same block, or one rubble of its kind. White lines can be paid with what you carry, red ones cannot. Cracks are mended for free. The world remembers the last 6,000 broken blocks of each dimension. It does not bring back what the land is made of, nor doors, beds and blocks that hold something.
- **Digging Spade:** use it on the ground and it digs a piece of trench, 3 long, 2 wide and 2 deep. Use it on a wall of earth and it digs on, as wide as a trench under the sky and as narrow as a tunnel below ground. White lines show what it will take.
- **Grappling Hook:** catches on the edge of a wall so that you can climb its rope, or is dragged back over the ground to set off trip wires and tear out barbed wire from a safe distance.
- **Close combat:** V strikes with the butt of any gun without a bayonet, which stuns for a moment. Clubs and maces stun too, and knives do far more harm from behind.
- **A pistol in each hand:** put a second pistol in your other hand. They fire in turn and are loaded one after the other, but you cannot aim over their sights.
- **Night raids:** Face Paint hides you from monsters in the dark, and Cloth Overshoes make your steps silent. A Bangalore torpedo is pushed through the wire pipe by pipe, up to 8, and blows a lane into wire and mines.
- **Barrage Balloon:** a winch lets it up on a steel cable that brings down whoever flies into it. It can be shot down in flames.
- **Decoys:** a wooden Dummy Gun that flashes and bangs, and Paradummies that come down on parachutes with crackers. Monsters go to see what the noise is.
- **Spying:** a Listening Set overhears the enemy's radios and telephones. A Code Machine hides what your side says, until the enemy has overheard enough or copies the code from the machine itself. Sides are the game's own teams.
- **Sound ranging:** microphones hear enemy artillery up to 256 blocks away. One tells the direction, two roughly the place, and three mark the gun.
- **Wire Roll:** rolls out up to 8 blocks of barbed wire ahead of you, up and down the ground. One roll holds 64.
- **Bridge Decks:** use one on the edge of a trench and the bridge reaches the other side, up to 12 blocks. Sneak and use it with an empty hand to take it up.
- **Tunnel Props:** a shell above a tunnel brings the earth down on whoever is inside. Props hold it up, 2 blocks to each side. One use sets them from the floor to the roof, up to 4 high. Stone holds by itself.
- **Geophone:** use it to hear who digs or walks below you, up to 40 blocks away.
- **Explosions break blocks,** as much as the weapon can. A grenade moves only loose earth, glass and leaves, a field shell digs a crater and breaks walls, and Big Bertha flattens a house. Sandbags hold much more than wood or stone, and only the heaviest shells break bunker concrete. Chests stay whole. You see a blast far away before you hear it, and one close by shakes you and makes your ears ring.
- **Trench blocks:** sandbags (block, slab and wall), barbed wire, wire and wattle fences, knife rests, trench boards, corrugated iron, duckboards, trench ladders and ammo crates. Wire and knife rests slow and cut whatever walks into them.
- **Paint your own flag:** craft a flag from wool and sticks, and use it in the air to paint it. There are brushes, lines, filling, emblems, mirror, undo, and ready flags of both wars to begin with.
  - It flies to the side or hangs down, in a normal or a big size, on a pole or on a wall. Use one that stands somewhere to paint it again.
- **Trench Stove:** cooks up to four things at once and gives light. It turns a Mess Tin of Stew into Hot Trench Stew. There is hardtack and coffee too.
- **Letters:** use a Field Post once a day for a letter from home with a parcel. Sign a book with a friend's name as its title and use it there to send it to them, with what is in your other hand.
- **Harmonica:** plays four old tunes, and heals everyone near by slowly while it lasts.
- **Rats** come out in dark trenches and eat food that lies about. They run from people, and cats and Rat Traps catch them.
- **Messenger pigeons:** use a pigeon on a Pigeon Loft to give it a home. Let it go with a letter or map in your other hand and it flies there. It can be shot down.
- **Horse armor** in any colour, and a gas mask for horses.
- **Skis:** put them down on snow with the use button and use them again to get on. Forward pushes, looking or left and right steer, back brakes and sneak gets off. A ski pole in each hand makes you faster, downhill is faster still, and you can shoot from them. Hit them to pick them up.
- **Artillery:** 20 guns, mortars and rocket launchers that stand on the ground. The first war has nine, from the French 75 and the Stokes mortar to Big Bertha. The second adds the 8.8 cm Flak 36, Pak 40, 25-pounder, M2A1 howitzer, ZiS-3, Type 92, M2 mortar and Nebelwerfer 41.
  - **Shells:** high explosive, shrapnel, smoke and gas. Armour-piercing ones go through walls and what is behind them, canister is for what is right in front of you, star shells light the night, and leaflets only have something to say.
  - **The Flak 36's** high explosive shells burst beside what flies.
  - **Three giants:** the Bofors fires clips of glowing shells at whatever flies, the Katyusha sends 16 rockets off in one salvo, and the Paris Gun reaches further than anything else.
  - **The Nebelwerfer** fires its six rockets one after another.
  - **The M2 mortar** can be carried on your back, in the backpack's place (H).
  - **Two at a gun:** when someone else holds the gun, use it to become the loader. A shell you load is ready sooner than one the gunner loads. When the gunner leaves, you take over.
  - **Shell Crate:** put it within 2 blocks of a gun, and the gun is loaded from it.
  - Place a gun and use it with an empty hand to take hold of it. Use loads a shell you carry, attack fires, and sneaking lets go. The keys are shown on the screen.
  - **You see where it lands:** a glowing line shows the shell's path, with a ring as wide as the blast.
  - **Aim by map or coordinates:** press M at the gun, then click the map or type X and Z, and the gun lays itself. B changes between a high and a flat arc, and J goes back to aiming by eye.
  - **Field Radar:** finds enemies under the open sky up to 160 blocks away. Guns within 64 blocks list them as targets. Use the radar to see its screen.
  - **Mark targets:** look through binoculars and press attack to mark what you see. The guns aim at where a marked mob is now.
- **Mounted machine guns:** the Vickers, MG 08 and Maxim stand on the ground and fire rifle rounds. They get hot, so let them cool.
- **Flak 38:** an anti-aircraft gun with shells that burst beside what flies.
- **Rocket launchers:** the Bazooka, the PIAT and the Panzerfaust, which is thrown away after its one shot. Raise one to your eye to see where the rocket will burst. Keep clear of the back of a Bazooka or Panzerfaust, because fire comes out there too.
- **Flamethrower:** needs a Fuel Tank on your back, in the backpack's place (H). It throws a stream of burning fuel up to 20 blocks, which sets fire to whatever it lands on.
- **Ghillie suits:** woodland, desert, snow, autumn and jungle. Mobs notice the wearer from less far away.

![Grenades, flares and headgear](docs/gear.png)

![A recipe in the Field Manual](docs/manual.png)

![Uniforms and ghillie suits, front and back](docs/uniforms.png)

![Artillery](docs/artillery.png)

![Binoculars with a marked target, and a barrage on its way](docs/binoculars.png)

![Artillery of the Second World War](docs/artillery_ww2.png)

![Nitre Bed, Powder Mill, Shell Press, Weapon Station and Attachment Bench](docs/stations.png)

![Aiming a gun: the path of its shell, and the map](docs/aiming.png)

![Trench blocks, flags, pigeons and horse armor](docs/field.png)

![A skier with two poles going downhill](docs/skis.png)

The settings are in `config/trenchline-server.toml`:

- `explosions_break_blocks`: whether grenades and shells break blocks. On by default.
- `blocks_that_never_break`: blocks that no explosion of this mod breaks, with commas between them. Chests, barrels, shulker boxes and crates by default.
- `wounded_can_be_saved`: whether players fall wounded before they die. On by default.
- `nitre_bed_per_day`: how much saltpetre a Nitre Bed grows in a Minecraft day. 12 by default.
- `powder_mills_explode`: whether a Powder Mill with powder in it can blow up. On by default.
- `fire_spreads`: whether burning fuel sets buildings and woods on fire. If not, it goes out where it fell. On by default.
- `mist`: whether there is mist on some mornings and nights. On by default.
- `rats`: whether rats come out in dark trenches. On by default.

| Control | Action |
|---|---|
| Attack (left mouse) | Fire. Hold it for the automatic guns. |
| Use, held (right mouse) | Aim down the sights |
| R | Reload. Fire to stop early. |
| V | Thrust with a fitted bayonet, or strike with the butt |
| G | Fire a rifle grenade from a grenade cup |
| N | Change to the next kind of round you carry |
| X | Single shots or automatic, on guns with a lever for it |
| Left Alt | Open or shut the door, gate or trapdoor you look at, also while you aim. It works buttons and levers too. |
| I | Look the gun over |
| Z | Lie down or get up. Jumping gets you up too. |
| C | Stay crouched, or stand up again. |
| H | Open your gear and backpack |
| M, at an artillery gun | Map and coordinates |
| B, at an artillery gun | High or flat arc |
| J, at an artillery gun | Aim by eye again |
| Attack, with a grenade | Hold to cook it, let go to throw. Use instead of attack throws it a short way. |
| Attack, with the flare pistol | Fire a flare, from the other hand first |

## Planned

Vehicles, as a separate mod that works together with Trenchline. Enemy soldiers and battlefields are ideas that are not decided yet. See [PLAN.md](PLAN.md) and the full list in [docs/ARSENAL.md](docs/ARSENAL.md).

## Compatibility

Vehicles from the Motorworks mod take damage from Trenchline's weapons. Rifle bullets bounce off an armoured car, while piercing rounds, anti-tank rifles, rockets, shells and heavy mines get through. Flak bursts when it passes close to any part of a plane. Trenchline works the same without Motorworks.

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

Item files, models, textures, sounds, `src/weapons.rs`, `src/attachments.rs`, `src/recipes.rs`, `src/grenades.rs`, `src/pieces.rs`, `src/tunes.rs` and `src/meshes.bin` are written by a script. After changing a file in `weapons/` or `tools/`, run:

```text
pip install pillow numpy scipy imageio-ffmpeg
python tools/generate.py
```

## Licence

[MIT](LICENSE). The sounds are cut from public domain (CC0) recordings of real rifles, listed in [tools/recordings](tools/recordings/README.md). Not affiliated with Mojang, Microsoft or the Horizon project.
