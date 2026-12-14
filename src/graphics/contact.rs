use super::*;

// World-space sparks. Hashing the origin and index makes the trajectories
// stable through camera changes and independent of render rate or ping.
fn hash(seed: u32) -> f32 {
    let mut v = seed.wrapping_mul(0x9e3779b9);
    v ^= v >> 16;
    v = v.wrapping_mul(0x21f0aaad);
    v ^= v >> 15;
    (v >> 8) as f32 / 16777216.
}

impl Graphics {
    pub(super) fn contact(&mut self, hit: Contact, eye: Vec3) {
        let (tone, count, scale) = match hit.kind {
            Kind::Strike => (0xffb759, 13, 1.),
            Kind::Guard => (0xa4ddff, 17, 1.14),
            Kind::Critical => (0xff8821, 23, 1.48),
            Kind::Arrow => (0xf3c686, 10, 0.83),
            Kind::Rod => (0x7dd9d8, 8, 0.62),
        };
        let t = hit.age;
        let origin = hit.point;
        let normal = hit.normal.try_normalize().unwrap_or(Vec3::Z);
        let across = Y.cross(normal);
        let view = (eye - origin).normalize_or_zero();
        let seed = origin.x.to_bits() ^ origin.y.to_bits() ^ origin.z.to_bits();
        for j in 0..count {
            let i = seed.wrapping_add(j * 7);
            let k = |n| hash(i.wrapping_add(n));
            let life = 0.105 + 0.195 * k(0);
            if t >= life {
                continue;
            }
            let angle = (j as f32 + 0.5 * k(1)) * 2.39996;
            let tangent = across * angle.cos() + Y * angle.sin();
            let vel =
                scale * (tangent * (1.1 + 1.84 * k(2)) + normal * (0.51 + 1.58 * k(3))) + Y * 0.8;
            let pos = |age: f32| origin + tangent * 0.035 + vel * age - Y * age * age * 7.2;
            let head = pos(t + 0.013);
            let tail = pos((t - 0.024 * k(4)).max(0.));
            let opacity = 1. - (t / life).powi(2);
            let width = (0.010 + 0.011 * k(5)) * opacity * scale;
            let side = (head - tail).cross(view).normalize_or_zero() * width;
            let mut c = color(tone);
            c.a = opacity;
            let i = self.ensure_batch(4, 6);
            let m = &mut self.batches[i];
            let base = m.vertices.len() as u16;
            for (pt, sign, u) in [
                (tail, -1., 0.),
                (tail, 1., 0.),
                (head, 1., 1.),
                (head, -1., 1.),
            ] {
                m.vertices
                    .push(vtx(pt + side * sign, vec2(sign, u), c, view, 11.));
            }
            for a in [0, 1, 2, 0, 2, 3] {
                m.indices.push(base + a)
            }
        }
    }
}
