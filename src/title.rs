use super::*;

impl Ui {
    pub(super) fn plate(
        &self,
        msg: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        primary: bool,
        hot: bool,
    ) {
        let tone = if primary {
            if hot {
                0xffe4ae
            } else {
                GOLD
            }
        } else if hot {
            0x493c2d
        } else {
            0x101114
        };
        let line = if primary || hot { 0xf6d79d } else { 0x83745e };
        self.translucent(x, y, w, h, tone, if primary { 1. } else { 0.80 });
        self.shade(
            x,
            y,
            w,
            h,
            if primary { 0x80501e } else { 0x6e5736 },
            0.,
            if primary { 0.23 } else { 0.19 },
            true,
        );
        self.rect(x, y, w, 1.2, line);
        self.rect(x, y + h - 1.2, w, 1.2, line);
        if primary {
            self.diamond(x + 16., y + h * 0.5, 3.3, 0x5d492b);
            self.diamond(x + w - 16., y + h * 0.5, 3.3, 0x5d492b);
        }
        let size = if primary {
            (h * 0.51).min(26.)
        } else {
            (h * 0.46).min(21.)
        };
        self.label(
            msg,
            x + w * 0.5,
            y + h * 0.5,
            size,
            if primary { NIGHT } else { CREAM },
        );
    }

    pub fn menu(
        &self,
        name: &str,
        skin: usize,
        mode: &mut usize,
        difficulty: Difficulty,
        launch: crate::game::Launch,
        active: bool,
    ) -> u8 {
        let left = -self.x / self.s;
        let top = -self.y / self.s;
        let height = screen_height() / self.s;
        let width = screen_width() / self.s;
        self.shade(left, top, 472. - left, height, 0x060809, 0.965, 0.72, false);
        self.shade(472., top, 200., height, 0x060809, 0.72, 0., false);
        self.shade(left, top, width, 119., 0x050608, 0.47, 0., true);
        self.shade(left, 513., width, 207. - top, 0x070709, 0., 0.98, true);
        let pressed = active && is_mouse_button_pressed(MouseButton::Left);
        let mut event = 0;
        let action = |msg: &str, x: f32, y: f32, w: f32, h: f32, primary: bool| {
            let hover = active && self.over(x, y, w, h);
            self.plate(msg, x, y, w, h, primary, hover);
            hover && pressed
        };
        let x = 62.;
        let w = 362.;
        self.text("Embervale", x - 4., 76., 84., CREAM, false);
        self.shade(x, 133., w * 0.48, 1.5, GOLD, 0.1, 1., false);
        self.diamond(x + w * 0.5, 133., 5.6, GOLD);
        self.shade(x + w * 0.52, 133., w * 0.48, 1.5, GOLD, 1., 0.1, false);
        self.text("D U E L    M O D E", x, 172., 16., GOLD, false);
        for k in 0..3 {
            let y = 195. + k as f32 * 73.;
            let on = *mode == k;
            let hot = active && self.over(x, y, w, 67.);
            if on || hot {
                self.shade(
                    x,
                    y,
                    w,
                    67.,
                    0xa97a42,
                    if on { 0.47 } else { 0.25 },
                    0.,
                    false,
                );
                self.rect(x, y, 2., 67., GOLD);
                self.shade(x, y, w, 1., 0xc1a67e, 0.8, 0., false);
                self.shade(x, y + 66., w, 1., 0xc1a67e, 0.7, 0., false);
                if on {
                    self.diamond(x + w - 18., y + 34., 5., GOLD);
                }
            }
            self.icon(k, x + 37., y + 33., 45.);
            self.text(
                MODES[k],
                x + 80.,
                y + 22.,
                25.,
                if on { GOLD } else { CREAM },
                false,
            );
            self.text(
                ["Sword, bow and fishing rod", "Bows only", "Swords only"][k],
                x + 81.,
                y + 48.,
                17.,
                0xcbc3b4,
                false,
            );
            if hot && pressed {
                *mode = k;
            }
        }
        self.text("P R A C T I C E    L E V E L", x, 439., 16., GOLD, false);
        for (i, level) in Difficulty::ALL.into_iter().enumerate() {
            let dx = x + i as f32 * ((w + 4.) * 0.25);
            let ww = (w - 12.) * 0.25;
            let on = level == difficulty;
            let hot = active && self.over(dx, 457., ww, 39.);
            self.translucent(
                dx,
                457.,
                ww,
                39.,
                if on {
                    0x59452d
                } else if hot {
                    0x413b31
                } else {
                    0x23211e
                },
                0.88,
            );
            self.label(
                level.label(),
                dx + ww * 0.5,
                476.,
                18.,
                if on { 0xffdfaa } else { CREAM },
            );
            self.rect(
                dx,
                495.,
                ww,
                if on { 2. } else { 1. },
                if on { GOLD } else { 0x665943 },
            );
            if hot && pressed {
                event = 12 + i as u8;
            }
        }
        if action("Practice duel", x, 513., w, 54., true) {
            event = 1
        }
        if action("Explore lobby", x, 580., 195., 43., false) {
            event = 2
        }
        if action("Sky Trail", x + 207., 580., 155., 43., false) {
            event = 11
        }
        if action("Creative Build",x,628.,w,36.,false){
            event=18
        }
        if action("Host online", 748., 34., 166., 43., true) {
            event = 3
        }
        if action("Join online", 924., 34., 158., 43., false) {
            event = 4
        }
        if action("LAN", 1092., 34., 76., 43., false) {
            event = 17
        }
        if action("F11", 1178., 34., 62., 43., false) {
            event = 5
        }
        let px = 805.;
        #[cfg(skinned)]
        let classes = ["Paladin", "Archer", "Vanguard"];
        #[cfg(not(skinned))]
        let classes = ["Sun Knight", "Wildwood Ranger", "Star Mage"];
        self.label(classes[skin], px, 616., 36., CREAM);
        self.shade(px - 167., 616., 85., 1., GOLD, 0., 0.84, false);
        self.shade(px + 82., 616., 85., 1., GOLD, 0.84, 0., false);
        if action("<", px - 163., 644., 45., 41., false) {
            event = 6
        }
        if action(name, px - 108., 644., 216., 41., false) {
            event = 7
        }
        if action(">", px + 118., 644., 45., 41., false) {
            event = 8
        }
        let profile = if launch == crate::game::Launch::Classic {
            "Knockback    /    Classic 1.8"
        } else {
            "Knockback    /    Low lift"
        };
        if action(profile, 993., 646., 245., 41., false) {
            event = 16
        }
        if action("Controls", x, 672., 144., 39., false) {
            event = 9
        }
        if action("Quit", x + 154., 672., 93., 39., false) {
            event = 10
        }
        self.text(
            concat!("BUILD   ", env!("CARGO_PKG_VERSION")),
            x + 270.,
            697.,
            15.,
            0xc6b797,
            false,
        );
        if active {
            event
        } else {
            0
        }
    }
}
