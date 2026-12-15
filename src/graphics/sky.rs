use macroquad::prelude::*;

pub(super) struct Sky {
    shader: Option<Material>,
    panorama: Texture2D,
    _sky: Texture2D,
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
                // Keep the panorama at the far depth plane so subsequent 3D
                // terrain, structures and characters can pass depth testing.
                gl_Position = vec4(p, 1.0, 1.0);
            }"#,
                fragment: include_str!("sky.frag"),
            },
            MaterialParams {
                textures: vec!["Clouds".into()],
                uniforms: vec![
                    UniformDesc::new("Facing", UniformType::Float3),
                    UniformDesc::new("Across", UniformType::Float3),
                    UniformDesc::new("Above", UniformType::Float3),
                    UniformDesc::new("Clock", UniformType::Float1),
                ],
                ..Default::default()
            },
        );
        if let Err(e) = &shader {
            eprintln!("Sky unavailable: {e:?}");
        }
        let clouds = crate::ui::image(include_bytes!("../../assets/keep/kloppenheim_06.png"));
        if let Ok(material) = &shader {
            material.set_texture("Clouds", clouds.clone());
        }
        Self {
            shader: shader.ok(),
            panorama: crate::ui::image(include_bytes!("../../assets/keep/alps_field.png")),
            _sky: clouds,
        }
    }

    pub(super) fn draw(&self, cam: &Camera3D, time: f32) {
        let Some(shader) = &self.shader else { return };
        let dir = (cam.target - cam.position).normalize();
        let right = dir.cross(cam.up).normalize();
        let scale = (cam.fovy * 0.5).tan();
        shader.set_uniform("Facing", dir);
        shader.set_uniform("Clock", time);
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
