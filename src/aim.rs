//! Mouse positions are cumulative raw deltas while the window has capture.
//! Use those counts directly. Normalizing by the screen size and subtracting
//! positions from different resolutions caused large jumps on F11.
use crate::game::{Input, PITCH_LIMIT};
use macroquad::prelude::*;

#[derive(Default)]
pub struct Mouse {
    previous: Option<Vec2>,
}
impl Mouse {
    pub fn reset(&mut self) {
        self.previous = None;
    }
    pub fn read(&mut self) -> Vec2 {
        let (x, y) = mouse_position();
        self.sample(vec2(x, y) * screen_dpi_scale())
    }
    fn sample(&mut self, position: Vec2) -> Vec2 {
        if !position.is_finite() {
            self.reset();
            return Vec2::ZERO;
        }
        let last = self.previous.replace(position).unwrap_or(position);
        position - last
    }
}
pub fn turn(input: &mut Input, delta: Vec2, gain: f32, keyboard: Vec2) {
    // Positive raw Y means down. Keep yaw bounded on long play sessions,
    // including after many turns at very low sensitivity.
    let yaw = input.yaw + delta.x * gain + keyboard.x;
    input.yaw = yaw % std::f32::consts::TAU;
    input.pitch = (input.pitch - delta.y * gain + keyboard.y).clamp(-PITCH_LIMIT, PITCH_LIMIT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn same_mouse_travel_produces_the_same_look_at_all_frame_rates() {
        let gain = Settings::default().view().radians_per_count();
        for frames in [1, 2, 10, 30, 60, 120, 144, 240] {
            let mut m = Mouse::default();
            let mut cmd = Input::default();
            let start = vec2(713., 281.);
            assert_eq!(m.sample(start), Vec2::ZERO);
            for i in 1..=frames {
                let motion = m.sample(start + vec2(600., -200.) * (i as f32 / frames as f32));
                turn(&mut cmd, motion, gain, Vec2::ZERO);
            }
            assert!((cmd.yaw.to_degrees() - 90.).abs() < 0.001);
            assert!((cmd.pitch.to_degrees() - 30.).abs() < 0.001);
            m.reset();
            assert_eq!(m.sample(vec2(-900., 773.)), Vec2::ZERO);
        }
    }

    #[test]
    fn looking_down_or_up_cannot_flip_the_camera() {
        let mut cmd = Input::default();
        turn(&mut cmd, vec2(0., 10000.), 0.2, Vec2::ZERO);
        assert_eq!(cmd.pitch, -PITCH_LIMIT);
        turn(&mut cmd, vec2(0., -10000.), 0.2, Vec2::ZERO);
        assert_eq!(cmd.pitch, PITCH_LIMIT);
        assert!(cmd.pitch.cos() > 0.);
    }
}
