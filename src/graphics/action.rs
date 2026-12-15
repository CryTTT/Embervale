//! Presentation clock only. Hits are always evaluated by the simulation.
//! A burst can buffer one follow-through, never a backlog of missed clicks.
use super::choreography::{Pose, COVER, READY};
use super::*;

const DURATIONS: [f32; 4] = [0.195, 0.190, 0.215, 0.192];
const RECOVER: f32 = 0.225;
pub(super) fn ramp(x: f32, start: f32, end: f32) -> f32 {
    let s = ((x - start) / (end - start)).clamp(0., 1.);
    s * s * (3. - 2. * s)
}
#[derive(Clone, Copy, Default)]
pub(super) struct Action {
    previous: f32,
    pending: bool,
    contact_beat: f32,
    track: usize,
    age: f32,
    origin: Option<(Pose, f32)>,
    prepared: bool,
    item: Option<u8>,
    cancel: Option<(Pose, f32)>,
    lower: f32,
    pub guard: f32,
    pub draw: f32,
    pub aim: f32,
    pub release: f32,
    pub lean: Vec2,
    pub traction: f32,
}
#[derive(Debug, Copy, Clone)]
#[allow(dead_code)]
pub(super) struct Cut {
    pub pose: Pose,
    pub travel: f32,
    pub weight: f32,
    pub wind: f32,
    pub force: f32,
    pub sign: f32,
}
impl Action {
    pub fn rested() -> Self {
        Self {
            age: 1.,
            traction: 1.,
            ..Default::default()
        }
    }
    fn pose(&self) -> (Pose, f32) {
        if let Some((last, strength)) = self.cancel {
            let k = ramp(self.age, 0., 0.115);
            return (last.mix(READY, k), strength * (1. - k));
        }
        let Some((start, from)) = self.origin else {
            return (READY, 0.);
        };
        let time = DURATIONS[self.track];
        let u = (self.age / time).clamp(0., 1.);
        let k = ramp(self.age, time, time + RECOVER);
        let pose = start.sample(self.track, u).mix(READY, k);
        (pose, (from + (1. - from) * ramp(u, 0., 0.35)) * (1. - k))
    }
    fn begin(&mut self, age: f32) {
        self.origin = Some(self.pose());
        self.track = if self.age < 0.55 && self.cancel.is_none() {
            (self.track + 1) % 4
        } else {
            0
        };
        self.pending = false;
        self.age = age;
        self.cancel = None;
    }
    pub fn advance(&mut self, p: &Hero, dt: f32, velocity: Vec2) {
        let item = if p.course.is_some() {
            0
        } else if p.enemy == 0 && p.id != 0 {
            1
        } else {
            p.weapon()
        };
        let changed = self.item.is_some_and(|old| old != item);
        let start = if changed {
            p.attack > 0.145
        } else {
            p.attack > self.previous + 0.004
        };
        self.previous = p.attack;
        self.item = Some(item);
        if changed {
            self.age = 1.;
            self.pending = false;
            self.origin = None;
            self.cancel = None;
            self.prepared = false;
            self.contact_beat = 0.;
            self.lower = if start { 0.20 } else { 1. };
            self.guard = 0.;
            self.aim = 0.;
            self.draw = 0.;
            self.release = 0.;
        }
        self.lower = (self.lower - dt * 7.).max(0.);
        let windup = p.bot && item == 1 && p.windup > 0.;
        // A strike and a block can share a snapshot. Retain the contact
        // beat before blending into the new guard, even at 30 Hz.
        self.contact_beat = (self.contact_beat - dt).max(0.);
        if start && item == 1 {
            self.contact_beat = if p.bot { 0.055 } else { 0.115 };
        }
        let guarding = p.blocking && self.contact_beat <= 0.;
        if guarding || item == 0 || item == 2 || p.result != 0 {
            self.interrupt();
            self.age += dt;
        } else if windup {
            if !self.prepared {
                self.begin(0.);
                self.prepared = true;
            }
            // The host exposes the wind-up before a bot click. Reach and
            // damage are resolved when the leading edge crosses, at u=0.5.
            self.age = DURATIONS[self.track]
                * (0.22 * ramp(p.windup, 0., 0.50) + 0.28 * ramp(p.windup, 0.58, 1.));
        } else if self.prepared {
            self.prepared = false;
            if start {
                self.age = DURATIONS[self.track] * 0.50;
            } else {
                self.interrupt();
            }
        } else {
            let period = DURATIONS[self.track];
            self.age = (self.age + dt).min(1.);
            if start && p.bot && item == 1 {
                self.begin(0.);
                self.age = DURATIONS[self.track] * 0.50;
            } else if start && (self.age >= period || self.cancel.is_some()) && !self.pending {
                self.begin(dt.min(0.033));
            } else {
                self.pending |= start && item == 1;
                if self.pending && self.age >= period {
                    self.begin(self.age - period);
                }
                if start && item == 3 {
                    self.begin(0.015)
                }
            }
        }
        if p.blocking {
            self.pending = false;
        }
        let guard = if guarding { 1. } else { 0. };
        self.guard +=
            (guard - self.guard) * (1. - (-dt * if p.blocking { 24. } else { 16. }).exp());
        let aim = if p.charge > 0. { 1. } else { 0. };
        if p.charge <= 0. && self.draw > 0.13 && self.release == 0. && p.weapon() == 2 {
            self.release = 1.;
        }
        self.release = (self.release - dt * 6.4).max(0.);
        self.draw +=
            (p.charge - self.draw) * (1. - (-dt * if p.charge > 0. { 28. } else { 55. }).exp());
        self.aim += (aim - self.aim) * (1. - (-dt * if p.charge > 0. { 16. } else { 9. }).exp());
        let accel = (p.vel.xz() - velocity).clamp_length_max(4.);
        let drift = if p.impact_time > 0. {
            Vec2::ZERO
        } else {
            accel * 0.032 + velocity * 0.016
        };
        self.lean += (drift - self.lean) * (1. - (-dt * 11.).exp());
        let stance = if p.impact_time > 0. { 0. } else { 1. };
        self.traction += (stance - self.traction) * (1. - (-dt * 25.).exp());
    }

    fn interrupt(&mut self) {
        if self.cancel.is_none() && self.origin.is_some() {
            self.cancel = Some(self.pose());
            self.origin = None;
            self.age = 0.;
        }
        self.prepared = false;
        self.pending = false;
    }

    pub fn cut(&self, p: &Hero, initialized: bool) -> Cut {
        let mut live = *self;
        if !initialized && p.attack > 0. {
            live.origin = Some((READY, 0.));
            live.age = (0.22 - p.attack).max(0.);
        }
        let u = live.age / DURATIONS[live.track];
        let (pose, strength) = live.pose();
        let weight = strength * (1. - live.guard);
        Cut {
            travel: pose.travel,
            wind: if live.origin.is_some() {
                ramp(u, 0., 0.20) * (1. - ramp(u, 0.22, 0.46))
            } else {
                0.
            },
            force: if live.origin.is_some() {
                ramp(u, 0.25, 0.50) * (1. - ramp(u, 0.56, 0.99))
            } else {
                0.
            },
            weight,
            pose,
            sign: if live.track % 2 == 0 { 1. } else { -1. },
        }
    }
    pub fn view(self) -> Pose {
        let mut pose = self.pose().0.mix(COVER, self.guard);
        pose.hand.y -= 0.21 * ramp(self.lower, 0., 1.);
        pose
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn immediate_guard_and_slot_swaps_cannot_hide_a_strike() {
        for fps in [30, 60, 120] {
            let mut p = Hero::new(7, String::new(), 0);
            p.enemy = 1;
            p.gear = [1, 2, 3, 0, 0, 0, 0, 0, 0];
            p.bot = true;
            let dt = 1. / fps as f32;
            let mut a = Action::rested();
            p.windup = 0.96;
            a.advance(&p, dt, Vec2::ZERO);
            p.windup = 0.;
            p.attack = 0.212;
            p.blocking = true;
            a.advance(&p, dt, Vec2::ZERO);
            assert!(a.cut(&p, true).force > 0.99 && a.guard < 0.01);
            for _ in 0..fps / 5 {
                p.attack = (p.attack - dt).max(0.);
                a.advance(&p, dt, Vec2::ZERO);
            }
            assert!(a.guard > 0.95);
            p.bot = false;
            p.blocking = false;
            p.attack = 0.21;
            a.advance(&p, dt, Vec2::ZERO);
            assert!(a.origin.is_some() && a.guard < 0.90);
            for slot in [2, 0] {
                p.slot = slot;
                p.attack = 0.212;
                a.advance(&p, dt, Vec2::ZERO);
                for _ in 0..fps / 12 {
                    p.attack = (p.attack - dt).max(0.);
                    a.advance(&p, dt, Vec2::ZERO);
                }
                assert!(a.cut(&p, true).force > 0.67, "{fps} Hz, slot {slot}");
            }
        }
    }
    #[test]
    fn chained_paths_retain_grip_continuity_on_fast_and_slow_displays() {
        for fps in [30, 60, 120, 240] {
            let mut p = Hero::new(7, String::new(), 0);
            p.enemy = 1;
            p.gear = [1, 2, 3, 0, 0, 0, 0, 0, 0];
            let mut action = Action::rested();
            let mut mask = 0;
            let mut held = 0;
            let dt = 1. / fps as f32;
            let mut prev = action.view();
            for i in 0..fps * 3 {
                p.attack = (p.attack - dt).max(0.);
                if i < fps * 2 && i % (fps / 10) == 0 && p.attack <= 0.11 {
                    p.attack = 0.22;
                }
                action.advance(&p, dt, Vec2::ZERO);
                let pose = action.view();
                let rate = pose.hand.distance(prev.hand) / dt;
                assert!(pose.rotation().is_normalized() && pose.hand.is_finite());
                assert!(rate < 11.5, "{fps} Hz frame {i} grip {rate}");
                assert!(
                    pose.rotation().angle_between(prev.rotation()).abs() < dt * 40. + 0.001,
                    "{fps} Hz frame {i} rotation"
                );
                if i > fps / 3 && i < fps * 2 {
                    mask |= 1 << action.track;
                    if action.cut(&p, true).weight > 0.85 {
                        held += 1;
                    }
                }
                prev = pose;
            }
            assert_eq!(mask, 15, "all four trajectories must play at {fps} Hz");
            assert!(held > fps, "must continue through the sequence");
            assert!(prev.hand.distance(READY.hand) < 1e-5);
        }
    }
    #[test]
    fn interruption_discards_every_queued_cut() {
        for slot in [0, 1, 2] {
            let mut p = Hero::new(7, String::new(), 0);
            p.enemy = 1;
            p.gear = [1, 2, 3, 0, 0, 0, 0, 0, 0];
            let mut a = Action::rested();
            for i in 0..40 {
                p.attack = if matches!(i, 0 | 7) {
                    0.22
                } else {
                    (p.attack - 1. / 60.).max(0.)
                };
                if i == 8 {
                    assert!(a.pending);
                }
                p.slot = if (8..19).contains(&i) { slot } else { 0 };
                p.blocking = slot == 0 && (8..19).contains(&i);
                a.advance(&p, 1. / 60., Vec2::ZERO);
                if i >= 8 {
                    assert!(!a.pending);
                }
            }
            assert!(a.view().hand.distance(READY.hand) < 0.003);
            assert_eq!(a.cut(&p, true).weight, 0.);
        }
    }
    #[test]
    fn bot_winds_up_before_the_contact_frame_and_finishes_the_cut() {
        let mut p = Hero::new(7, String::new(), 0);
        p.bot = true;
        p.gear[0] = 1;
        let mut a = Action::rested();
        p.windup = 0.5;
        a.advance(&p, 1. / 60., Vec2::ZERO);
        let tell = a.cut(&p, true);
        assert!(tell.wind > 0.94 && tell.force == 0.);
        p.windup = 0.;
        p.attack = 0.22;
        a.advance(&p, 1. / 60., Vec2::ZERO);
        let contact = a.cut(&p, true);
        assert!(contact.weight > 0.95 && contact.force > 0.8);
        p.attack = 0.;
        for _ in 0..22 {
            a.advance(&p, 1. / 60., Vec2::ZERO);
        }
        assert!(a.cut(&p, true).weight < 0.001);
        p.windup = 0.93;
        a.advance(&p, 1. / 60., Vec2::ZERO);
        let return_cut = a.cut(&p, true);
        assert_ne!(return_cut.sign, contact.sign);
        p.windup = 0.;
        p.attack = 0.22;
        a.advance(&p, 1. / 60., Vec2::ZERO);
        assert_eq!(a.cut(&p, true).sign, return_cut.sign);
    }
    #[test]
    fn jitter_inputs_respect_the_current_arc_and_play_the_return() {
        let mut a = Action::rested();
        let mut p = Hero::new(2, "".into(), 0);
        let mut changes = 0;
        let mut last = 0.;
        for i in 0..100 {
            p.attack = if i < 60 && i % 7 == 0 {
                0.22
            } else {
                (p.attack - 1. / 60.).max(0.)
            };
            a.advance(&p, 1. / 60., Vec2::ZERO);
            let cut = a.cut(&p, true);
            assert!((cut.weight - last).abs() < 0.45, "cut {i} {cut:?}");
            if cut.sign < 0. && cut.weight > 0.8 {
                changes += 1;
            }
            last = cut.weight;
        }
        assert!(changes > 3);
        assert_eq!(last, 0.);
    }
}
