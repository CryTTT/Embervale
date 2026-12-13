use macroquad::prelude::*;

pub(super) struct Sky {
    shader: Option<Material>,
    panorama: Texture2D,
}

impl Sky {
    pub(super) fn new() -> Self {
        let shader = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
            attribute vec2 texcoord;
            uniform vec3 Facing;
            uniform vec3 Across;
            uniform vec3 Above;
            varying highp vec3 direction;
            void main() {
                vec2 p = (texcoord*2.0-1.0)*vec2(1.0,-1.0);
                direction = Facing + Across*p.x + Above*p.y;
                gl_Position = vec4(p, 0.0, 1.0);
            }"#,
                fragment: include_str!("sky.frag"),
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Facing", UniformType::Float3),
                    UniformDesc::new("Across", UniformType::Float3),
                    UniformDesc::new("Above", UniformType::Float3),
                ],
                ..Default::default()
            },
        );
        if let Err(e) = &shader {
            eprintln!("Sky unavailable: {e:?}");
        }
        Self {
            shader: shader.ok(),
            panorama: crate::ui::image(include_bytes!("../../assets/keep/misty_pines.png")),
        }
    }

    pub(super) fn draw(&self, cam: &Camera3D, _time: f32) {
        let Some(shader) = &self.shader else { return };
        let dir = (cam.target - cam.position).normalize();
        let right = dir.cross(cam.up).normalize();
        let scale = (cam.fovy * 0.5).tan();
        shader.set_uniform("Facing", dir);
        shader.set_uniform(
            "Across",
            right * scale * screen_width() / screen_height().max(1.),
        );
        shader.set_uniform("Above", right.cross(dir) * scale);

        gl_use_material(shader);
        draw_texture(&self.panorama, 0., 0., WHITE);
        gl_use_default_material();
    }
}
