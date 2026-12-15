//! Macro baked radial valley, forest bands and high broken ridges.
use super::action::ramp;
use super::*;
use macroquad::miniquad::{MipmapFilterMode, TextureWrap};
use std::collections::HashMap;
use std::f32::consts::TAU;
const A: usize = 224;
const R: usize = 91;
const MAX_MESH_INDICES: usize = 4500;
fn high(r: f32, a: f32) -> f32 {
    let ridge =
        (0.56 + 0.44 * (3. * a + 0.4).sin()) * (0.5 + 0.5 * (0.052 * r + 2.2 * a.cos()).sin());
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
    (raw - 11. * (-((x / 18.).powi(2) + ((z + 70.) / 31.).powi(2)) * 1.5).exp()).max(0.22)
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
    let mut m = Mesh {
        vertices: Vec::with_capacity((A + 1) * (R + 1)),
        indices: Vec::with_capacity(A * R * 6),
        texture: None,
    };
    for i in 0..=R {
        let r = min_r + (max_r - min_r) * i as f32 / R as f32;
        for j in 0..=A {
            let a = TAU * j as f32 / A as f32;
            let y = high(r, a);
            let p = vec3(a.sin() * r, y, a.cos() * r);
            m.vertices.push(vertex(
                p,
                vec2(p.x, p.z),
                Color::new(0.94, 0.93, 0.89, 1.),
                up(r, a),
            ));
        }
    }
    let row = A + 1;
    for i in 0..R {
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
fn clearing() -> Mesh {
    let mut m = Mesh {
        vertices: Vec::with_capacity(A + 2),
        indices: Vec::with_capacity(A * 3),
        texture: None,
    };
    let center = vec3(0., 4.96, 0.);
    let probe = Color::new(0.18, 0.95, 0.22, 1.);
    m.vertices.push(vertex(center, vec2(0., 0.), probe, Y));
    for j in 0..A {
        let a = TAU * j as f32 / A as f32;
        let p = vec3(23.5 * a.sin(), 4.96, 23.5 * a.cos());
        m.vertices.push(vertex(p, vec2(p.x, p.z) * 0.026, probe, Y));
    }
    for j in 0..A {
        m.indices
            .extend_from_slice(&[0, 1 + j as u16, 1 + ((j + 1) % A) as u16]);
    }
    m
}
fn tri(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, tint: Color) {
    let n = (b - a).cross(c - a).normalize_or_zero();
    let k = m.vertices.len() as u16;
    for p in [a, b, c] {
        m.vertices.push(vertex(p, vec2(p.x, p.z) * 0.42, tint, n));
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
                .push(vertex(p, vec2(p.x, p.z) * 0.42, col, normal));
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
    let ground = high(vec2(x, z).length(), z.atan2(x));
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
    clearing: Mesh,
    outer: Vec<Mesh>,
    forest: Vec<Mesh>,
    material: Option<Material>,
    _grass: Texture2D,
    _rock: Texture2D,
}
impl Valley {
    pub(super) fn new() -> Self {
        let mat = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
   attribute vec3 position;attribute vec2 texcoord;attribute vec4 color0;attribute vec4 normal;
   uniform mat4 Model;uniform mat4 Projection;
   varying highp vec2 uv;varying lowp vec4 tint;varying highp vec3 world;varying highp vec3 nrm;
   void main(){vec4 p=Model*vec4(position,1.0);world=p.xyz;uv=texcoord;tint=color0/255.0;nrm=mat3(Model)*normal.xyz;gl_Position=Projection*p;}"#,
                fragment: include_str!("valley.frag"),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: macroquad::miniquad::Comparison::LessOrEqual,
                    color_blend: Some(macroquad::miniquad::BlendState::new(
                        macroquad::miniquad::Equation::Add,
                        macroquad::miniquad::BlendFactor::Value(
                            macroquad::miniquad::BlendValue::SourceAlpha,
                        ),
                        macroquad::miniquad::BlendFactor::OneMinusValue(
                            macroquad::miniquad::BlendValue::SourceAlpha,
                        ),
                    )),
                    ..Default::default()
                },
                textures: vec!["Grass".into(), "Rock".into()],
                uniforms: vec![UniformDesc::new("CamPos", UniformType::Float3)],
                ..Default::default()
            },
        );
        if let Err(e) = &mat {
            eprintln!("Valley shader unavailable: {e:?}");
        }
        let grass = crate::ui::image(include_bytes!(
            "../../assets/valley/aerial_grass_rock_Diffuse.png"
        ));
        let rock = crate::ui::image(include_bytes!(
            "../../assets/valley/rock_face_03_Diffuse.png"
        ));
        for texture in [&grass, &rock] {
            unsafe {
                let c = macroquad::window::get_internal_gl().quad_context;
                c.texture_set_wrap(
                    texture.raw_miniquad_id(),
                    TextureWrap::Repeat,
                    TextureWrap::Repeat,
                );
                c.texture_set_filter(
                    texture.raw_miniquad_id(),
                    FilterMode::Linear,
                    MipmapFilterMode::Linear,
                );
            }
        }
        if let Ok(m) = &mat {
            m.set_texture("Grass", grass.clone());
            m.set_texture("Rock", rock.clone());
        }
        let mut forest_meshes = forest();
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
            lake.vertices.push(vertex(
                p,
                vec2(p.x, p.z),
                Color::new(0.39, 0.55, 0.59, 0.80),
                Y,
            ));
        }
        lake.indices.extend_from_slice(&[0, 2, 1, 0, 3, 2]);
        forest_meshes.push(lake);
        let forest = forest_meshes.into_iter().flat_map(split_mesh).collect();
        let clearing = clearing();
        Self {
            material: mat.ok(),
            _grass: grass,
            _rock: rock,
            clearing,
            outer: split_mesh(land(23.5, 144.)),
            forest,
        }
    }
    pub(super) fn draw(&self, camera: &Camera3D, inner_landscape: bool) {
        let Some(m) = &self.material else { return };
        m.set_uniform("CamPos", camera.position);
        gl_use_material(m);
        if inner_landscape {
            gl_use_default_material();
            draw_mesh(&self.clearing);
            gl_use_material(m);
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
