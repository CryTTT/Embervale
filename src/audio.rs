//! Original PCM effects. A shared event list feeds live play and captured rounds.
mod mixer;
use crate::game::{forward, Hero, Kind, World};
pub use mixer::{open, play, probe, Cue};
use std::f32::consts::TAU;
const EFFECTS: usize = 18;
const RATE: u32 = 44100;
const VARIANTS: usize = 4;
fn wav(pcm: &[i16], channels: u32) -> Vec<u8> {
    let bytes = pcm.len() as u32 * 2;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    for word in [
        16u32,
        (channels << 16) | 1,
        RATE,
        RATE * channels * 2,
        (16 << 16) | (channels * 2),
    ] {
        out.extend(word.to_le_bytes())
    }
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for s in pcm {
        out.extend(s.to_le_bytes())
    }
    out
}
fn sample(id: usize, variant: usize) -> Vec<i16> {
    let durations: [f32; EFFECTS] = [
        0.10, 0.14, 0.155, 0.16, 0.12, 0.42, 0.32, 0.18, 0.16, 0.145, 0.225, 0.195, 0.195, 0.25,
        0.16, 0.155, 0.185, 0.19,
    ];
    let secs = durations[id];
    let n = (secs * RATE as f32) as usize;
    let mut seed = 73737u32 + variant as u32 * 977 + id as u32;
    let pitch = [1., 0.938, 1.045, 0.976][variant];
    let (mut bass, mut mid, mut high) = (0., 0., 0.);
    (0..n)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = seed as i32 as f32 / i32::MAX as f32;
            bass += 0.042 * (noise - bass);
            mid += 0.21 * (noise - mid);
            high += 0.50 * (noise - high);
            let t = i as f32 / RATE as f32;
            let x = t * pitch;
            let ring = |hz: f32, decay: f32| (TAU * hz * x).sin() * (-decay * x).exp();
            let transient = (1. - (-1800. * t).exp()) * ((secs - t) * 250.).min(1.);
            let rustle = mid - bass;
            let v = match id {
                1 => rustle * 0.49 * (t / secs * std::f32::consts::PI).sin().powi(2),
                2 | 7 | 8 => {
                    let snap = (high - mid) * 0.64 * (-210. * x).exp();
                    let grain = (rustle * 0.84 + bass * 1.4) * (-48. * x).exp();
                    let body =
                        0.24 * ring(172., 49.) + 0.13 * ring(284., 69.) + 0.12 * ring(107., 38.);
                    match id {
                        7 => 0.54 * (body + grain) + 0.054 * ring(543., 45.),
                        8 => {
                            0.62 * (snap + grain)
                                + 0.14 * ring(450., 62.)
                                + 0.075 * ring(961., 43.)
                                + 0.06 * ring(1408., 49.)
                        }
                        _ => {
                            snap + body
                                + grain
                                + 0.078 * ring(723., 99.)
                                + 0.055 * ring(1139., 108.)
                        }
                    }
                }
                3 => 0.11 * ring(291., 35.) + 0.45 * rustle * (-27. * t).exp(),
                4 => 0.65 * bass * (-32. * t).exp() + 0.06 * ring(108., 48.),
                5 => 0.11 * ring(440., 10.) + 0.09 * ring(660., 9.) + 0.048 * ring(880., 7.),
                6 => 0.09 * ring(196., 11.) + 0.06 * ring(294., 12.),
                9 => {
                    0.13 * ring(320., 48.)
                        + 0.06 * ring(618., 42.)
                        + rustle * 0.62 * (-34. * x).exp()
                }
                10 => {
                    0.29 * ring(135., 26.)
                        + 0.18 * ring(236., 41.)
                        + 0.085 * ring(824., 53.)
                        + 0.051 * ring(1270., 29.)
                        + ((high - mid) * 0.65 + rustle * 0.7 + bass * 1.23) * (-55. * x).exp()
                }
                11 => {
                    0.20 * ring(203., 39.)
                        + 0.09 * ring(421., 45.)
                        + 0.13 * ring(641., 70.)
                        + ((high - mid) * 1.3 + rustle * 0.8 + bass) * (-78. * x).exp()
                }
                12 | 13 => {
                    let heel = if id == 12 { 1. } else { 1.42 };
                    let grit = (-(x - 0.066).abs() * 66.).exp();
                    heel * (0.17 * ring(86., 38.)
                        + 0.09 * ring(160., 52.)
                        + bass * 1.2 * (-39. * x).exp())
                        + 0.19 * rustle * (-23. * x).exp()
                        + grit * (0.32 * bass + 0.12 * rustle)
                }
                // Stone clack, hollow timber knock and a muted rope lashing.
                14 => {
                    0.22 * ring(122., 41.)
                        + 0.09 * ring(438., 42.)
                        + 0.066 * ring(936., 68.)
                        + (0.84 * rustle + bass) * (-59. * x).exp()
                }
                15 => {
                    0.24 * ring(164., 35.)
                        + 0.125 * ring(362., 46.)
                        + 0.07 * ring(688., 61.)
                        + 0.6 * rustle * (-81. * x).exp()
                }
                16 => {
                    0.16 * ring(131., 38.)
                        + 0.075 * ring(315., 52.)
                        + 0.64 * bass * (-32. * x).exp()
                        + 0.14 * rustle * (-17. * x).exp()
                }
                17 => {
                    let crunch = (-40. * x).exp()
                        + 0.55 * (-95. * (x - 0.04).abs()).exp()
                        + 0.27 * (-58. * (x - 0.091).abs()).exp();
                    0.16 * ring(97., 43.) + (rustle * 0.66 + bass * 1.06) * crunch
                }
                _ => 0.08 * ring(495., 50.) + 0.06 * ring(743., 60.),
            };
            (v.tanh() * transient * 17200.) as i16
        })
        .collect()
}
pub fn preview(events: &[(u32, Cue)], frames: u32) {
    let mut mix = mixer::Mixer::new(RATE);
    let mut out = Vec::with_capacity((frames * RATE / 30) as usize);
    let mut events = events.iter().peekable();
    for frame in 0..frames {
        while let Some(&&(_, event)) = events.peek().filter(|entry| entry.0 == frame) {
            mix.play(event);
            events.next();
        }
        for _ in 0..RATE / 60 {
            out.extend(mix.pair().map(|s| (s * 32767.) as i16));
        }
    }
    std::fs::write("test-duel.wav", wav(&out, 2)).unwrap();
}

pub fn cue(id: usize) {
    play(Cue::new(id));
}
pub fn build_edit(kind: u8, removed: bool) -> Cue {
    let id = if removed {
        17
    } else {
        14 + usize::from(kind.min(2))
    };
    Cue::spatial(id, 0., 0.72)
}
fn footsteps(p: &Hero, prev: &Hero, pan: f32, volume: f32, events: &mut Vec<Cue>) {
    let on_ground = p.pos.y <= p.floor_height() + 0.002 && p.vel.y.abs() < 0.1;
    if on_ground && prev.vel.y < -2. && prev.pos.y > prev.floor_height() + 0.003 {
        events.push(Cue::spatial(13, pan, volume * 0.82));
    } else if on_ground
        && p.gait > prev.gait
        && (p.gait / 3.45).floor() > (prev.gait / 3.45).floor()
    {
        let weight = if p.low > 0.09 {
            0.19
        } else if p.running {
            0.62
        } else {
            0.42
        };
        events.push(Cue::spatial(12, pan, weight * volume));
    }
    if prev.charge > 0.15 && p.charge == 0. && p.weapon() == 2 {
        events.push(Cue::spatial(3, pan, volume));
    }
    if p.attack > prev.attack + 0.01 {
        events.push(Cue::spatial(1, pan, 0.57 * volume));
    }
}

pub fn collect(w: &World, prev: &World, id: u32, out: &mut Vec<Cue>) {
    out.clear();
    let (Some(p), Some(old)) = (w.get(id), prev.get(id)) else {
        return;
    };
    if p.enemy != old.enemy || p.respawns != old.respawns || old.result != 0 {
        return;
    }
    footsteps(p, old, 0., 0.76, out);
    if p.vel.y > 7. && old.vel.y <= 0. && p.flash == 0. && p.impact_time <= 0. {
        out.push(Cue::new(4))
    }
    if p.result != 0 {
        out.push(Cue::spatial(if p.result == 1 { 5 } else { 6 }, 0., 0.53))
    }
    if p.hp < old.hp {
        out.push(Cue::spatial(if p.blocking { 8 } else { 7 }, 0., 0.93))
    }
    let (Some(q), Some(last)) = (w.get(p.enemy), prev.get(p.enemy)) else {
        return;
    };
    let d = q.pos - p.pos;
    let pan = d.normalize_or_zero().dot(forward(p.yaw + TAU * 0.25)) * 0.9;
    let attenuation = (1. / (1. + 0.19 * d.length())).min(0.9);
    footsteps(q, last, pan, attenuation, out);
    if q.hp < last.hp {
        let kind = q.contact.map(|v| v.kind);
        let id = match kind {
            Some(Kind::Guard) => 8,
            Some(Kind::Critical) => 10,
            Some(Kind::Arrow) => 11,
            _ => 2,
        };
        out.push(Cue::spatial(id, pan * 0.57, 1.));
    }
    if p.score.interrupts > old.score.interrupts || q.score.interrupts > last.score.interrupts {
        out.push(Cue::spatial(9, pan * 0.4, 0.92));
    }
}

#[cfg(test)]
#[test]
fn impact_variants_are_distinct_and_fade_to_silence() {
    let mut preview = Vec::new();
    for (id, v) in [(2, 0), (2, 1), (2, 2), (2, 3), (8, 0), (7, 0)] {
        let data = sample(id, v);
        assert_eq!(data[0], 0);
        assert!(data.last().unwrap().abs() < 20);
        assert!(data.iter().any(|x| x.abs() > 2500));
        assert_ne!(data, sample(id, (v + 1) % VARIANTS));
        preview.extend(data);
        preview.extend(std::iter::repeat(0).take(15000));
    }
    std::fs::write("target/impact-preview.wav", wav(&preview, 1)).unwrap();
}
