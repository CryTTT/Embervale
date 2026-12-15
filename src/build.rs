//! Small local bridge-building sandbox used to prototype future island modes.
use crate::{
    game::{Hero, Input},
    platforms::Deck,
};
use macroquad::prelude::*;
pub const MEADOW: f32 = 1.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub x: i16,
    pub y: i8,
    pub z: i16,
    pub kind: u8,
    pub fixed: bool,
}
#[derive(Clone, Debug)]
pub struct Sandbox {
    pub blocks: Vec<Block>,
    pub stock: [u8; 3],
    pub selected: u8,
    pub notice: String,
    notice_until: f64,
}
impl Default for Sandbox {
    fn default() -> Self {
        let mut blocks = Vec::new();
        for &(x0, z0) in &[(-9i16, -1i16), (-1i16, -1i16), (7i16, -1i16)] {
            for dx in 0..4 {
                for dz in 0..4 {
                    blocks.push(Block {
                        x: x0 + dx,
                        y: 0,
                        z: z0 + dz,
                        kind: 0,
                        fixed: true,
                    });
                }
            }
        }
        Self {
            blocks,
            stock: [22, 30, 12],
            selected: 1,
            notice: "Three supports. Span the gaps with a bridge.".into(),
            notice_until: 0.,
        }
    }
}
impl Sandbox {
    const UNIT: f32 = 2.;
    const BASE: f32 = 4.35;
    const STEP: f32 = 0.65;
    pub fn center(b: Block) -> Vec3 {
        vec3(
            b.x as f32 * Self::UNIT,
            Self::BASE + b.y as f32 * Self::STEP + Self::STEP * 0.5,
            b.z as f32 * Self::UNIT,
        )
    }
    pub fn deck(b: Block) -> Deck {
        Deck::new(
            Self::center(b) + Vec3::Y * (Self::STEP * 0.5),
            vec3(Self::UNIT, Self::STEP, Self::UNIT),
        )
    }
    pub fn decks(&self) -> Vec<Deck> {
        let mut decks = Vec::with_capacity(self.blocks.len() + 1);
        // A shallow meadow below the raised supports gives the build sandbox
        // a real landing surface instead of a textured but non-colliding void.
        decks.push(Deck::new(Vec3::Y * MEADOW, vec3(44., 1., 44.)));
        decks.extend(self.blocks.iter().copied().map(Self::deck));
        decks
    }
    pub fn counts(&self) -> [u8; 3] {
        self.stock
    }
    fn ray_box(origin: Vec3, dir: Vec3, b: Block) -> Option<(f32, Vec3)> {
        let c = Self::center(b);
        let h = vec3(1., Self::STEP * 0.5, 1.);
        let lo = c - h;
        let hi = c + h;
        let (mut near, mut far) = (-f32::INFINITY, f32::INFINITY);
        let mut normal = Vec3::ZERO;
        for axis in 0..3 {
            if dir[axis].abs() < 1e-6 {
                if origin[axis] < lo[axis] || origin[axis] > hi[axis] {
                    return None;
                }
                continue;
            }
            let a = (lo[axis] - origin[axis]) / dir[axis];
            let b = (hi[axis] - origin[axis]) / dir[axis];
            let (t, n) = if a < b {
                (a, -Vec3::AXES[axis])
            } else {
                (b, Vec3::AXES[axis])
            };
            if t > near {
                near = t;
                normal = n
            }
            far = far.min(a.max(b));
            if near > far {
                return None;
            }
        }
        if far < 0. {
            None
        } else if near < 0. {
            Some((far, -normal))
        } else {
            Some((near, normal))
        }
    }
    pub fn target(&self, hero: &Hero) -> Option<Block> {
        let f = vec3(
            hero.yaw.sin() * hero.pitch.cos(),
            hero.pitch.sin(),
            -hero.yaw.cos() * hero.pitch.cos(),
        )
        .normalize_or_zero();
        let eye = hero.eye();
        let (_, _, face) = self
            .blocks
            .iter()
            .filter_map(|&b| Self::ray_box(eye, f, b).map(|(t, n)| (t, b, n)))
            .filter(|(t, _, _)| *t < 9.)
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let mut cell = self
            .blocks
            .iter()
            .filter_map(|&b| Self::ray_box(eye, f, b).map(|(t, _)| (t, b)))
            .filter(|(t, _)| *t < 9.)
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        if face.x.abs() > 0.5 {
            cell.x += face.x.signum() as i16;
        } else if face.z.abs() > 0.5 {
            cell.z += face.z.signum() as i16;
        } else {
            cell.y += face.y.signum() as i8;
        }
        Some(cell)
    }
    pub fn pick(&self, hero: &Hero) -> Option<Block> {
        let f = vec3(
            hero.yaw.sin() * hero.pitch.cos(),
            hero.pitch.sin(),
            -hero.yaw.cos() * hero.pitch.cos(),
        )
        .normalize_or_zero();
        self.blocks
            .iter()
            .filter_map(|&b| Self::ray_box(hero.eye(), f, b).map(|(t, _)| (t, b)))
            .filter(|(t, _)| *t < 9.)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, b)| b)
    }
    fn notice(&mut self, s: &str) {
        self.notice = s.into();
        self.notice_until = 2.5;
    }
    pub fn tick(&mut self, dt: f32) {
        self.notice_until = (self.notice_until - dt as f64).max(0.);
    }
    pub fn place(&mut self, h: &mut Hero) {
        let Some(b) = self.target(h) else {
            self.notice("Look at a block or island edge");
            return;
        };
        if self.blocks.len() >= 112 {
            self.notice("Bridge limit reached");
            return;
        }
        let k = self.selected as usize;
        if self.stock[k] == 0 {
            self.notice("No blocks of this type left");
            return;
        }
        if b.x.abs() > 10 || b.z.abs() > 10 || !(-2..=12).contains(&b.y) {
            self.notice("Out of building range");
            return;
        }
        if self
            .blocks
            .iter()
            .any(|q| q.x == b.x && q.y == b.y && q.z == b.z)
        {
            self.notice("Space is occupied");
            return;
        }
        let d = Self::deck(b);
        if d.intersects_body(h.pos + Vec3::Y * 0.1) {
            self.notice("Step away from the block you are placing");
            return;
        }
        self.blocks.push(Block {
            kind: self.selected,
            fixed: false,
            ..b
        });
        self.stock[k] -= 1;
        h.build_decks = self.decks();
        self.notice("Block placed");
    }
    pub fn remove(&mut self, h: &mut Hero) {
        let Some(hit) = self.pick(h) else {
            self.notice("Aim at a placed block");
            return;
        };
        if hit.fixed {
            self.notice("Island foundations are fixed");
            return;
        }
        if let Some(i) = self.blocks.iter().position(|b| *b == hit) {
            let b = self.blocks.remove(i);
            self.stock[b.kind as usize] = self.stock[b.kind as usize].saturating_add(1);
            h.build_decks = self.decks();
            self.notice("Block returned to inventory");
        }
    }
    pub fn input(&mut self, h: &mut Hero, c: Input) {
        h.input = c;
        h.input.attack = false;
        h.input.hold = false;
        if c.attack {
            self.place(h)
        }
        if c.hold {
            self.remove(h)
        }
    }
    pub fn render(&self, g: &mut crate::graphics::Graphics, hero: &Hero, time: f32) {
        for (i, &x) in [-14., 2., 18.].iter().enumerate() {
            g.masonry(
                vec3(x, 3.58, 0.),
                vec3(9.0, 1.55, 9.0),
                Quat::IDENTITY,
                3.,
                0.77,
            );
            g.masonry(
                vec3(x, 4.39, 0.),
                vec3(8.12, 0.08, 8.12),
                Quat::IDENTITY,
                5.,
                0.89,
            );
            for side in [-1., 1.] {
                g.rod(
                    vec3(x + side * 3.78, 4.43, -3.78),
                    vec3(x + side * 3.78, 4.43, 3.78),
                    0.027,
                    if i == 0 { 0x86ddcb } else { 0xc4a368 },
                );
                g.rod(
                    vec3(x - 3.78, 4.43, side * 3.78),
                    vec3(x + 3.78, 4.43, side * 3.78),
                    0.027,
                    0xc4a368,
                );
            }
        }
        for b in &self.blocks {
            let at = Self::center(*b);
            let (material, shade) = match b.kind {
                0 => (3., 0.92),
                1 => (4., 1.04),
                _ => (5., 0.96),
            };
            g.masonry(
                at,
                vec3(1.96, Self::STEP, 1.96),
                Quat::IDENTITY,
                material,
                shade,
            );
            if !b.fixed && b.kind == 2 {
                g.rod(
                    at - Vec3::X * 0.74 + Vec3::Y * 0.332,
                    at + Vec3::X * 0.74 + Vec3::Y * 0.332,
                    0.019,
                    0xb99b6a,
                );
                g.rod(
                    at - Vec3::Z * 0.74 + Vec3::Y * 0.332,
                    at + Vec3::Z * 0.74 + Vec3::Y * 0.332,
                    0.019,
                    0xb99b6a,
                );
            }
        }
        if let Some(b) = self.target(hero) {
            let c = Self::center(b);
            let x = 0.99;
            let y = Self::STEP * 0.51;
            let tone = if b.x.abs() <= 10
                && b.z.abs() <= 10
                && (-2..=12).contains(&b.y)
                && !self
                    .blocks
                    .iter()
                    .any(|q| q.x == b.x && q.y == b.y && q.z == b.z)
            {
                0x98e1c1
            } else {
                0xef9281
            };
            let corners = [
                vec3(-x, -y, -x),
                vec3(x, -y, -x),
                vec3(x, -y, x),
                vec3(-x, -y, x),
                vec3(-x, y, -x),
                vec3(x, y, -x),
                vec3(x, y, x),
                vec3(-x, y, x),
            ];
            for (a, d) in [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 0),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 4),
                (0, 4),
                (1, 5),
                (2, 6),
                (3, 7),
            ] {
                g.rod(c + corners[a], c + corners[d], 0.025, tone);
            }
        }
        let _ = time;
    }
    pub fn held(&self, g: &mut crate::graphics::Graphics, anchor: Vec3, rotation: Quat) {
        let material = [3., 4., 5.][self.selected.min(2) as usize];
        g.masonry(
            anchor + rotation * vec3(0., 0.17, -0.12),
            vec3(0.14, 0.14, 0.14),
            rotation,
            material,
            0.96,
        );
    }
    pub fn inventory(&mut self, u: &crate::ui::Ui) {
        u.fade();
        u.frame(330., 150., 620., 405., 0x100f10, 0xe6c388);
        u.label("Bridge materials", 640., 198., 40., 0xe6c388);
        u.label(
            "Limited stock returns when a placed block is removed",
            640.,
            234.,
            17.,
            0xf5ead3,
        );
        let counts = self.counts();
        for i in 0..3 {
            let x = 365. + i as f32 * 183.;
            let active = self.selected as usize == i;
            u.frame(
                x,
                280.,
                164.,
                142.,
                if active { 0x514333 } else { 0x23211e },
                if active { 0xe6c388 } else { 0x6a604e },
            );
            u.label(["STONE", "OAK", "ROPE"][i], x + 82., 318., 20., 0xf5ead3);
            u.label(&format!("{} left", counts[i]), x + 82., 354., 17., 0xdccbab);
            if u.button(
                &format!("Select  {}", i + 1),
                x + 16.,
                376.,
                132.,
                36.,
                active,
            ) {
                self.selected = i as u8;
            }
        }
        u.label(
            "Press 1–3 to choose quickly.  E or Esc to return.",
            640.,
            482.,
            19.,
            0xe6c388,
        );
    }
    pub fn hud(&self, u: &crate::ui::Ui) {
        let count = self.counts();
        u.shade(24., 24., 322., 104., 0x100f10, 0.91, 0.55, false);
        u.rect(24., 24., 3., 104., 0xe6c388);
        u.text("BRIDGEWORKS", 44., 49., 24., 0xf5ead3, false);
        u.text(
            &format!(
                "Stone   {}     Timber   {}     Rope   {}",
                count[0], count[1], count[2]
            ),
            44.,
            79.,
            18.,
            0xdccbab,
            false,
        );
        u.shade(430., 642., 420., 59., 0x100f10, 0.86, 0., false);
        for i in 0..3 {
            let x = 520. + i as f32 * 102.;
            let active = self.selected as usize == i;
            u.frame(
                x - 37.,
                648.,
                73.,
                44.,
                if active { 0x514333 } else { 0x171717 },
                if active { 0xe6c388 } else { 0x6a604e },
            );
            u.label(
                &format!("{}  {}", i + 1, ["STONE", "OAK", "ROPE"][i]),
                x,
                670.,
                13.,
                if active { 0xffdc9a } else { 0xe5ded2 },
            );
        }
        u.shade(282., 105., 716., 46., 0x100f10, 0.84, 0.22, false);
        u.label(
            "Place  Left click       Remove  Right click       Material  1–3       Esc  Menu",
            640.,
            128.,
            19.,
            0xf5ead3,
        );
        if self.notice_until > 0. || self.blocks.len() == 48 {
            u.shade(423., 160., 434., 35., 0x100f10, 0.82, 0., false);
            u.label(
                &format!("{}    /    {} blocks", self.notice, self.blocks.len() - 48),
                640.,
                178.,
                17.,
                0xe6c388,
            );
        }
    }
    #[cfg(test)]
    pub fn assert_connected(&self) -> bool {
        use std::collections::HashSet;
        let mut seen: HashSet<_> = self
            .blocks
            .iter()
            .filter(|b| b.fixed)
            .map(|b| (b.x, b.y, b.z))
            .collect();
        if seen.is_empty() {
            return false;
        }
        loop {
            let before = seen.len();
            for b in &self.blocks {
                if [
                    (-1, 0, 0),
                    (1, 0, 0),
                    (0, -1, 0),
                    (0, 1, 0),
                    (0, 0, -1),
                    (0, 0, 1),
                ]
                .iter()
                .any(|d| seen.contains(&(b.x + d.0, b.y + d.1, b.z + d.2)))
                {
                    seen.insert((b.x, b.y, b.z));
                }
            }
            if seen.len() == before {
                return seen.len() == self.blocks.len();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starts_with_three_islands_and_small_finite_inventory() {
        let b = Sandbox::default();
        assert_eq!(b.blocks.len(), 48);
        assert_eq!(b.stock, [22, 30, 12]);
        assert!(b.assert_connected());
        assert_eq!(b.counts(), [22, 30, 12]);
    }
    #[test]
    fn build_action_notices_expire_without_needing_a_graphics_context() {
        let mut b = Sandbox::default();
        b.notice("Block placed");
        b.tick(1.);
        assert!((b.notice_until - 1.5).abs() < 1e-6);
        b.tick(2.);
        assert_eq!(b.notice_until, 0.);
    }
    #[test]
    fn placements_are_adjacent_bounded_and_reversible() {
        let mut b = Sandbox::default();
        let mut h = Hero::new(1, String::new(), 0);
        h.build_mode = true;
        h.build_decks = b.decks();
        h.pos = vec3(-14., 5., 0.);
        h.yaw = std::f32::consts::FRAC_PI_2;
        h.pitch = -0.55;
        let mut staged = false;
        for _ in 0..8 {
            let Some(target) = b.target(&h) else {
                h.pitch = 0.06;
                continue;
            };
            if b.blocks
                .iter()
                .any(|v| v.x == target.x && v.y == target.y && v.z == target.z)
            {
                h.pitch = 0.10;
                continue;
            }
            b.selected = 1;
            b.place(&mut h);
            staged = true;
            break;
        }
        assert!(staged);
        assert_eq!(b.stock[1], 29);
        assert!(b.assert_connected());
        let placed = *b.blocks.last().unwrap();
        let aim = Sandbox::center(placed) - Vec3::Y * 0.25 - h.eye();
        h.yaw = aim.x.atan2(-aim.z);
        h.pitch = aim.y.atan2(aim.xz().length());
        assert_eq!(b.pick(&h), Some(placed));
        b.remove(&mut h);
        assert_eq!(b.stock[1], 30);
    }

    #[test]
    fn build_islands_support_walks_jumps_and_landings() {
        let b = Sandbox::default();
        let start = b
            .blocks
            .iter()
            .find(|p| p.x == -7 && p.z == 0)
            .copied()
            .unwrap();
        let mut h = Hero::new(7, "Builder".into(), 0);
        h.build_mode = true;
        h.build_decks = b.decks();
        h.pos = Sandbox::center(start) + Vec3::Y * 0.325;
        h.yaw = std::f32::consts::FRAC_PI_2;
        h.input = Input {
            yaw: h.yaw,
            x: 1.,
            ..Default::default()
        };
        for _ in 0..36 {
            h.walk(crate::game::STEP);
        }
        assert!(h.build_decks.iter().any(|d| d.supports(h.pos)));

        h.input.x = 0.;
        h.input.jump = true;
        for _ in 0..12 {
            h.walk(crate::game::STEP);
        }
        assert!(h.pos.y > 5.2, "jump should leave the island deck");
        h.input.jump = false;
        for _ in 0..120 {
            h.walk(crate::game::STEP);
        }
        assert!(
            h.build_decks.iter().any(|d| d.supports(h.pos)),
            "the player should land on the solid island"
        );
    }
}
