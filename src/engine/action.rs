//! What a player's hands are doing with a gun: working the bolt or reloading. The server keeps one
//! `Hands` a player; the rounds themselves are kept in the item.

use super::heat::Heat;
use super::spec::GunSpec;

/// A shot may arrive this many ticks early, for the network's jitter. It is a loan: the next shot
/// is timed from when this one was due, so the average rate never rises.
const EARLY_TICKS: i64 = 2;

/// From one thrust of the bayonet to the next.
pub const STAB_TICKS: i64 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Open,
    /// This many rounds go in when the phase ends.
    Load(u32),
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Reload {
    phase: Phase,
    ends_at: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hands {
    /// The hotbar slot and gun held, to notice a change.
    held: Option<(u32, &'static str)>,
    ready_at: i64,
    reload: Option<Reload>,
    heat: Heat,
}

const TICK: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Fired,
    Empty,
    Busy,
}

/// What a tick of a reload did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Put this many rounds in the gun and take them from the player.
    Loaded(u32),
    /// A new phase began and lasts this many ticks.
    Began(Phase, i64),
    Finished,
}

impl Hands {
    /// Call with what the player holds before anything else in a tick. Taking up a gun costs its
    /// draw time and drops a reload under way. A bolt still being worked is waited for, so changing
    /// guns never makes one fire sooner.
    pub fn hold(&mut self, held: Option<(u32, &GunSpec)>, now: i64) {
        let key = held.map(|(slot, gun)| (slot, gun.id));
        if key == self.held {
            return;
        }
        self.held = key;
        self.reload = None;
        if let Some((_, gun)) = held {
            self.ready_at = self.ready_at.max(now + gun.draw_ticks);
        }
    }

    pub fn reloading(&self) -> bool {
        self.reload.is_some()
    }

    /// The trigger was pulled with `rounds` in the gun. On `Fired` the caller takes one round.
    pub fn shoot(&mut self, gun: &GunSpec, rounds: u32, now: i64) -> Shot {
        if self.reload.is_some() || now + EARLY_TICKS < self.ready_at {
            return Shot::Busy;
        }
        let seconds = now as f64 * TICK;
        // The client counts too, and may be a little ahead.
        if self.heat.stopped(gun.id, seconds + 0.3) {
            return Shot::Busy;
        }
        if rounds == 0 {
            return Shot::Empty;
        }
        self.ready_at = self.ready_at.max(now) + gun.bolt_ticks;
        self.heat.shot(gun.id, gun.heat, seconds);
        Shot::Fired
    }

    /// From 0 to 1.
    pub fn heat(&self, gun: &GunSpec, now: i64) -> f64 {
        self.heat.level(gun.id, now as f64 * TICK)
    }

    /// Whether they are doing nothing with the gun.
    pub fn free(&self, now: i64) -> bool {
        self.reload.is_none() && now + EARLY_TICKS >= self.ready_at
    }

    /// A thrust with the bayonet, if the hands are free. The gun cannot fire until it is over.
    pub fn stab(&mut self, now: i64) -> bool {
        let free = self.reload.is_none() && now + EARLY_TICKS >= self.ready_at;
        if free {
            self.ready_at = self.ready_at.max(now) + STAB_TICKS;
        }
        free
    }

    /// Starts a reload, if there is room, ammo and the hands are free.
    pub fn start_reload(
        &mut self,
        gun: &GunSpec,
        rounds: u32,
        available: u32,
        now: i64,
    ) -> Option<Step> {
        if self.reload.is_some()
            || now + EARLY_TICKS < self.ready_at
            || next_load(gun, rounds, available).is_none()
        {
            return None;
        }
        Some(self.begin(gun, Phase::Open, now))
    }

    /// Stops loading and closes the bolt, to fire with what is in the gun.
    pub fn stop_reload(&mut self, gun: &GunSpec, now: i64) -> Option<Step> {
        let r = self.reload.as_ref()?;
        if r.phase == Phase::Close {
            return None;
        }
        Some(self.begin(gun, Phase::Close, now))
    }

    /// Moves the reload on. `rounds` is in the gun and `available` is what the player carries, as
    /// they are now: rounds dropped during the reload are not loaded. Returns the steps in order.
    pub fn tick(&mut self, gun: &GunSpec, rounds: u32, available: u32, now: i64) -> Vec<Step> {
        let Some(r) = self.reload.as_ref().filter(|r| now >= r.ends_at) else {
            return Vec::new();
        };
        let phase = r.phase;
        let mut steps = Vec::new();
        let (mut rounds, mut available) = (rounds, available);
        match phase {
            Phase::Close => {
                self.reload = None;
                return vec![Step::Finished];
            }
            Phase::Load(planned) => {
                let n = planned
                    .min(available)
                    .min(gun.magazine.saturating_sub(rounds));
                if n > 0 {
                    steps.push(Step::Loaded(n));
                    rounds += n;
                    available -= n;
                }
            }
            Phase::Open => {}
        }
        let next = next_load(gun, rounds, available).map_or(Phase::Close, Phase::Load);
        steps.push(self.begin(gun, next, now));
        steps
    }

    fn begin(&mut self, gun: &GunSpec, phase: Phase, now: i64) -> Step {
        let ticks = phase_ticks(gun, phase);
        self.reload = Some(Reload {
            phase,
            ends_at: now + ticks,
        });
        Step::Began(phase, ticks)
    }
}

fn phase_ticks(gun: &GunSpec, phase: Phase) -> i64 {
    let r = &gun.reload;
    match phase {
        Phase::Open => r.open_ticks,
        Phase::Load(n) if r.at_once(n) => r.clip_ticks,
        Phase::Load(_) => r.round_ticks,
        Phase::Close => r.close_ticks,
    }
}

/// The next rounds to go in: a whole clip if one fits and the player has it, else a loose round.
pub fn next_load(gun: &GunSpec, rounds: u32, available: u32) -> Option<u32> {
    let room = gun.magazine.saturating_sub(rounds);
    let clip = gun.reload.clip_rounds;
    match room.min(available) {
        0 => None,
        n if gun.reload.whole => Some(n),
        n if clip > 0 && n >= clip => Some(clip),
        _ => Some(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapons::{GUNS, LEE_ENFIELD as GUN, LEWIS, MP18};

    fn ready() -> Hands {
        let mut h = Hands::default();
        h.hold(Some((0, &GUN)), -100);
        h
    }

    /// Runs a reload to its end; returns the rounds in the gun, the rounds left and the ticks taken.
    fn run(h: &mut Hands, rounds: u32, available: u32) -> (u32, u32, i64) {
        run_gun(&GUN, h, rounds, available)
    }

    fn run_gun(
        gun: &GunSpec,
        h: &mut Hands,
        mut rounds: u32,
        mut available: u32,
    ) -> (u32, u32, i64) {
        assert!(h.start_reload(gun, rounds, available, 0).is_some());
        for now in 1..2000 {
            for step in h.tick(gun, rounds, available, now) {
                match step {
                    Step::Loaded(n) => {
                        rounds += n;
                        available -= n;
                    }
                    Step::Finished => return (rounds, available, now),
                    Step::Began(..) => {}
                }
            }
        }
        panic!("the reload never ended");
    }

    #[test]
    fn fires_only_after_the_bolt_is_worked() {
        let mut h = ready();
        assert_eq!(h.shoot(&GUN, 10, 0), Shot::Fired);
        assert_eq!(h.shoot(&GUN, 9, 1), Shot::Busy);
        assert_eq!(
            h.shoot(&GUN, 9, GUN.bolt_ticks - EARLY_TICKS - 1),
            Shot::Busy
        );
        assert_eq!(h.shoot(&GUN, 9, GUN.bolt_ticks), Shot::Fired);
    }

    #[test]
    fn early_shots_do_not_raise_the_rate() {
        let mut h = ready();
        let fired = (0..20 * GUN.bolt_ticks)
            .filter(|t| h.shoot(&GUN, 10, *t) == Shot::Fired)
            .count();
        assert!(fired <= 21, "{fired} shots in the time of 20");
    }

    #[test]
    fn every_gun_reloads_to_full_and_no_further() {
        for gun in GUNS {
            for start in [0, gun.magazine - 1] {
                let mut h = Hands::default();
                h.hold(Some((0, gun)), -100);
                let (rounds, left, _) = run_gun(gun, &mut h, start, 200);
                assert_eq!(rounds, gun.magazine, "{}", gun.id);
                assert_eq!(left, 200 - (gun.magazine - start), "{}", gun.id);
            }
        }
    }

    #[test]
    fn a_magazine_goes_in_at_once() {
        assert_eq!(next_load(&LEWIS, 0, 64), Some(47));
        assert_eq!(next_load(&LEWIS, 40, 3), Some(3));
    }

    #[test]
    fn automatic_fire_keeps_its_rate() {
        let mut h = Hands::default();
        h.hold(Some((0, &MP18)), -100);
        let fired = (0..200)
            .filter(|t| h.shoot(&MP18, 32, *t) == Shot::Fired)
            .count() as i64;
        let due = 200 / MP18.bolt_ticks;
        assert!((due..=due + 2).contains(&fired), "{fired} of {due}");
    }

    #[test]
    fn a_thrust_waits_for_the_gun_and_the_gun_for_a_thrust() {
        let mut h = ready();
        assert!(h.stab(0));
        assert!(!h.stab(3));
        assert_eq!(h.shoot(&GUN, 10, 3), Shot::Busy);
        assert_eq!(h.shoot(&GUN, 10, STAB_TICKS), Shot::Fired);
        assert!(!h.stab(STAB_TICKS + 1));
    }

    #[test]
    fn an_empty_gun_clicks() {
        assert_eq!(ready().shoot(&GUN, 0, 0), Shot::Empty);
    }

    #[test]
    fn changing_guns_does_not_skip_the_bolt() {
        let mut h = ready();
        assert_eq!(h.shoot(&GUN, 10, 0), Shot::Fired);
        h.hold(None, 1);
        h.hold(Some((1, &GUN)), 2);
        assert_eq!(h.shoot(&GUN, 10, 3), Shot::Busy);
        assert_eq!(h.shoot(&GUN, 10, GUN.bolt_ticks), Shot::Fired);
    }

    #[test]
    fn drawing_takes_time() {
        let mut h = Hands::default();
        h.hold(Some((0, &GUN)), 0);
        assert_eq!(h.shoot(&GUN, 10, 1), Shot::Busy);
        assert_eq!(h.shoot(&GUN, 10, GUN.draw_ticks), Shot::Fired);
    }

    #[test]
    fn an_empty_gun_takes_two_clips() {
        let r = &GUN.reload;
        assert_eq!(
            run(&mut ready(), 0, 64),
            (10, 54, r.open_ticks + 2 * r.clip_ticks + r.close_ticks)
        );
    }

    #[test]
    fn loose_rounds_fill_what_a_clip_cannot() {
        assert_eq!(run(&mut ready(), 3, 64).0, 10);
        assert_eq!(next_load(&GUN, 3, 64), Some(5));
        assert_eq!(next_load(&GUN, 8, 64), Some(1));
        assert_eq!(next_load(&GUN, 0, 4), Some(1));
    }

    #[test]
    fn a_reload_uses_only_what_the_player_has() {
        let (rounds, left, _) = run(&mut ready(), 0, 7);
        assert_eq!((rounds, left), (7, 0));
    }

    #[test]
    fn no_reload_when_full_or_without_ammo() {
        assert!(ready().start_reload(&GUN, 10, 64, 0).is_none());
        assert!(ready().start_reload(&GUN, 0, 0, 0).is_none());
    }

    #[test]
    fn rounds_dropped_during_a_reload_are_not_loaded() {
        let mut h = ready();
        h.start_reload(&GUN, 0, 5, 0);
        assert_eq!(
            h.tick(&GUN, 0, 5, GUN.reload.open_ticks),
            vec![Step::Began(Phase::Load(5), GUN.reload.clip_ticks)]
        );
        let steps = h.tick(&GUN, 0, 0, 1000);
        assert_eq!(
            steps,
            vec![Step::Began(Phase::Close, GUN.reload.close_ticks)]
        );
    }

    #[test]
    fn a_reload_can_be_cut_short_and_the_gun_fires_after_the_bolt_closes() {
        let mut h = ready();
        h.start_reload(&GUN, 4, 64, 0);
        assert_eq!(h.shoot(&GUN, 4, 1), Shot::Busy);
        assert!(h.stop_reload(&GUN, 1).is_some());
        assert!(h.stop_reload(&GUN, 2).is_none());
        assert_eq!(
            h.tick(&GUN, 4, 64, 1 + GUN.reload.close_ticks),
            vec![Step::Finished]
        );
        assert_eq!(h.shoot(&GUN, 4, 1 + GUN.reload.close_ticks), Shot::Fired);
    }

    #[test]
    fn putting_the_gun_away_drops_the_reload() {
        let mut h = ready();
        h.start_reload(&GUN, 0, 64, 0);
        h.hold(None, 3);
        assert!(!h.reloading());
        assert!(h.tick(&GUN, 0, 64, 500).is_empty());
    }
}
