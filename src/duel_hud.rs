//! Thin, high-contrast HUD. Screen gradients fade out well before either
//! fighter's hands. The central reticle stays clear during a trade.
use super::*;

impl Ui {
    fn edge(&self, x: f32, y: f32, w: f32, h: f32, colour: u32, alpha: f32) {
        self.shade(x, y, w * 0.5, h, colour, 0., alpha, false);
        self.shade(x + w * 0.5, y, w * 0.5, h, colour, alpha, 0., false);
    }
    fn life(&self, x: f32, y: f32, w: f32, hp: i32, flash: f32, own: bool) {
        self.translucent(x - 2., y - 2., w + 4., 14., 0x100e0e, 0.95);
        self.rect(x, y, w, 10., 0x352628);
        let progress = hp.clamp(0, 100) as f32 * w * 0.01;
        let lost = if flash > 0. {
            (w - progress).min(w * 0.077) * (flash / 0.5).min(1.)
        } else {
            0.
        };
        if lost > 0. {
            self.rect(x + progress, y, lost, 10., 0xf4c981);
        }
        if progress > 0. {
            let colour = if flash > 0.42 {
                0xee8875
            } else if own {
                0xb5362a
            } else {
                0xa32924
            };
            self.rect(x, y, progress, 10., colour);
            self.shade(x, y, progress, 5., 0xffbf87, 0.49, 0., true);
            self.shade(x, y + 5., progress, 5., 0x420e11, 0., 0.48, true);
            self.rect(x + progress - 1., y, 1., 10., 0xffe2aa);
        }
        for tick in 1..10 {
            let dx = tick as f32 * w / 10.;
            self.translucent(x + dx - 0.8, y, 1.5, 10., 0x160e0c, 0.78);
        }
        self.rect(x, y - 2., w, 1., 0xc59e66);
        self.rect(x, y + 11., w, 1., 0x967c54);
        self.diamond(x - 3., y + 5., 4., GOLD);
        self.diamond(x + w + 3., y + 5., 4., GOLD);
    }
    pub fn duel_hud(&self, me: &Hero, rival: Option<&Hero>, slot: usize) {
        let w = screen_width() / self.s;
        let h = screen_height() / self.s;
        let left = (1280. - w) * 0.5;
        let top = (720. - h) * 0.5;
        let bottom = 720. - top;
        self.shade(left, top, w, 142., 0x070707, 0.53, 0., true);
        self.shade(left, bottom - 144., w, 144., 0x080807, 0., 0.68, true);
        if let Some(enemy) = rival {
            self.edge(339., top + 11., 602., 54., 0x10100e, 0.67);
            let name = if enemy.bot {
                format!("{}     /     {}", enemy.name, enemy.level.label())
            } else {
                enemy.name.clone()
            };
            self.text(&name, 474., top + 32., 22., CREAM, false);
            self.label(&format!("{} HP", enemy.hp), 778., top + 32., 19., GOLD);
            self.life(470., top + 49., 340., enemy.hp, enemy.flash, false);
            if enemy.waiting {
                self.edge(392., top + 79., 496., 36., 0x0b0c0c, 0.91);
                self.label("Move or attack to begin", 640., top + 96., 20., CREAM);
            } else if enemy.bot && me.result == 0 {
                use crate::game::Kind;
                let right = 1280. - left - 52.;
                let readout = |hit: Option<(Kind, u16)>| match hit {
                    Some((Kind::Rod, _)) => "Rod".to_string(),
                    Some((Kind::Arrow, _)) => "Arrow".to_string(),
                    Some((_, cm)) => format!("{:.2} m", cm as f32 / 100.),
                    None => "-".to_string(),
                };
                if me.score.received.is_some() || enemy.score.received.is_some() {
                    self.edge(right - 195., bottom - 99., 242., 77., 0x09090a, 0.76);
                    self.label(
                        "LAST HIT    /    EYE TO TARGET",
                        right - 74.,
                        bottom - 81.,
                        14.,
                        0xd0b998,
                    );
                    for (x, label, last) in [
                        (right - 133., "You", enemy.score.received),
                        (right - 14., "Rival", me.score.received),
                    ] {
                        self.label(label, x, bottom - 60., 15., 0xcbb896);
                        self.label(&readout(last), x, bottom - 39., 20., CREAM);
                    }
                }
            }
        }
        if me.combo >= 2 && me.combo_time > 0. {
            let x = 1280. - left - 114.;
            let remaining = (me.combo_time / 2.).clamp(0., 1.);
            self.edge(x - 132., top + 109., 264., 65., 0x0e0d0c, 0.81);
            self.label(
                &format!("{}  ×  COMBO", me.combo),
                x,
                top + 134.,
                24. + (remaining - 0.92).max(0.) * 55.,
                GOLD,
            );
            self.translucent(x - 62., top + 154., 124., 2.5, 0x14100e, 0.88);
            self.rect(x - 62., top + 154., 124. * remaining, 2.5, GOLD);
        }
        let x = left + 50.;
        self.text(&me.name, x, bottom - 90., 24., CREAM, false);
        self.label(&format!("{} HP", me.hp), x + 255., bottom - 90., 20., GOLD);
        self.life(x, bottom - 71., 286., me.hp, me.flash, true);
        let pace = if me.blocking {
            "Guard"
        } else if me.running {
            "Sprint"
        } else if me.low > 0.12 {
            "Sneak"
        } else if me.charge > 0. {
            "Drawing"
        } else {
            ""
        };
        self.text(MODES[me.mode], x, bottom - 37., 18., CREAM, false);
        if !pace.is_empty() {
            self.text(pace, x + 193., bottom - 37., 18., GOLD, false);
        }
        let mut slots: Vec<_> = (0..9).filter(|&i| me.gear[i] != 0 || slot == i).collect();
        if let Some((_, index, _, _)) = me.drop {
            if !slots.contains(&index) {
                slots.push(index);
                slots.sort_unstable();
            }
        }
        let count = slots.len() as f32;
        for (j, &i) in slots.iter().enumerate() {
            let x = 640. + (j as f32 + 0.5 - count * 0.5) * 66.;
            let raised = if i == slot { 6. } else { 0. };
            let y = bottom - 62. - raised;
            let gold = if i == slot { GOLD } else { 0x938972 };
            self.translucent(x - 29., y - 28., 58., 58., 0x0f1010, 0.85);
            if i == slot {
                self.shade(x - 29., y - 28., 58., 58., 0x937952, 0.22, 0.58, true);
            }
            self.rect(x - 29., y - 28., 58., 1., gold);
            self.rect(x - 29., y + 29., 58., if i == slot { 2. } else { 1. }, gold);
            if i == slot {
                self.diamond(x, y + 30., 4., GOLD);
            }
            if me.gear[i] != 0 {
                self.icon(
                    match me.gear[i] {
                        1 => 2,
                        3 => 3,
                        _ => 1,
                    },
                    x + 1.5,
                    y + 2.,
                    40.,
                );
            }
            self.text(&(i + 1).to_string(), x - 24., y - 18., 14., CREAM, false);
        }
        if me.charge > 0. {
            self.translucent(590., 393., 100., 5., NIGHT, 0.91);
            self.rect(
                591.,
                394.,
                98. * me.charge,
                3.,
                if me.charge >= 0.999 { 0xfff9de } else { GOLD },
            );
            if me.charge >= 0.999 {
                self.diamond(640., 395.5, 4., CREAM);
            }
        }
        if me.flash > 0.18 {
            let alpha = ((me.flash - 0.18) / 0.32).powf(1.7) * 0.61;
            let ink = if me.blocking { 0xffbd69 } else { 0x970e0b };
            for (x, y, ew, eh, a, b, vert) in [
                (left, top, w, 91., alpha, 0., true),
                (left, bottom - 91., w, 91., 0., alpha, true),
                (left, top, 109., h, alpha, 0., false),
                (1280. - left - 109., top, 109., h, 0., alpha, false),
            ] {
                self.shade(x, y, ew, eh, ink, a, b, vert);
            }
        }
    }
}

impl Ui {
    pub fn results(&self, me: &Hero, rival: Option<&Hero>) {
        self.fade();
        self.frame(315., 54., 650., 612., NIGHT, GOLD);
        let title = match me.result {
            1 => "Victory",
            2 => "Draw",
            _ => "Defeat",
        };
        self.label(title, 640., 116., 62., CREAM);
        let secs = me.elapsed.max(0.).round() as u32;
        self.label(
            &format!(
                "{}    /    {} m {:02} s",
                MODES[me.mode],
                secs / 60,
                secs % 60
            ),
            640.,
            168.,
            19.,
            GOLD,
        );
        self.rect(366., 197., 548., 1., 0x655743);
        self.label(&me.name, 465., 226., 21., CREAM);
        let label = match rival {
            Some(r) if r.bot => format!("{} bot", r.level.label()),
            Some(r) => r.name.clone(),
            None => "Disconnected".to_string(),
        };
        self.label(&label, 815., 226., 21., CREAM);
        self.diamond(640., 226., 4., GOLD);
        let mut row = 0.;
        let mut stat = |name: &str, display: fn(&Hero) -> String| {
            let y = 264. + row * 31.;
            if row as usize % 2 == 0 {
                self.translucent(366., y - 15., 548., 30., 0xf2ce9a, 0.053);
            }
            self.label(&display(me), 465., y, 20., CREAM);
            self.label(name, 640., y, 17., 0xc6b496);
            self.label(
                &rival.map(display).unwrap_or_else(|| "-".into()),
                815.,
                y,
                20.,
                CREAM,
            );
            row += 1.;
        };
        stat("Health left", |p| p.hp.to_string());
        stat("Damage dealt", |p| p.score.dealt.to_string());
        stat("Hits landed", |p| p.score.landed.to_string());
        stat("Longest combo", |p| p.score.longest.to_string());
        if me.mode != 1 {
            stat("Critical hits", |p| p.score.crits.to_string());
            stat("Blocks", |p| p.score.guards.to_string());
        }
        if me.mode != 2 {
            stat("Arrows hit / fired", |p| {
                format!("{} / {}", p.score.accurate, p.score.arrows)
            });
        }
        if me.mode == 0 {
            stat("Rod interrupts", |p| p.score.interrupts.to_string());
        }
        self.rect(366., 512., 548., 1., 0x655743);
    }
}
