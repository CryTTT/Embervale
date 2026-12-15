//! Solid boxes shared by Sky Trail and Creative Build. The position of a
//! player is the centre of the soles. Expand the boxes by the player body
//! and sweep that point through the entire tick, including edge crossings.
use crate::game::{PLAYER_HALF_WIDTH, PLAYER_HEIGHT};
use macroquad::prelude::*;
const EPS: f32 = 0.00008;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deck {
    pub min: Vec3,
    pub max: Vec3,
}
impl Deck {
    pub fn new(top: Vec3, size: Vec3) -> Self {
        let half = vec3(size.x * 0.5, 0., size.z * 0.5);
        Self {
            min: top - half - Vec3::Y * size.y,
            max: top + half,
        }
    }
    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
    pub fn size(self) -> Vec3 {
        self.max - self.min
    }
    pub fn top(self) -> Vec3 {
        vec3(self.center().x, self.max.y, self.center().z)
    }
    fn bounds(self) -> (Vec3, Vec3) {
        let foot = vec3(PLAYER_HALF_WIDTH, 0., PLAYER_HALF_WIDTH);
        (self.min - foot - Vec3::Y * PLAYER_HEIGHT, self.max + foot)
    }
    pub fn overlaps(self, p: Vec3) -> bool {
        let r = PLAYER_HALF_WIDTH - EPS;
        p.x > self.min.x - r && p.x < self.max.x + r && p.z > self.min.z - r && p.z < self.max.z + r
    }
    pub fn intersects_body(self, p: Vec3) -> bool {
        self.overlaps(p) && p.y < self.max.y - EPS && p.y + PLAYER_HEIGHT > self.min.y + EPS
    }
    pub fn supports(self, p: Vec3) -> bool {
        (self.max.y - p.y).abs() < 0.001 && self.overlaps(p)
    }
}

#[derive(Debug)]
pub struct Motion {
    pub pos: Vec3,
    pub contact: [bool; 3],
    pub floor: Option<usize>,
}

fn safe_edge(start: Vec3, end: Vec3, decks: &[Deck]) -> Vec3 {
    let floor = |p| decks.iter().any(|d| d.supports(p));
    if floor(end) {
        return end;
    }
    let mut result = start;
    // Slide along a ledge while crouched. Search independently along X
    // and Z to avoid sticking when approaching a corner diagonally.
    for axis in [0, 2] {
        let (mut safe, mut far) = (start[axis], end[axis]);
        result[axis] = far;
        if floor(result) {
            continue;
        }
        for _ in 0..12 {
            let mid = (safe + far) * 0.5;
            result[axis] = mid;
            if floor(result) {
                safe = mid
            } else {
                far = mid
            }
        }
        result[axis] = safe;
    }
    result
}

pub fn sweep(start: Vec3, mut end: Vec3, decks: &[Deck], sneak: bool) -> Motion {
    if sneak && (end.y - start.y).abs() < EPS && decks.iter().any(|d| d.supports(start)) {
        end = safe_edge(start, end, decks);
    }
    let mut pos = start;
    let mut contact = [false; 3];
    // Resolving one axis removes its remaining motion. At most three
    // faces can constrain a step, even when two meet at a corner.
    for _ in 0..3 {
        let delta = end - pos;
        let mut first = 1.00001;
        let mut hit = None;
        for &d in decks {
            let (min, max) = d.bounds();
            if pos.min(end).cmpgt(max + Vec3::splat(EPS)).any()
                || pos.max(end).cmplt(min - Vec3::splat(EPS)).any()
            {
                continue;
            }
            for axis in [1, 0, 2] {
                let speed = delta[axis];
                if speed.abs() < 1e-7 {
                    continue;
                }
                let face = if speed > 0. { min[axis] } else { max[axis] };
                let t = (face - pos[axis]) / speed;
                if t < -0.0001 || t >= first {
                    continue;
                }
                let cross = pos + delta * t;
                let inside = |j: usize| {
                    let v = cross[j];
                    // Coplanar faces between neighbouring blocks have no
                    // rim. Only a simultaneous motion INTO a corner counts.
                    (v > min[j] + EPS && v < max[j] - EPS)
                        || ((v - min[j]).abs() <= EPS && delta[j] > EPS)
                        || ((v - max[j]).abs() <= EPS && delta[j] < -EPS)
                };
                if inside((axis + 1) % 3) && inside((axis + 2) % 3) {
                    first = t.max(0.);
                    hit = Some((axis, face));
                }
            }
        }
        let Some((axis, face)) = hit else { break };
        pos += delta * first;
        pos[axis] = face;
        end[axis] = face;
        contact[axis] = true;
    }
    // Support is a physical property. Never narrow this search by the
    // player's route progress, checkpoint, facing, or rendering distance.
    let floor = if end.y <= start.y + EPS {
        decks.iter().position(|d| d.supports(end))
    } else {
        None
    };
    if let Some(i) = floor {
        end.y = decks[i].max.y;
    }
    Motion {
        pos: end,
        contact,
        floor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seams_do_not_block_walking_and_sneak_stops_at_outer_edge() {
        let d = [
            Deck::new(Vec3::ZERO, Vec3::ONE),
            Deck::new(Vec3::X, Vec3::ONE),
        ];
        let stop = sweep(Vec3::ZERO, Vec3::X * 1.3, &d, true);
        assert_eq!(stop.floor, Some(1));
        assert_eq!(stop.pos.x, 1.3);
        let edge = sweep(stop.pos, Vec3::X * 2., &d, true);
        assert!(edge.pos.x < 1.801 && edge.pos.x > 1.798);
        assert!(d[1].supports(edge.pos));
        assert_eq!(sweep(stop.pos, Vec3::X * 2., &d, false).floor, None);
    }
    #[test]
    fn sweep_checks_crossing_instead_of_end_and_handles_side_and_ceiling() {
        let d = [Deck::new(Vec3::ZERO, Vec3::ONE)];
        let grab = sweep(vec3(0.2, 0.1, 0.), vec3(1.1, -0.4, 0.), &d, false);
        assert_eq!(grab.pos.y, 0.);
        assert_eq!(grab.floor, None);
        let side = sweep(vec3(-1., -0.3, 0.), vec3(0., -0.3, 0.4), &d, false);
        assert_eq!(side.pos, vec3(-0.8, -0.3, 0.4));
        let head = sweep(vec3(0., -3., 0.), vec3(0., -2., 0.), &d, false);
        assert_eq!(head.pos.y, -1. - PLAYER_HEIGHT);
        assert!(head.contact[1]);
        let stack = [d[0], Deck::new(Vec3::Y * 3., Vec3::ONE)];
        let first = sweep(Vec3::Y * 4., Vec3::NEG_Y, &stack, false);
        assert_eq!(first.floor, Some(1));
    }
}
