use crate::game::{Difficulty, Launch};
use crate::ui::{Ui, CREAM, GOLD, NIGHT};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
pub struct Settings {
    pub percent: f32,
    pub launch: Launch,
    #[serde(default)]
    pub difficulty: Difficulty,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            percent: 100.,
            launch: Launch::Low,
            difficulty: Difficulty::default(),
        }
    }
}
impl Settings {
    fn path() -> Option<PathBuf> {
        Some(
            PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("Embervale")
                .join("controls.json"),
        )
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|s| (0.0..=200.).contains(&s.percent))
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if let Some(p) = Self::path() {
            if let Some(parent) = p.parent() {
                if std::fs::create_dir_all(parent).is_ok() {
                    let _ = std::fs::write(p, serde_json::to_vec_pretty(self).unwrap());
                }
            }
        }
    }
    pub fn radians_per_pixel(&self) -> f32 {
        (1.2 * (0.2 + 0.003 * self.percent).powi(3)).to_radians()
    }
    fn slide(x: f32, left: f32, width: f32) -> f32 {
        ((x - left) * 200. / width).round().clamp(0., 200.)
    }
    pub fn slider(&mut self, ui: &Ui, x: f32, y: f32, w: f32, drag: &mut bool, smoke: bool) {
        let reset = ui.button("Reset", x + w - 78., y, 78., 30., false);
        let hot = ui.over(x - 7., y + 32., w + 14., 30.);
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        if pressed {
            *drag = hot;
        }
        if reset {
            self.percent = 100.;
        }
        if *drag {
            let px = (mouse_position().0 - ui.x) / ui.s;
            self.percent = Self::slide(px, x, w);
        }
        let end = *drag && !is_mouse_button_down(MouseButton::Left);
        if end {
            *drag = false;
        }
        if (end || reset) && !smoke {
            self.save();
        }
        ui.text("Mouse sensitivity", x, y + 15., 20., CREAM, false);
        ui.label(
            &format!("{:.0}%", self.percent),
            x + w - 127.,
            y + 15.,
            21.,
            GOLD,
        );
        let progress = w * self.percent / 200.;
        ui.rect(x, y + 44., w, 6., 0x3b5368);
        ui.rect(x, y + 44., progress, 6., GOLD);
        ui.rect(x + w * 0.5 - 1., y + 40., 2., 14., CREAM);
        let cx = ui.x + (x + progress) * ui.s;
        let cy = ui.y + (y + 47.) * ui.s;
        let radius = if *drag || hot { 11. } else { 9. };
        draw_circle(cx, cy, (radius + 2.) * ui.s, crate::graphics::color(NIGHT));
        draw_circle(
            cx,
            cy,
            radius * ui.s,
            crate::graphics::color(if *drag || hot { CREAM } else { GOLD }),
        );
        ui.text("0%", x, y + 69., 14., CREAM, false);
        ui.label("100%", x + w * 0.5, y + 69., 14., CREAM);
        ui.label("200%", x + w - 16., y + 69., 14., CREAM);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn older_preferences_keep_sensitivity_and_launch() {
        let before = br#"{"percent":74.0,"launch":"Classic"}"#;
        let mut s: Settings = serde_json::from_slice(before).unwrap();
        assert_eq!(
            (s.percent, s.launch, s.difficulty),
            (74., Launch::Classic, Difficulty::Pro)
        );
        for difficulty in Difficulty::ALL {
            s.difficulty = difficulty;
            let bytes = serde_json::to_vec(&s).unwrap();
            assert_eq!(serde_json::from_slice::<Settings>(&bytes).unwrap(), s);
        }
    }

    #[test]
    fn slider_clamps_and_scales() {
        for (x, want) in [
            (0., 0.),
            (25., 0.),
            (100., 50.),
            (175., 100.),
            (325., 200.),
            (450., 200.),
        ] {
            assert_eq!(Settings::slide(x, 25., 300.), want);
        }
        let mut s = Settings::default();
        for (percent, gain) in [(0., 0.0096), (100., 0.15), (200., 0.6144)] {
            s.percent = percent;
            assert!((s.radians_per_pixel().to_degrees() - gain).abs() < 0.00001);
        }
        assert_eq!(
            serde_json::from_slice::<Settings>(&serde_json::to_vec(&s).unwrap()).unwrap(),
            s
        );
    }
}
