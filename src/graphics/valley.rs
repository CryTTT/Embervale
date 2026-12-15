//! A contiguous valley floor, ridges and tree stands around the play space.
use super::action::ramp;
use super::*;
use crate::build::MEADOW;
use std::collections::HashMap;
use std::f32::consts::TAU;
const A: usize = 224;
const R: usize = 91;
const MAX_MESH_INDICES: usize = 4500;
fn high(r: f32, a: f32) -> f32 {
    let ridge =
        (0.56 + 0.44 * (3. * a + 0.4).sin()) * (0.5 + 0.5 * (0.052 * r + 2.2 * a.cos()).sin());
    // Even the playable square's furthest corners must meet the flat deck.
    if r <= 32. {
        return MEADOW;
    }
    let land = (0.32 + (r - 26.) * 0.08).clamp(0., 4.7);
    let apron = (ramp((r - 29.) / 9., 0., 1.)) * ramp((128. - r) / 30., 0., 1.);
    let raw = land
        + apron
            * (2.9
                + 6.4 * ridge
                + 2.2 * (r * 0.108 + 1.7 * a.sin()).sin()
                + 1.1 * (r * 0.264 - 4.7 * a.cos()).sin());
    let x = a.sin() * r;
    let z = a.cos() * r;
    let y = (raw - 11. * (-((x / 18.).powi(2) + ((z + 70.) / 31.).powi(2)) * 1.5).exp()).max(0.22);
    // A broken second ridgeline runs behind the pines, with a lower pass
    // towards the water. Keep the playable clearing perfectly level.
    let spur = (a * 13. + r * 0.074).sin() * 2.2
        + (a * 29. - r * 0.19).cos() * 1.4
        + (a * 5. + 0.9).sin() * 4.8;
    let crest =
        ramp(r, 87., 128.) * (13.5 + spur + 4. * ridge) * (1. - 0.67 * ramp(-a.cos(), 0.62, 1.));
    MEADOW + (y - MEADOW) * ramp(r, 32., 41.) + crest
}
fn up(r: f32, a: f32) -> Vec3 {
    let dr = (high(r + 0.18, a) - high(r - 0.18, a)) / 0.36;
    let da = (high(r, a + 0.007) - high(r, a - 0.007)) / (r * 0.014).max(0.02);
    let radial = vec3(a.sin(), 0., a.cos());
    let tangent = vec3(a.cos(), 0., -a.sin());
    (Y - radial * dr - tangent * da).normalize_or_zero()
}
fn vertex(p: Vec3, uv: Vec2, tint: Color, n: Vec3) -> Vertex {
    Vertex {
        position: p,
        uv,
        color: tint.into(),
        normal: vec4(n.x, n.y, n.z, 0.),
    }
}
fn terrain_color(p: Vec3, n: Vec3) -> Color {
    let variation =
        0.86 + 0.09 * (p.x * 0.31 + p.z * 0.21).sin() + 0.05 * (p.z * 0.17 - p.x * 0.12).sin();
    let grass = vec3(0.25, 0.33, 0.25) * variation;
    let rock = vec3(0.40, 0.39, 0.36) * (0.91 + variation * 0.12);
    let exposed = ((1. - n.y.clamp(0., 1.)) * 1.4 + ((p.y - 5.) / 8.).clamp(0., 0.8)).clamp(0., 1.);
    let snow = ramp((p.y - 18.) / 5., 0., 1.) * 0.72;
    let albedo = grass.lerp(rock, exposed).lerp(vec3(0.70, 0.72, 0.72), snow);
    Color::new(albedo.x, albedo.y, albedo.z, 1.)
}
// Macroquad clamps individual draw calls to its configured index and vertex
// limits. Keep every submitted mesh below both limits and remap shared grid
// vertices inside each slice so the terrain remains continuous.
fn split_mesh(source: Mesh) -> Vec<Mesh> {
    let mut parts = Vec::new();
    let mut remap = HashMap::<u16, u16>::new();
    let mut part = Mesh {
        vertices: Vec::with_capacity(MAX_MESH_INDICES),
        indices: Vec::with_capacity(MAX_MESH_INDICES),
        texture: source.texture.clone(),
    };
    for triangle in source.indices.chunks_exact(3) {
        if part.indices.len() + 3 > MAX_MESH_INDICES {
            parts.push(part);
            remap.clear();
            part = Mesh {
                vertices: Vec::with_capacity(MAX_MESH_INDICES),
                indices: Vec::with_capacity(MAX_MESH_INDICES),
                texture: source.texture.clone(),
            };
        }
        for original in triangle {
            let local = *remap.entry(*original).or_insert_with(|| {
                let index = part.vertices.len() as u16;
                part.vertices.push(source.vertices[*original as usize]);
                index
            });
            part.indices.push(local);
        }
    }
    if !part.indices.is_empty() {
        parts.push(part);
    }
    parts
}
fn land(min_r: f32, max_r: f32) -> Mesh {
    // The inner disc is planar and only needs the boundary vertices.
    let rings = if max_r <= 32. { 1 } else { R };
    let mut m = Mesh {
        vertices: Vec::with_capacity((A + 1) * (rings + 1)),
        indices: Vec::with_capacity(A * rings * 6),
        texture: None,
    };
    for i in 0..=rings {
        let r = min_r + (max_r - min_r) * i as f32 / rings as f32;
        for j in 0..=A {
            let a = TAU * j as f32 / A as f32;
            let y = high(r, a);
            let p = vec3(a.sin() * r, y, a.cos() * r);
            let normal = up(r, a);
            m.vertices
                .push(vertex(p, vec2(p.x, p.z), terrain_color(p, normal), normal));
        }
    }
    let row = A + 1;
    // Submit nearby strips together so the camera can reject whole sections.
    for sector in 0..28 {
        let start = sector * A / 28;
        let end = (sector + 1) * A / 28;
        for i in 0..rings {
            for j in start..end {
                let a = (i * row + j) as u16;
                let b = a + 1;
                let c = a + row as u16;
                let d = c + 1;
                m.indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }
    m
}
fn tri(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, tint: Color) {
    let n = (b - a).cross(c - a).normalize_or_zero();
    let k = m.vertices.len() as u16;
    for p in [a, b, c] {
        m.vertices.push(vtx(p, vec2(p.x, p.z) * 0.42, tint, n, 1.));
    }
    m.indices.extend_from_slice(&[k, k + 1, k + 2]);
}
// Each whorl is a set of overlapping, folded boughs. Random offsets are
// stable across frames, and the outer needles droop below the branch centre.
fn pine(m: &mut Mesh, base: Vec3, h: f32, phase: f32, near: bool) {
    let fan = if near { 9 } else { 6 };
    let tiers = if near { 7 } else { 5 };
    let axis = vec3(phase.sin() * 0.043, 1., phase.cos() * 0.036);
    let at = |t: f32| base + axis * (t * h);
    let radius = h * (0.188 + 0.032 * (phase * 8.1).cos());
    let radial = |a: f32| vec3(a.cos(), 0., a.sin());
    let stem = h * 0.018;
    let bark = Color::new(0.26, 0.193, 0.13, 1.);
    let trunk = if near { 6 } else { 4 };
    for i in 0..trunk {
        let a = TAU * i as f32 / trunk as f32;
        let b = a + TAU / trunk as f32;
        let p = at(-0.11) + radial(a) * stem;
        let q = at(-0.11) + radial(b) * stem;
        let r = at(0.78) + radial(b) * stem * 0.21;
        let s = at(0.78) + radial(a) * stem * 0.21;
        tri(m, p, s, q, bark);
        tri(m, q, s, r, bark);
    }
    let needles = vec3(0.115, 0.235, 0.205).lerp(
        vec3(0.34, 0.375, 0.195),
        (0.5 + 0.5 * (phase * 5.3).sin()).powi(3),
    );
    let shade = 0.88 + 0.16 * (phase * 2.).cos();
    let step = TAU / fan as f32;
    for i in 0..tiers {
        let t = i as f32 / (tiers - 1) as f32;
        let y = 0.20 + 0.61 * t;
        let peak = at((y + 0.25 - 0.06 * t).min(1.));
        let spread = radius * (1. - 0.78 * t.powf(1.38));
        let hue = needles * shade * (0.73 + 0.38 * t);
        for j in 0..fan {
            let seed = phase * 4.1 + i as f32 * 31.71 + j as f32 * 11.31;
            let a = step * j as f32 + phase + i as f32 * 2.399 + seed.sin() * 0.1;
            let d = radial(a);
            let tip =
                at(y - 0.032 + 0.027 * seed.cos()) + d * spread * (1. + 0.19 * (seed * 2.4).sin());
            // A staggered fringe gives the canopy a broken silhouette.
            let left =
                at(y + 0.043) + radial(a - step * 0.67) * spread * (0.63 + 0.12 * seed.sin());
            let right =
                at(y + 0.034) + radial(a + step * 0.67) * spread * (0.64 + 0.14 * seed.cos());
            let k = m.vertices.len() as u16;
            for (p, u, v, gain, n) in [
                (peak, 0.5, 0., 0.75, d + Y * 0.88),
                (left, 0., 0.68, 0.86, radial(a - 0.34) + Y * 0.29),
                (tip, 0.5, 1., 1.24, d + Y * 0.58),
                (right, 1., 0.68, 0.94, radial(a + 0.34) + Y * 0.29),
            ] {
                let col = hue * (gain + 0.08 * (seed * 0.31).sin());
                m.vertices.push(vtx(
                    p,
                    vec2(u, v),
                    Color::new(col.x, col.y, col.z, 1.),
                    n.normalize(),
                    2.,
                ));
            }
            m.indices
                .extend_from_slice(&[k, k + 2, k + 1, k, k + 3, k + 2]);
        }
    }
}
fn forest() -> Vec<Mesh> {
    let mut meshes = Vec::new();
    let mut hash = 971u32;
    let mut random = || {
        hash = hash.wrapping_mul(1664525).wrapping_add(1013904223);
        hash as f32 / u32::MAX as f32
    };
    // Keep neighbouring trees together for the camera culling pass. Jittered
    // cells maintain separation, while two scales of openings break up rings.
    const SECTORS: usize = 20;
    for sector in 0..SECTORS {
        for layer in 0..4 {
            let mut trees = blank();
            for row in 0..5 {
                let radius = 30. + (layer * 5 + row) as f32 * 4.05;
                let count = (TAU * radius / (SECTORS as f32 * 3.55)).round() as usize;
                for i in 0..count {
                    let t = (i as f32 + 0.10 + 0.80 * random()) / count as f32;
                    let a = TAU * (sector as f32 + t) / SECTORS as f32;
                    let r = radius + (random() - 0.5) * 3.65;
                    let (x, z) = (a.sin() * r, a.cos() * r);
                    let clearings =
                        0.18 * (x * 0.124 + z * 0.184).cos() + 0.23 * (z * 0.072 - x * 0.164).sin();
                    if random() > 0.69 + clearings {
                        continue;
                    }
                    let ground = high(r, a);
                    if (ground < 1.55 && z < -41. && x.abs() < 17.) || up(r, a).y < 0.69 {
                        continue;
                    }
                    let h = (3.1 + random() * 7.3 + 1.5 * clearings)
                        * (0.79 + 0.21 * ramp(r, 28., 54.));
                    pine(
                        &mut trees,
                        vec3(x, ground - 0.19, z),
                        h,
                        TAU * random(),
                        layer < 2,
                    );
                }
            }
            if !trees.indices.is_empty() {
                meshes.push(trees);
            }
        }
    }
    meshes
}
pub(super) struct Valley {
    ground: Vec<Mesh>,
    outer: Vec<StaticBatch>,
    forest: Vec<StaticBatch>,
    material: Option<Material>,
    _surfaces: [Texture2D; 3],
}
impl Valley {
    pub(super) fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
                attribute vec3 position;
                attribute vec2 texcoord;
                attribute vec4 color0;
                attribute vec4 normal;
                uniform mat4 Projection;
                uniform mat4 Model;
                varying highp vec2 uv;
                varying lowp vec4 tint;
                varying highp vec3 world;
                varying highp vec4 surface;
                void main() {
                    world = (Model * vec4(position, 1.)).xyz;
                    uv = texcoord;
                    tint = color0 / 255.;
                    surface = normal;
                    gl_Position = Projection * vec4(world, 1.);
                }"#,
                fragment: &super::shadow::fragment(include_str!("valley.frag")),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: macroquad::miniquad::Comparison::LessOrEqual,
                    ..Default::default()
                },
                textures: vec![
                    "Grass".into(),
                    "Rock".into(),
                    "SunDepth".into(),
                    "Cast".into(),
                    "Relief".into(),
                ],
                uniforms: vec![
                    UniformDesc::new("CamPos", UniformType::Float3),
                    UniformDesc::new("Clock", UniformType::Float1),
                    UniformDesc::new("SunMap", UniformType::Float3),
                    UniformDesc::new("Deck", UniformType::Float1),
                    UniformDesc::new("HillMap", UniformType::Float3),
                    UniformDesc::new("Courtyard", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .map_err(|e| eprintln!("Valley shader unavailable: {e:?}"))
        .ok();
        let grass = crate::ui::image(include_bytes!(
            "../../assets/valley/aerial_grass_rock_Diffuse.png"
        ));
        let rock = crate::ui::image(include_bytes!(
            "../../assets/valley/rock_face_03_Diffuse.png"
        ));
        // A mipmapped sampler needs every level populated before the first draw.
        // Use the same generation and wrap path as the courtyard materials.
        super::surface(&grass, true);
        super::surface(&rock, true);
        if let Some(m) = &material {
            m.set_texture("Grass", grass.clone());
            m.set_texture("Rock", rock.clone());
        }
        let mut forest_meshes = forest();
        let outer = land(32., 144.);
        let relief = shadow::HILLS.bake(std::iter::once(&outer).chain(forest_meshes.iter()));
        if let Some(m) = &material {
            m.set_texture("Relief", relief.clone());
            m.set_uniform("HillMap", shadow::HILLS.uniform());
        }
        // A real sheet of water lies below the keep in the valley basin.
        let mut lake = Mesh {
            vertices: Vec::with_capacity(4),
            indices: Vec::with_capacity(6),
            texture: None,
        };
        let rect = [
            vec3(-16., 1.1, -100.),
            vec3(16., 1.1, -100.),
            vec3(16., 1.1, -42.),
            vec3(-16., 1.1, -42.),
        ];
        for p in rect {
            lake.vertices.push(vtx(
                p,
                vec2(p.x, p.z),
                Color::new(0.39, 0.55, 0.59, 0.80),
                Y,
                3.,
            ));
        }
        lake.indices.extend_from_slice(&[0, 2, 1, 0, 3, 2]);
        forest_meshes.push(lake);
        let forest = forest_meshes
            .into_iter()
            .flat_map(split_mesh)
            .map(StaticBatch::from_mesh)
            .collect();
        Self {
            ground: split_mesh(land(0., 32.)),
            outer: split_mesh(outer)
                .into_iter()
                .map(StaticBatch::from_mesh)
                .collect(),
            forest,
            material,
            _surfaces: [grass, rock, relief],
        }
    }
    pub(super) fn sun(&self, map: Texture2D, spec: Vec3, cast: Texture2D) {
        if let Some(m) = &self.material {
            m.set_texture("SunDepth", map);
            m.set_uniform("SunMap", spec);
            m.set_texture("Cast", cast);
        }
    }
    pub(super) fn draw(
        &self,
        camera: &Camera3D,
        frustum: &Frustum,
        inner_landscape: bool,
        time: f32,
        deck: f32,
    ) {
        if let Some(m) = &self.material {
            m.set_uniform("CamPos", camera.position);
            m.set_uniform("Clock", time);
            m.set_uniform("Deck", deck);
            m.set_uniform(
                "Courtyard",
                if inner_landscape { 0f32 } else { KEEP_RADIUS },
            );
            gl_use_material(m);
        } else {
            gl_use_default_material();
        }
        if self.material.is_some() || inner_landscape {
            for mesh in &self.ground {
                draw_mesh(mesh);
            }
        }
        for batch in self.outer.iter().chain(&self.forest) {
            if frustum.sees(batch) {
                draw_mesh(&batch.mesh);
            }
        }
        gl_use_default_material();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valley_mesh_reaches_the_lake_basin_and_has_real_ridge_geometry() {
        let basin = high(70., std::f32::consts::PI);
        let ridge = high(112., 1.1);
        assert!(
            basin < 1.1,
            "the lake needs a depressed physical terrain basin"
        );
        assert!(
            ridge > 5.,
            "the landscape should rise above the plaza as 3D ridges"
        );
        let mesh = land(0., 144.);
        assert!(mesh.vertices.len() > 20_000);
        assert!(mesh.indices.len() > 100_000);
        let parts = split_mesh(mesh);
        assert!(parts
            .iter()
            .all(|m| m.vertices.len() < 10_000 && m.indices.len() < 5_000));
        let trees: Vec<_> = forest().into_iter().flat_map(split_mesh).collect();
        assert!(!trees.is_empty());
        assert!(trees
            .iter()
            .all(|m| m.vertices.len() < 10_000 && m.indices.len() < 5_000));
    }
}
