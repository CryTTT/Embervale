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
    MEADOW + (y - MEADOW) * ramp(r, 32., 41.)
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
    for i in 0..rings {
        for j in 0..A {
            let a = (i * row + j) as u16;
            let b = a + 1;
            let c = a + row as u16;
            let d = c + 1;
            m.indices.extend_from_slice(&[a, c, b, b, c, d]);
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
fn canopy(m: &mut Mesh, c: Vec3, radii: Vec3, phase: f32, col: Color) {
    const SIDES: usize = 9;
    const RINGS: usize = 6;
    let start = m.vertices.len() as u16;
    for ring in 0..=RINGS {
        let lat = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * ring as f32 / RINGS as f32;
        for side in 0..=SIDES {
            let a = TAU * side as f32 / SIDES as f32 + phase;
            let wobble = 1. + 0.065 * (3. * a + phase).sin() * (2. * lat).cos();
            let radial = lat.cos() * wobble;
            let normal = vec3(
                a.cos() * lat.cos() / radii.x,
                lat.sin() / radii.y,
                a.sin() * lat.cos() / radii.z,
            )
            .normalize_or_zero();
            let p = c + vec3(
                radii.x * radial * a.cos(),
                radii.y * lat.sin(),
                radii.z * radial * a.sin(),
            );
            m.vertices
                .push(vtx(p, vec2(p.x, p.z) * 0.42, col, normal, 2.));
        }
    }
    for ring in 0..RINGS {
        for side in 0..SIDES {
            let a = start + (ring * (SIDES + 1) + side) as u16;
            let b = a + (SIDES + 1) as u16;
            m.indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
}
fn make_tree(m: &mut Mesh, x: f32, z: f32, seed: f32) {
    let ground = high(vec2(x, z).length(), x.atan2(z));
    let top = ground - 0.12;
    let h = 2.2 + 0.45 * (seed.sin() + 1.);
    let branch = vec3(x + 0.09 * seed.sin(), top + h * 0.68, z + 0.09 * seed.cos());
    for i in 0..7 {
        let a = TAU * i as f32 / 7.;
        let b = TAU * (i + 1) as f32 / 7.;
        let lo = vec3(x + a.cos() * 0.09, top, z + a.sin() * 0.09);
        let hi = vec3(x + b.cos() * 0.09, top, z + b.sin() * 0.09);
        let t1 = branch + vec3(a.cos() * 0.035, h * 0.32, a.sin() * 0.035);
        let t2 = branch + vec3(b.cos() * 0.035, h * 0.32, b.sin() * 0.035);
        tri(m, lo, t1, hi, Color::new(0.36, 0.25, 0.17, 1.));
        tri(m, hi, t1, t2, Color::new(0.30, 0.21, 0.15, 1.));
    }
    let green = if seed.sin() > 0.35 {
        Color::new(0.24, 0.35, 0.29, 1.)
    } else {
        Color::new(0.32, 0.40, 0.32, 1.)
    };
    canopy(
        m,
        branch + Y * h * 0.16,
        vec3(0.77, h * 0.28, 0.78),
        seed,
        green,
    );
    canopy(
        m,
        branch + vec3(0.43, h * 0.22, 0.14),
        vec3(0.45, h * 0.21, 0.51),
        seed + 1.7,
        green,
    );
    canopy(
        m,
        branch + vec3(-0.38, h * 0.31, -0.12),
        vec3(0.46, h * 0.24, 0.46),
        seed + 3.2,
        Color::new(green.r * 1.12, green.g * 1.10, green.b * 1.08, 1.),
    );
}
fn forest() -> Vec<Mesh> {
    let mut meshes = vec![Mesh {
        vertices: Vec::with_capacity(30_000),
        indices: Vec::with_capacity(45_000),
        texture: None,
    }];
    let mut hash = 7u32;
    for band in 0..12 {
        let radius = 36. + band as f32 * 5.;
        let count = (TAU * radius / 4.9) as usize;
        for i in 0..count {
            hash = hash.wrapping_mul(1664525).wrapping_add(1013904223);
            let phase = hash as f32 / u32::MAX as f32 * TAU;
            let a = TAU * i as f32 / count as f32 + phase * 0.12;
            let r = radius + (phase * 31.).sin() * 1.4;
            let m = meshes.last_mut().unwrap();
            if m.vertices.len() > 28000 {
                meshes.push(Mesh {
                    vertices: Vec::with_capacity(30_000),
                    indices: Vec::with_capacity(45_000),
                    texture: None,
                });
            }
            make_tree(meshes.last_mut().unwrap(), a.cos() * r, a.sin() * r, phase);
        }
    }
    meshes
}
pub(super) struct Valley {
    ground: Vec<Mesh>,
    outer: Vec<Mesh>,
    forest: Vec<Mesh>,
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
        let forest = forest_meshes.into_iter().flat_map(split_mesh).collect();
        Self {
            ground: split_mesh(land(0., 32.)),
            outer: split_mesh(outer),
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
    pub(super) fn draw(&self, camera: &Camera3D, inner_landscape: bool, time: f32, deck: f32) {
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
        for mesh in &self.outer {
            draw_mesh(mesh);
        }
        for mesh in &self.forest {
            draw_mesh(mesh);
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
