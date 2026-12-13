use super::*;

// Each gate is built in local coordinates with the courtyard facing +Z.
impl Graphics {
    pub(super) fn masonry(&mut self, center: Vec3, size: Vec3, r: Quat, material: f32, shade: f32) {
        let idx = self.ensure_batch(24, 36);
        let mesh = &mut self.batches[idx];
        let half = size * 0.5;
        for (n, u, v) in [
            (Vec3::Z, Vec3::X, Y),
            (Vec3::X, -Vec3::Z, Y),
            (Y, Vec3::X, -Vec3::Z),
        ] {
            for side in [-1., 1.] {
                let start = mesh.vertices.len() as u16;
                let normal = r * n * side;
                for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let delta = half * (n * side + u * a * side + v * b);
                    let p = center + r * delta;
                    let light = (0.76 + 0.23 * normal.dot(SUN_DIR) + 0.09 * normal.y) * shade;
                    let uv = vec2(u.dot(delta) + center.x + center.z, -v.dot(delta) - center.y);
                    mesh.vertices.push(vtx(
                        p,
                        uv,
                        Color::new(light, light, light, 1.),
                        normal,
                        material,
                    ));
                }
                for j in [0, 1, 2, 0, 2, 3] {
                    mesh.indices.push(start + j)
                }
            }
        }
    }
    pub(super) fn terrain(&mut self) {
        for side in 0..4 {
            let r = Quat::from_rotation_y(side as f32 * PI * 0.5);
            let pt = |x, y, z: f32| r * vec3(x, y, z - 11.8);
            // Recessed oak gates, iron straps, keystones and a weathered outer arch.
            for k in 0..18 {
                let x = (k as f32 - 8.5) * 0.24;
                let h = 2.52 + (4.5 - x * x).max(0.).sqrt();
                self.masonry(
                    pt(x, h / 2. - 0.08, -0.68),
                    vec3(0.234, h + 0.2, 0.23),
                    r,
                    4.,
                    0.69,
                );
            }
            for s in [-1., 1.] {
                for h in [0.46, 1.46, 2.43, 3.03] {
                    self.masonry(
                        pt(s * 1.05, h, -0.52),
                        vec3(1.96, 0.115, 0.065),
                        r,
                        5.,
                        0.55,
                    );
                    for k in 0..4 {
                        self.ball_tiny(
                            pt(s * (0.28 + k as f32 * 0.48), h, -0.47),
                            Vec3::splat(0.041),
                            0x6c6451,
                        )
                    }
                }
                self.masonry(
                    pt(s * 0.095, 1.97, -0.48),
                    vec3(0.13, 3.94, 0.1),
                    r,
                    5.,
                    0.56,
                );
                for i in 0..6 {
                    self.masonry(
                        pt(s * 2.31, 0.2 + i as f32 * 0.41, 0.),
                        vec3(0.65, 0.395, 1.64),
                        r,
                        3.,
                        1.06,
                    );
                }
                for k in 0..2 {
                    let x = s * (3.83 + 4.32 * k as f32);
                    let h = if k == 0 {
                        7.6 + side as f32 * 0.28
                    } else {
                        5.1
                    };
                    self.masonry(
                        pt(x, h / 2. - 0.65, -0.36),
                        vec3(2.56, h + 1.3, 2.32),
                        r,
                        3.,
                        0.93,
                    );
                    for (y, w, dy) in [
                        (0.42, 3.05, 0.84),
                        (1., 2.82, 0.31),
                        (h - 1.1, 2.82, 0.28),
                        (h - 0.58, 3.03, 0.78),
                    ] {
                        self.masonry(pt(x, y, -0.36), vec3(w, dy, w), r, 3., 1.08);
                    }
                    for j in -1..=1 {
                        self.masonry(
                            pt(x + j as f32, h + 0.18, 0.77),
                            vec3(0.59, 0.82, 0.74),
                            r,
                            3.,
                            1.,
                        );
                    }
                    for y in [2.45, h - 1.95] {
                        self.masonry(pt(x, y, 0.825), vec3(0.13, 0.93, 0.09), r, 5., 0.17);
                        self.masonry(pt(x, y - 0.51, 0.88), vec3(0.6, 0.11, 0.3), r, 3., 1.2);
                    }
                }
                // Low broken walls keep the distant forest visible between the piers.
                for j in 0..8 {
                    let x = s * (5.43 + j as f32 * 0.41);
                    let h = 1.07 + 0.28 * ((j * 7 + side) as f32).sin();
                    self.masonry(
                        pt(x, h / 2. - 0.1, -0.08),
                        vec3(0.405, h + 0.2, 0.91),
                        r,
                        3.,
                        0.85,
                    );
                }
                self.masonry(pt(s * 10.46, 1.14, 0.), vec3(2.2, 2.58, 1.23), r, 3., 0.92);
                for j in 0..4 {
                    let x = s * (9.68 + 0.56 * j as f32);
                    self.masonry(pt(x, 2.57, 0.), vec3(0.38, 0.62, 1.2), r, 3., 1.);
                }
                // Iron fire baskets and masonry footings.
                let base = pt(s * 2.98, 0., 1.24);
                for (h, w, dy) in [(0.17, 0.88, 0.34), (0.67, 0.61, 0.72), (1.09, 0.82, 0.17)] {
                    self.masonry(base + Y * h, vec3(w, dy, w), r, 3., 1.08);
                }
                for i in 0..12 {
                    let a = i as f32 * TAU / 12.;
                    let d = vec3(a.cos(), 0., a.sin());
                    self.rod(
                        base + Y * 1.15 + d * 0.23,
                        base + Y * 1.58 + d * 0.42,
                        0.031,
                        0x2b2221,
                    );
                    self.rod(
                        base + Y * 1.53 + d * 0.4,
                        base + Y * 1.53
                            + vec3((a + TAU / 12.).cos(), 0., (a + TAU / 12.).sin()) * 0.4,
                        0.039,
                        0x352b28,
                    );
                }
            }
            for i in 0..19 {
                let a = (i as f32 + 0.5) * PI / 19.;
                let keystone = i == 9;
                self.masonry(
                    pt(2.31 * a.cos(), 2.44 + 2.31 * a.sin(), 0.),
                    vec3(
                        if keystone { 0.91 } else { 0.68 },
                        0.375,
                        if keystone { 1.87 } else { 1.65 },
                    ),
                    r * Quat::from_rotation_z(a),
                    3.,
                    if keystone { 1.28 } else { 1. },
                );
            }
            self.masonry(pt(0., 5.53, -0.28), vec3(5.76, 0.95, 1.54), r, 3., 0.84);
            for i in -3..=3 {
                self.masonry(
                    pt(i as f32 * 0.8, 6.26, -0.27),
                    vec3(0.41, 0.58, 1.43),
                    r,
                    3.,
                    1.,
                );
            }
            self.flush_static();
        }
    }
    pub(super) fn braziers(&mut self, t: f32) {
        for i in 0..4 {
            let r = Quat::from_rotation_y(i as f32 * PI * 0.5);
            for s in [-1., 1.] {
                let base = r * vec3(2.98 * s, 1.21, -10.56);
                for k in 0..3 {
                    let x = Quat::from_rotation_y(k as f32 * PI / 3.) * Vec3::X * 0.48;
                    let bi = self.ensure_batch(4, 6);
                    let m = &mut self.batches[bi];
                    let off = m.vertices.len() as u16;
                    for (u, v) in [(-1., 0.), (1., 0.), (1., 1.), (-1., 1.)] {
                        m.vertices
                            .push(vtx(base + x * u + Y * v * 1.38, vec2(u, v), WHITE, Y, 7.));
                    }
                    for j in [0, 1, 2, 0, 2, 3] {
                        m.indices.push(off + j)
                    }
                }
                for j in 0..14 {
                    let k = j as f32;
                    let a = k * 2.4;
                    let h = (0.38 + 0.2 * (t * 9.2 + a).sin()) * (1. - k / 24.);
                    let start = base + vec3(a.sin() * 0.19, 0., a.cos() * 0.19);
                    let tip = start + vec3((t * 5. + k).cos() * 0.08, h + 0.3, 0.);
                    let u = (t * 0.74 + k * 0.31).fract();
                    self.ball_tiny(
                        tip + vec3(0.2 * (a + t + u).sin(), u * 1.1, 0.),
                        Vec3::splat(0.018 * (1. - u)),
                        0xffa232,
                    );
                }
                let mut rows = [(base, r, 0.); 5];
                for (j, row) in rows.iter_mut().enumerate() {
                    let f = j as f32;
                    *row = (
                        r * vec3(
                            s * 3.83,
                            5.57 - f * 0.68,
                            -10.48 + 0.061 * f * (t * 1.9 - f * 0.9 + s).sin(),
                        ),
                        r,
                        if j == 4 { 0.06 } else { 0.57 },
                    );
                }
                self.cape(rows, 0x671d1a);
            }
        }
    }
}
