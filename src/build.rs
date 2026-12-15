//! The same solid bounds drive rendering, aiming and movement in Creative Build.
mod save;
use crate::{
    game::{look, Hero, Input},
    platforms::Deck,
};
use macroquad::prelude::*;

pub const MEADOW: f32 = 1.;
pub const WORLD_RADIUS: f32 = 143.;
const ISLAND_TOP: f32 = 5.;
const STOCK: [u32; 3] = [u32::MAX; 3];
const MATERIALS: [&str; 3] = ["Stone", "Oak", "Rope"];
const BUILD_REACH: f32 = 5.;
const REPEAT: f32 = 0.2;
const LIMIT: i32 = 144;
const HEIGHT: i32 = 48;

fn ramp(x: f32, start: f32, end: f32) -> f32 {
    let s = ((x - start) / (end - start)).clamp(0., 1.);
    s * s * (3. - 2. * s)
}

/// Shared Creative ground profile for movement, construction and the valley renderer.
/// The visible terrain must call this same function to keep the walk surface aligned.
pub fn terrain_height(xz: Vec2) -> f32 {
    let r = xz.length();
    if r <= 32. {
        return MEADOW;
    }
    let a = xz.x.atan2(xz.y);
    let ridge = (0.56 + 0.44 * (3. * a + 0.4).sin())
        * (0.5 + 0.5 * (0.052 * r + 2.2 * a.cos()).sin());
    let land = (0.32 + (r - 26.) * 0.08).clamp(0., 4.7);
    let apron = ramp((r - 29.) / 9., 0., 1.) * ramp((128. - r) / 30., 0., 1.);
    let raw = land
        + apron
            * (2.9
                + 6.4 * ridge
                + 2.2 * (r * 0.108 + 1.7 * a.sin()).sin()
                + 1.1 * (r * 0.264 - 4.7 * a.cos()).sin());
    let y = (raw - 11. * (-((xz.x / 18.).powi(2) + ((xz.y + 70.) / 31.).powi(2)) * 1.5).exp())
        .max(0.22);
    let spur = (a * 13. + r * 0.074).sin() * 2.2
        + (a * 29. - r * 0.19).cos() * 1.4
        + (a * 5. + 0.9).sin() * 4.8;
    let crest = ramp(r, 87., 128.)
        * (13.5 + spur + 4. * ridge)
        * (1. - 0.67 * ramp(-a.cos(), 0.62, 1.));
    MEADOW + (y - MEADOW) * ramp(r, 32., 41.) + crest
}

fn terrain_block_base(cell: IVec2) -> i32 {
    let x = cell.x as f32;
    let z = cell.y as f32;
    [vec2(0.03, 0.03), vec2(0.97, 0.03), vec2(0.03, 0.97), vec2(0.97, 0.97), vec2(0.5, 0.5)]
        .into_iter()
        .map(|offset| terrain_height(vec2(x, z) + offset))
        .fold(MEADOW, f32::max)
        .ceil() as i32
}

fn in_build_bounds(cell: IVec3) -> bool {
    (-LIMIT..LIMIT).contains(&cell.x)
        && (-LIMIT..LIMIT).contains(&cell.z)
        && vec2(cell.x as f32 + 0.5, cell.z as f32 + 0.5).length() <= WORLD_RADIUS - 0.5
        && (MEADOW as i32..HEIGHT).contains(&cell.y)
}

fn valid_cell(cell: IVec3) -> bool {
    in_build_bounds(cell) && cell.y >= terrain_block_base(ivec2(cell.x, cell.z))
}

fn islands() -> [Deck; 3] {
    [-15., 0., 15.].map(|x| Deck::new(vec3(x, ISLAND_TOP, 0.), vec3(8., ISLAND_TOP - MEADOW, 8.)))
}
fn meadow() -> Deck {
    let side = 2. * LIMIT as f32;
    Deck::new(Vec3::Y * MEADOW, vec3(side, 1., side))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    // Integer coordinates are the minimum corner of a one-metre cube.
    cell: IVec3,
    kind: u8,
}
impl Block {
    fn deck(self) -> Deck {
        let min = self.cell.as_vec3();
        Deck {
            min,
            max: min + Vec3::ONE,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Hit {
    at: Vec3,
    face: Vec3,
    surface: Deck,
    placed: Option<usize>,
}
impl Hit {
    // Bias into the hit box first, then advance exactly one cell along the
    // outward face. Aiming along a seam cannot move to the wrong neighbour.
    fn cell(self) -> IVec3 {
        let p = self.at.clamp(
            self.surface.min + Vec3::splat(0.0001),
            self.surface.max - Vec3::splat(0.0001),
        );
        p.floor().as_ivec3() + self.face.as_ivec3()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Place,
    Break,
}

pub struct Sandbox {
    blocks: Vec<Block>,
    storage: save::Storage,
    history: save::History,
    pub confirm_clear: bool,
    stock: [u32; 3],
    pub selected: u8,
    notice: String,
    notice_until: f32,
    held_action: Option<Action>,
    next_repeat: f32,
    stroke: f32,
}
impl Default for Sandbox {
    fn default() -> Self {
        Self {
            blocks: Vec::new(),
            storage: save::Storage::default(),
            history: save::History::default(),
            confirm_clear: false,
            stock: STOCK,
            selected: 1,
            notice: String::new(),
            notice_until: 0.,
            held_action: None,
            next_repeat: 0.,
            stroke: 0.,
        }
    }
}
impl Sandbox {
    fn decks(&self) -> Vec<Deck> {
        std::iter::once(meadow())
            .chain(islands())
            .chain(self.blocks.iter().copied().map(Block::deck))
            .collect()
    }
    pub fn spawn(&mut self, hero: &mut Hero) {
        self.confirm_clear = false;
        self.stroke = 0.;
        hero.build_mode = true;
        hero.build_decks = self.decks();
        let mut p = islands()[0].top() + vec3(-0.75, 0., 0.5);
        // Returning to the island stays safe even if you built on the spawn.
        for deck in &hero.build_decks {
            if deck.overlaps(p) {
                p.y = p.y.max(deck.max.y);
            }
        }
        hero.pos = p;
        hero.vel = Vec3::ZERO;
        hero.kb = Vec3::ZERO;
        hero.running = false;
        hero.low = 0.;
        hero.jump_pending = false;
        hero.buffer_jump = 0.;
        hero.takeoff = 0.;
        hero.fall_step = 0.;
        hero.airborne_motion = false;
        hero.yaw = std::f32::consts::FRAC_PI_2;
        hero.pitch = -0.365;
        hero.input = Input {
            yaw: hero.yaw,
            pitch: hero.pitch,
            ..Default::default()
        };
        self.cancel_action();
    }
    fn ray_box(origin: Vec3, dir: Vec3, bounds: Deck) -> Option<(f32, Vec3)> {
        let mut near = f32::NEG_INFINITY;
        let mut far = f32::INFINITY;
        let mut face = Vec3::ZERO;
        for axis in [1, 0, 2] {
            if dir[axis].abs() < 1e-6 {
                // The high face belongs to the next cell on a shared seam.
                if origin[axis] < bounds.min[axis] || origin[axis] >= bounds.max[axis] {
                    return None;
                }
                continue;
            }
            let a = (bounds.min[axis] - origin[axis]) / dir[axis];
            let b = (bounds.max[axis] - origin[axis]) / dir[axis];
            if a.min(b) > near {
                near = a.min(b);
                face = -dir[axis].signum() * Vec3::AXES[axis];
            }
            far = far.min(a.max(b));
            if far <= near {
                return None;
            }
        }
        (near >= 0. && far > 0.).then_some((near, face))
    }
    fn terrain_hit(&self, eye: Vec3, dir: Vec3) -> Option<(f32, Hit)> {
        let gap = |t: f32| {
            let p = eye + dir * t;
            (p.y - terrain_height(p.xz()), p)
        };
        let (mut prev, _) = gap(0.);
        let slices = 32;
        for i in 1..=slices {
            let far = BUILD_REACH * i as f32 / slices as f32;
            let (next, _) = gap(far);
            if prev > 0. && next <= 0. {
                let (mut near, mut far) = (BUILD_REACH * (i - 1) as f32 / slices as f32, far);
                for _ in 0..9 {
                    let mid = (near + far) * 0.5;
                    if gap(mid).0 > 0. {
                        near = mid;
                    } else {
                        far = mid;
                    }
                }
                let t = (near + far) * 0.5;
                let (_, at) = gap(t);
                if at.xz().length() > WORLD_RADIUS {
                    return None;
                }
                let cell = ivec2(at.x.floor() as i32, at.z.floor() as i32);
                let top = terrain_block_base(cell);
                let min = vec3(cell.x as f32, top as f32 - 1., cell.y as f32);
                return Some((
                    t,
                    Hit {
                        at,
                        face: Vec3::Y,
                        surface: Deck {
                            min,
                            max: min + Vec3::ONE,
                        },
                        placed: None,
                    },
                ));
            }
            prev = next;
        }
        None
    }

    fn ray(&self, eye: Vec3, dir: Vec3) -> Option<Hit> {
        std::iter::once(meadow())
            .chain(islands())
            .map(|deck| (deck, None))
            .chain(
                self.blocks
                    .iter()
                    .enumerate()
                    .map(|(i, b)| (b.deck(), Some(i))),
            )
            .filter_map(|(surface, placed)| {
                let (t, face) = Self::ray_box(eye, dir, surface)?;
                (t <= BUILD_REACH).then_some((
                    t,
                    Hit {
                        at: eye + dir * t,
                        face,
                        surface,
                        placed,
                    },
                ))
            })
            .chain(self.terrain_hit(eye, dir))
            .min_by(|a, b| {
                a.0.total_cmp(&b.0)
                    .then_with(|| b.1.placed.is_some().cmp(&a.1.placed.is_some()))
            })
            .map(|(_, hit)| hit)
    }
    fn hit(&self, hero: &Hero) -> Option<Hit> {
        self.ray(hero.eye(), look(hero.yaw, hero.pitch))
    }
    pub fn aim_point(&self, hero: &Hero) -> Vec3 {
        self.hit(hero).map_or_else(
            || hero.eye() + look(hero.yaw, hero.pitch) * BUILD_REACH,
            |h| h.at,
        )
    }
    pub fn chase_arm(&self, eye: Vec3, arm: Vec3) -> Vec3 {
        let dir = arm.normalize_or_zero();
        self.ray(eye, dir).map_or(arm, |h| {
            dir * arm.length().min((eye.distance(h.at) - 0.18).max(0.05))
        })
    }
    fn notice(&mut self, text: &str) {
        self.notice = text.into();
        self.notice_until = 2.5;
    }
    pub fn tick(&mut self, dt: f32) {
        self.confirm_clear = false;
        self.notice_until = (self.notice_until - dt).max(0.);
        self.next_repeat = (self.next_repeat - dt).max(0.);
        self.stroke = (self.stroke - dt).max(0.);
    }
    fn available(&self, block: Block) -> Result<(), &'static str> {
        let cell = block.cell;
        if !in_build_bounds(cell) {
            return Err("Outside the build area");
        }
        if cell.y < terrain_block_base(ivec2(cell.x, cell.z)) {
            return Err("The terrain blocks this space");
        }
        let p = block.deck().center();
        if islands()
            .iter()
            .any(|d| p.cmpge(d.min).all() && p.cmplt(d.max).all())
            || self.blocks.iter().any(|b| b.cell == cell)
        {
            return Err("Space occupied");
        }
        if block.kind as usize >= MATERIALS.len() {
            return Err("Choose a material");
        }
        Ok(())
    }
    fn candidate(&self, feet: Vec3, hit: Hit) -> Result<Block, &'static str> {
        let b = Block {
            cell: hit.cell(),
            kind: self.selected,
        };
        self.available(b)?;
        if b.deck().intersects_body(feet) {
            return Err("Step back to leave room for the block");
        }
        Ok(b)
    }
    fn apply(&mut self, hero: &mut Hero, hit: Option<Hit>, action: Action) -> Option<u8> {
        let Some(hit) = hit else {
            self.notice("Aim at a nearby surface");
            return None;
        };
        let kind = match action {
            Action::Place => {
                let b = match self.candidate(hero.pos, hit) {
                    Ok(b) => b,
                    Err(reason) => {
                        self.notice(reason);
                        return None;
                    }
                };
                self.remember();
                self.blocks.push(b);
                b.kind
            }
            Action::Break => {
                let Some(i) = hit.placed else {
                    self.notice("Only placed blocks can be removed");
                    return None;
                };
                self.remember();
                let b = self.blocks.remove(i);
                b.kind
            }
        };
        self.sync_build(hero);
        self.notice_until = 0.;
        self.stroke = REPEAT;
        Some(kind)
    }
    pub fn select(&mut self, keys: &[KeyCode]) {
        let wheel = mouse_wheel().1;
        if let Some(i) = keys.iter().take(3).position(|&key| is_key_pressed(key)) {
            self.selected = i as u8;
        } else if wheel.abs() > 0.01 {
            self.selected = (self.selected + if wheel > 0. { 2 } else { 1 }) % 3;
        }
    }
    pub fn cancel_action(&mut self) {
        self.held_action = None;
        self.next_repeat = 0.;
    }
    // Exercise the real crouch, collision, eye ray and stock during the
    // Windows package capture. No construction is injected into the scene.
    pub fn bridge_preview(&mut self, hero: &mut Hero) {
        use crate::game::STEP;
        hero.input = Input {
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -80.5_f32.to_radians(),
            shift: true,
            z: -1.,
            ..Default::default()
        };
        let mut cooldown = 0.;
        for _ in 0..1800 {
            hero.walk(STEP);
            assert!(
                (hero.pos.y - ISLAND_TOP).abs() < 0.001,
                "lost footing while bridging"
            );
            if hero.pos.x > -1.8 {
                break;
            }
            cooldown -= STEP;
            if cooldown > 0. {
                continue;
            }
            self.selected = match self.blocks.len() {
                0 | 6 => 0,
                3 => 2,
                _ => 1,
            };
            if let Some(h) = self.hit(hero) {
                if let Ok(b) = self.candidate(hero.pos, h) {
                    assert_eq!(b.cell, ivec3(-11 + self.blocks.len() as i32, 4, 0));
                    self.apply(hero, Some(h), Action::Place).unwrap();
                    cooldown = REPEAT;
                }
            }
        }
        assert!(islands()[1].supports(hero.pos));
        assert_eq!(self.stock, STOCK);
        hero.input = Input {
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -0.38,
            ..Default::default()
        };
        for _ in 0..48 {
            hero.walk(STEP);
        }
        self.stroke = 0.;
    }
    pub fn input(&mut self, hero: &mut Hero, eye: Vec3, c: Input) -> Option<crate::audio::Cue> {
        // Only a fresh press can start a hold, so clicking a menu button
        // never destroys a block when the pointer is recaptured.
        let button = |action| match action {
            Action::Place => MouseButton::Right,
            Action::Break => MouseButton::Left,
        };
        let pressed = [Action::Break, Action::Place]
            .into_iter()
            .find(|&a| is_mouse_button_pressed(button(a)));
        if let Some(a) = pressed {
            self.held_action = Some(a);
            self.next_repeat = 0.;
        } else if self
            .held_action
            .is_some_and(|a| !is_mouse_button_down(button(a)))
        {
            self.cancel_action();
        }
        if let Some(action) = self.held_action.filter(|_| self.next_repeat <= 0.) {
            self.next_repeat = REPEAT;
            let hit = self.ray(eye, look(c.yaw, c.pitch));
            // A held click can spend several frames crossing the top of the
            // last piece. Don't flash an error until a new deliberate press.
            if pressed.is_none()
                && !hit.is_some_and(|h| match action {
                    Action::Place => self.candidate(hero.pos, h).is_ok(),
                    Action::Break => h.placed.is_some(),
                })
            {
                return None;
            }
            let kind = self.apply(hero, hit, action)?;
            return Some(crate::audio::build_edit(kind, action == Action::Break));
        }
        None
    }
    fn outline(g: &mut crate::graphics::Graphics, deck: Deck, thickness: f32, colour: u32) {
        let half = deck.size() * 0.5 + Vec3::splat(0.005);
        for axis in 0..3 {
            let along = Vec3::AXES[axis] * half[axis];
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    let q =
                        deck.center() + Vec3::AXES[u] * half[u] * i + Vec3::AXES[v] * half[v] * j;
                    g.rod(q - along, q + along, thickness, colour);
                }
            }
        }
    }
    fn piece(g: &mut crate::graphics::Graphics, at: Vec3, r: Quat, size: f32, kind: u8) {
        // The construction shader draws the same joinery at hand scale and
        // world scale. Bindings lie flush with the physical cubic bounds.
        g.masonry(at, Vec3::splat(size), r, 12. + kind as f32, 1.08);
    }
    pub fn render(&self, g: &mut crate::graphics::Graphics, hero: &Hero, _time: f32) {
        for d in islands() {
            g.masonry(d.center(), d.size(), Quat::IDENTITY, 15., 1.09);
        }
        for &b in &self.blocks {
            Self::piece(g, b.deck().center(), Quat::IDENTITY, 1., b.kind);
        }
        if let Some(hit) = self.hit(hero) {
            if let Some(index) = hit.placed {
                Self::outline(g, self.blocks[index].deck(), 0.007, 0x26201b);
            }
            let ghost = Block {
                cell: hit.cell(),
                kind: self.selected,
            };
            let tone = if self.candidate(hero.pos, hit).is_ok() {
                0x93f5ca
            } else {
                0xff8069
            };
            Self::outline(g, ghost.deck(), 0.014, tone);
        }
    }
    pub fn hand_motion(&self) -> f32 {
        (self.stroke / REPEAT * std::f32::consts::PI).sin()
    }
    pub fn carry(g: &mut crate::graphics::Graphics, grip: Vec3, yaw: f32, kind: u8, push: f32) {
        let rotation =
            Quat::from_rotation_y(-yaw + 0.28) * Quat::from_rotation_x(0.08 - 0.36 * push);
        Self::piece(
            g,
            grip + rotation * vec3(-0.02, 0.127, -0.043),
            rotation,
            0.232,
            kind,
        );
    }
    pub fn held(&self, g: &mut crate::graphics::Graphics, anchor: Vec3, rotation: Quat) {
        Self::piece(
            g,
            anchor + rotation * vec3(-0.018, 0.105, -0.045),
            rotation,
            0.148,
            self.selected,
        );
    }
    pub fn inventory(&mut self, u: &crate::ui::Ui) {
        u.fade();
        u.frame(330., 150., 620., 405., 0x100f10, 0xe6c388);
        u.label("Bridge materials", 640., 198., 40., 0xe6c388);
        u.label(
            "Place and remove any material freely",
            640.,
            234.,
            17.,
            0xf5ead3,
        );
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
            u.label(MATERIALS[i], x + 82., 318., 20., 0xf5ead3);
            u.label("∞ available", x + 82., 354., 17., 0xdccbab);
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
    pub fn hud(&self, u: &crate::ui::Ui, hero: &Hero, autorun: bool, auto_sprint: bool) {
        use crate::ui::{CREAM, GOLD, NIGHT};
        u.shade(24., 24., 308., 103., NIGHT, 0.90, 0.35, false);
        u.rect(24., 24., 3., 103., GOLD);
        u.text("Creative Build", 44., 48., 25., CREAM, false);
        u.text(
            &format!("{} placed    /    unlimited blocks", self.blocks.len()),
            44.,
            80.,
            17.,
            GOLD,
            false,
        );
        let sprint = if auto_sprint {
            "Z   Auto-sprint ON"
        } else {
            "Z   Auto-sprint OFF"
        };
        u.text(
            sprint,
            44.,
            105.,
            15.,
            if auto_sprint { GOLD } else { CREAM },
            false,
        );
        u.text(
            if autorun { "N   Run ON" } else { "N   Run OFF" },
            206.,
            105.,
            15.,
            if autorun { GOLD } else { CREAM },
            false,
        );
        if self.save_warning() {
            u.shade(24., 130., 325., 30., NIGHT, 0.90, 0.55, false);
            u.text(self.save_status(), 42., 145., 15., 0xffad94, false);
        }
        u.shade(945., 24., 310., 115., NIGHT, 0.36, 0.89, false);
        u.label(
            "Right click   Place     Left click   Break",
            1100.,
            43.,
            17.,
            CREAM,
        );
        u.label(
            "1–3 or scroll   Select     E   Inventory",
            1100.,
            69.,
            16.,
            GOLD,
        );
        u.label(
            "C   Return to island      Esc   Menu",
            1100.,
            94.,
            16.,
            CREAM,
        );
        u.label("U   Undo       Y   Redo", 1100., 119., 16., GOLD);
        for (i, name) in MATERIALS.iter().enumerate() {
            let x = 431. + i as f32 * 142.;
            let active = self.selected as usize == i;
            u.frame(
                x,
                640.,
                134.,
                57.,
                if active { 0x493928 } else { NIGHT },
                if active { GOLD } else { 0x756754 },
            );
            if active {
                u.rect(x, 639., 134., 3., GOLD);
            }
            u.text(
                &format!("{}   {name}", i + 1),
                x + 12.,
                668.,
                18.,
                if active { GOLD } else { CREAM },
                false,
            );
            u.label("∞", x + 110., 668., 19., CREAM);
        }
        let hint = if self.notice_until > 0. {
            &self.notice
        } else if hero.pos.y < ISLAND_TOP - 0.1 {
            "Free-roam valley    /    C returns to the island"
        } else if hero.input.shift
            && self.hit(hero).is_some_and(|h| {
                h.face.y == 0.
                    && h.cell().y + 1 == hero.pos.y.round() as i32
                    && self.candidate(hero.pos, h).is_ok()
            })
        {
            "Level bridge    /    Right-click to extend"
        } else if hero.input.shift
            && self
                .ray(hero.eye(), look(hero.yaw, -80.5_f32.to_radians()))
                .is_some_and(|h| h.face.y == 0. && h.cell().y + 1 == hero.pos.y.round() as i32)
        {
            if hero.pitch > -80.5_f32.to_radians() {
                "Look almost straight down at the exposed side"
            } else {
                "Raise your aim slightly towards the rim"
            }
        } else if hero.input.shift && hero.pitch < -0.7 {
            "Hold Shift and back up to the very edge"
        } else if self.blocks.is_empty() {
            "To bridge, face the island and back up with Shift"
        } else {
            ""
        };
        if !hint.is_empty() {
            u.shade(420., 588., 440., 32., NIGHT, 0.83, 0.61, false);
            u.label(hint, 640., 604., 17., CREAM);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starts_with_three_islands_and_unlimited_building_materials() {
        let b = Sandbox::default();
        assert_eq!(islands().len(), 3);
        assert!(b.blocks.is_empty());
        assert_eq!(b.stock, STOCK);
        assert_eq!(b.decks().len(), islands().len() + 1);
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
        let hit = b.hit(&h).expect("starting island surface");
        let target = b.candidate(h.pos, hit).unwrap();
        assert_eq!(target.deck().min.y, hit.surface.max.y);
        b.selected = 1;
        b.apply(&mut h, Some(hit), Action::Place);
        assert_eq!(b.stock, STOCK);
        let placed = *b.blocks.last().unwrap();
        assert_eq!(target, placed);
        let aim = placed.deck().center() - Vec3::Y * 0.25 - h.eye();
        h.yaw = aim.x.atan2(-aim.z);
        h.pitch = aim.y.atan2(aim.xz().length());
        let hit = b.hit(&h).unwrap();
        assert_eq!(hit.placed.map(|i| b.blocks[i]), Some(placed));
        b.apply(&mut h, Some(hit), Action::Break);
        assert_eq!(b.stock, STOCK);
    }

    #[test]
    fn placement_follows_each_face_even_at_negative_coordinates() {
        let base = Block {
            cell: ivec3(-10, 6, -2),
            kind: 1,
        };
        let mut b = Sandbox::default();
        b.blocks.push(base);
        for axis in Vec3::AXES {
            for sign in [-1., 1.] {
                let normal = axis * sign;
                let origin = base.deck().center() + normal * 2.;
                let hit = b.ray(origin, -normal).unwrap();
                assert_eq!(hit.placed, Some(0));
                assert_eq!(hit.cell(), base.cell + normal.as_ivec3());
                assert_eq!(hit.face, normal);
            }
        }
        for i in 0..80 {
            assert!(b
                .available(Block {
                    cell: ivec3(-21 + i / 16, 9, i % 16 - 8),
                    kind: (i % 3) as u8
                })
                .is_ok());
        }
    }
    #[test]
    fn crouching_backwards_bridges_the_whole_gap_without_falling_or_building_up() {
        let mut b = Sandbox::default();
        let mut h = Hero::new(1, String::new(), 0);
        b.spawn(&mut h);
        b.bridge_preview(&mut h);
    }
    #[test]
    fn build_islands_support_walks_jumps_and_landings() {
        let b = Sandbox::default();
        let start = islands()[0].top();
        let mut h = Hero::new(7, "Builder".into(), 0);
        h.build_mode = true;
        h.build_decks = b.decks();
        h.pos = start;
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
