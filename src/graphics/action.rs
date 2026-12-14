//! Local animation clock. Gameplay evaluates every click. A rapid sequence
//! can queue one return cut, without teleporting the hand back mid-stroke.
use super::*;

const PERIOD: f32 = 0.265;
pub(super) fn ramp(x: f32, start: f32, end: f32) -> f32 {
    let s = ((x - start) / (end - start)).clamp(0., 1.);
    s * s * (3. - 2. * s)
}
#[derive(Clone, Copy, Default)]
pub(super) struct Action {
    previous: f32,
    pending: bool,
    left: f32,
    alternate: bool,
    prepared: Option<bool>,
    since: f32,
    pub guard: f32,
    pub draw: f32,
    pub aim: f32,
    pub release: f32,
    pub lean: Vec2,
    pub traction: f32,
}
#[derive(Default, Debug, Copy, Clone)]
pub(super) struct Cut {
    pub travel: f32,
    pub weight: f32,
    pub wind: f32,
    pub force: f32,
    pub sign: f32,
}

impl Action {
    pub fn rested() -> Self {
        Self {
            since: 1.,
            traction: 1.,
            ..Default::default()
        }
    }
    pub fn advance(&mut self, p: &Hero, dt: f32, velocity: Vec2) {
        self.since += dt;
        let start = p.attack > self.previous + 0.004;
        self.previous = p.attack;
        self.left = (self.left - dt).max(0.);
        // Pick the side once at the start of the wind-up. Crossing the
        // combo timeout mid-cut should never flip the arm on the hit frame.
        if p.bot && p.windup > 0. && p.weapon() == 1 {
            self.prepared
                .get_or_insert(self.since < 0.51 && !self.alternate);
        } else if !start && !self.pending {
            self.prepared = None;
        }
        if start {
            self.pending = true;
        }
        if self.pending && self.left <= 0.001 {
            self.pending = false;
            self.alternate = self
                .prepared
                .take()
                .unwrap_or(self.since < 0.51 && !self.alternate);
            self.since = 0.;
            // A bot has already shown the lifting and loading part of the
            // sword arc before the authoritative strike lands.
            self.left = PERIOD * if p.bot && p.weapon() == 1 { 0.61 } else { 1. };
        }
        let guard = if p.blocking { 1. } else { 0. };
        self.guard +=
            (guard - self.guard) * (1. - (-dt * if p.blocking { 26. } else { 14. }).exp());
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

    pub fn cut(&self, p: &Hero, initialized: bool) -> Cut {
        let progress = if initialized {
            1. - self.left / PERIOD
        } else {
            1. - p.attack / 0.22
        };
        // A swing is readable well before contact. The hand rises, pauses
        // over the shoulder, then drives into the cut on the last third.
        let u = if p.bot && p.windup > 0. && p.weapon() == 1 {
            let t = p.windup;
            0.115 * ramp(t, 0., 0.44) + 0.275 * ramp(t, 0.50, 1.)
        } else {
            progress.clamp(0., 1.)
        };
        let weight = ramp(u, 0., 0.27) * (1. - ramp(u, 0.54, 1.));
        let travel = ramp(u, 0.085, 0.68);
        let alternate = self.prepared.unwrap_or(self.alternate);
        let sign = if alternate { -1. } else { 1. };
        Cut {
            wind: ramp(u, 0., 0.115) * (1. - ramp(u, 0.115, 0.29)),
            weight,
            force: ramp(u, 0.12, 0.32) * (1. - ramp(u, 0.32, 0.64)),
            travel: if alternate { 1. - travel } else { travel },
            sign,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        for _ in 0..15 {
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
        let mut a = Action {
            since: 1.,
            ..Default::default()
        };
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
