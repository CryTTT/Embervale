//! Embedded PCM effects. A shared event list feeds live play and captured rounds.
mod mixer;
use crate::game::{forward, Hero, Kind, World};
pub use mixer::{open, play, probe, Cue};
use std::f32::consts::TAU;
const EFFECTS: usize = 18;
const RATE: u32 = 44100;
const VARIANTS: usize = 4;
const SWORD_SWING_GAIN: f32 = 0.004;
const SOURCES: [&[u8]; EFFECTS] = [
    include_bytes!("../assets/audio/ui_click.wav"),
    include_bytes!("../assets/audio/sword_swing.wav"),
    include_bytes!("../assets/audio/sword_hit.wav"),
    include_bytes!("../assets/audio/bow_release.wav"),
    include_bytes!("../assets/audio/jump.wav"),
    include_bytes!("../assets/audio/victory.wav"),
    include_bytes!("../assets/audio/defeat.wav"),
    include_bytes!("../assets/audio/player_hit.wav"),
    include_bytes!("../assets/audio/guard_parry.wav"),
    include_bytes!("../assets/audio/clash_spark.wav"),
    include_bytes!("../assets/audio/critical_hit.wav"),
    include_bytes!("../assets/audio/arrow_impact.wav"),
    include_bytes!("../assets/audio/footstep.wav"),
    include_bytes!("../assets/audio/landing.wav"),
    include_bytes!("../assets/audio/place_stone.wav"),
    include_bytes!("../assets/audio/place_wood.wav"),
    include_bytes!("../assets/audio/place_rope.wav"),
    include_bytes!("../assets/audio/remove_block.wav"),
];

fn pcm_wav(bytes: &[u8]) -> Vec<i16> {
    assert!(bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WAVE");
    let mut channels = 0usize;
    let mut rate = 0u32;
    let mut format = 0u16;
    let mut bits = 0u16;
    let mut pcm = None;
    let mut offset = 12usize;
    while offset + 8 <= bytes.len() {
        let size = u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
        let start = offset + 8;
        let end = start.saturating_add(size).min(bytes.len());
        if &bytes[offset..offset + 4] == b"fmt " && size >= 16 && end >= start + 16 {
            format = u16::from_le_bytes(bytes[start..start + 2].try_into().unwrap());
            channels = u16::from_le_bytes(bytes[start + 2..start + 4].try_into().unwrap()) as usize;
            rate = u32::from_le_bytes(bytes[start + 4..start + 8].try_into().unwrap());
            bits = u16::from_le_bytes(bytes[start + 14..start + 16].try_into().unwrap());
        } else if &bytes[offset..offset + 4] == b"data" {
            pcm = Some(&bytes[start..end]);
        }
        offset = start.saturating_add(size).saturating_add(size & 1);
    }
    assert_eq!(format, 1, "sound must be uncompressed PCM");
    assert_eq!(bits, 16, "sound must use 16-bit PCM");
    assert_eq!(rate, RATE, "sound must be 44.1 kHz");
    assert!(channels > 0);
    let stride = channels * 2;
    pcm.expect("WAV has no data chunk")
        .chunks_exact(stride)
        .map(|frame| {
            let sum: i32 = frame
                .chunks_exact(2)
                .map(|sample| i16::from_le_bytes([sample[0], sample[1]]) as i32)
                .sum();
            (sum / channels as i32) as i16
        })
        .collect()
}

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
    let source = pcm_wav(SOURCES[id]);
    let pitch = [1., 0.96, 1.04, 0.985][variant % VARIANTS];
    if pitch == 1. {
        return source;
    }
    let length = (source.len() as f32 / pitch) as usize;
    (0..length)
        .map(|i| {
            let position = i as f32 * pitch;
            let a = (position as usize).min(source.len() - 1);
            let b = (a + 1).min(source.len() - 1);
            let fraction = position - a as f32;
            (source[a] as f32 * (1. - fraction) + source[b] as f32 * fraction) as i16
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
        events.push(Cue::spatial(1, pan, SWORD_SWING_GAIN * volume));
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
    // Vanilla 1.8.9's player jump path does not play a jump sound. The
    // supplied jump cue stays in the bank for future non-player uses.
    if p.result != 0 {
        out.push(Cue::spatial(if p.result == 1 { 5 } else { 6 }, 0., 0.53))
    }
    if p.hp < old.hp {
        out.push(Cue::spatial(if p.blocking { 8 } else { 7 }, 0., 0.66))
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
        out.push(Cue::spatial(id, pan * 0.57, 0.76));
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
        let peak = data.iter().map(|x| x.abs()).max().unwrap_or(0);
        assert!(peak > 1600, "impact {id}, variant {v} peak {peak}");
        assert_ne!(data, sample(id, (v + 1) % VARIANTS));
        preview.extend(data);
        preview.extend(std::iter::repeat(0).take(15000));
    }
    std::fs::write("target/impact-preview.wav", wav(&preview, 1)).unwrap();
}
