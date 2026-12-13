use crate::graphics::color;
use macroquad::prelude::*;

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

pub struct Horizon {
    flight: Mesh,
}
impl Horizon {
    pub fn new() -> Self {
        Self { flight: mesh() }
    }

    pub fn draw(&mut self, cam: &Camera3D, trail: bool, t: f32) {
        set_camera(cam);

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
