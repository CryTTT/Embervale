use crate::game::*;
use macroquad::prelude::*;
pub const FINISH: usize = 120;
pub const INTERVAL: usize = 10;

// Three ascending circuits over the plaza. The same geometry is used by the
// renderer, authoritative host, solo simulation and client prediction.
pub fn platform(i: usize) -> (Vec3, f32) {
    let a = i as f32 * std::f32::consts::TAU / 40.;
    let stage = (i / INTERVAL) as f32;
    let offset = (i as f32 * 1.26).sin() * (0.45 + stage * 0.085);
    let radius = 20. + stage * 0.35 + offset;
    let y = 15. + i as f32 * 0.235 + 0.22 * (i as f32 * 1.35).sin();
    let width = if i % INTERVAL == 0 {
        3.3
    } else {
        2.42 - stage * 0.058
    };
    (vec3(a.sin() * radius, y, a.cos() * radius), width)
}
pub fn facing(i: usize) -> (f32, f32) {
    let d = platform((i + 1).min(FINISH)).0 - platform(i).0;
    (d.x.atan2(-d.z), -0.32)
}
fn on_tile(pos: Vec3, i: usize) -> bool {
    let (at, w) = platform(i);
    (pos - at).xz().abs().max_element() <= w * 0.5 + PLAYER_HALF_WIDTH
}
impl Hero {
    pub fn floor_height(&self) -> f32 {
        self.course.map_or(0., |i| platform(i).0.y)
    }
    pub fn course_spawn(&mut self, step: Option<usize>) {
        self.course = step;
        self.respawns = self.respawns.wrapping_add(1);
        self.kb = Vec3::ZERO;
        self.vel = Vec3::ZERO;
        self.takeoff = 0.;
        self.fall_step = 0.;
        self.airborne_motion = false;
        self.running = false;
        self.spent = false;
        self.sprint_delay = 0.;
        if let Some(i) = step {
            self.pos = platform(i).0;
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
        (self.pos.y - self.floor_height()).abs() < 0.001 && self.vel.y <= 0. && on_tile(self.pos, i)
    }
    pub fn land_on_course(&mut self, before: Vec3, i: usize) {
        if self.vel.y > 0. {
            return;
        }
        for tile in (i..=(i + 1).min(FINISH)).rev() {
            let top = platform(tile).0.y;
            if before.y >= top && self.pos.y <= top && on_tile(self.pos, tile) {
                self.pos.y = top;
                self.vel.y = 0.;
                self.fall_step = 0.;
                self.course = Some(tile);
                if tile % INTERVAL == 0 {
                    self.checkpoint = tile
                }
                return;
            }
        }
        if self.pos.y < self.floor_height() - 3.5 {
            self.course_spawn(Some(self.checkpoint));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_gap_is_reachable_with_normal_movement() {
        for i in 0..FINISH {
            let mut p = Hero::new(1, "Runner".into(), 0);
            p.course_spawn(Some(i));
            p.input.z = 1.;
            p.input.sprint = true;
            for _ in 0..7 {
                p.walk(STEP)
            }
            p.input.jump = true;
            for _ in 0..90 {
                p.walk(STEP);
                p.input.jump = false;
                if p.course == Some(i + 1) {
                    break;
                }
            }
            assert_eq!(p.course, Some(i + 1), "gap {i}");
        }
    }
    #[test]
    fn a_platform_supports_the_same_width_as_the_player_body() {
        let (center, width) = platform(117);
        let edge = center + Vec3::X * width * 0.5;
        assert!(on_tile(edge + Vec3::X * 0.29, 117));
        assert!(!on_tile(edge + Vec3::X * 0.31, 117));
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
        w.p[0].pos = platform(20).0 + Vec3::Y * 0.001;
        w.update(STEP);
        assert_eq!(w.p[0].checkpoint, 20);
        w.p[0].pos.x += 4.;
        for _ in 0..100 {
            w.update(STEP)
        }
        assert_eq!(w.p[0].pos, platform(20).0);
        assert!(w.p[0].queue);
        w.act(2, Cmd::Queue(0));
        assert!(w.p[0].course.is_none() && w.p[0].enemy == 2);
    }
}
