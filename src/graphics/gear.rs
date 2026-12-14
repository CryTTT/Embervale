//! Continuous ornamental surfaces for equipped items. The same geometry is
//! used for the inventory in hand, other fighters and the silhouette pass.
use super::*;
const STEEL: f32 = 8.;
const BRASS: f32 = 9.;
const HIDE: f32 = 10.;

impl Graphics {
    fn enamel(&mut self, points: [Vec3; 4], coords: [Vec2; 4], tone: u32, kind: f32) {
        let b = self.ensure_batch(4, 6);
        let mesh = &mut self.batches[b];
        let offset = mesh.vertices.len() as u16;
        let n = (points[1] - points[0])
            .cross(points[3] - points[0])
            .normalize_or_zero();
        let tint = color(tone);
        for i in 0..4 {
            mesh.vertices.push(vtx(points[i], coords[i], tint, n, kind));
        }
        for i in [0, 1, 2, 0, 2, 3] {
            mesh.indices.push(offset + i);
        }
    }

    fn loft(
        &mut self,
        transform: impl Fn(Vec3) -> Vec3,
        rows: &[(f32, f32, f32, f32)],
        tint: u32,
        mat: f32,
        sides: usize,
    ) {
        let uv = |i: usize, y: f32| vec2(i as f32 / sides as f32, y);
        let section = |i: usize, (y, rx, rz, d): (f32, f32, f32, f32)| {
            let theta = (i as f32 + 0.5) * TAU / sides as f32;
            transform(vec3(theta.cos() * rx, y, d + theta.sin() * rz))
        };
        for row in rows.windows(2) {
            let (a, b) = (row[0], row[1]);
            for i in 0..sides {
                self.enamel(
                    [
                        section(i, a),
                        section(i + 1, a),
                        section(i + 1, b),
                        section(i, b),
                    ],
                    [uv(i, a.0), uv(i + 1, a.0), uv(i + 1, b.0), uv(i, b.0)],
                    tint,
                    mat,
                );
            }
        }
    }

    pub(super) fn court_blade(&mut self, at: Vec3, rot: Quat, scale: f32) {
        let point = |p: Vec3| at + rot * p * scale;
        let profile: [(f32, f32); 9] = [
            (-1., 0.),
            (-0.72, 0.85),
            (-0.295, 1.),
            (-0.215, 0.68),
            (0., 0.63),
            (0.215, 0.68),
            (0.295, 1.),
            (0.72, 0.85),
            (1., 0.),
        ];
        let rows = [
            (0.114, 0.058, 0.018),
            (0.221, 0.056, 0.018),
            (0.262, 0.047, 0.016),
            (0.88, 0.037, 0.013),
            (1.013, 0.024, 0.009),
            (1.106, 0.0002, 0.001),
        ];
        for sign in [-1., 1.] {
            for segment in rows.windows(2) {
                let corner = |(x, z): (f32, f32), (h, w, d): (f32, f32, f32)| {
                    point(vec3(x * w, h, sign * z * d))
                };
                for pair in profile.windows(2) {
                    let (a, b) = (segment[0], segment[1]);
                    let (l, r) = (pair[0], pair[1]);
                    let tone = if l.0.abs() < 0.28 && r.0.abs() < 0.28 {
                        0x384552
                    } else if l.0.abs() + r.0.abs() > 1.6 {
                        0xe6edf0
                    } else {
                        0x8795a1
                    };
                    self.enamel(
                        [corner(l, a), corner(r, a), corner(r, b), corner(l, b)],
                        [
                            vec2(l.0, a.0),
                            vec2(r.0, a.0),
                            vec2(r.0, b.0),
                            vec2(l.0, b.0),
                        ],
                        tone,
                        STEEL,
                    );
                }
            }
            // Swept cast guard with fluted end caps.
            let cross = |p: Vec3| point(vec3(p.y * sign, 0.121 - p.z, p.x));
            self.loft(
                cross,
                &[
                    (0., 0.037, 0.046, 0.),
                    (0.065, 0.024, 0.022, 0.003),
                    (0.139, 0.019, 0.019, -0.007),
                    (0.175, 0.018, 0.016, -0.026),
                    (0.208, 0.009, 0.009, -0.066),
                ],
                0x856344,
                BRASS,
                8,
            );
            self.loft(
                cross,
                &[
                    (0.155, 0.021, 0.021, -0.014),
                    (0.168, 0.021, 0.021, -0.021),
                    (0.173, 0.016, 0.016, -0.024),
                ],
                0xceaf73,
                BRASS,
                8,
            );
            self.loft(
                cross,
                &[
                    (0.195, 0.014, 0.016, -0.05),
                    (0.208, 0.022, 0.018, -0.063),
                    (0.223, 0.006, 0.004, -0.079),
                ],
                0xb79156,
                BRASS,
                8,
            );
        }
        self.loft(
            point,
            &[(-0.18, 0.027, 0.024, 0.), (0.108, 0.03, 0.026, 0.)],
            0x582f21,
            HIDE,
            10,
        );
        self.loft(
            point,
            &[
                (0.073, 0.033, 0.03, 0.),
                (0.098, 0.044, 0.034, 0.),
                (0.136, 0.063, 0.039, 0.),
                (0.177, 0.046, 0.031, 0.),
                (0.22, 0.006, 0.022, 0.),
            ],
            0xb58e57,
            BRASS,
            8,
        );
        self.loft(
            point,
            &[
                (-0.25, 0.005, 0.005, 0.),
                (-0.22, 0.044, 0.038, 0.),
                (-0.189, 0.049, 0.041, 0.),
                (-0.17, 0.027, 0.024, 0.),
                (-0.146, 0.032, 0.028, 0.),
            ],
            0x886333,
            BRASS,
            10,
        );
        for h in [-0.157, -0.142, 0.06, 0.076] {
            self.loft(
                point,
                &[(h, 0.033, 0.032, 0.), (h + 0.007, 0.033, 0.032, 0.)],
                0xcfb580,
                BRASS,
                10,
            );
        }
        for s in [-1., 1.] {
            self.add(
                GEM,
                point(vec3(0., 0.128, 0.037 * s)),
                vec3(0.019, 0.035, 0.009) * scale,
                rot,
                0x387873,
            );
        }
    }

    pub(super) fn longbow(&mut self, at: Vec3, rot: Quat, pull: f32, scale: f32) {
        let pt = |p: Vec3| at + rot * p * scale;
        let tail = 0.254 + pull * 0.43;
        for s in [-1., 1.] {
            let bend = |f: f32| 0.264 * f * f - 0.037 * f + pull * f * 0.076;
            let y = |f: f32| f * s * (0.657 - pull * 0.034);
            for i in 0..18 {
                let u = i as f32 / 18.;
                let v = (i + 1) as f32 / 18.;
                let piece = |t: f32| (y(t), 0.029 - 0.021 * t, 0.036 - 0.022 * t, bend(t));
                let decor = matches!(i, 2 | 6 | 15 | 17);
                self.loft(
                    pt,
                    &[piece(u), piece(v)],
                    if decor { 0xb9905e } else { 0x774525 },
                    if decor { BRASS } else { HIDE },
                    8,
                );
            }
            self.rod(
                pt(vec3(0., y(1.), bend(1.))),
                pt(vec3(0., 0., tail)),
                0.0026 * scale,
                0xc6bda8,
            );
        }
        if pull > 0.04 {
            let tip = tail - 0.8;
            self.rod(
                pt(vec3(0., 0., tip)),
                pt(vec3(0., 0., tail)),
                0.008 * scale,
                0x815a3b,
            );
            self.add(
                GEM,
                pt(vec3(0., 0., tip)),
                vec3(0.026, 0.054, 0.014) * scale,
                rot * Quat::from_rotation_x(PI * 0.5),
                0x59636d,
            );
            for j in 0..3 {
                let v = Quat::from_rotation_z(j as f32 * TAU / 3.) * Y;
                let root = Vec3::Z * tail;
                self.enamel(
                    [
                        pt(root),
                        pt(root - Vec3::Z * 0.136),
                        pt(root - Vec3::Z * 0.106 + v * 0.027),
                        pt(root + v * 0.033 - Vec3::Z * 0.012),
                    ],
                    [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                    if j == 1 { 0x87322b } else { 0xf0e1c6 },
                    HIDE,
                );
            }
        }
    }
}
