"""The Field Manual: what is on its pages. generate.py writes it to src/pages.rs and the language file.

A page has a name, the things pictured on it, and lines of text. `{reload}` in a line is the key that the
reader has set for that. A line that is a pair begins with a key: ("reload", "Load the gun.").
"""

import json
import re

MOD = "trenchline"
OURS = {"reload", "stab", "lob", "load", "look", "select", "door", "lie", "crouch", "gear", "map", "arc", "by_eye"}
GAME = {"attack", "use", "sneak", "sprint", "jump"}

CHAPTERS = [
    ("start", "Getting started", "field_manual", [
        ("welcome", "Welcome", ["lee_enfield", "sandbags", "stokes_mortar"], [
            "Trenchline brings the weapons, the trenches and the life of both world wars. All of it is made from what the normal game has.",
            "The pictures on the left edge are the chapters. The last one, Recipes, shows how everything is made.",
            "Click any picture on a page to see how that thing is made.",
        ]),
        ("first_gun", "Your first gun", ["weapon_station", "lee_enfield", "rifle_round"], [
            "1. Make a Weapon Station at a crafting table and put it down. It needs two blocks of room.",
            "2. Use it, pick a tab and a gun, and press Craft.",
            "3. Make rounds for it in the tab Ammunition. The gun's page under Recipes says which it takes.",
            "4. Hold the gun and press {reload} to load it.",
            "5. Hold {use} to aim and press {attack} to fire.",
        ]),
        ("next", "What to make next", ["attachment_bench", "nitre_bed", "bandage", "digging_spade", "field_radio"], [
            "Attachment Bench: sights, bayonets and more for your gun.",
            "Nitre Bed and Powder Mill: gunpowder without creepers.",
            "Bandages, before you need them.",
            "Digging Spade and sandbags: a trench of your own in minutes.",
            "Field Radio and Binoculars: let the guns behind you do the work.",
        ]),
        ("book", "How to use this book", ["field_manual"], [
            "Click a line on the left page to read it on the right. Turn the mouse wheel over a page that is longer than it looks.",
            "In Recipes, click the search line and type a name. A click on an ingredient shows how that is made, and Back returns.",
            "The book opens where you closed it.",
        ]),
    ]),
    ("guns", "Guns", "lee_enfield", [
        ("firing", "Firing and aiming", ["lee_enfield", "m1911"], [
            ("attack", "Fire. Hold it for automatic guns."),
            ("use", "Hold to aim over the sights."),
            ("reload", "Load. Fire to stop early."),
            ("select", "Single shots or automatic, on guns with a lever for it."),
            ("look", "Look the gun over."),
            "Aimed shots go much straighter than shots from the hip. Crouching steadies you, and lying down steadies you most.",
        ]),
        ("choosing", "Which gun for what", ["springfield_1903", "thompson", "m1897", "mg_42"], [
            "Rifles hit hard and far. Bolt-action ones are slow, self-loading ones are quicker.",
            "Submachine guns are for the trench itself: fast, but weak far away.",
            "Shotguns clear a corner.",
            "Machine guns hold a field. Fire short bursts, or they overheat.",
            "Pistols are drawn quickly and are cheap. You can hold one in each hand.",
            "Hover over a gun to read its damage, range and magazine.",
        ]),
        ("melee", "Close combat", ["trench_club", "trench_mace", "trench_knife", "commando_dagger", "kukri"], [
            ("stab", "Strike with the butt of the gun, or thrust with its bayonet. A butt does less harm, but stuns."),
            "Clubs are slow. Whoever takes a good blow of one can hardly move for a moment.",
            "Knives are quick. A stab in the back does far more, most of all with the Commando Dagger.",
        ]),
        ("pair", "A pistol in each hand", ["m1911", "luger_p08", "webley_mk6"], [
            "Hold one pistol and put another in your other hand. They need not be the same.",
            ("attack", "Fire them in turn, twice as fast."),
            ("reload", "Load one after the other."),
            "You cannot aim over the sights of two pistols, so get close.",
        ]),
        ("rounds", "Special rounds", ["rifle_round_tracer", "rifle_round_piercing", "rifle_round_incendiary"], [
            ("load", "Change to the next kind of round you carry."),
            "Tracers glow, so you see where you hit. They bounce off hard ground.",
            "Piercing rounds go through a body or a thin wooden wall.",
            "Incendiary rounds set the target on fire, and sometimes wood too.",
        ]),
        ("heavy", "Heavy weapons", ["boys", "bazooka", "panzerfaust", "flamethrower", "fuel_tank"], [
            "Anti-tank rifles shoot through armour and several enemies. Crouch or lie down first: they kick.",
            "Rocket launchers show where the rocket will burst while you aim. Nobody should stand behind you.",
            "The Panzerfaust is thrown away after its one shot.",
            "The Flamethrower needs a Fuel Tank on your back: press {gear} and put it in the backpack's place. It sets the world on fire, so mind your own house.",
        ]),
        ("mounted", "Guns on a mount", ["vickers", "mg_08", "maxim_1910", "flak_38"], [
            "Place one, then use it with an empty hand to take hold of it. {sneak} lets go.",
            "The Vickers, MG 08 and Maxim fire rifle rounds. The Flak 38 is for whatever flies.",
            "Watch the heat, and let the barrel cool.",
        ]),
        ("quiet", "Quiet and dark", ["welrod", "de_lisle", "suppressor", "flash_hider", "vampir_scope", "night_battery"], [
            "At night a muzzle flash is seen from far away, and monsters come for whoever fired. A Suppressor or Flash Hider helps.",
            "The Welrod and the De Lisle are silent as they are.",
            "The Vampir scope fits the StG 44 and sees in the dark while you wear its battery: press {gear}.",
        ]),
    ]),
    ("attachments", "Attachments", "rifle_scope", [
        ("bench", "Attachment Bench", ["attachment_bench"], [
            "Hold a gun and use the bench. It lists only what fits that gun, with what each part changes: green is better, red is worse.",
            "Make the parts at the Weapon Station first, and carry them.",
        ]),
        ("sights", "Sights", ["reflector_sight", "trench_scope", "rifle_scope", "sniper_scope", "long_scope"], [
            "The Reflector Sight is quick, for near fights. Scopes go from 2x to 8x: the stronger, the slower to raise.",
        ]),
        ("barrel", "Barrel and bayonet", ["bayonet", "suppressor", "flash_hider", "grenade_cup", "wire_cutter"], [
            ("stab", "Thrust with the bayonet. Harder at a sprint. With a Wire Cutter it cuts wire. Without a bayonet you strike with the butt."),
            ("lob", "Fire a rifle grenade from a Grenade Cup."),
        ]),
        ("grip", "Grip, stock and magazine", ["foregrip", "bipod", "shoulder_stock", "cheek_rest", "drum_magazine", "trench_magazine"], [
            "A Bipod helps while you crouch or lie still. A Shoulder Stock makes a small carbine of a pistol.",
            "Bigger magazines hold more, but take longer to load.",
        ]),
        ("oddities", "Oddities", ["krummlauf", "periscope_stock", "pritchard_bayonet", "maxim_silencer"], [
            "All of these were real. The Krummlauf shoots round a corner, and the Periscope Stock over the trench with your head down.",
        ]),
        ("finish", "Finishes", ["walnut_stain", "bright_steel", "forest_paint", "snow_paint"], [
            "Woods, steels and camouflage. They change only how the gun looks.",
        ]),
    ]),
    ("powder", "Gunpowder", "powder_mill", [
        ("nitre", "Nitre Bed", ["nitre_bed", "saltpetre"], [
            "Put in any four things that rot: plants, leaves, rotten flesh, bone meal.",
            "Pour a bucket of water on it, or keep water near.",
            "Over the day white crystals grow on it, about 12 saltpetre. Pick them by hand.",
        ]),
        ("mill", "Powder Mill", ["powder_mill", "saltpetre", "minecraft:charcoal", "minecraft:gunpowder"], [
            "3 saltpetre and 1 charcoal make 2 gunpowder. With 1 sulfur as well they make 4.",
            "Turn the crank with an empty hand, or give it redstone.",
            "Keep fire and bullets away from it, or it blows up.",
        ]),
        ("press", "Shell Press", ["shell_press", "rifle_round"], [
            "Makes ammunition in bulk: five times as much for four times the cost.",
            "Hoppers can fill and empty it. Sneak and use a round on it to choose what it makes from them.",
        ]),
        ("line", "A powder works", ["minecraft:hopper", "nitre_bed", "powder_mill", "shell_press"], [
            "Hoppers fill and empty all three blocks. Lead saltpetre into the mill and gunpowder into the press, and ammunition makes itself.",
        ]),
    ]),
    ("explosives", "Grenades and traps", "mills_bomb", [
        ("grenades", "Grenades", ["mills_bomb", "stick_grenade", "egg_grenade", "sticky_bomb", "bundled_charge"], [
            ("attack", "Hold to cook it, let go to throw. Do not hold too long."),
            ("use", "Throw it a short way."),
            "Stick grenades fly further, but the blast is smaller. A Sticky Bomb stays on whatever it hits.",
        ]),
        ("gas", "Gas and smoke", ["smoke_grenade", "tear_gas_grenade", "chlorine_grenade", "phosgene_grenade", "mustard_gas_grenade", "gas_mask"], [
            "Smoke hides you. Tear gas spoils the aim. The other gases kill, and sink into trenches.",
            "A Gas Mask stops them all, until its filter is used up after 5 minutes in gas. Horses have one too.",
            "The wind carries gas. Binoculars show where it blows, and rain washes it away.",
            "Ring a Gas Bell to warn the others.",
        ]),
        ("fire", "Fire", ["molotov", "incendiary_grenade", "flamethrower"], [
            "Fuel burns for a while on any ground. Houses, trees and grass go on burning after it.",
            "Rain puts it out sooner.",
        ]),
        ("mines", "Mines", ["mine", "heavy_mine", "s_mine", "gas_mine", "mine_detector", "wire_cutters"], [
            "A mine goes off under whoever steps on it. Sneaking is safe, and sneaking with an empty hand takes one up.",
            "A Heavy Mine waits for horses, carts and boats.",
            "The Mine Detector beeps faster the nearer one is.",
        ]),
        ("traps", "Traps", ["trip_wire", "bear_trap", "spikes"], [
            "Use a grenade, a flare or a bell on a Trip Wire to arm it. Lines of up to 8 go off together.",
            "A Bear Trap holds whoever steps in it. Spikes slow and wound.",
        ]),
        ("charges", "Blowing things up", ["dynamite", "satchel_charge", "blasting_machine"], [
            "Light a charge with flint and steel, or use a Blasting Machine on up to 8 charges and then use it elsewhere.",
            "Explosions break blocks, as much as the weapon can. Sandbags hold more than stone, and bunker concrete holds against nearly all.",
        ]),
        ("torpedo", "Bangalore torpedo", ["bangalore_torpedo", "barbed_wire", "minecraft:flint_and_steel"], [
            "Lay a pipe before the wire, then use more pipes on its end. Each pushes the torpedo one block further through the wire, up to 8.",
            "Light it with flint and steel or a Blasting Machine, and get away. It blows a lane into wire and mines.",
        ]),
        ("flares", "Flares", ["flare_pistol", "white_flare", "red_flare", "green_flare"], [
            "White flares light the ground. Red and green ones are signals.",
            "The pistol fires the flare in your other hand first.",
        ]),
    ]),
    ("artillery", "Artillery", "french_75", [
        ("working", "Working a gun", ["french_75", "stokes_mortar", "field_shell_he"], [
            "Place the gun and use it with an empty hand to take hold of it.",
            ("use", "Load a shell that you carry."),
            ("attack", "Fire."),
            ("sneak", "Let go of the gun."),
            "The glowing line shows the shell's path. The ring at its end is as wide as the blast.",
            "Turn the mouse wheel for another kind of shell.",
        ]),
        ("aiming", "Aim by map or numbers", ["qf_25_pounder", "paris_gun"], [
            ("map", "Open the map. Click a place, or type X and Z, and the gun lays itself."),
            ("arc", "High or flat arc."),
            ("by_eye", "Aim by eye again."),
        ]),
        ("shells", "Which shell", ["field_shell_he", "field_shell_shrapnel", "field_shell_ap", "field_shell_canister", "field_shell_star", "field_shell_smoke"], [
            "Field guns, mortars, flak, heavy guns and rocket launchers each have their own shells. A shell's note says what it is for.",
            "High explosive for walls, shrapnel for whoever stands in the open, armour-piercing for what hides behind a wall, canister for what is right in front of you.",
            "Star shells light the night.",
        ]),
        ("ranging", "Finding guns by sound", ["microphone", "field_radio"], [
            "Put up microphones at least 10 blocks from each other. They hear enemy artillery 256 blocks far.",
            "One tells which way the gun is, two roughly where, and three mark the place for your side.",
            "To be told, carry a Field Radio, be near a telephone or stand by a microphone.",
        ]),
        ("crew", "Crew and crates", ["shell_crate"], [
            "When a friend holds the gun, use it to become the loader. That is faster than one alone.",
            "Put a Shell Crate within 2 blocks of a gun and it is loaded from the crate.",
        ]),
        ("radar", "Field Radar", ["radar"], [
            "Finds enemies under the open sky, 160 blocks far. Guns within 64 blocks list them as targets.",
            "Use it to see its screen.",
        ]),
        ("kinds", "Mortars, flak and giants", ["m2_mortar", "flak_36", "bofors", "katyusha", "big_bertha", "paris_gun"], [
            "Mortars throw bombs over walls. The M2 can be worn on your back.",
            "The Flak 36 and the Bofors shoot at whatever flies.",
            "The Katyusha sends off 16 rockets at once. Big Bertha flattens a house. The Paris Gun reaches 2000 blocks, and is laid by coordinates.",
        ]),
    ]),
    ("radio", "Radio and marks", "field_radio", [
        ("binoculars", "Marking targets", ["binoculars", "trench_periscope"], [
            "Hold {use} to look through binoculars.",
            ("attack", "Mark what you look at. A mark on someone goes with them."),
            ("reload", "Remove your marks."),
            "The wheel changes the mark: enemy, attack here, defend here. Your side sees your marks too.",
            "A Periscope looks over the trench without raising your head.",
        ]),
        ("calling", "Calling for help", ["field_radio", "field_telephone"], [
            "Use a Field Radio, or wear it and press {gear}. Pick a target, then what should come: shells, smoke, supplies, a star shell, gas or one heavy shell.",
            "Each call costs something, which is shown when you point at it.",
            ("lob", "Behind binoculars, with the radio on you: call it on what you look at."),
            "{sneak} and the wheel change what is called.",
        ]),
        ("battery", "Your own guns by radio", ["french_75", "shell_crate", "field_radio"], [
            "Every artillery gun you placed or worked answers your radio, and your team's. Put full Shell Crates beside them.",
            "1. Look at the target through binoculars and call One round.",
            "2. Correct with the arrow keys: 5 blocks a press, or 1 while sneaking.",
            "3. When it hits, call Fire for effect, or a Creeping barrage that walks forward. Cease fire stops them.",
            "A ring with a countdown shows your side where it lands.",
        ]),
        ("spying", "Listening and codes", ["listening_set", "code_machine", "field_radio"], [
            "A Listening Set overhears the enemy's radios and telephones 48 blocks far.",
            "A Code Machine hides what your side says. Use yours for a new code.",
            "Whoever overhears a code learns a letter of it with each message, and in the end reads it all. Using the enemy's own machine copies the code at once.",
        ]),
        ("signals", "Signals", ["officers_whistle", "siren", "gas_bell", "messenger_pigeon", "pigeon_loft"], [
            "A whistle makes everyone near run faster for a moment.",
            "Use a pigeon on a Pigeon Loft to give it a home. Let it go with a letter in your other hand, and it flies there.",
        ]),
    ]),
    ("trench", "Building a trench", "sandbags", [
        ("digging", "Digging", ["digging_spade", "trench_ladder", "firestep"], [
            "The Digging Spade digs a piece of trench at once: 3 long, 2 wide and 2 deep. White lines show what it takes. Used on a wall of earth it digs on.",
            "Set Trench Ladders to get out, and Firesteps to shoot over the edge.",
        ]),
        ("walls", "Walls and floors", ["sandbags", "trench_boards", "corrugated_iron", "wattle_fence", "duckboards"], [
            "Sandbags stop more than stone does. Boards and iron hold the walls.",
            "Rain turns bare earth to mud that slows you, so lay Duckboards.",
        ]),
        ("wire", "Wire", ["barbed_wire", "concertina_wire", "low_wire", "knife_rest", "wire_roll", "wire_cutters"], [
            "Wire slows and cuts whatever walks into it. The Wire Roll lays 8 blocks at once.",
            "Wire Cutters go through it.",
        ]),
        ("hook", "Grappling Hook", ["grappling_hook", "trip_wire", "barbed_wire"], [
            ("use", "Throw it. A green mark shows where it will hold, an orange one that it only lands there."),
            ("jump", "Climb the rope, and over the edge."),
            ("sneak", "Slide down the rope."),
            "Use it again to let go. Whoever holds it in the other hand can shoot from the rope.",
            "To climb down, stand at an edge, hold {sneak} and use it. Then step off.",
            "On the ground, use it again to drag it back. It sets off mines and loaded trip wires, and tears out up to 4 pieces of wire.",
        ]),
        ("bunker", "Bunkers and tunnels", ["bunker_concrete", "bunker_slit", "tunnel_prop", "geophone", "dragons_tooth"], [
            "Only the heaviest shells break bunker concrete.",
            "A shell above a tunnel brings the earth down. Tunnel Props hold it, 2 blocks to each side.",
            "The Geophone hears who digs or walks below you.",
        ]),
        ("hiding", "Bridges and nets", ["bridge_deck", "camo_net", "helmet_on_a_stick"], [
            "Use a Bridge Deck on the edge of a trench and it reaches across, up to 12 blocks.",
            "Camouflage Nets hang on walls, posts and ceilings. Use a net on a net to go on with it.",
            "Hold up a Helmet on a Stick, and learn where the sniper is.",
        ]),
        ("decoys", "Decoys", ["dummy_gun", "paradummy", "helmet_on_a_stick"], [
            "The Dummy Gun is made of wood. Use it, or give it redstone, and it flashes and bangs like a real one. Microphones believe it.",
            "Throw a Paradummy. It comes down on a parachute, and its crackers sound like a fight.",
            "Monsters go to see what the noise is.",
        ]),
        ("balloon", "Barrage Balloon", ["barrage_balloon"], [
            "Use the winch under the open sky to let the balloon up, and again to get it down. Whoever flies into its cable crashes.",
            "Bullets and flak set it alight. 8 wool mend it.",
        ]),
        ("repair", "Repairs", ["pioneer_hammer", "stone_rubble", "brick_rubble", "wood_rubble"], [
            "Hold a Pioneer Hammer to see what explosions broke near you. Hold {use} on a gap to put the blocks back.",
            "Each block costs the same block, or one rubble of its kind. White lines you can pay, red ones not.",
        ]),
        ("base", "Your base", ["gun_rack", "ammo_crate", "field_bed", "map_table", "trench_lantern", "searchlight", "radio_set"], [
            "Racks, stands and shelves show your guns, helmets and uniforms.",
            "Whoever stands near an Ammo Crate with a gun is given rounds from it.",
            "Use a Searchlight and it turns with your eyes until you sneak.",
        ]),
    ]),
    ("health", "Wounds and healing", "medkit", [
        ("carry", "What to carry", ["bandage", "medkit", "morphine", "canteen"], [
            "Bandages heal slowly, a Medkit heals a lot. Morphine takes the pain for half a minute.",
            "A drink from the Canteen washes gas out of your eyes.",
        ]),
        ("wounded", "Wounded friends", ["morphine", "medkit", "medics_bag"], [
            "With another player near, you do not die at once: you lie wounded for 30 seconds.",
            "Use Morphine or a Medkit on a wounded friend to get them up. With a Medic's Bag, bandages do it too.",
        ]),
        ("hospital", "Field hospital", ["stretcher", "operating_table", "medicine_cabinet", "hospital_screen"], [
            "Use a Stretcher on someone wounded, a villager or a small animal, and they lie on it behind you. Their time stands still there.",
            "The Operating Table gives back full health, for a bandage. A Medicine Cabinet with bandages in it heals whoever is near.",
        ]),
    ]),
    ("gear", "Gear and uniforms", "backpack", [
        ("slots", "Your gear", ["backpack", "ammo_pouch", "binoculars", "parachute", "dog_tag"], [
            ("gear", "Open your gear and backpack."),
            "The gear has its own places beside the inventory. A pouch makes you load faster. A Parachute opens when you jump while you fall.",
            "The backpack's place also takes a Field Radio, a Fuel Tank, the night battery or an M2 mortar.",
        ]),
        ("uniform", "Your own uniform", ["weapon_station", "uniform_horse_armor"], [
            "The tab Uniforms of the Weapon Station puts one together: hat, jacket, trousers and boots, in any dye or cloth. The figure shows how it looks.",
            "Ready outfits are there to start from. Your flag goes on both sleeves.",
        ]),
        ("ghillie", "Ghillie suits", ["ghillie_woodland_hood", "ghillie_desert_smock", "ghillie_snow_trousers"], [
            "Mobs notice the wearer from less far away. Pick the one that looks like the land.",
        ]),
        ("raid", "For a night raid", ["face_paint", "cloth_boots", "suppressor", "bangalore_torpedo"], [
            "Put them on in your gear: press {gear}.",
            "With Face Paint, monsters see you less than half as far in the dark.",
            "With Cloth Overshoes your steps make no sound unless you run.",
        ]),
        ("flags", "Flags", ["flag", "flagpole"], [
            "Hold a Flag and use it in the air to paint it, with brushes, emblems and ready flags to begin with.",
            "It goes on the ground, a Flagpole or a wall. Use one that stands to paint it again.",
        ]),
        ("medals", "Medals and blades", ["victoria_cross", "bravery_medal", "trench_club", "trench_knife", "officers_sword"], [
            "Use a medal on another player to award it. Three can be worn.",
            "Clubs, knives and swords are for when the magazine is empty. See Close combat, under Guns.",
        ]),
        ("skis", "Skis", ["skis", "ski_pole"], [
            "Put them down on snow and use them to get on. Forward pushes, back brakes, and {sneak} gets off.",
            "A pole in each hand makes you faster, and you can shoot from them. Hit them to pick them up.",
        ]),
    ]),
    ("life", "Trench life", "trench_stove", [
        ("food", "Food", ["trench_stove", "cold_stew", "trench_stew", "hardtack", "field_rations"], [
            "Use raw food on a Trench Stove to cook up to four things at once. A Mess Tin of Stew gets hot on it, and hot stew heals you for a while.",
            "Hardtack keeps for ever.",
        ]),
        ("comfort", "Warmth and music", ["mug_of_tea", "mug_of_coffee", "harmonica", "radio_set"], [
            "Tea gets you moving again, and coffee makes your hands quick.",
            "A Harmonica heals everyone near by slowly while it plays.",
        ]),
        ("letters", "Letters", ["field_post"], [
            "Use a Field Post once a day for a letter from home with a parcel.",
            "Sign a book with a friend's name as its title and use it there. They get it, with what is in your other hand.",
        ]),
        ("rats", "Rats", ["rat_trap"], [
            "They come out in dark trenches and eat food that lies about. Light, cats and Rat Traps help.",
        ]),
        ("weather", "Weather", ["duckboards", "trench_lantern"], [
            "Rain makes mud, washes gas away and puts fires out. Mist on some mornings hides you, and monsters see less far in it.",
            "Rain and snow stop at the mod's roofs and walls.",
        ]),
    ]),
    ("keys", "Keys and settings", "minecraft:comparator", [
        ("with_gun", "With a gun", [], [
            ("attack", "Fire"),
            ("use", "Aim"),
            ("reload", "Reload"),
            ("stab", "Bayonet or butt"),
            ("lob", "Rifle grenade"),
            ("load", "Next kind of round"),
            ("select", "Single or automatic"),
            ("look", "Look the gun over"),
            ("door", "Open or shut a door, also while you aim"),
        ]),
        ("moving", "Moving and gear", [], [
            ("lie", "Lie down or get up"),
            ("crouch", "Stay crouched, or stand up"),
            ("gear", "Gear and backpack"),
        ]),
        ("at_artillery", "At an artillery gun", [], [
            ("use", "Load a shell"),
            ("attack", "Fire"),
            ("map", "Map and coordinates"),
            ("arc", "High or flat arc"),
            ("by_eye", "Aim by eye"),
            ("sneak", "Let go"),
        ]),
        ("glasses", "Behind binoculars", [], [
            ("attack", "Mark"),
            ("reload", "Remove your marks"),
            ("lob", "Call on the radio"),
            "The wheel changes the mark, and {sneak} with the wheel changes what is called.",
        ]),
        ("change", "Changing keys", [], [
            "All of these are in the game's options, under Controls. This book always shows the keys as you have set them.",
        ]),
        ("settings", "Settings", [], [
            "The file config/trenchline-server.toml in the game's folder can turn things off:",
            "Broken blocks, wounded players, spreading fire, exploding mills, mist and rats. It also sets how much a Nitre Bed grows, and which blocks never break.",
        ]),
    ]),
]

# What is made at a crafting table, by the parts of the recipes' chapter. The rest is for the trench.
STATIONS = ("field_manual", "weapon_station", "attachment_bench", "nitre_bed", "powder_mill", "shell_press", "trench_stove")
PARTS = {"stations": "Stations", "trench": "Trench and base", "flags": "Ready flags", "salvage": "From rubble"}
TAGS = {"#minecraft:planks": "planks", "#minecraft:wool": "wool", "#minecraft:wooden_slabs": "slabs", "#minecraft:coals": "coals"}


def part(name):
    if name.startswith("minecraft:"):
        return "salvage"
    name = name.split(":")[1]
    return "stations" if name in STATIONS else "flags" if name.endswith("_flag") else "trench"


def text(lines):
    out = []
    for line in lines:
        key, words = line if isinstance(line, tuple) else ("", line)
        for k in [*re.findall(r"\{(.*?)\}", words), *([key] if key else [])]:
            assert k in OURS | GAME, k
        assert "\n" not in words and "%" not in words, words
        out.append(f"[{key}] {words}" if key else words)
    return "\n".join(out)


def words(lang):
    """All that the book says. Every thing pictured in it must exist."""
    out = {f"part.{MOD}.{k}": v for k, v in PARTS.items()}
    for chapter, title, icon, pages in CHAPTERS:
        out[f"manual.{MOD}.{chapter}"] = title
        for page, name, items, lines in pages:
            for i in [icon, *items]:
                assert ":" in i or {f"item.{MOD}.{i}", f"block.{MOD}.{i}"} & lang.keys(), i
            out[f"manual.{MOD}.{chapter}.{page}"] = name
            out[f"manual.{MOD}.{chapter}.{page}.text"] = text(lines)
    return out


def grids(folder):
    """The crafting table's recipes, as the game itself reads them."""
    for file in sorted(folder.glob("*.json")):
        r = json.loads(file.read_text(encoding="utf-8"))
        if r["type"] == "minecraft:crafting_shaped":
            cells = [r["key"].get(c, "") for row in r["pattern"] for c in f"{row:3}"]
        elif r["type"] == "minecraft:crafting_shapeless":
            cells = list(r["ingredients"])
        else:
            continue
        yield r["result"]["id"], r["result"].get("count", 1), cells + [""] * (9 - len(cells))


def rust(folder, groups):
    full = lambda i: i if ":" in i else f"{MOD}:{i}"
    out = [
        "//! What is in the Field Manual, from tools/manual.py and the crafting table's recipes.",
        "//! Written by tools/generate.py: do not edit.",
        "",
        "use crate::manual::{Chapter, Grid, Page};",
        "",
        "/// The recipes' parts that are made at a crafting table.",
        f"pub static PARTS: &[&str] = &{json.dumps(list(PARTS))};",
        "",
        "pub static CHAPTERS: &[Chapter] = &[",
    ]
    for chapter, _, icon, pages in CHAPTERS:
        out.append(f'    Chapter {{ id: "{chapter}", icon: "{full(icon)}", pages: &[')
        out += [f'        Page {{ id: "{page}", items: &{json.dumps([full(i) for i in items])} }},' for page, _, items, _ in pages]
        out.append("    ] },")
    out += ["];", ""]
    for tag, name in TAGS.items():
        out.append(f"const {name.upper()}: &[&str] = &{json.dumps([f'minecraft:{i}' for i in groups[name]])};")
    out += ["", "pub static GRIDS: &[Grid] = &["]
    order = list(PARTS)
    for result, count, cells in sorted(grids(folder), key=lambda g: (order.index(part(g[0])), g[0] != f"{MOD}:field_manual")):
        cells = ", ".join("&[]" if not c else TAGS[c].upper() if c in TAGS else f'&["{c}"]' for c in cells)
        out.append(f'    Grid {{ result: "{result}", count: {count}, part: {order.index(part(result))}, cells: [{cells}] }},')
    return "\n".join(out + ["];", ""])
