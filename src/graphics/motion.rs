use super::*;
use std::sync::OnceLock;

// Spine followed by upper arm, forearm, thigh and shin for each side.
type Frame = [Vec3; 9];
type Bank = [Vec<Frame>; 5];
const DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/motion.json"));

fn bank() -> Option<&'static Bank> {
    static CLIPS: OnceLock<Option<Bank>> = OnceLock::new();
    CLIPS
        .get_or_init(|| {
            let clips: Bank = serde_json::from_slice(DATA).ok()?;
            clips
                .iter()
                .all(|clip| {
                    clip.len() >= 2
                        && clip
                            .iter()
                            .flatten()
                            .all(|v| (v.length_squared() - 1.).abs() < 0.001)
                })
                .then_some(clips)
        })
        .as_ref()
}

pub(super) fn cadence(speed: f32) -> f32 {
    // One full stride per cycle. Cap playback rate during knockback.
    if bank().is_none() {
        return 4.425;
    }
    TAU / (1.55 + (speed - 1.5).max(0.) * 0.55)
        .min(4.3)
        .max(speed * 0.54)
}

fn mix(a: Frame, b: Frame, weight: f32) -> Frame {
    std::array::from_fn(|i| a[i].lerp(b[i], weight).normalize_or_zero())
}

fn sample(clip: &[Frame], phase: f32, looping: bool) -> Frame {
    let n = clip.len();
    let frame = if looping {
        phase.rem_euclid(1.) * n as f32
    } else {
        phase.clamp(0., 1.) * (n - 1) as f32
    };
    let i = frame.floor() as usize;
    mix(clip[i % n], clip[(i + 1) % n], frame.fract())
}

pub(super) fn pose(
    p: &Hero,
    anim: &AnimState,
    t: f32,
    blend: f32,
    run: f32,
    item: u8,
) -> Option<Frame> {
    let [idle, walk, sprint, jump, cut] = bank()?;
    let phase = anim.stride_phase / TAU;
    let breathing = sample(
        idle,
        t * 30. / idle.len() as f32 + (p.id % 97) as f32 * 0.13,
        true,
    );
    let stride = mix(sample(walk, phase, true), sample(sprint, phase, true), run);
    let mut body = mix(breathing, stride, blend);
    let flight = sample(jump, 0.5 - p.vel.y / 17.3, false);
    body = mix(body, flight, anim.air_blend);
    if item == 1 && p.attack > 0. && !p.blocking {
        let progress = (1. - p.attack / 0.22).clamp(0., 1.);
        let slash = sample(cut, progress, false);
        // Leave the off hand and legs free for movement during the swing.
        for i in [0, 5, 6] {
            body[i] = body[i]
                .lerp(slash[i], (PI * progress).sin())
                .normalize_or_zero();
        }
    }
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loops_wrap_but_actions_hold_the_last_frame() {
        let clip = [[Vec3::X; 9], [Vec3::Y; 9]];
        assert_eq!(sample(&clip, 1., true), clip[0]);
        assert_eq!(sample(&clip, 1.2, false), clip[1]);
        assert_eq!(sample(&clip, -0.25, true), sample(&clip, 0.75, true));
        assert!(sample(&clip, 0.25, true)[0].is_normalized());
    }

    #[test]
    fn validate_local_bake_when_present() {
        if DATA.is_empty() {
            assert!(bank().is_none());
            return;
        }
        let b = bank().expect("invalid motion bake");
        for clip in b {
            assert!(clip.iter().any(|frame| frame != &clip[0]));
        }
        let mut hero = Hero::new(0, String::new(), 0);
        let anim = AnimState::default();
        let rest = pose(&hero, &anim, 0., 0., 0., 1).unwrap();
        hero.attack = 0.11;
        let cut = pose(&hero, &anim, 0., 0., 0., 1).unwrap();
        assert_eq!(rest[1..5], cut[1..5]);
        assert_eq!(rest[7..], cut[7..]);
        assert!(rest[6].distance(cut[6]) > 0.1);
        hero.blocking = true;
        assert_eq!(rest, pose(&hero, &anim, 0., 0., 0., 1).unwrap());
    }
}
