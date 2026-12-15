use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation};
use macroquad::prelude::*;

pub(super) struct Toon {
    mat: Option<Material>,
    // Material only retains raw GPU identifiers.
    _surfaces: [Texture2D; 3],
}

impl Toon {
    pub(super) fn new(ground: &Texture2D) -> Self {
        let mat = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
                attribute vec3 position;
                attribute vec2 texcoord;
                attribute vec4 color0;
                attribute vec4 normal;

                varying highp vec2 uv;
                varying lowp vec4 color;
                varying highp vec3 v_world;
                varying highp vec4 v_normal;

                uniform mat4 Model;
                uniform mat4 Projection;
                uniform float Time;

                void main() {
                    vec3 pos = position;
                    vec4 world = Model * vec4(pos, 1.0);
                    v_world = world.xyz;
                    v_normal = normal;
                    color = color0 / 255.0;
                    uv = texcoord;
                    gl_Position = Projection * world;
                }"#,
                fragment: &super::shadow::fragment(include_str!("toon.frag"))
                    .replace("// @craft", include_str!("craft.glsl")),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                textures: vec![
                    "Stone".into(),
                    "Oak".into(),
                    "Paving".into(),
                    "SunDepth".into(),
                    "Cast".into(),
                    "Flagstone".into(),
                ],
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("FireRadius", UniformType::Float1),
                    UniformDesc::new("Deck", UniformType::Float1),
                    UniformDesc::new("SunMap", UniformType::Float3),
                    UniformDesc::new("CamPos", UniformType::Float3),
                    UniformDesc::new("HazeOn", UniformType::Float1),
                ],
                ..Default::default()
            },
        );
        if let Err(e) = &mat {
            eprintln!("Toon material unavailable: {e:?}");
        }
        let stone = crate::ui::image(include_bytes!("../../assets/keep/mossy_stone_wall.png"));
        let oak = crate::ui::image(include_bytes!("../../assets/keep/medieval_wood.png"));
        let normals = crate::ui::image(include_bytes!("../../assets/keep/stone_normal.png"));
        for map in [&normals, &stone, &oak] {
            super::surface(map, true);
        }
        if let Ok(shader) = &mat {
            shader.set_uniform("FireRadius", crate::game::KEEP_RADIUS - 1.24);
            shader.set_texture("Paving", normals.clone());
            shader.set_texture("Stone", stone.clone());
            shader.set_texture("Oak", oak.clone());
            shader.set_texture("Flagstone", ground.clone());
        }
        Self {
            mat: mat.ok(),
            _surfaces: [stone, oak, normals],
        }
    }

    pub(super) fn sun(&self, texture: Texture2D, spec: Vec3) {
        if let Some(m) = &self.mat {
            m.set_texture("SunDepth", texture);
            m.set_uniform("SunMap", spec);
        }
    }

    pub(super) fn silhouettes(&self, mask: Texture2D, deck: f32) {
        if let Some(m) = &self.mat {
            m.set_texture("Cast", mask);
            m.set_uniform("Deck", deck);
        }
    }

    pub(super) fn begin(&self, cam_pos: Vec3, time: f32, haze: bool) {
        if let Some(m) = &self.mat {
            m.set_uniform("Time", time);
            m.set_uniform("CamPos", cam_pos);
            m.set_uniform("HazeOn", if haze { 1.0f32 } else { 0.0f32 });
            gl_use_material(m);
        }
    }

    pub(super) fn end(&self) {
        if self.mat.is_some() {
            gl_use_default_material();
        }
    }
}
