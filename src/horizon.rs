use crate::graphics::color;
use macroquad::prelude::*;
use std::f32::consts::TAU;

fn mesh() -> Mesh {
    Mesh {
        vertices: Vec::with_capacity(3800),
        indices: Vec::with_capacity(4800),
        texture: None,
    }
}
fn facet(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, ink: u32) {
    let start = m.vertices.len() as u16;
    for v in [a, b, c] {
        m.vertices.push(Vertex::new2(v, Vec2::ZERO, color(ink)))
    }
    m.indices.extend([start, start + 1, start + 2]);
}

// Keep the distant silhouettes outside the entire playable spiral.
pub struct Horizon {
    islands: Mesh,
    flight: Mesh,
}
impl Horizon {
    pub fn new() -> Self {
        let mut islands = mesh();
        for i in 0..9 {
            let t = i as f32;
            let a = t * TAU / 9. + 0.24;
            let center = vec3(51. * a.cos(), 21. + 10. * (t * 2.2).sin(), 51. * a.sin());
            let r = 3.6 + 1.5 * (t * 1.67).cos();
            let rim = |j: i32| {
                let u = (j % 10) as f32 * TAU / 10.;
                vec3(u.cos(), 0., u.sin()) * r * (1. + 0.12 * (u * 3. + t).sin())
            };
            for j in 0..10 {
                let a = rim(j);
                let b = rim(j + 1);
                let lower = center - Vec3::Y * r * 0.42;
                let base = center - Vec3::Y * r * 1.58 + Vec3::X * 0.44;
                let bright = (a.x + a.z) > 0.;
                facet(
                    &mut islands,
                    center,
                    center + a,
                    center + b,
                    if bright { 0x81ad69 } else { 0xaecf77 },
                );
                facet(
                    &mut islands,
                    center + a,
                    center + b,
                    lower + a * 0.89,
                    0x487869,
                );
                facet(
                    &mut islands,
                    center + b,
                    lower + b * 0.89,
                    lower + a * 0.89,
                    0x49736d,
                );
                facet(
                    &mut islands,
                    lower + a * 0.89,
                    lower + b * 0.89,
                    base,
                    [0x51657c, 0x637b93, 0x7891a5, 0x52687b][(j as usize + i) % 4],
                );
            }
            for j in 0..3 {
                let root = center + rim(3 * j + 1) * 0.53;
                let size = 0.7 + (t + j as f32).cos().abs() * 0.66;
                for k in 0..2 {
                    let bottom = root + Vec3::Y * (k as f32 * 1.18 * size);
                    for l in 0..5 {
                        let pt =
                            |n: i32| bottom + rim(n * 2) * (size * (1.12 - k as f32 * 0.34) / r);
                        facet(
                            &mut islands,
                            pt(l),
                            pt(l + 1),
                            bottom + Vec3::Y * (size * 2.65),
                            [0x215355, 0x347462, 0x428867][(l + k) as usize % 3],
                        );
                    }
                }
            }
            // Slender ruin with open arch on the largest outcrops.
            if i % 3 == 0 {
                let along = vec3(-a.sin(), 0., a.cos());
                let out = vec3(a.cos(), 0., a.sin());
                for j in 0..14 {
                    let arch = |n: i32, w: f32| {
                        let u = n as f32 * std::f32::consts::PI / 14.;
                        center + along * (w * u.cos()) + Vec3::Y * (w * u.sin() + 2.4)
                    };
                    let (p, q, b, c) = (
                        arch(j, 1.35),
                        arch(j + 1, 1.35),
                        arch(j, 1.85),
                        arch(j + 1, 1.85),
                    );
                    facet(&mut islands, p, q, b, 0xf7d59e);
                    facet(&mut islands, q, c, b, 0xecd5a4);
                }
                for side in [-1., 1.] {
                    let p = center + along * side * 1.35;
                    let q = p + along * side * 0.5;
                    let h = Vec3::Y * 2.4;
                    facet(&mut islands, p, q, p + h, 0xf1d6a1);
                    facet(&mut islands, q, p + h, q + h, 0xead09d);
                    facet(&mut islands, p, p + h, p + out * 0.45, 0x907c70);
                }
            }
        }
        Self {
            islands,
            flight: mesh(),
        }
    }

    pub fn draw(&mut self, cam: &Camera3D, trail: bool, t: f32) {
        set_camera(cam);
        if trail {
            draw_mesh(&self.islands)
        }
        self.flight.indices.clear();
        self.flight.vertices.clear();
        for flock in 0..3 {
            for j in 0..5 {
                let i = j as f32;
                let a = t * 0.103 + flock as f32 * 2.094 - i * 0.051;
                let axis = vec3(a.cos(), 0., a.sin());
                let forward = vec3(-a.sin(), 0., a.cos());
                let span = axis * (if j % 2 == 0 { 1. } else { -1. });
                let center = axis * (38. + if j % 2 == 0 { i * 0.56 } else { -i * 0.56 })
                    + Vec3::Y
                        * (if trail { cam.position.y + 4. } else { 16. }
                            + 1.3 * (a * 2.).cos()
                            + i * 0.23);
                let flap = (t * 5. + i * 1.2).sin() * 0.27;
                for side in [-1., 1.] {
                    let bend = center + span * side * 0.32 + Vec3::Y * (0.14 + flap * 0.55);
                    let tip = center + span * side * 0.68 + Vec3::Y * flap - forward * 0.12;
                    facet(
                        &mut self.flight,
                        center - forward * 0.15,
                        center + forward * 0.15,
                        bend,
                        0x364c64,
                    );
                    facet(
                        &mut self.flight,
                        bend,
                        center - forward * 0.15,
                        tip,
                        0x364c64,
                    );
                }
            }
        }
        draw_mesh(&self.flight);
        set_default_camera();
    }
}
