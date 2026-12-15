//! Reproducible in-engine exercise for frame timing and visual checks.
//! This drives only the local player's input. The rival runs the regular Pro logic.
use super::*;
use std::io::Write;

pub const FRAMES: u32 = 900;
pub const REVIEW_FRAMES: u32 = 360;
// Capture the live renderer and the real control/physics pipeline. Three
// two-second bursts use different actors, an interruption and a perspective
// change. No scripted bone transforms or time scaling.
pub fn motion_review(s: &mut Client) {
    let n = s.smoke_frame % 120;
    if n == 0 {
        s.skin = (s.smoke_frame / 120) as usize;
        s.solo(false);
        s.actual.act(2, Cmd::Join("Rowan".into(), (s.skin + 1) % 3));
        s.actual.act(2, Cmd::Duel(1, 0));
        s.cmd(Cmd::Accept);
        s.view = 0;
    }
    let t = n as f32 / 60.;
    s.controls = Input {
        yaw: 0.14 * (t * 1.5).sin(),
        pitch: -0.045,
        attack: ((8..=76).contains(&n) && (n - 8) % 6 == 0) || matches!(n, 89 | 102),
        hold: (77..89).contains(&n) || n == 94,
        slot: if (94..102).contains(&n) { 2 } else { 0 },
        x: if (45..75).contains(&n) { 0.65 } else { 0. },
        ..Default::default()
    };
    if s.skin == 2 && n > 24 {
        s.view = 2
    }
}
pub fn drive(s: &mut Client) {
    let n = s.smoke_frame;
    if n == 0 || n == 660 {
        s.mode = if n == 0 { 0 } else { 1 };
        s.skin = if n == 0 { 0 } else { 2 };
        s.solo(false);
        s.actual.time = 3.62;
        s.cmd(Cmd::Practice(s.mode, Difficulty::Pro));
        s.view = 1;
    }
    let p = &s.actual.p[0];
    let q = &s.actual.p[1];
    let delta = q.pos - p.pos;
    let dist = delta.xz().length().max(0.1);
    let yaw = delta.x.atan2(-delta.z);
    let mut c = Input {
        yaw,
        pitch: ((delta.y - 0.49) / dist).atan(),
        ..Default::default()
    };
    if n < 660 {
        s.view = if (204..488).contains(&n) { 0 } else { 1 };
        c.x = if n % 111 < 50 { 0.64 } else { -0.64 };
        c.sprint = true;
        c.z = if dist < 2.24 {
            -0.6
        } else if p.combo_time > 1.90 {
            0.
        } else {
            1.
        };
        if n < 62 && dist > 3.8 {
            if (4.8..7.6).contains(&dist) {
                c.slot = 2;
                c.hold = true;
            }
        } else {
            c.attack = dist < 3.66 && n % 6 == 0;
            c.hold = !c.attack && q.flash > 0.37 && n % 27 < 19;
            c.jump = dist > 3.8 && n % 141 == 20;
        }
    } else {
        s.view = if n < 748 { 1 } else { 0 };
        let flight = dist / 60.;
        let lead = delta + q.vel * flight;
        c.x = if n % 112 < 56 { 1. } else { -1. };
        c.hold = (n - 660) % 78 < 62;
        c.yaw = lead.x.atan2(-lead.z);
        c.pitch = ((lead.y - 0.45 + 10. * flight * flight) / dist).atan();
    }
    s.controls = c;
}

pub struct Run {
    times: Vec<f32>,
    frames: Option<std::io::BufWriter<std::fs::File>>,
    events: Vec<(u32, audio::Cue)>,
}
impl Run {
    pub fn new(record: bool) -> Self {
        Self {
            times: Vec::new(),
            frames: record.then(|| {
                std::io::BufWriter::with_capacity(
                    4_000_000,
                    std::fs::File::create("test-duel.rgba").unwrap(),
                )
            }),
            events: Vec::new(),
        }
    }
    pub fn after_frame(&mut self, s: &Client) {
        let n = s.smoke_frame;
        if let Some(file) = &mut self.frames {
            if n % 2 == 0 {
                let frame = get_screen_data();
                assert_eq!((frame.width, frame.height), (1280, 720));
                // Macroquad reads OpenGL rows from the bottom. Raw video uses top-down rows.
                for row in frame.bytes.chunks_exact(frame.width as usize * 4).rev() {
                    file.write_all(row).unwrap();
                }
            }
            self.events.extend(s.audio_events.iter().map(|&c| (n, c)));
        } else if n > 60 {
            self.times.push(get_frame_time() * 1000.);
        }
        let frames = if s.motion_review {
            REVIEW_FRAMES
        } else {
            FRAMES
        };
        if n + 1 == frames {
            if self.frames.is_some() {
                audio::preview(&self.events, frames);
            } else {
                self.times.sort_by(f32::total_cmp);
                let n = self.times.len();
                let avg = self.times.iter().sum::<f32>() / n as f32;
                let report=format!("1280x720, {n} gameplay frames, {:.1} FPS, mean {avg:.2} ms, median {:.2} ms, p95 {:.2} ms, p99 {:.2} ms\n",
                      1000./avg,self.times[n/2],self.times[n*95/100],self.times[n*99/100]);
                std::fs::write("bench-report.txt", report).unwrap();
            }
        }
    }
}
