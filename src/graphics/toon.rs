use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation};
use macroquad::prelude::*;

pub(super) struct Toon {
    mat: Option<Material>,
}

impl Toon {
    pub(super) fn new() -> Self {
        let mat = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
                attribute vec3 position;
                attribute vec2 texcoord;
                attribute vec4 color0;
                attribute vec4 normal;

                varying lowp vec2 uv;
                varying lowp vec4 color;
                varying highp vec3 v_world;
                varying highp vec4 v_normal;

                uniform mat4 Model;
                uniform mat4 Projection;
                uniform float Time;

                void main() {
                    vec3 pos = position;
                    if (texcoord.x < -0.5 && texcoord.x > -1.5) {
                        float w = texcoord.y;
                        float gust = sin(Time * 2.4 + pos.x * 0.38 + pos.z * 0.31) * 0.7
                                   + sin(Time * 4.1 + pos.x * 0.85 - pos.z * 0.5) * 0.3;
                        pos.x += (0.04 + gust * 0.16) * w;
                        pos.z += (0.02 + gust * 0.10) * w;
                        pos.y -= abs(gust) * 0.03 * w;
                    }
                    vec4 world = Model * vec4(pos, 1.0);
                    v_world = world.xyz;
                    v_normal = normal;
                    color = color0 / 255.0;
                    uv = texcoord;
                    gl_Position = Projection * world;
                }"#,
                fragment: include_str!("toon.frag"),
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
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("CamPos", UniformType::Float3),
                    UniformDesc::new("HazeOn", UniformType::Float1),
                ],
                ..Default::default()
            },
        );
        if let Err(e) = &mat {
            eprintln!("Toon material unavailable: {e:?}");
        }
        Self { mat: mat.ok() }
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
