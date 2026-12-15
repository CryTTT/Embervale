#[path = "duel_hud.rs"]
mod duel_hud;
#[path = "title.rs"]
mod title;
use crate::game::{Difficulty, Hero, MODES};
use crate::graphics::color as c;
use macroquad::prelude::*;
pub const CREAM: u32 = 0xf5ead3;
pub const GOLD: u32 = 0xe6c388;
pub const NIGHT: u32 = 0x100f10;
pub const BLUE: u32 = 0x292727;
pub struct Ui {
    font: Font,
    small: Font,
    pub s: f32,
    pub x: f32,
    pub y: f32,
}
pub fn image(bytes: &[u8]) -> Texture2D {
    Texture2D::from_file_with_format(bytes, None)
}
impl Ui {
    pub fn trail_hud(&self,me:&Hero,step:usize,autorun:bool,auto_sprint:bool) {
        use crate::course::{FINISH,INTERVAL};
        let section=match step {0..=39=>"The ramparts",40..=79=>"The spires",_=>"The crown"};
        self.shade(24.,24.,294.,88.,NIGHT,0.91,0.58,false);
        self.rect(24.,24.,3.,88.,GOLD);
        self.text(section,42.,48.,26.,CREAM,false);
        self.label(&format!("{step} / {FINISH}"),266.,48.,18.,GOLD);
        self.text(&format!("Sky Trail     /     Gate {} of 12",me.checkpoint/INTERVAL),42.,76.,17.,GOLD,false);
        for i in 0..INTERVAL {
            let on=step==FINISH || i<step%INTERVAL;
            self.rect(42.+i as f32*25.,94.,21.,3.,if on{GOLD}else{0x756754});
        }
        self.translucent(959.,25.,296.,38.,NIGHT,0.77);
        self.label(if me.checkpoint==FINISH{"G   Plaza       C   Run again"}else{"G   Plaza       C   Checkpoint"},1107.,44.,19.,CREAM);
        if me.queue || autorun {
            self.translucent(959.,66.,296.,32.,NIGHT,0.72);
            self.label(if me.queue{"Searching for a rival"}else{"N    Auto-run on"},1107.,82.,17.,GOLD);
        }
        if step==0 && me.vel.xz().length()<0.01 {
            self.translucent(24.,656.,355.,38.,NIGHT,0.74);
            self.label(if auto_sprint {"W   Sprint      Space   Jump"} else {"Ctrl + W   Sprint      Space   Jump"},201.,675.,19.,CREAM);
        }
    }
    pub fn new() -> Self {
        let small = std::env::var_os("WINDIR")
            .and_then(|root| {
                std::fs::read(std::path::PathBuf::from(root).join("Fonts/seguisb.ttf")).ok()
            })
            .and_then(|data| load_ttf_font_from_bytes(&data).ok())
            .unwrap_or_else(|| {
                load_ttf_font_from_bytes(include_bytes!("../assets/nunito.ttf")).unwrap()
            });
        let font = std::env::var_os("WINDIR")
            .and_then(|root| {
                std::fs::read(std::path::PathBuf::from(root).join("Fonts/georgia.ttf")).ok()
            })
            .and_then(|data| load_ttf_font_from_bytes(&data).ok())
            .unwrap_or_else(|| small.clone());
        Self {
            font,
            small,
            s: 1.,
            x: 0.,
            y: 0.,
        }
    }
    pub fn resize(&mut self) {
        self.s = (screen_width() / 1280.).min(screen_height() / 720.);
        self.x = (screen_width() - self.s * 1280.) * 0.5;
        self.y = (screen_height() - self.s * 720.) * 0.5
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, tone: u32) {
        draw_rectangle(
            self.x + x * self.s,
            self.y + y * self.s,
            w * self.s,
            h * self.s,
            c(tone),
        )
    }
    fn translucent(&self, x: f32, y: f32, w: f32, h: f32, tone: u32, a: f32) {
        let mut colour = c(tone);
        colour.a = a;
        draw_rectangle(
            self.x + x * self.s,
            self.y + y * self.s,
            w * self.s,
            h * self.s,
            colour,
        );
    }
    pub(crate) fn shade(&self, x: f32, y: f32, w: f32, h: f32, tone: u32, a: f32, b: f32, vertical: bool) {
        let mut mesh = Mesh {
            vertices: Vec::with_capacity(4),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        };
        for (s, t) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let mut col = c(tone);
            col.a = a + (b - a) * if vertical { t } else { s };
            let p = vec3(
                self.x + (x + s * w) * self.s,
                self.y + (y + t * h) * self.s,
                0.,
            );
            mesh.vertices.push(Vertex::new2(p, Vec2::ZERO, col));
        }
        draw_mesh(&mesh);
    }
    fn diamond(&self, x: f32, y: f32, r: f32, col: u32) {
        let p = vec2(self.x + x * self.s, self.y + y * self.s);
        let a = Vec2::X * r * self.s;
        let b = Vec2::Y * r * self.s;
        draw_triangle(p - a, p - b, p + a, c(col));
        draw_triangle(p - a, p + b, p + a, c(col));
    }
    pub fn reticle(&self, me:&Hero, rival: Option<&Hero>) {
        let center = vec2(screen_width(), screen_height()) * 0.5;
        let scale = self.s.clamp(0.8, 2.);
        let stroke = |v: Vec2, a: f32, b: f32, width: f32, tone: Color| {
            let p = center + v * a * scale;
            let q = center + v * b * scale;
            draw_line(p.x, p.y, q.x, q.y, width * scale, tone);
        };
        let inside=me.weapon()==1 && rival.is_some_and(|q|me.reaches(q));
        for v in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            stroke(v, 2., 10., 3.4, c(NIGHT));
            stroke(v, 3., 9., if inside{2.2}else{1.6}, if inside{c(0xffdb86)}else{WHITE});
        }
        if let Some(hit) = rival.and_then(|p| p.contact).filter(|h| h.age < 0.22) {
            use crate::game::Kind;
            let t = hit.age / 0.22;
            let (tint, label) = match hit.kind {
                Kind::Critical => (GOLD, "Critical"),
                Kind::Guard => (0xb6e2ff, "Blocked"),
                Kind::Rod => (0x8be4d9, "Interrupt"),
                Kind::Arrow => (0xf9da9b, ""),
                Kind::Strike => (0xffffe2, ""),
            };
            for v in [vec2(1., 1.), vec2(-1., 1.), vec2(1., -1.), vec2(-1., -1.)] {
                let mut tone = c(tint);
                tone.a = 1. - t * t;
                stroke(
                    v,
                    6. + 5. * t,
                    13. + 4. * t,
                    4.,
                    Color::new(0.04, 0.09, 0.12, tone.a * 0.76),
                );
                stroke(v, 6. + 5. * t, 13. + 4. * t, 2., tone);
            }
            if !label.is_empty() {
                self.label(label, 640., 421. + 4. * t, 20., tint)
            }
        }
    }
    pub fn fade(&self) {
        draw_rectangle(
            0.,
            0.,
            screen_width(),
            screen_height(),
            Color::new(0.016, 0.018, 0.02, 0.68),
        )
    }
    pub fn frame(&self, x: f32, y: f32, w: f32, h: f32, base: u32, rim: u32) {
        self.translucent(x - 2., y + 3., w + 4., h + 2., 0x040404, 0.44);
        self.translucent(x, y, w, h, base, 0.935);
        let accent = if rim == GOLD { GOLD } else { 0x8c785a };
        self.rect(x, y, w, 1.4, accent);
        self.rect(x, y + h - 1.4, w, 1.4, accent);
        self.shade(x, y, w, h.min(68.), 0xc19254, 0.081, 0., true);
    }
    pub fn text(&self, msg: &str, x: f32, y: f32, sz: f32, col: u32, center: bool) {
        let font = if sz < 32. { &self.small } else { &self.font };
        let size = (sz * 0.89 * self.s).round().max(9.) as u16;
        let dims = measure_text(msg, Some(font), size, 1.);
        let x = self.x + self.s * x - if center { dims.width * 0.5 } else { 0. };
        let y = self.y + y * self.s + dims.offset_y - dims.height * 0.5;
        for (offset, color) in [(if sz >= 24. { 2. } else { 1. }, 0x080707), (0., col)] {
            if offset > 0. && col == NIGHT {
                continue;
            }
            draw_text_ex(
                msg,
                x.round(),
                (y + offset * self.s).round(),
                TextParams {
                    font: Some(font),
                    font_size: size,
                    color: c(color),
                    ..Default::default()
                },
            );
        }
    }
    pub fn label(&self, msg: &str, x: f32, y: f32, sz: f32, col: u32) {
        self.text(msg, x, y, sz, col, true)
    }
    pub fn over(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (mx, my) = mouse_position();
        Rect::new(x, y, w, h).contains(vec2((mx - self.x) / self.s, (my - self.y) / self.s))
    }
    pub fn button(&self, msg: &str, x: f32, y: f32, w: f32, h: f32, primary: bool) -> bool {
        let hover = self.over(x, y, w, h);
        self.plate(msg, x, y, w, h, primary, hover);
        hover && is_mouse_button_pressed(MouseButton::Left)
    }
    pub fn icon(&self, kind: usize, x: f32, y: f32, z: f32) {
        let pt =
            |a: f32, b: f32| vec2(self.x + (x + a * z) * self.s, self.y + (y + b * z) * self.s);
        let stroke = |a: Vec2, b: Vec2, w: f32, col: u32| {
            draw_line(a.x, a.y, b.x, b.y, w * z * self.s, c(col))
        };
        if kind == 3 {
            stroke(pt(-0.33, 0.38), pt(0.13, -0.38), 0.095, 0x99623e);
            stroke(pt(0.13, -0.38), pt(0.29, 0.16), 0.022, CREAM);
            let dot = pt(0.29, 0.16);
            draw_circle(dot.x, dot.y, 0.09 * z * self.s, c(0xc45740));
        } else if kind == 1 {
            for j in 0..18 {
                let f = j as f32 / 18.;
                let g = f + 1. / 18.;
                let loc = |a: f32| {
                    pt(
                        -0.36 + a * 0.72 + 0.19 * (a * 3.14).sin(),
                        -0.36 + a * 0.72 - 0.19 * (a * 3.14).sin(),
                    )
                };
                stroke(loc(f), loc(g), 0.096, 0x8b4e21);
                stroke(loc(f), loc(g), 0.048, GOLD)
            }
            stroke(pt(-0.36, -0.36), pt(0.36, 0.36), 0.024, CREAM);
            stroke(pt(-0.36, 0.35), pt(0.27, -0.27), 0.052, 0xe7ab61);
            stroke(pt(-0.33, 0.32), pt(-0.16, 0.15), 0.105, 0x98836b);
            draw_triangle(
                pt(0.37, -0.37),
                pt(0.29, -0.13),
                pt(0.13, -0.29),
                c(0xc9ecff),
            );
        } else {
            for k in if kind == 2 { vec![1.] } else { vec![1., -1.] } {
                let grip = pt(-k * 0.31, 0.31);
                let tip = pt(k * 0.345, -0.345);
                stroke(grip, tip, 0.162, NIGHT);
                stroke(grip, tip, 0.093, 0xb06939);
                stroke(pt(-k * 0.11, 0.11), tip, 0.108, 0xbba57c);
                stroke(pt(-k * 0.11, 0.085), tip, 0.052, 0xfff8dd);
                stroke(pt(-k * 0.27, 0.01), pt(-k * 0.01, 0.27), 0.085, GOLD);
                let gem = pt(-k * 0.145, 0.145);
                draw_circle(
                    gem.x,
                    gem.y,
                    z * 0.052 * self.s,
                    c(if kind == 2 { 0xc66f4b } else { 0xd8b77e }),
                );
            }
        }
    }
}
