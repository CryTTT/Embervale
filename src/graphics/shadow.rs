//! Orthographic sunlight depth, baked once from the finished keep geometry.
//! Store the highest world Y along each ray. The shaders compare this against
//! the receiver height, so towers can shade both the ground and moving actors.
use super::*;

const SIZE: usize = 2048;
fn project(p: Vec3) -> Vec2 {
    ((p.xz() + vec2(1.18, 0.84) * p.y) / 64. + Vec2::splat(0.5)) * SIZE as f32
}
fn raster(depth: &mut [u8], triangle: [Vec3; 3]) {
    let [a, b, c] = triangle.map(project);
    let det = (b - a).perp_dot(c - a);
    if det.abs() < 0.0001 {
        return;
    }
    let lo = a.min(b).min(c).max(Vec2::ZERO).floor();
    let hi = a.max(b).max(c).min(Vec2::splat(SIZE as f32)).ceil();
    for y in lo.y as usize..hi.y as usize {
        for x in lo.x as usize..hi.x as usize {
            let v = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
            let u = v.perp_dot(c - a) / det;
            let w = (b - a).perp_dot(v) / det;
            if u < 0. || w < 0. || u + w > 1. {
                continue;
            }
            let height = triangle[0].y * (1. - u - w) + triangle[1].y * u + triangle[2].y * w;
            let texel = &mut depth[y * SIZE + x];
            *texel = (*texel).max((height * 20.).round() as u8);
        }
    }
}
pub(super) fn bake(world: &[StaticBatch]) -> Texture2D {
    let mut depth = vec![0; SIZE * SIZE];
    for batch in world {
        for face in batch.mesh.indices.chunks_exact(3) {
            raster(
                &mut depth,
                std::array::from_fn(|i| batch.mesh.vertices[face[i] as usize].position),
            );
        }
    }
    let rgba: Vec<_> = depth.into_iter().flat_map(|z| [z, z, z, 255]).collect();
    let map = Texture2D::from_rgba8(SIZE as u16, SIZE as u16, &rgba);
    map.set_filter(FilterMode::Nearest);
    map
}
// A separate orthographic coverage pass lets the floor receive animated
// silhouettes, including the player's full body when the camera draws only
// their hand. Overlapping faces write the same mask instead of darkening it
// repeatedly. The deck under the player becomes the receiver on the sky trail.
pub(super) struct Moving {
    target: RenderTarget,
    shader: Material,
}
impl Moving {
    pub(super) fn new() -> Self {
        let target = render_target(1536, 1536);
        target.texture.set_filter(FilterMode::Linear);
        let shader = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
            attribute vec3 position;
            uniform float Deck;
            void main() {
                vec2 ground = position.xz + (position.y - Deck) * vec2(1.18, .84);
                gl_Position = vec4(ground / 27., 0., 1.);
            }"#,
                fragment: r#"#version 100
            #ifdef GL_ES
            precision mediump float;
            #endif
            void main() { gl_FragColor = vec4(1.); }"#,
            },
            MaterialParams {
                uniforms: vec![UniformDesc::new("Deck", UniformType::Float1)],
                ..Default::default()
            },
        )
        .expect("Character shadow pass");
        Self { target, shader }
    }
    pub(super) fn texture(&self) -> Texture2D {
        self.target.texture.clone()
    }
    pub(super) fn begin(&self, deck: f32) {
        set_camera(&Camera2D {
            render_target: Some(self.target.clone()),
            ..Default::default()
        });
        clear_background(BLACK);
        self.shader.set_uniform("Deck", deck);
        gl_use_material(&self.shader);
    }
    pub(super) fn end(&self) {
        gl_use_default_material();
        set_default_camera();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tallest_surface_occludes_independent_of_draw_order() {
        let mut depth = vec![0; SIZE * SIZE];
        for h in [2., 6., 1.] {
            let p = vec3(-1.18 * h, h, -0.84 * h);
            raster(
                &mut depth,
                [
                    p - Vec3::X - Vec3::Z,
                    p + Vec3::Z * 2.,
                    p + Vec3::X - Vec3::Z,
                ],
            );
        }
        assert_eq!(depth[SIZE / 2 * SIZE + SIZE / 2], 120);
        assert_eq!(depth[0], 0);
    }
}
