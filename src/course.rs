use crate::game::*;
use crate::platforms::{self, Deck};
use macroquad::prelude::*;
use std::sync::LazyLock;
pub const FINISH: usize = 120;
pub const INTERVAL: usize = 10;

// Ascending circuits with alternate approach angles and no moving targets.
// Long jumps have room to run up. Narrow beams demand a different line.
static DECKS: LazyLock<[Deck; FINISH + 1]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let n = i as f32;
        let u = n / FINISH as f32;
        let checkpoint = i % INTERVAL == 0;
        let a = n * std::f32::consts::TAU / 40.;
        let bend = (n * 1.32).sin() * (0.46 + 1.05 * u);
        let radius = 19.35 + 4.05 * u + bend;
        let y = 15. + n * 0.239 + (0.20 + u * 0.204) * (n * 1.19).sin();
        let width = 2.31 - u * 1.04;
        let (mut x, mut z) = if checkpoint {
            (3.08, 3.08)
        } else if i >= 22 && matches!(i % 10, 3 | 6 | 7) {
            let across = (1.20 - u * 0.39).max(0.82);
            if a.cos().abs() > a.sin().abs() {
                (width + 0.37, across)
            } else {
                (across, width + 0.37)
            }
        } else if i % 10 == 8 && i >= 40 {
            (width * 0.84, width * 0.84)
        } else {
            (width, width)
        };
        if i % 10 == 5 && !checkpoint {
            x += 0.17;
            z += 0.17;
        }
        Deck::new(
            vec3(a.sin() * radius, y, a.cos() * radius),
            vec3(x, if checkpoint { 0.72 } else { 0.48 }, z),
        )
    })
});

pub fn deck(i: usize) -> Deck {
    DECKS[i.min(FINISH)]
}
pub fn facing(i: usize) -> (f32, f32) {
    let index = i.min(FINISH - 1);
    let d = deck(index + 1).top() - deck(index).top();
    (d.x.atan2(-d.z), -0.34)
}

impl Hero {
    pub fn floor_height(&self) -> f32 {
        if let Some(i) = self.course {
            deck(i).max.y
        } else if self.build_mode {
            self.build_decks
                .iter()
                .filter(|d| d.max.y <= self.pos.y + 0.001 && d.overlaps(self.pos))
                .map(|d| d.max.y)
                .fold(crate::build::terrain_height(self.pos.xz()), f32::max)
        } else {
            0.
        }
    }
    pub fn course_spawn(&mut self, step: Option<usize>) {
        self.course = step;
        self.trail_best = step.unwrap_or(0);
        self.respawns = self.respawns.wrapping_add(1);
        self.kb = Vec3::ZERO;
        self.vel = Vec3::ZERO;
        self.takeoff = 0.;
        self.fall_step = 0.;
        self.jump_pending = false;
        self.buffer_jump = 0.;
        self.airborne_motion = false;
        self.running = false;
        self.spent = false;
        self.sprint_delay = 0.;
        self.low = 0.;
        self.attack = 0.;
        if let Some(i) = step {
            self.pos = deck(i).top();
            (self.yaw, self.pitch) = facing(i);
        } else {
            self.pos = forward(self.id as f32 * 2.4) * 3.8;
            self.yaw = self.id as f32 * 2.4 + std::f32::consts::PI;
            self.pitch = -0.06;
        }
        self.input = Input {
            yaw: self.yaw,
            pitch: self.pitch,
            ..Default::default()
        };
    }
    pub fn on_course_ground(&self, i: usize) -> bool {
        self.vel.y <= 0. && deck(i).supports(self.pos)
    }
    pub fn move_on_decks(&mut self, before: Vec3, decks: &[Deck]) -> Option<usize> {
        let step = platforms::sweep(before, self.pos, decks, self.input.shift);
        self.pos = step.pos;
        for axis in 0..3 {
            if step.contact[axis] {
                self.vel[axis] = 0.;
                self.kb[axis] = 0.;
            }
        }
        if step.contact[1] || step.floor.is_some() {
            self.vel.y = 0.;
            self.fall_step = 0.;
            self.takeoff = 0.;
        }
        step.floor
    }
    pub fn land_on_course(&mut self, before: Vec3, _previous: usize) {
        let previous = self.floor_height();
        if let Some(i) = self.move_on_decks(before, &DECKS[..]) {
            self.course = Some(i);
            if i == self.trail_best + 1 {
                self.trail_best = i;
                if i % INTERVAL == 0 {
                    self.checkpoint = self.checkpoint.max(i);
                }
            }
        } else if self.pos.y < previous - 3.5 {
            self.course_spawn(Some(self.checkpoint));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_gap_is_reachable_with_normal_movement() {
        let mut precision = 0;
        let mut failed = vec![];
        for i in 0..FINISH {
            let mut ok = false;
            // Use a real acceleration and sprint jump. Longer takeoffs
            // must remain physically on the starting deck when jumping.
            for run in [7, 3, 12, 17, 21, 24, 29, 33, 37] {
                let mut p = Hero::new(1, "Runner".into(), 0);
                p.course_spawn(Some(i));
                p.input.z = 1.;
                p.input.sprint = true;
                for _ in 0..run {
                    p.walk(STEP)
                }
                if !p.on_course_ground(i) {
                    continue;
                }
                p.input.jump = true;
                for _ in 0..90 {
                    p.walk(STEP);
                    p.input.jump = false;
                    if p.course == Some(i + 1) && p.on_course_ground(i + 1) {
                        if run != 7 {
                            precision += 1;
                        }
                        ok = true;
                        break;
                    }
                }
                if ok {
                    break;
                }
            }
            if !ok {
                failed.push(i);
            }
        }
        assert!(failed.is_empty(), "unreachable jumps {failed:?}");
        assert!(
            precision >= 6,
            "only {precision} jumps demand a timing change"
        );
    }
    #[test]
    fn all_decks_support_backtracking_and_precise_edges() {
        for i in 0..=FINISH {
            let d = deck(i);
            let edge = d.top() + Vec3::X * d.size().x * 0.5;
            assert!(d.overlaps(edge + Vec3::X * 0.29));
            assert!(!d.overlaps(edge + Vec3::X * 0.31));
            let mut p = Hero::new(1, String::new(), 0);
            let from = (i + 2).min(FINISH);
            p.course_spawn(Some(from));
            p.checkpoint = from / INTERVAL * INTERVAL;
            let checkpoint = p.checkpoint;
            p.pos = d.top() - Vec3::Y * 0.02;
            p.vel.y = -5.;
            p.land_on_course(d.top() + Vec3::Y * 0.12, from);
            assert_eq!(p.course, Some(i));
            assert_eq!(p.checkpoint, checkpoint);
            assert!(p.on_course_ground(i));
        }
    }
    #[test]
    fn a_skipped_gate_is_still_solid_but_does_not_advance_the_respawn() {
        let mut p = Hero::new(1, String::new(), 0);
        p.course_spawn(Some(8));
        p.pos = deck(10).top();
        p.land_on_course(p.pos + Vec3::Y, 8);
        assert!(p.on_course_ground(10));
        assert_eq!(p.checkpoint, 0);
    }
    #[test]
    fn a_tap_just_before_landing_is_buffered_once() {
        let mut p = Hero::new(1, String::new(), 0);
        p.course_spawn(Some(4));
        p.pos.y += 0.05;
        p.vel.y = -5.;
        p.input.jump = true;
        p.walk(STEP);
        p.input.jump = false;
        for _ in 0..4 {
            p.walk(STEP)
        }
        assert!(p.vel.y > 0.);
        assert_eq!(p.buffer_jump, 0.);
    }
    #[test]
    fn falling_keeps_checkpoint_queue_and_matchmaking() {
        let mut w = World::default();
        for id in 1..=2 {
            w.act(id, Cmd::Join(format!("Runner{id}"), 0))
        }
        w.act(1, Cmd::Queue(0));
        w.act(1, Cmd::Course);
        w.p[0].course_spawn(Some(19));
        w.p[0].pos = deck(20).top() + Vec3::Y * 0.001;
        w.update(STEP);
        assert_eq!(w.p[0].checkpoint, 20);
        w.p[0].pos.x += 4.;
        for _ in 0..100 {
            w.update(STEP)
        }
        assert_eq!(w.p[0].course, Some(19));
        assert_eq!(w.p[0].checkpoint,20);
        // A real open drop, radially outside both nearby decks.
        w.p[0].pos.z-=5.;
        for _ in 0..100 {w.update(STEP)}
        assert_eq!(w.p[0].pos, deck(20).top());
        assert!(w.p[0].queue);
        w.act(2, Cmd::Queue(0));
        assert!(w.p[0].course.is_none() && w.p[0].enemy == 2);
    }
}
