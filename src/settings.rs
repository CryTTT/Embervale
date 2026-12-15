use crate::game::{Difficulty, Launch};
use crate::ui::{Ui, CREAM, GOLD, NIGHT};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
#[serde(default)]
pub struct View {
    pub percent: f32,
    pub fov: f32,
    pub bob: bool,
    pub dynamic: bool,
    pub inverted: bool,
    pub sprint_j: bool,
}

impl Default for View {
    fn default() -> Self {
        Self {
            percent: 100.,
            fov: 68.,
            bob: true,
            dynamic: true,
            inverted: false,
            sprint_j: false,
        }
    }
}
impl View {
    fn valid(self) -> bool {
        (0.0..=200.).contains(&self.percent) && (30.0..=110.).contains(&self.fov)
    }
    pub fn radians_per_count(self) -> f32 {
        (1.2 * (0.2 + 0.003 * self.percent).powi(3)).to_radians()
    }
    pub fn fov_offset(self, running: bool, charge: f32) -> f32 {
        if !self.dynamic {
            return 0.;
        }
        let sprint = if running { 1.15 } else { 1. };
        let pull = 1. - 0.15 * charge.clamp(0., 1.).powi(2);
        self.fov * (sprint * pull - 1.)
    }

    // An explicit import, never performed at startup or when joining a game.
    // Convert a small whitelist to game units and discard the text.
    fn parse(options: &str, optifine: &str) -> Option<Self> {
        fn get<'a>(text: &'a str, key: &str) -> Option<&'a str> {
            text.lines()
                .filter_map(|row| row.split_once(':'))
                .find_map(|(k, v)| (key == k).then_some(v.trim()))
        }
        let value = Self {
            percent: get(options, "mouseSensitivity")?.parse::<f32>().ok()? * 200.,
            fov: 70. + 40. * get(options, "fov")?.parse::<f32>().ok()?,
            bob: get(options, "bobView")?.parse().ok()?,
            inverted: get(options, "invertYMouse")
                .unwrap_or("false")
                .parse()
                .ok()?,
            sprint_j: get(options, "key_key.sprint") == Some("36"),
            dynamic: get(optifine, "ofDynamicFov")
                .unwrap_or("true")
                .parse()
                .ok()?,
        };
        value.valid().then_some(value)
    }
    fn import() -> Option<Self> {
        let root = PathBuf::from(std::env::var_os("APPDATA")?).join(".minecraft");
        let text = |name: &str| {
            let path = root.join(name);
            if std::fs::metadata(&path).ok()?.len() > 1_048_576 {
                return None;
            }
            std::fs::read_to_string(path).ok()
        };
        Self::parse(
            &text("options.txt")?,
            &text("optionsof.txt").unwrap_or_default(),
        )
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
pub struct Settings {
    // Shared across camera profiles. Auto-run is a separate, temporary input.
    #[serde(default)]
    pub auto_sprint: bool,
    #[serde(default)]
    pub hotbars: crate::hotbar::Layouts,
    #[serde(flatten)]
    pub custom: View,
    pub launch: Launch,
    #[serde(default)]
    pub difficulty: Difficulty,
    #[serde(default)]
    pub matched: Option<View>,
    #[serde(default)]
    pub use_match: bool,
    #[serde(skip)]
    import_failed: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_sprint: false,
            hotbars: crate::hotbar::Layouts::default(),
            custom: View::default(),
            launch: Launch::Classic,
            difficulty: Difficulty::default(),
            matched: None,
            use_match: false,
            import_failed: false,
        }
    }
}
impl Settings {
    pub fn toggle_sprint(&mut self, smoke: bool) {
        self.auto_sprint = !self.auto_sprint;
        if !smoke {
            self.save();
        }
    }
    pub fn sprint_button(&mut self, ui: &Ui, x: f32, y: f32, width: f32, smoke: bool) {
        let label = if self.auto_sprint { "Auto-sprint ON   [Z]" } else { "Auto-sprint OFF   [Z]" };
        if ui.button(label, x, y, width, 40., self.auto_sprint) {
            self.toggle_sprint(smoke)
        }
    }
    pub fn view(&self) -> View {
        if self.use_match {
            self.matched.unwrap_or(self.custom)
        } else {
            self.custom
        }
    }
    fn edit(&mut self) -> &mut View {
        if self.use_match {
            if let Some(ref mut view) = self.matched {
                return view;
            }
        }
        &mut self.custom
    }
    pub fn set_percent(&mut self, value: f32) {
        self.edit().percent = value.clamp(0., 200.);
    }
    pub fn import(&mut self) -> bool {
        if let Some(v) = View::import() {
            self.matched = Some(v);
            self.use_match = true;
            self.import_failed = false;
            true
        } else {
            self.import_failed = true;
            false
        }
    }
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
            .filter(|s| s.custom.valid() && s.matched.is_none_or(View::valid))
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if let Some(p) = Self::path() {
            if let Some(parent) = p.parent() {
                if std::fs::create_dir_all(parent).is_ok() {
                    let tmp = p.with_extension("json.tmp");
                    if std::fs::write(&tmp, serde_json::to_vec_pretty(self).unwrap()).is_ok() {
                        let _ = std::fs::rename(tmp, p);
                    }
                }
            }
        }
    }
    fn slide(x: f32, left: f32, width: f32) -> f32 {
        (((x - left) * 2000. / width).round() / 10.).clamp(0., 200.)
    }

    /// Shared by the title screen and pause menu, in a 560 by 170 area.
    pub fn camera(&mut self, ui: &Ui, x: f32, y: f32, drag: &mut bool, smoke: bool) {
        let w = 560.;
        let reset = ui.button("Reset", x + w - 78., y, 78., 30., false);
        let hot = ui.over(x - 7., y + 32., w + 14., 30.);
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        if pressed {
            *drag = hot;
        }
        if reset {
            self.set_percent(100.)
        }
        if *drag {
            let px = (mouse_position().0 - ui.x) / ui.s;
            self.set_percent(Self::slide(px, x, w));
        }
        let end = *drag && !is_mouse_button_down(MouseButton::Left);
        if end {
            *drag = false;
        }
        let mut change = end || reset;
        let before = self.view();
        let percent = before.percent;
        ui.text("Mouse sensitivity", x, y + 15., 20., CREAM, false);
        ui.label(&format!("{percent:.1}%"), x + w - 125., y + 15., 21., GOLD);
        let progress = w * percent / 200.;
        ui.rect(x, y + 44., w, 6., 0x52453c);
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
        let y = y + 69.;
        ui.text("Field of view", x, y + 18., 18., CREAM, false);
        if ui.button("-", x + 117., y, 35., 36., false) {
            self.edit().fov = (before.fov - 5.).max(30.);
            change = true;
        }
        ui.label(&format!("{:.0}°", before.fov), x + 186., y + 18., 20., GOLD);
        if ui.button("+", x + 220., y, 35., 36., false) {
            self.edit().fov = (before.fov + 5.).min(110.);
            change = true;
        }
        if ui.button(
            if before.bob { "Bob on" } else { "Bob off" },
            x + 272.,
            y,
            113.,
            36.,
            before.bob,
        ) {
            self.edit().bob = !before.bob;
            change = true;
        }
        if ui.button(
            if before.dynamic {
                "Dynamic FOV"
            } else {
                "Fixed FOV"
            },
            x + 396.,
            y,
            164.,
            36.,
            before.dynamic,
        ) {
            self.edit().dynamic = !before.dynamic;
            change = true;
        }
        let y = y + 48.;
        let active = if self.use_match {
            "1.8 profile"
        } else {
            "Custom profile"
        };
        ui.text(
            if self.import_failed {
                "No compatible local settings found"
            } else {
                active
            },
            x,
            y + 19.,
            18.,
            GOLD,
            false,
        );
        if !self.import_failed {
            let counts = 360. / before.radians_per_count().to_degrees();
            ui.text(
                &format!("{counts:.0} counts / turn"),
                x + 133.,
                y + 19.,
                16.,
                0xbcae98,
                false,
            );
        }
        let button = if self.use_match {
            "Use custom"
        } else if self.matched.is_some() {
            "Use 1.8 profile"
        } else {
            "Import 1.8 settings"
        };
        if ui.button(button, x + 368., y, 192., 38., false) {
            if self.matched.is_some() {
                self.use_match = !self.use_match;
                change = true;
            } else if !smoke {
                change = self.import();
            }
        }
        if change && !smoke {
            self.save()
        }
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
            (s.custom.percent, s.launch, s.difficulty),
            (74., Launch::Classic, Difficulty::Duelist)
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
            s.custom.percent = percent;
            assert!((s.view().radians_per_count().to_degrees() - gain).abs() < 0.00001);
        }
        assert_eq!(
            serde_json::from_slice::<Settings>(&serde_json::to_vec(&s).unwrap()).unwrap(),
            s
        );
    }

    #[test]
    fn local_profile_is_reversible_and_only_uses_camera_preferences() {
        let raw="mouseSensitivity:0.125\r\nfov:0.5\nbobView:false\ninvertYMouse:true\nkey_key.sprint:36\nignored:private";
        let v = View::parse(raw, "ofDynamicFov:false\n").unwrap();
        assert_eq!(
            (v.percent, v.fov, v.bob, v.dynamic, v.inverted, v.sprint_j),
            (25., 90., false, false, true, true)
        );
        let mut s = Settings::default();
        s.matched = Some(v);
        s.use_match = true;
        s.set_percent(26.);
        assert_eq!(s.view().percent, 26.);
        assert_eq!(s.view().fov_offset(true, 0.), 0.);
        let data = serde_json::to_string(&s).unwrap();
        assert!(!data.contains("private"));
        let mut saved: Settings = serde_json::from_str(&data).unwrap();
        saved.use_match = false;
        assert_eq!(saved.view(), View::default());
        assert!(View::parse(&raw.replace("0.125", "NaN"), "").is_none());
        assert!(View::parse(&raw.replace("0.5", "2.0"), "").is_none());
        assert!(View::parse("", "").is_none());
    }
}
