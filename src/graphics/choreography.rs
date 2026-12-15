//! Camera and body tracks use the same key times. The palm, the blade axis,
//! the grip roll, the IK wrist target and the torso clip can lead one another.
//! Coordinates are in view space, with a forward direction of -Z.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    pub hand: Vec3,
    pub axis: Vec3,
    pub roll: f32,
    pub wrist: Vec3,
    pub travel: f32,
}

const fn key(hand: [f32; 3], axis: [f32; 3], roll: f32, wrist: [f32; 3], travel: f32) -> Pose {
    Pose {
        hand: Vec3::from_array(hand),
        axis: Vec3::from_array(axis),
        roll,
        wrist: Vec3::from_array(wrist),
        travel,
    }
}
pub(super) const READY: Pose = key(
    [0.357, -0.264, -0.607],
    [-0.22, 0.92, -0.37],
    -0.10,
    [0.31, -0.16, -0.27],
    0.05,
);
pub(super) const COVER: Pose = key(
    [0.239, -0.181, -0.616],
    [-0.92, 0.38, -0.12],
    0.06,
    [0.11, -0.006, -0.38],
    0.41,
);

// Each row contains the gathering motion, the passing pose and the
// follow-through. The first point is the actual live pose from the previous
// stroke, including a partially completed recovery. No shared neutral frame.
const TRACKS: [[Pose; 3]; 4] = [
    [
        key(
            [0.440, -0.135, -0.568],
            [0.37, 0.87, -0.31],
            -0.40,
            [0.47, 0.19, -0.17],
            0.09,
        ),
        key(
            [0.154, -0.136, -0.799],
            [-0.41, 0.38, -0.88],
            0.02,
            [0.113, 0.06, -0.55],
            0.44,
        ),
        key(
            [-0.075, -0.282, -0.680],
            [-0.94, -0.10, -0.38],
            0.59,
            [-0.18, -0.108, -0.32],
            0.88,
        ),
    ],
    [
        key(
            [-0.087, -0.311, -0.632],
            [-0.87, -0.29, -0.37],
            0.91,
            [-0.191, -0.21, -0.27],
            0.94,
        ),
        key(
            [0.126, -0.210, -0.809],
            [-0.19, 0.36, -0.91],
            0.49,
            [0.065, -0.01, -0.55],
            0.53,
        ),
        key(
            [0.428, -0.099, -0.609],
            [0.64, 0.69, -0.35],
            -0.35,
            [0.489, 0.198, -0.20],
            0.16,
        ),
    ],
    [
        key(
            [0.480, -0.210, -0.563],
            [0.77, 0.29, -0.57],
            -0.69,
            [0.53, -0.01, -0.19],
            0.14,
        ),
        key(
            [0.164, -0.166, -0.763],
            [-0.30, 0.19, -0.94],
            -0.76,
            [0.107, 0.02, -0.53],
            0.51,
        ),
        key(
            [-0.125, -0.142, -0.641],
            [-0.85, 0.43, -0.31],
            -0.34,
            [-0.197, 0.105, -0.30],
            0.81,
        ),
    ],
    [
        key(
            [-0.059, -0.074, -0.555],
            [-0.64, 0.75, -0.17],
            0.22,
            [-0.108, 0.20, -0.223],
            0.77,
        ),
        key(
            [0.081, -0.162, -0.811],
            [-0.21, 0.35, -0.914],
            0.06,
            [0.161, 0.004, -0.605],
            0.48,
        ),
        key(
            [0.339, -0.257, -0.662],
            [0.78, 0.30, -0.54],
            -0.42,
            [0.408, -0.15, -0.351],
            0.23,
        ),
    ],
];

impl Pose {
    pub fn rotation(self) -> Quat {
        Quat::from_rotation_arc(Y, self.axis.normalize()) * Quat::from_rotation_y(self.roll)
    }
    pub fn mix(self, next: Self, t: f32) -> Self {
        Self {
            hand: self.hand.lerp(next.hand, t),
            axis: self.axis.lerp(next.axis, t),
            roll: self.roll + (next.roll - self.roll) * t,
            wrist: self.wrist.lerp(next.wrist, t),
            travel: self.travel + (next.travel - self.travel) * t,
        }
    }
    // Cubic Hermite, continuous velocity at both internal keys. A short
    // lead-in keeps the tip behind the grip before it accelerates across.
    pub fn sample(self, index: usize, progress: f32) -> Self {
        let [a, b, c] = TRACKS[index];
        let (i, t, span) = if progress < 0.22 {
            (0, progress / 0.22, 0.22)
        } else if progress < 0.50 {
            (1, (progress - 0.22) / 0.28, 0.28)
        } else {
            (2, (progress - 0.5) / 0.5, 0.5)
        };
        let curve = |keys: [Vec3; 4]| {
            let tangent = [
                Vec3::ZERO,
                (keys[2] - keys[0]) / 0.50,
                (keys[3] - keys[1]) / 0.78,
                Vec3::ZERO,
            ];
            keys[i].lerp(keys[i + 1], t * t * (3. - 2. * t))
                + (tangent[i] * (1. - t) - tangent[i + 1] * t) * (span * t * (1. - t))
        };
        let k = [self, a, b, c];
        let params = curve(k.map(|p| vec3(p.roll, p.travel, 0.)));
        Self {
            hand: curve(k.map(|p| p.hand)),
            wrist: curve(k.map(|p| p.wrist)),
            axis: curve(k.map(|p| p.axis)).normalize_or_zero(),
            roll: params.x,
            travel: params.y.clamp(0., 1.),
        }
    }
}
