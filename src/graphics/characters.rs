use super::*;

// Oriented cross sections for fitted clothing and articulated, tapered limbs.
// A section contains height, half width, half depth and fore/aft offset.
impl Graphics {
    fn form(&mut self, o: Vec3, r: Quat, sections: &[(f32, f32, f32, f32)], tone: u32) {
        const N: usize = 12;
        let count = sections.len();
        let bi = self.ensure_batch(N * count + 2, N * count * 6);
        let mesh = &mut self.batches[bi];
        let base = mesh.vertices.len() as u16;
        for (j, &(y, w, d, z)) in sections.iter().enumerate() {
            let lo = sections[j.saturating_sub(1)];
            let hi = sections[(j + 1).min(count - 1)];
            for k in 0..N {
                let (sx, cz) = (k as f32 * TAU / N as f32).sin_cos();
                let normal =
                    r * vec3(sx, (lo.1 - hi.1) / (hi.0 - lo.0).max(0.002), -cz).normalize();
                let pos = o + r * vec3(w * sx, y, z - d * cz);
                let lit = Self::lit_color(pos, normal, color(tone), tone, false);
                mesh.vertices.push(Vertex::new2(pos, Vec2::ZERO, lit));
                let a = base + (j * N + k) as u16;
                let b = base + (j * N + (k + 1) % N) as u16;
                if j > 0 {
                    let n = N as u16;
                    mesh.indices.extend([a - n, a, b, b, b - n, a - n]);
                }
                if j == 0 || j == count - 1 {
                    let cap = base + (N * count) as u16 + if j == 0 { 0 } else { 1 };
                    mesh.indices.extend([a, b, cap]);
                }
            }
        }
        for j in [0, count - 1] {
            let (y, _, _, z) = sections[j];
            mesh.vertices.push(Vertex::new2(
                o + r * vec3(0., y, z),
                Vec2::ZERO,
                color(tone),
            ));
        }
    }
    fn taper(&mut self, a: Vec3, b: Vec3, wa: f32, wb: f32, tone: u32) {
        let v = b - a;
        if v.length_squared() < 1e-8 {
            return;
        }
        self.form(
            a,
            Quat::from_rotation_arc(Y, v.normalize()),
            &[(0., wa, wa, 0.), (v.length(), wb, wb, 0.)],
            tone,
        );
    }
    pub(super) fn hero(&mut self, p: &Hero, anim: &AnimState, t: f32, own: bool) {
        let k = p.skin.min(3);
        let coat = if p.flash > 0.33 {
            0xdf5846
        } else {
            [0x244a80, 0x137563, 0x493972, 0xaf3829][k]
        };
        let accent = [0x27aacc, 0xb6d276, 0xbfa1f6, 0xffaa45][k];
        let silk = [0xf7e1b1, 0xead09e, 0xe2d3ff, 0xf9dcb0][k];
        let leather = 0x623c33;
        let boots = 0x402739;
        let hair = [0x352137, 0x482128, 0xd4bdee, 0x9c3525][k];
        let skin = [0xd6936e, 0xa05f46, 0xefb393, 0xe79864][k];
        let root = Quat::from_rotation_y(-p.yaw);
        let speed = anim.smooth_vel.length();
        let blend = (speed / 0.65).min(1.);
        let run = ((speed - 3.5) / 2.2).clamp(0., 1.);
        let vel = anim.smooth_vel.extend(0.).xzy();
        let dir = (root.inverse() * vel).xz().normalize_or_zero();
        let clock = t * 2.2 + (p.id % 257) as f32;
        let cut=anim.action.cut(p,anim.init);
        let swing = cut.weight;
        let stride = anim.stride_phase.cos() * blend * (1. - anim.air_blend);
        let rise = 0.007 * clock.sin() + 0.036 * stride * stride - p.low - anim.land_squash;
        let hip = p.pos + Y * (0.88 + rise);
        let item = equipment(p);
        let pose = motion::pose(p, anim, t, blend, run, item);
        let tilt = pose.map_or(I, |bones| {
            Quat::from_rotation_arc(Y, bones[0]).slerp(I, 0.5)
        });
        let chest = root
            * tilt
            * Quat::from_rotation_y(-0.16 * stride)
            * Quat::from_rotation_x(0.16 * dir.y * blend - 0.34 * p.low - 0.18 * anim.land_squash)
            * Quat::from_rotation_z(-dir.x * 0.07 + anim.yaw_vel * 0.012);
        let pt = |x, y, z| hip + chest * vec3(x, y, z);
        let mut grip = Vec3::ZERO;
        for side in [-1., 1.] {
            let (foot, lift, phase) =
                Self::foot_local(anim, dir, blend, run, 0., p.vel.y / 9., side);
            let index = if side > 0. { 5 } else { 1 };
            let mut foot = foot - Y * 0.022;
            if let Some(bones) = pose {
                // Keep planted feet on the floor and preserve lateral separation on strafes.
                let reach = (bones[index + 2] + bones[index + 3]) * 0.412;
                let air = anim.air_blend;
                let weight = 0.62 * (air + (1. - air) * blend * (-dir.y).max(0.));
                let target = vec3(
                    side * (0.089 + side * reach.x).clamp(0.07, 0.24),
                    (0.88 + rise + reach.y).max(0.083),
                    reach.z.clamp(-0.39, 0.39),
                );
                let planted = phase >= PI;
                let height = foot.y;
                foot = foot.lerp(target, weight);
                if planted {
                    foot.y = height + (foot.y - height) * air;
                }
            }
            let foot = p.pos + root * foot;
            let thigh = hip + root * vec3(0.089 * side, 0., 0.);
            let span = foot - thigh;
            let bend = (0.422_f32.powi(2) - span.length_squared() * 0.25)
                .max(0.001)
                .sqrt();
            let lateral = root * Vec3::X;
            let knee = thigh + span * 0.5 + lateral.cross(span).normalize_or_zero() * bend;
            self.taper(thigh, knee, 0.099, 0.067, 0x283047);
            self.taper(knee + Y * 0.03, foot, 0.071, 0.048, boots);
            let ankle = foot.lerp(knee, 0.16);
            let cuff = foot.lerp(knee, 0.80);
            self.taper(ankle, cuff, 0.059, 0.084, leather);
            self.taper(
                cuff,
                cuff.lerp(knee, 0.34),
                0.089,
                0.084,
                if k == 0 { SILVER } else { accent },
            );
            self.taper(ankle, ankle.lerp(knee, 0.07), 0.063, 0.064, GOLD);
            let sole = root
                * Quat::from_rotation_y(-side * 0.105)
                * Quat::from_rotation_x(if phase < PI { lift * blend } else { 0. });
            self.form(
                foot,
                sole,
                &[(-0.082, 0.072, 0.14, -0.048), (-0.058, 0.073, 0.145, -0.05)],
                INK,
            );
            self.form(
                foot,
                sole,
                &[
                    (-0.06, 0.073, 0.142, -0.05),
                    (-0.014, 0.069, 0.135, -0.052),
                    (0.057, 0.057, 0.067, 0.),
                ],
                boots,
            );
            let shoulder = pt(side * 0.195, 0.479, 0.);
            let arm = side * stride;
            let wrist = if side > 0. && anim.build.is_some() {
                let push = anim.build.unwrap().1;
                pt(0.33 - 0.08*push,0.27 + 0.09*push,-0.32 - 0.18*push)
            } else if side > 0. && item != 0 {
                if p.blocking {
                    pt(0.132, 0.27, -0.40)
                } else if item == 1 {
                    let w=vec3(0.31,-0.19,-0.29).lerp(cut.pose.wrist,cut.weight);
                    pt(w.x,0.47+w.y,w.z)
                } else if item == 2 && p.charge > 0. {
                    pt(0.09, 0.47, -0.58)
                } else {
                    pt(
                        0.33 - 0.38 * swing,
                        0.064 + 0.32 * swing + 0.05 * arm,
                        -0.235 - 0.32 * swing + 0.09 * arm,
                    )
                }
            } else if item == 2 && p.charge > 0. {
                pt(-0.12, 0.49, -0.28 + p.charge * 0.15)
            } else {
                pt(
                    0.256 * side,
                    0.015 + arm.abs() * 0.07 + anim.air_blend * 0.14,
                    -0.078 + 0.27 * arm,
                )
            };
            let elbow = (shoulder + wrist) * 0.5 + chest * vec3(side * 0.067, -0.054, 0.115);
            let (elbow, wrist) = match pose {
                Some(bones) if !p.blocking && !(item == 2 && p.charge > 0.) => {
                    let upper = root * bones[index];
                    let lower = root * bones[index + 1];
                    // Retain the authored grip for equipped tools and blend into the cut.
                    let weight = if side < 0. || (item == 0 && anim.build.is_none()) {
                        0.94
                    } else if item == 1 {
                        0.31 + 0.36 * swing
                    } else {
                        0.16
                    };
                    let elbow = shoulder
                        + (elbow - shoulder)
                            .lerp(upper * 0.275, weight)
                            .normalize_or_zero()
                            * 0.275;
                    let target = shoulder + upper * 0.275 + lower * 0.255;
                    let forearm = (wrist.lerp(target, weight) - elbow).normalize_or_zero();
                    (elbow, elbow + forearm * 0.255)
                }
                _ => (elbow, wrist),
            };
            self.taper(shoulder, elbow, 0.086, 0.059, silk);
            self.taper(shoulder, shoulder.lerp(elbow, 0.52), 0.102, 0.094, coat);
            self.taper(
                shoulder.lerp(elbow, 0.46),
                shoulder.lerp(elbow, 0.57),
                0.096,
                0.097,
                accent,
            );
            if k == 0 || k == 2 {
                self.add(
                    PAULDRON,
                    shoulder - Y * 0.064,
                    vec3(0.121, 0.143, 0.15),
                    chest * Quat::from_rotation_z(-side * 0.34),
                    if k == 0 { SILVER } else { coat },
                );
            }
            self.taper(elbow, wrist, 0.068, 0.042, leather);
            self.taper(
                elbow.lerp(wrist, 0.12),
                elbow.lerp(wrist, 0.72),
                0.075,
                0.055,
                if k == 0 { SILVER } else { boots },
            );
            for q in [0.12, 0.64] {
                self.taper(
                    elbow.lerp(wrist, q),
                    elbow.lerp(wrist, q + 0.07),
                    0.078 - 0.03 * q,
                    0.077 - 0.03 * q,
                    GOLD,
                )
            }
            self.form(
                wrist,
                chest,
                &[
                    (-0.086, 0.031, 0.043, -0.016),
                    (-0.016, 0.047, 0.059, -0.008),
                    (0.035, 0.038, 0.043, 0.),
                ],
                boots,
            );
            if side > 0. {
                grip = wrist;
            }
        }
        self.form(
            hip,
            chest,
            &[
                (-0.154, 0.235, 0.166, 0.012),
                (0.075, 0.15, 0.109, 0.),
                (0.20, 0.146, 0.108, 0.),
                (0.394, 0.207, 0.134, -0.007),
                (0.49, 0.218, 0.115, 0.),
                (0.54, 0.098, 0.079, 0.),
            ],
            coat,
        );
        self.form(
            hip,
            chest,
            &[(-0.156, 0.237, 0.169, 0.012), (-0.128, 0.229, 0.163, 0.012)],
            accent,
        );
        self.form(
            hip,
            chest,
            &[(0.068, 0.167, 0.126, 0.), (0.15, 0.16, 0.121, 0.)],
            leather,
        );
        for s in [-1., 1.] {
            self.add(
                GEM,
                pt(0.128 * s, -0.066, -0.124),
                vec3(0.025, 0.046, 0.019),
                chest,
                accent,
            );
            self.rod(pt(0.18 * s, 0.47, -0.07), pt(0., 0.33, -0.15), 0.013, silk);
        }
        self.rod(
            pt(-0.16, 0.46, -0.093),
            pt(0.11, 0.109, -0.114),
            0.029,
            leather,
        );
        self.add(
            GEM,
            pt(0., 0.112, -0.133),
            vec3(0.064, 0.056, 0.028),
            chest,
            GOLD,
        );
        self.form(
            pt(-0.177, 0.05, 0.01),
            chest,
            &[
                (-0.055, 0.066, 0.066, 0.),
                (0.043, 0.072, 0.073, 0.),
                (0.081, 0.062, 0.066, 0.),
            ],
            leather,
        );
        self.form(
            hip,
            chest,
            &[(0.49, 0.073, 0.068, 0.), (0.68, 0.066, 0.065, 0.)],
            skin,
        );
        self.form(
            hip,
            chest,
            &[
                (0.43, 0.155, 0.138, -0.016),
                (0.51, 0.183, 0.148, 0.),
                (0.584, 0.112, 0.112, 0.),
            ],
            accent,
        );
        self.add(
            GEM,
            pt(0., 0.461, -0.159),
            vec3(0.048, 0.073, 0.024),
            chest,
            GOLD,
        );
        self.add(
            GEM,
            pt(0., 0.461, -0.174),
            vec3(0.028, 0.047, 0.019),
            chest,
            0x43eaff,
        );
        let mut rows = [(hip, chest, 0.20); 5];
        for (j, row) in rows.iter_mut().enumerate() {
            let u = j as f32 / 4.;
            let wave = (t * 4. - u * 3.).sin();
            *row = (
                pt(
                    anim.cape_lag.x * u * 0.28,
                    0.51 - u * if k == 2 { 1.01 } else { 0.78 },
                    0.126 + u * (0.18 + blend * 0.24 + 0.06 * wave),
                ),
                chest,
                0.18 + 0.114 * u,
            );
        }
        self.cape(rows, coat);
        for j in 0..4 {
            for side in [-1., 1.] {
                let edge = |i: usize| rows[i].0 + chest * Vec3::X * (rows[i].2 * side);
                self.rod(edge(j), edge(j + 1), 0.011, accent);
            }
        }
        self.add(
            GEM,
            rows[2].0 + chest * Vec3::Z * 0.047,
            vec3(0.073, 0.15, 0.024),
            chest,
            GOLD,
        );
        if k == 1 {
            let q = chest * Quat::from_rotation_z(-0.47);
            let start = pt(-0.10, 0.09, 0.24);
            self.add(QUIVER, start, vec3(0.071, 0.52, 0.071), q, leather);
            for x in [-0.04, 0., 0.04] {
                let at = start + q * vec3(x, 0.49, 0.);
                self.rod(at, at + q * Y * 0.24, 0.013, silk)
            }
        }
        let face = chest * Quat::from_rotation_x(p.pitch * 0.65 + 0.055);
        self.portrait(pt(0., 0.742, -0.016), face, k, skin, hair, accent, t);
        let turn = chest
            * Quat::from_rotation_z(if p.blocking {
                1.35
            } else {
                -0.26 + swing * 1.45
            })
            * Quat::from_rotation_x(if item == 2 { 0. } else { -0.30 - swing * 0.82 });
        let turn=if item==1 {chest*anim.action.view().rotation()}else{turn};
        if let Some((kind,push)) = anim.build {
            crate::build::Sandbox::carry(self,grip,p.yaw,kind,push);
        } else {
            self.weapon(grip, turn, item, p.charge, 0.79);
        }
        if item == 3 {
            self.line_to_float(grip + turn * vec3(0., 0.79, -0.087), p);
        }
        if !own && p.flash > 0.29 {
            for j in 0..10 {
                let a = j as f32 * 2.4;
                let d = (0.5 - p.flash) * 3.;
                self.ball_tiny(
                    pt(a.sin() * d, 0.24 + a.cos() * d, (a * 2.).cos() * d),
                    Vec3::splat(0.028),
                    if p.crit { GOLD } else { SNOW },
                );
            }
        }
    }
    fn portrait(&mut self, o: Vec3, r: Quat, k: usize, skin: u32, hair: u32, accent: u32, t: f32) {
        let pt = |x, y, z| o + r * vec3(x, y, z);
        self.form(
            o,
            r,
            &[
                (-0.154, 0.034, 0.044, -0.054),
                (-0.122, 0.083, 0.081, -0.028),
                (-0.055, 0.127, 0.114, -0.012),
                (0.052, 0.132, 0.134, 0.),
                (0.128, 0.106, 0.106, 0.),
                (0.162, 0.038, 0.052, 0.),
            ],
            skin,
        );
        self.form(
            o,
            r,
            &[
                (-0.11, 0.116, 0.082, 0.066),
                (0.016, 0.149, 0.107, 0.049),
                (0.117, 0.147, 0.142, 0.015),
                (0.167, 0.109, 0.118, 0.01),
                (0.194, 0.04, 0.046, 0.018),
            ],
            hair,
        );
        let blink = if (t + 0.8 * k as f32) % 4.2 < 0.104 {
            0.12
        } else {
            1.
        };
        for s in [-1., 1.] {
            let eye = r * Quat::from_rotation_y(-s * 0.34) * Quat::from_rotation_z(s * 0.11);
            let at = pt(0.054 * s, -0.015, -0.119);
            self.add(
                ORB_LOD,
                at,
                vec3(0.035, 0.020 * blink, 0.008),
                eye,
                0xfff6e3,
            );
            self.add(
                ORB_LOD,
                at + eye * vec3(-s * 0.004, 0., -0.008),
                vec3(0.014, 0.019 * blink, 0.005),
                eye,
                0x143041,
            );
            self.ball_tiny(
                at + eye * vec3(-s * 0.007, 0.006 * blink, -0.014),
                Vec3::splat(0.004 * blink),
                SNOW,
            );
            self.taper(
                at + eye * vec3(-0.033, 0.013 * blink, -0.009),
                at + eye * vec3(0.033, 0.013 * blink, -0.009),
                0.004,
                0.005,
                INK,
            );
            self.taper(
                pt(0.023 * s, 0.019, -0.139),
                pt(0.089 * s, 0.034, -0.104),
                0.007,
                0.003,
                0x472239,
            );
            self.add(
                EAR,
                pt(0.117 * s, -0.051, 0.),
                vec3(0.063, 0.085, 0.06),
                r * Quat::from_rotation_z(-0.72 * s),
                skin,
            );
            self.add(
                GEM,
                pt(0.136 * s, -0.073, -0.019),
                vec3(0.013, 0.034, 0.012),
                r,
                GOLD,
            );
            self.taper(
                pt(0.128 * s, 0.104, -0.046),
                pt(0.121 * s, if k == 2 { -0.27 } else { -0.116 }, -0.097),
                0.043,
                0.003,
                hair,
            );
            if k == 3 {
                self.add(
                    EAR,
                    pt(0.099 * s, 0.113, 0.),
                    vec3(0.15, 0.175, 0.126),
                    r * Quat::from_rotation_z(-s * 0.28),
                    hair,
                );
                self.add(
                    EAR,
                    pt(0.10 * s, 0.134, -0.039),
                    vec3(0.078, 0.113, 0.073),
                    r * Quat::from_rotation_z(-s * 0.28),
                    SNOW,
                );
            }
        }
        self.taper(
            pt(0., -0.026, -0.127),
            pt(0., -0.057, -0.147),
            0.008,
            0.012,
            skin,
        );
        self.taper(
            pt(-0.026, -0.093, -0.117),
            pt(0.026, -0.093, -0.117),
            0.003,
            0.003,
            0x813e3a,
        );
        for j in -3..=3 {
            let u = j as f32 / 3.;
            let x = u * 0.118;
            let z = -0.132 + 0.054 * u * u;
            self.taper(
                pt(x, 0.104, z + 0.019),
                pt(x + 0.032, 0.054 - 0.032 * (j as f32 * 2.5).sin(), z - 0.014),
                0.036,
                0.002,
                hair,
            );
        }
        match k {
            0 => {
                self.form(
                    o,
                    r,
                    &[
                        (0.069, 0.157, 0.163, 0.005),
                        (0.09, 0.152, 0.159, 0.005),
                        (0.173, 0.13, 0.125, 0.01),
                        (0.21, 0.058, 0.071, 0.01),
                    ],
                    SILVER,
                );
                self.form(
                    o,
                    r,
                    &[(0.061, 0.16, 0.165, 0.005), (0.085, 0.159, 0.166, 0.005)],
                    GOLD,
                );
                self.add(
                    GEM,
                    pt(0., 0.096, -0.162),
                    vec3(0.033, 0.053, 0.023),
                    r,
                    accent,
                );
                for s in [-1., 1.] {
                    self.taper(
                        pt(0.147 * s, 0.088, -0.027),
                        pt(0.132 * s, -0.092, -0.034),
                        0.031,
                        0.019,
                        SILVER,
                    );
                    for i in 0..3 {
                        let f = i as f32;
                        self.taper(
                            pt(0.136 * s, 0.095, -0.023 + f * 0.038),
                            pt(s * (0.20 - f * 0.015), 0.147 + f * 0.039, 0.082 + f * 0.032),
                            0.032,
                            0.001,
                            GOLD,
                        );
                    }
                }
                self.taper(
                    pt(0., 0.19, 0.),
                    pt(0., 0.29, 0.126),
                    0.048,
                    0.054,
                    0xe03b39,
                );
                self.taper(
                    pt(0., 0.29, 0.126),
                    pt(0.035 * (t * 3.).sin(), 0.17, 0.338),
                    0.054,
                    0.003,
                    0xc72742,
                );
            }
            1 => {
                self.form(
                    o,
                    r,
                    &[
                        (-0.154, 0.164, 0.108, 0.114),
                        (0.055, 0.166, 0.148, 0.072),
                        (0.142, 0.159, 0.174, 0.008),
                        (0.202, 0.097, 0.106, 0.038),
                        (0.223, 0.026, 0.03, 0.085),
                    ],
                    0x12554a,
                );
                self.taper(
                    pt(0.115, 0.126, 0.004),
                    pt(0.219, 0.288, 0.089),
                    0.035,
                    0.002,
                    GOLD,
                );
            }
            2 => {
                self.add(
                    HAT,
                    pt(0., 0.095, 0.),
                    vec3(0.418, 0.43, 0.419),
                    r * Quat::from_rotation_z(0.14),
                    0x392659,
                );
                self.add(RING, pt(-0.01, 0.148, 0.), vec3(0.211, 0.29, 0.20), r, GOLD);
                self.add(
                    GEM,
                    pt(-0.012, 0.157, -0.192),
                    vec3(0.042, 0.076, 0.033),
                    r,
                    0x65ffdc,
                );
            }
            _ => {
                for s in [-1., 1.] {
                    self.taper(
                        pt(0.084 * s, -0.05, -0.102),
                        pt(0.113 * s, -0.032, -0.077),
                        0.006,
                        0.003,
                        0xba3229,
                    );
                }
                self.taper(pt(0., 0.08, 0.12), pt(0., 0.038, 0.267), 0.065, 0.083, hair);
                self.taper(
                    pt(0., 0.038, 0.267),
                    pt(0.068 * (t * 2.).sin(), -0.31, 0.32),
                    0.081,
                    0.009,
                    hair,
                );
            }
        }
    }
}
