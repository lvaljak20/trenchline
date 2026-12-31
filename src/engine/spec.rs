//! What makes one gun different from another. `tools/generate.py` writes the values from
//! `weapons/*.json` into `src/weapons.rs`.

use super::load::Load;

#[derive(Debug, Clone, PartialEq)]
pub struct GunSpec {
    /// The item's path: `lee_enfield` for `trenchline:lee_enfield`.
    pub id: &'static str,
    /// Its key in `weapons/categories.json`, which its name in the tooltip goes by.
    pub category: &'static str,
    /// Where it comes from, by its key in tools/generate.py.
    pub country: &'static str,
    /// The path of the item it fires.
    pub ammo: &'static str,
    pub fires: Fires,
    pub action: Action,
    /// Fires for as long as the trigger is held.
    pub automatic: bool,
    /// It has a lever for single shots.
    pub selects: bool,
    /// Bullets in one shot, each with the gun's damage.
    pub pellets: u32,
    pub magazine: u32,
    /// Half hearts to the body, before armour.
    pub damage: f64,
    pub headshot_multiplier: f64,
    /// Blocks a bullet is followed. The ranges come from the gun's category.
    pub range: f64,
    /// Damage is whole up to here, then falls evenly to `falloff_end_multiplier` at `range`.
    pub falloff_start: f64,
    pub falloff_end_multiplier: f64,
    /// From one shot to the next.
    pub bolt_ticks: i64,
    /// From taking the gun in hand to the first shot.
    pub draw_ticks: i64,
    pub reload: ReloadSpec,
    pub spread: SpreadSpec,
    pub recoil: RecoilSpec,
    pub aim_seconds: f64,
    pub aim_zoom: f64,
    /// The line through the sights, in model units above the bore.
    pub sight_line: f64,
    pub overlay: Overlay,
    /// Made against armour: every bullet goes through it, and through several things behind.
    pub heavy: bool,
    /// Suppressed: heard only near by, and no flash.
    pub quiet: bool,
    /// Its clip leaves it with a ping after the last shot.
    pub pings: bool,
    /// Ready to fire, its bolt waits at the back.
    pub open_bolt: bool,
    /// The bolt stays back after the last shot.
    pub holds_open: bool,
    /// The handle only draws the bolt: it stays in front while the gun fires.
    pub fixed_handle: bool,
    /// Its clip falls out below as the last round goes into the barrel.
    pub drops_clip: bool,
    /// The bayonet's damage; 0 without one.
    pub stab: f64,
    /// Whether it has a cup for rifle grenades.
    pub lobs: bool,
    /// Its flash is hidden, but not its bang.
    pub hides_flash: bool,
    /// The part of the heat it can take that one shot brings; 0 for a gun that stays cool.
    pub heat: f64,
    /// The rounds that are in it.
    pub load: Load,
    /// Lights what it points at.
    pub lamp: bool,
    /// The barrel shoots this many degrees to the right of where the gun points.
    pub bend: f64,
    /// Aimed, eye and barrel are this far to the right and up, in blocks.
    pub peek: [f64; 2],
    /// Its scope sees in the dark, with a battery on the back.
    pub night: bool,
    /// A stab cuts wire.
    pub cuts: bool,
    pub geometry: Geometry,
}

impl GunSpec {
    /// Whether one can be held in each hand.
    pub fn pairs(&self) -> bool {
        self.category == "pistol" && !self.once()
    }

    /// Sets its lever to single shots, which go where they are aimed.
    pub fn single(&mut self) {
        self.automatic = false;
        self.spread.aim *= 0.7;
        self.spread.hip *= 0.85;
    }

    /// Comes loaded, and is thrown away after its only shot.
    pub fn once(&self) -> bool {
        self.ammo == self.id
    }

    /// Whether a reload has to open the action first. `dry`: the gun was empty.
    pub fn opens(&self, dry: bool) -> bool {
        self.geometry.feed != Feed::Top || !(dry && self.holds_open)
    }

    /// Whether the action moves at the end of a reload. With a new magazine it only does when the
    /// gun was empty: there is a round in the barrel else, or the bolt waits behind it.
    pub fn closes(&self, dry: bool) -> bool {
        self.geometry.feed != Feed::Magazine || dry && !(self.open_bolt && self.holds_open)
    }
}

/// What leaves the barrel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fires {
    Bullets,
    Rocket(Rocket),
    /// A stream of burning fuel, from the tank on the back.
    Flame,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rocket {
    /// The item it looks like as it flies.
    pub shown: &'static str,
    /// Blocks a tick, and how much of that it falls faster each tick.
    pub speed: f64,
    pub drop: f64,
    /// How far off its sights are set, in blocks: there it crosses the line of sight.
    pub sights: f64,
    pub damage: f64,
    pub radius: f64,
    /// Its fire also leaves the back of the tube.
    pub behind: bool,
}

/// How a gun gets its next round into the barrel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    TurnBolt,
    StraightBolt,
    Pump,
    SelfLoading,
    Revolver,
    /// Nothing moves, and no case is left.
    Fixed,
}

impl Action {
    /// Whether the shooter works it after each shot.
    pub fn by_hand(self) -> bool {
        matches!(self, Self::TurnBolt | Self::StraightBolt | Self::Pump)
    }
}

/// What is seen through the sights besides the gun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    None,
    /// A glowing mark in the sight's ring.
    Reflector,
    /// A picture that fills the screen.
    Scope,
}

/// Where rounds go in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feed {
    /// From above, through the open bolt.
    Top,
    /// The magazine is changed.
    Magazine,
    /// Through a gate or port, along `load_dir`.
    Gate,
}

/// The gun's shape as the hands and attachments need it. Points are in model units.
#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    pub muzzle: [f64; 3],
    /// The handle that is pulled to work the action.
    pub knob: [f64; 3],
    pub grip: [f64; 3],
    pub fore: [f64; 3],
    /// How far the moving part slides back, how many degrees it turns, and the height it turns at.
    pub travel: f64,
    pub lift: f64,
    pub axis: f64,
    /// Where the gun is held from the hip, in blocks from the eye, and how far when aiming.
    pub hip: [f64; 3],
    pub eye: f64,
    pub feed: Feed,
    /// Where the hand is with a magazine or round in place, and the way it comes from.
    pub load_at: [f64; 3],
    pub load_dir: [f64; 3],
    /// The left hand works the action after a reload.
    pub rack_left: bool,
    /// How far to the right the sights stand: a magazine on top is in the way of some.
    pub side: f64,
    /// The height and depth of a sight's foot, the bayonet's height, and the magazine well.
    pub rail: [f64; 2],
    pub lug: f64,
    pub well: [f64; 2],
    /// The same for what hangs under the barrel, and for the middle of the butt.
    pub under: [f64; 2],
    pub butt: [f64; 2],
    /// Where the empty cases leave, and how fast: units a second.
    pub port: [f64; 3],
    pub throws: [f64; 3],
    /// The depth a flat magazine on top turns at as it empties.
    pub pan: Option<f64>,
    /// The height and depth of the hinge the barrel tips down on, and by how many degrees.
    pub breaks: Option<[f64; 3]>,
    /// A bolt that folds up at its knee: the height of its three joints, then the depth of each from
    /// the front.
    pub toggle: Option<[f64; 4]>,
    /// A lever under the grip that works the bolt: the height and depth of its joint, and how many
    /// degrees it swings down.
    pub lever: Option<[f64; 3]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReloadSpec {
    /// All the rounds go in at once, in a magazine or a clip that stays in the gun.
    pub whole: bool,
    pub open_ticks: i64,
    /// Rounds in one clip; 0 when they are only loaded one by one.
    pub clip_rounds: u32,
    pub clip_ticks: i64,
    /// One loose round, when a whole clip does not fit or the player has too few.
    pub round_ticks: i64,
    pub close_ticks: i64,
}

impl ReloadSpec {
    /// Whether `n` rounds go in together, on a clip or in a magazine.
    pub fn at_once(&self, n: u32) -> bool {
        self.whole || (self.clip_rounds > 0 && n == self.clip_rounds)
    }
}

/// Degrees from the line of sight.
#[derive(Debug, Clone, PartialEq)]
pub struct SpreadSpec {
    pub hip: f64,
    pub aim: f64,
    pub moving: f64,
    pub airborne: f64,
    pub crouch_multiplier: f64,
    /// What is left of the spread and the kick with the gun on its bipod; 1 without one.
    pub rest: f64,
}

/// Degrees the view is kicked.
#[derive(Debug, Clone, PartialEq)]
pub struct RecoilSpec {
    pub pitch: f64,
    pub yaw: f64,
    pub aim_multiplier: f64,
    /// The part of the kick that settles back by itself, 0 to 1.
    pub recovery: f64,
}

#[cfg(test)]
mod tests {
    use crate::weapons::GUNS;

    #[test]
    fn every_gun_weakens_with_distance_before_its_bullet_ends() {
        for gun in GUNS {
            let id = gun.id;
            assert!(0.0 < gun.falloff_start, "{id}");
            assert!(gun.falloff_start < gun.range, "{id}");
            assert!((0.0..=1.0).contains(&gun.falloff_end_multiplier), "{id}");
        }
    }

    #[test]
    fn only_automatic_guns_have_a_lever() {
        assert!(GUNS.iter().all(|g| g.automatic || !g.selects));
        let mut gun = crate::weapons::STG_44.clone();
        assert!(gun.selects);
        gun.single();
        assert!(!gun.automatic && gun.spread.aim < crate::weapons::STG_44.spread.aim);
    }

    #[test]
    fn every_gun_can_be_loaded() {
        for gun in GUNS {
            let r = &gun.reload;
            assert!(gun.magazine > 0 && gun.pellets > 0, "{}", gun.id);
            assert!(gun.bolt_ticks > 0 && gun.damage > 0.0, "{}", gun.id);
            assert!(r.whole || r.round_ticks > 0, "{}", gun.id);
            assert!(
                !(r.whole || r.clip_rounds > 0) || r.clip_ticks > 0,
                "{}",
                gun.id
            );
        }
    }
}
