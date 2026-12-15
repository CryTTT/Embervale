//! Hotbar keys are a local permutation of the authoritative inventory.
//! Every packet, drop, pickup and held item still uses the host's slot.
use super::*;
use serde::{Deserialize, Serialize};

type Order = [u8; 9];
const NATURAL: Order = [0, 1, 2, 3, 4, 5, 6, 7, 8];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "[Order; 3]")]
pub struct Layouts([Order; 3]);
impl Default for Layouts {
    fn default() -> Self {
        let mut classic = NATURAL;
        classic.swap(1, 2);
        Self([classic, NATURAL, NATURAL])
    }
}
impl From<[Order; 3]> for Layouts {
    fn from(mut orders: [Order; 3]) -> Self {
        for (i, order) in orders.iter_mut().enumerate() {
            let mut sorted = *order;
            sorted.sort_unstable();
            if sorted != NATURAL {
                *order = Self::default().0[i];
            }
        }
        Self(orders)
    }
}
impl Layouts {
    pub fn slot(self, mode: usize, key: usize) -> usize {
        self.0[mode][key] as usize
    }
    fn key(self, mode: usize, slot: usize) -> usize {
        self.0[mode]
            .iter()
            .position(|&i| i as usize == slot)
            .unwrap_or(0)
    }
    // Keep the equipped item when it moves to another number.
    pub fn display(self, p: &mut Hero, slot: usize) -> usize {
        p.gear = self.0[p.mode].map(|index| p.gear[index as usize]);
        p.slot = self.key(p.mode, p.slot);
        if let Some((_, index, _, _)) = &mut p.drop {
            *index = self.key(p.mode, *index);
        }
        self.key(p.mode, slot)
    }
    pub fn scroll(self, hero: &Hero, slot: usize, wheel: f32) -> usize {
        let key = self.key(hero.mode, slot);
        let step = if wheel > 0. { 8 } else { 1 };
        for j in 1..=9 {
            let next = self.slot(hero.mode, (key + j * step) % 9);
            if hero.gear[next] != 0 {
                return next;
            }
        }
        slot
    }
}

impl Client {
    pub fn equipment_panel(&mut self, me: &Hero) {
        let lobby = me.enemy == 0;
        let mode = if lobby { self.mode } else { me.mode };
        let gear = if lobby {
            match mode {
                0 => [1, 2, 3, 0, 0, 0, 0, 0, 0],
                1 => [2, 0, 0, 0, 0, 0, 0, 0, 0],
                _ => [1, 0, 0, 0, 0, 0, 0, 0, 0],
            }
        } else {
            me.gear
        };
        let u = &self.ui;
        let map = self.settings.hotbars;
        let left = 640. - 9. * 43.;
        let x = |i: usize| left + i as f32 * 86.;
        let hovered = (0..9).find(|&i| u.over(x(i), 282., 80., 102.));
        let number = KEYS.iter().position(|&k| is_key_pressed(k));
        let mut swap = None;
        if let Some(key) = number {
            if let Some(from) = self.picked.or(hovered) {
                swap = Some((from, key));
            } else if !lobby {
                self.controls.slot = map.slot(mode, key);
            }
        } else if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(key) = hovered {
                if let Some(from) = self.picked {
                    swap = Some((from, key));
                } else if gear[map.slot(mode, key)] != 0
                    || me.drop.is_some_and(|d| d.1 == map.slot(mode, key))
                {
                    self.picked = Some(key);
                }
            }
        } else if is_mouse_button_released(MouseButton::Left) {
            if let (Some(from), Some(to)) = (self.picked, hovered) {
                if from != to {
                    swap = Some((from, to))
                }
            }
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            self.picked = None;
        }
        let mut changed = false;
        if let Some((a, b)) = swap {
            self.picked = None;
            if a != b {
                self.settings.hotbars.0[mode].swap(a, b);
                changed = true;
            }
        }
        let map = self.settings.hotbars;
        u.fade();
        u.frame(201., 160., 878., 397., NIGHT, GOLD);
        u.label(MODES[mode], 640., 196., 20., GOLD);
        u.label("Arrange equipment", 640., 239., 42., CREAM);
        for key in 0..9 {
            let slot = map.slot(mode, key);
            let selected = self.picked == Some(key);
            let hover = hovered == Some(key);
            let edge = if selected || hover { GOLD } else { 0x78654e };
            u.frame(
                x(key),
                282.,
                80.,
                102.,
                if selected {
                    0x59432c
                } else if hover {
                    0x38352e
                } else {
                    0x151719
                },
                edge,
            );
            u.text(&(key + 1).to_string(), x(key) + 8., 296., 16., GOLD, false);
            if gear[slot] != 0 {
                u.icon(
                    match gear[slot] {
                        1 => 2,
                        3 => 3,
                        _ => 1,
                    },
                    x(key) + 40.,
                    329.,
                    48.,
                );
                u.label(
                    match gear[slot] {
                        1 => "Sword",
                        3 => "Rod",
                        _ => "Bow",
                    },
                    x(key) + 40.,
                    369.,
                    15.,
                    CREAM,
                );
            } else if me.drop.is_some_and(|d| d.1 == slot) {
                u.label("Dropped", x(key) + 40., 337., 14., GOLD);
            }
            if !lobby && slot == self.controls.slot {
                u.rect(x(key) + 7., 382., 66., 3., GOLD);
            }
        }
        u.label(
            if self.picked.is_some() {
                "Choose a slot or press 1–9. Right-click to cancel."
            } else {
                "Drag an item, click two slots, or hover over an item and press 1–9."
            },
            640.,
            419.,
            21.,
            CREAM,
        );
        u.label(
            "Saved for this mode on this computer",
            640.,
            450.,
            17.,
            0xd1ba8e,
        );
        if u.button("Restore order", 375., 480., 240., 48., false) {
            self.settings.hotbars.0[mode] = Layouts::default().0[mode];
            self.picked = None;
            changed = true;
        }
        if u.button("Done    [E]", 665., 480., 240., 48., true) {
            self.picked = None;
            self.panel = Panel::None;
        }
        if changed && !self.smoke {
            self.settings.save();
            if !self.silent {
                audio::cue(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rebindings_round_trip_without_mutating_equipment_or_dropped_slots() {
        let mut settings = settings::Settings::default();
        let mut world = World::default();
        world.act(1, Cmd::Join("Test".into(), 0));
        world.act(1, Cmd::Practice(0, Difficulty::default()));
        let player = world.get(1).unwrap();
        assert_eq!(player.gear[settings.hotbars.slot(0, 1)], 3);
        assert_eq!(settings.hotbars.scroll(player, 0, -1.), 2);
        assert_eq!(settings.hotbars.scroll(player, 0, 1.), 1);
        settings.hotbars.0[0].swap(1, 8);
        let data = serde_json::to_vec(&settings).unwrap();
        let loaded: settings::Settings = serde_json::from_slice(&data).unwrap();
        let mut visible = player.clone();
        visible.drop = Some((Vec3::ZERO, 2, 3, 0.));
        visible.gear[2] = 0;
        assert_eq!(loaded.hotbars.display(&mut visible, 2), 8);
        assert_eq!(visible.drop.unwrap().1, 8);
        assert_eq!(visible.gear[8], 0);
        assert_eq!(loaded.hotbars.slot(1, 1), 1);
        assert_eq!(player.gear[2], 3);
        world.act(
            1,
            Cmd::Controls(Input {
                slot: loaded.hotbars.slot(0, 8),
                hold: true,
                ..Default::default()
            }),
        );
        world.update(STEP);
        assert!(world.get(1).unwrap().float.is_some());
    }
    #[test]
    fn invalid_slot_orders_recover_per_mode() {
        let mut data = [NATURAL; 3];
        data[0][0] = 255;
        data[1][1] = 0;
        data[2].swap(0, 1);
        let orders = Layouts::from(data);
        assert_eq!(orders.slot(0, 1), 2);
        assert_eq!(orders.slot(1, 1), 1);
        assert_eq!(orders.slot(2, 1), 0);
    }
}
