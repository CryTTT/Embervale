// Original mono PCM. Short resonant transients with a filtered, seeded noise bed.
// Windows reads these buffers asynchronously, so samples live for the process.
use std::{
    f32::consts::TAU,
    sync::{
        atomic::{AtomicUsize, Ordering},
        OnceLock,
    },
};
#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundA(data: *const u8, module: usize, flags: u32) -> i32;
}
const RATE: u32 = 44100;
const VARIANTS: usize = 4;
fn wav(pcm: &[i16]) -> Vec<u8> {
    let bytes = pcm.len() as u32 * 2;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    for word in [16u32, 65537, RATE, RATE * 2, 1048578] {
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
    let secs = [0.10, 0.14, 0.155, 0.16, 0.12, 0.42, 0.32, 0.18, 0.16][id];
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
                _ => 0.08 * ring(495., 50.) + 0.06 * ring(743., 60.),
            };
            (v.tanh() * transient * 17200.) as i16
        })
        .collect()
}
pub fn preview(events: &[(u32, usize)], frames: u32) {
    let mut out = vec![0i16; (frames * RATE / 60) as usize];
    for (i, &(frame, id)) in events.iter().enumerate() {
        for (d, v) in out[(frame * RATE / 60) as usize..]
            .iter_mut()
            .zip(sample(id, i % VARIANTS))
        {
            *d = d.saturating_add(v);
        }
    }
    std::fs::write("test-duel.wav", wav(&out)).unwrap();
}
pub fn cue(id: usize) {
    static SAMPLES: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let variant = if matches!(id, 2 | 7 | 8) {
        SEQ.fetch_add(1, Ordering::Relaxed) % VARIANTS
    } else {
        0
    };
    let bank = SAMPLES.get_or_init(|| {
        (0..9 * VARIANTS)
            .map(|i| wav(&sample(i / VARIANTS, i % VARIANTS)))
            .collect()
    });
    let sound = &bank[id * VARIANTS + variant];
    #[cfg(windows)]
    unsafe {
        PlaySoundA(sound.as_ptr(), 0, 7);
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
    std::fs::write("target/impact-preview.wav", wav(&preview)).unwrap();
}
