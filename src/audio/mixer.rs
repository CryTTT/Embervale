//! Stereo voice mixer shared by the live device and the replay recorder.
use super::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    mpsc, Arc, OnceLock,
};

#[derive(Clone, Copy, Debug)]
pub struct Cue {
    id: usize,
    gain: f32,
    pan: f32,
}
impl Cue {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            gain: 1.,
            pan: 0.,
        }
    }
    pub fn spatial(id: usize, pan: f32, gain: f32) -> Self {
        Self {
            id,
            gain,
            pan: pan.clamp(-0.88, 0.88),
        }
    }
}
#[derive(Clone, Copy)]
struct Voice {
    number: usize,
    cursor: f32,
    gain: [f32; 2],
}

pub(super) struct Mixer {
    bank: Vec<Vec<i16>>,
    voices: [Option<Voice>; 20],
    seq: [usize; EFFECTS],
    advance: f32,
}
impl Mixer {
    pub(super) fn new(rate: u32) -> Self {
        let bank = (0..EFFECTS * VARIANTS)
            .map(|i| sample(i / VARIANTS, i % VARIANTS))
            .collect();
        Self {
            bank,
            voices: [None; 20],
            seq: [0; EFFECTS],
            advance: RATE as f32 / rate as f32,
        }
    }
    pub(super) fn play(&mut self, cue: Cue) {
        let i = cue.id;
        let variant = self.seq[i] % VARIANTS;
        self.seq[i] = self.seq[i].wrapping_add(1);
        // At capacity replace the voice furthest into its decay.
        let count = self
            .voices
            .iter()
            .position(Option::is_none)
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, v)| v.unwrap().cursor as u32)
                    .unwrap()
                    .0
            });
        let gain = cue.gain / 32768.;
        self.voices[count] = Some(Voice {
            number: i * VARIANTS + variant,
            cursor: 0.,
            gain: [gain * (1. - cue.pan).sqrt(), gain * (1. + cue.pan).sqrt()],
        });
    }
    pub(super) fn pair(&mut self) -> [f32; 2] {
        let mut out = [0.; 2];
        for item in self.voices.iter_mut() {
            let Some(v) = item else { continue };
            let data = &self.bank[v.number];
            let i = v.cursor as usize;
            if i + 1 >= data.len() {
                *item = None;
                continue;
            }
            let frac = v.cursor - i as f32;
            let mono = data[i] as f32 * (1. - frac) + data[i + 1] as f32 * frac;
            v.cursor += self.advance;
            out[0] += v.gain[0] * mono;
            out[1] += v.gain[1] * mono;
        }
        out.map(|s| s / (1. + 0.18 * s.abs()).max(s.abs()))
    }
}

static CUES: OnceLock<mpsc::SyncSender<Cue>> = OnceLock::new();
pub fn play(cue: Cue) {
    if let Some(tx) = CUES.get() {
        let _ = tx.try_send(cue);
    }
}
pub struct Device {
    _stream: cpal::Stream,
    frames: Arc<AtomicUsize>,
}
pub fn open() -> Option<Device> {
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?;
    let frames = Arc::new(AtomicUsize::new(0));
    let (tx, rx) = mpsc::sync_channel(128);
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => stream::<f32>,
        cpal::SampleFormat::I16 => stream::<i16>,
        cpal::SampleFormat::U16 => stream::<u16>,
        cpal::SampleFormat::I32 => stream::<i32>,
        cpal::SampleFormat::F64 => stream::<f64>,
        _ => return None,
    }(&device, &config.config(), rx, frames.clone())
    .ok()?;
    stream.play().ok()?;
    CUES.set(tx).ok()?;
    Some(Device {
        _stream: stream,
        frames,
    })
}
fn stream<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    rx: mpsc::Receiver<Cue>,
    counter: Arc<AtomicUsize>,
) -> Result<cpal::Stream, cpal::BuildStreamError> {
    let channels = config.channels as usize;
    let mut mixer = Mixer::new(config.sample_rate.0);
    device.build_output_stream(
        config,
        move |out: &mut [T], _| {
            for cue in rx.try_iter() {
                mixer.play(cue);
            }
            for frame in out.chunks_exact_mut(channels) {
                let stereo = mixer.pair();
                if channels == 1 {
                    frame[0] = T::from_sample((stereo[0] + stereo[1]) * 0.5);
                } else {
                    frame[0] = T::from_sample(stereo[0]);
                    frame[1] = T::from_sample(stereo[1]);
                    for rest in &mut frame[2..] {
                        *rest = T::from_sample(0.);
                    }
                }
            }
            counter.fetch_add(out.len() / channels, Ordering::Relaxed);
        },
        |err| eprintln!("Audio output stopped: {err}"),
        None,
    )
}
pub fn probe() -> bool {
    let Some(out) = open() else { return false };
    for _ in 0..100 {
        if out.frames.load(Ordering::Relaxed) > 1024 {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impact_tail_and_footstep_mix_without_clipping() {
        let mut mix = Mixer::new(48000);
        mix.play(Cue::spatial(2, -0.75, 1.));
        let (mut left, mut right) = (0., 0.);
        for _ in 0..1800 {
            let [l, r] = mix.pair();
            left += l.abs();
            right += r.abs();
        }
        assert!(left > 2. * right);
        mix.play(Cue::spatial(12, 0.78, 0.46));
        assert_eq!(mix.voices.iter().flatten().count(), 2);
        for _ in 0..24 {
            mix.play(Cue::new(8));
        }
        for _ in 0..48000 {
            assert!(mix.pair().iter().all(|v| v.abs() <= 1.));
        }
        assert_eq!(mix.voices.iter().flatten().count(), 0);
    }
}
