//! Orthographic sunlight. Keep geometry is baked once. Construction reuses
//! a smaller map and only uploads new depth after the solids change.
use super::*;
use crate::platforms::Deck;

#[derive(Clone, Copy)]
pub(super) struct Projection {
    pixels: usize,
    span: f32,
    height: f32,
}
const KEEP: Projection = Projection {
    pixels: 2048,
    span: 64.,
    height: 12.75,
};
const BUILD: Projection = Projection {
    pixels: 1024,
    span: 92.,
    height: 21.25,
};
pub(super) const HILLS: Projection = Projection {
    pixels: 1024,
    span: 320.,
    height: 51.,
};

impl Projection {
    pub(super) fn uniform(self) -> Vec3 {
        vec3(self.span, self.height, self.pixels as f32)
    }
    fn project(self, p: Vec3) -> Vec2 {
        ((p.xz() + vec2(1.18, 0.84) * p.y) / self.span + Vec2::splat(0.5)) * self.pixels as f32
    }
    fn map(self) -> Vec<u8> {
        vec![0; self.pixels * self.pixels]
    }
    fn raster(self, depth: &mut [u8], triangle: [Vec3; 3]) {
        let [a, b, c] = triangle.map(|p| self.project(p));
        let det = (b - a).perp_dot(c - a);
        if det.abs() < 0.0001 {
            return;
        }
        let lo = a.min(b).min(c).max(Vec2::ZERO).floor();
        let hi = a.max(b).max(c).min(Vec2::splat(self.pixels as f32)).ceil();
        for y in lo.y as usize..hi.y as usize {
            for x in lo.x as usize..hi.x as usize {
                let v = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
                let u = v.perp_dot(c - a) / det;
                let w = (b - a).perp_dot(v) / det;
                if u < 0. || w < 0. || u + w > 1. {
                    continue;
                }
                let height = triangle[0].y * (1. - u - w) + triangle[1].y * u + triangle[2].y * w;
                let texel = &mut depth[y * self.pixels + x];
                *texel = (*texel).max((height * (255. / self.height)).round() as u8);
            }
        }
    }
    fn texture(self, depth: &[u8]) -> Texture2D {
        let rgba: Vec<u8> = depth.iter().flat_map(|&z| [z, z, z, 255]).collect();
        let map = Texture2D::from_rgba8(self.pixels as u16, self.pixels as u16, &rgba);
        map.set_filter(FilterMode::Nearest);
        map
    }
    pub(super) fn bake<'a>(self, meshes: impl Iterator<Item = &'a Mesh>) -> Texture2D {
        let mut depth = self.map();
        for mesh in meshes {
            for face in mesh.indices.chunks_exact(3) {
                self.raster(
                    &mut depth,
                    std::array::from_fn(|i| mesh.vertices[face[i] as usize].position),
                );
            }
        }
        self.texture(&depth)
    }
    fn solid(self, depth: &mut [u8], d: Deck) {
        // The light is above and towards negative X and Z. Only the three
        // sun-facing faces can contribute a highest surface along a ray.
        let start = d.min;
        let s = d.size();
        let x = Vec3::X * s.x;
        let y = Y * s.y;
        let z = Vec3::Z * s.z;
        for (corner, u, v) in [(start + y, x, z), (start, y, z), (start, x, y)] {
            let far = corner + u + v;
            self.raster(depth, [corner, corner + u, far]);
            self.raster(depth, [corner, far, corner + v]);
        }
    }
}

struct BuildMap {
    decks: Vec<Deck>,
    depth: Vec<u8>,
    rgba: Vec<u8>,
    texture: Texture2D,
}

impl BuildMap {
    fn new() -> Self {
        let depth = BUILD.map();
        Self {
            decks: Vec::new(),
            texture: BUILD.texture(&depth),
            rgba: vec![255; depth.len() * 4],
            depth,
        }
    }
    fn update(&mut self, decks: &[Deck]) {
        if decks == self.decks {
            return;
        }
        self.decks.clear();
        self.decks.extend_from_slice(decks);
        self.depth.fill(0);
        for d in decks
            .iter()
            .copied()
            .filter(|d| d.max.y > crate::build::MEADOW)
        {
            BUILD.solid(&mut self.depth, d);
        }
        for (dst, src) in self.rgba.chunks_exact_mut(4).zip(&self.depth) {
            dst[0] = *src;
        }
        self.texture
            .update_from_bytes(BUILD.pixels as u32, BUILD.pixels as u32, &self.rgba);
    }
}

#[derive(Default)]
pub(super) struct Sun {
    keep: Option<Texture2D>,
    build: Option<BuildMap>,
    in_build: Option<bool>,
}
impl Graphics {
    pub(super) fn illuminate(&mut self, decks: Option<&[Deck]>) {
        if let Some(decks) = decks {
            self.sun
                .build
                .get_or_insert_with(BuildMap::new)
                .update(decks);
        }
        if self.sun.in_build == Some(decks.is_some()) {
            return;
        }
        self.sun.in_build = Some(decks.is_some());
        let (map, spec) = if let Some(build) = self.sun.build.as_ref().filter(|_| decks.is_some()) {
            (build.texture.clone(), BUILD.uniform())
        } else {
            let keep = self
                .sun
                .keep
                .get_or_insert_with(|| KEEP.bake(self.static_world.iter().map(|b| &b.mesh)));
            (keep.clone(), KEEP.uniform())
        };
        #[cfg(skinned)]
        self.actors.sun(map.clone(), spec);
        self.toon.sun(map.clone(), spec);
        self.valley.sun(map, spec, self.shadows.texture());
    }
}

// Macroquad does not preprocess GLSL includes. Reuse exactly the same depth
// comparison for the courtyard, the character skin and the meadow.
pub(super) fn fragment(source: &str) -> String {
    source.replace("// @sunlight", include_str!("sunlight.glsl"))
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
    fn construction_shades_the_meadow_and_the_highest_build_cells() {
        let mut depth = BUILD.map();
        let deck = Deck::new(vec3(21.5, 18., 21.5), Vec3::ONE);
        BUILD.solid(&mut depth, deck);
        let uv = BUILD.project(deck.top());
        let idx = uv.y as usize * BUILD.pixels + uv.x as usize;
        assert_eq!(depth[idx], 216);
        let on_lawn = Deck::new(vec3(0., 5., 0.), vec3(8., 4., 8.));
        BUILD.solid(&mut depth, on_lawn);
        let under = BUILD.project(vec3(6., 1., 3.5));
        assert!(depth[under.y as usize * BUILD.pixels + under.x as usize] > 12);
        assert_eq!(depth[0], 0);
    }
    #[test]
    fn tallest_surface_occludes_independent_of_draw_order() {
        let mut depth = KEEP.map();
        const SIZE: usize = KEEP.pixels;
        for h in [2., 6., 1.] {
            let p = vec3(-1.18 * h, h, -0.84 * h);
            KEEP.raster(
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
