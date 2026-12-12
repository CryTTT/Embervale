use macroquad::prelude::*;

// Fully periodic multi-scale noise. The duplicated border keeps bilinear samples
// continuous when the cloud plane wraps, including on older OpenGL drivers.
fn cloud_map() -> Texture2D {
    const N: usize = 512;
    let mut seed = 123456789u32;
    let mut values = vec![0.; N*N];
    for (cells, weight) in [(8,0.43), (16,0.25), (32,0.15), (64,0.09), (128,0.05), (256,0.03)] {
        let grid: Vec<_> = (0..cells*cells).map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32
        }).collect();
        let at = |x:usize,y:usize| grid[(y%cells)*cells+x%cells];
        let axis = |i:usize| {
            let f = (i*cells) as f32 / N as f32;
            let t = f.fract();
            (f as usize, t*t*(3.-2.*t))
        };
        for y in 0..N {
            let (j, v) = axis(y);
            for x in 0..N {
                let (i, u) = axis(x);
                let row = |k| at(i,k)*(1.-u)+at(i+1,k)*u;
                values[y*N+x] += weight*(row(j)*(1.-v)+row(j+1)*v);
            }
        }
    }
    let mut data = Vec::with_capacity((N+1)*(N+1)*4);
    for y in 0..=N {
        for x in 0..=N {
            let n = (values[y%N*N+x%N]*255.) as u8;
            data.extend_from_slice(&[n,n,n,255]);
        }
    }
    let tex = Texture2D::from_rgba8(513,513,&data);
    tex.set_filter(FilterMode::Linear);
    tex
}

pub(super) struct Sky {
    shader: Option<Material>,
    clouds: Texture2D,
}

impl Sky {
    pub(super) fn new() -> Self {
        let shader = load_material(ShaderSource::Glsl {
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
        }, MaterialParams {
            uniforms: vec![
                UniformDesc::new("Facing",UniformType::Float3),
                UniformDesc::new("Across",UniformType::Float3),
                UniformDesc::new("Above",UniformType::Float3),
                UniformDesc::new("Wind",UniformType::Float1),
            ], ..Default::default()
        });
        if let Err(e)=&shader { eprintln!("Sky unavailable: {e:?}"); }
        Self { shader: shader.ok(), clouds:cloud_map() }
    }

    pub(super) fn draw(&self, cam:&Camera3D, time:f32) {
        let Some(shader)=&self.shader else { return };
        let dir=(cam.target-cam.position).normalize();
        let right=dir.cross(cam.up).normalize();
        let scale=(cam.fovy*0.5).tan();
        shader.set_uniform("Facing",dir);
        shader.set_uniform("Across",right*scale*screen_width()/screen_height().max(1.));
        shader.set_uniform("Above",right.cross(dir)*scale);
        shader.set_uniform("Wind",time*0.0018);
        gl_use_material(shader);
        draw_texture(&self.clouds,0.,0.,WHITE);
        gl_use_default_material();
    }
}
