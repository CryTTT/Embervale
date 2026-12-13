//! Mixamo bind-space animation. Skinning is local to rendering, never sent over the network.
use super::*;
use macroquad::miniquad::Comparison;

type Joint = (String, i32, Vec3);
type Point = (Vec3, Vec3, [usize; 4], [f32; 4]);
type Corner = (usize, f32, f32);
type Surface = (String, Vec<Point>, Vec<Corner>);
type Clip = (Vec<String>, Vec<Vec<Quat>>);
type Skeleton = Vec<(Quat, Vec3)>;

struct Part {
    texture: Texture2D,
    points: Vec<Point>,
    faces: Vec<Corner>,
    arm: Vec<Corner>,
    deformed: Vec<(Vec3, Vec3)>,
}
struct Actor {
    joints: Vec<Joint>,
    parts: Vec<Part>,
    tracks: Vec<Vec<Option<usize>>>,
    hand: usize,
    elbow: usize,
    knuckle: usize,
}
pub(super) struct Actors {
    models: Vec<Actor>,
    clips: Vec<Clip>,
    shader: Material,
    scratch: Mesh,
}

fn skin(name: &str) -> &'static [u8] {
    include!(concat!(env!("OUT_DIR"), "/skins.rs"))
}

pub(super) fn cadence(speed: f32) -> f32 {
    TAU / (1.55 + (speed - 1.5).max(0.) * 0.55)
        .min(4.3)
        .max(speed * 0.54)
}

fn sample(clip: &Clip, track: Option<usize>, t: f32, looped: bool) -> Quat {
    let Some(channel) = track else { return I };
    let frames = &clip.1;
    let n = frames.len();
    let f = if looped {
        t.rem_euclid(1.) * n as f32
    } else {
        t.clamp(0., 1.) * (n - 1) as f32
    };
    let i = f.floor() as usize;
    frames[i % n][channel]
        .slerp(frames[(i + 1) % n][channel], f.fract())
        .normalize()
}

fn equipment(p: &Hero) -> u8 {
    if p.course.is_some() {
        0
    } else if p.enemy == 0 && p.id != 0 {
        1
    } else {
        p.weapon()
    }
}

impl Actors {
    pub(super) fn new() -> Self {
        let clips: Vec<Clip> =
            serde_json::from_slice(include_bytes!("../../rigs/clips.json")).unwrap();
        let models = [
            include_bytes!("../../rigs/actor1.json").as_slice(),
            include_bytes!("../../rigs/actor2.json").as_slice(),
            include_bytes!("../../rigs/actor3.json").as_slice(),
            include_bytes!("../../rigs/actor4.json").as_slice(),
        ]
        .iter()
        .map(|bytes| {
            let (joints, surfaces): (Vec<Joint>, Vec<Surface>) =
                serde_json::from_slice(bytes).unwrap();
            let bone = |name: &str| joints.iter().position(|b| b.0 == name).unwrap();
            let mut parts = Vec::new();
            for (name, points, faces) in surfaces {
                let texture = Texture2D::from_file_with_format(skin(&name), Some(ImageFormat::Png));
                texture.set_filter(FilterMode::Linear);
                let arm = faces
                    .chunks_exact(3)
                    .filter(|tri| {
                        tri.iter().all(|&(i, _, _)| {
                            let name = &joints[points[i].2[0]].0;
                            name.starts_with("RightHand") || name == "RightForeArm"
                        })
                    })
                    .flatten()
                    .copied()
                    .collect();
                let deformed = vec![(Vec3::ZERO, Vec3::ZERO); points.len()];
                parts.push(Part {
                    points,
                    faces,
                    texture,
                    arm,
                    deformed,
                });
            }
            let tracks = clips
                .iter()
                .map(|c| {
                    joints
                        .iter()
                        .map(|j| c.0.iter().position(|x| *x == j.0))
                        .collect()
                })
                .collect();
            Actor {
                hand: bone("RightHand"),
                elbow: bone("RightForeArm"),
                knuckle: bone("RightHandMiddle1"),
                joints,
                parts,
                tracks,
            }
        })
        .collect();
        let shader = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
 attribute vec3 position;
 attribute vec4 normal;
 attribute vec2 texcoord;
 uniform mat4 Projection;
 uniform mat4 Model;
 varying highp vec3 P;
 varying highp vec3 N;
 varying lowp vec2 uv;
 void main(){P=position; N=normal.xyz;uv=texcoord;gl_Position=Projection*Model*vec4(P,1.0);}
 "#,
                fragment: include_str!("skin.frag"),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Eye", UniformType::Float3),
                    UniformDesc::new("Hit", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        Self {
            models,
            clips,
            shader,
            scratch: blank(),
        }
    }

    fn draw(
        &mut self,
        p: &Hero,
        anim: &AnimState,
        t: f32,
        eye: Vec3,
        first: Option<(Vec3, Quat)>,
    ) -> Vec3 {
        let actor = &mut self.models[p.skin.min(3)];
        let pose = actor.pose(&self.clips, p, anim, t);
        let mut floor = f32::INFINITY;
        for part in &mut actor.parts {
            if first.is_some() && part.arm.is_empty() {
                continue;
            }
            for ((point, normal, ids, weights), dest) in part.points.iter().zip(&mut part.deformed)
            {
                let mut pos = Vec3::ZERO;
                let mut n = Vec3::ZERO;
                for (&i, &w) in ids.iter().zip(weights) {
                    if w == 0. {
                        break;
                    }
                    let (r, j) = pose[i];
                    pos += (j + r * (*point - actor.joints[i].2)) * w;
                    n += (r * *normal) * w;
                }
                floor = floor.min(pos.y);
                *dest = (pos, n);
            }
        }
        let wrist = pose[actor.hand].1;
        let grip = wrist.lerp(pose[actor.knuckle].1, 0.8);
        let (origin, rot, scale) = if let Some((anchor, turn)) = first {
            // Bring the posed forearm into camera space without detaching its fingers.
            let axis = (wrist - pose[actor.elbow].1).normalize();
            let align = Quat::from_rotation_arc(axis, vec3(-0.18, 0.34, -0.93).normalize());
            let rot = turn * align;
            (eye + (anchor - eye) * 0.21 - rot * grip * 0.265, rot, 0.265)
        } else {
            let lift =
                (-floor).clamp(-0.18, 0.18) * (1. - anim.air_blend) - anim.land_squash - p.low;
            (p.pos + Y * lift, Quat::from_rotation_y(-p.yaw), 1.)
        };
        self.shader.set_uniform("Eye", eye);
        self.shader
            .set_uniform("Hit", ((p.flash - 0.32) * 5.).clamp(0., 0.8));
        gl_use_material(&self.shader);
        let mesh = &mut self.scratch;
        for part in &actor.parts {
            let faces = if first.is_some() {
                &part.arm
            } else {
                &part.faces
            };
            mesh.texture = Some(part.texture.clone());
            for chunk in faces.chunks(4950) {
                mesh.vertices.clear();
                mesh.indices.clear();
                for &(index, u, v) in chunk {
                    let (x, n) = part.deformed[index];
                    mesh.indices.push(mesh.vertices.len() as u16);
                    mesh.vertices.push(vtx(
                        origin + rot * x * scale,
                        vec2(u, v),
                        WHITE,
                        rot * n,
                        0.,
                    ));
                }
                draw_mesh(mesh);
            }
        }
        gl_use_default_material();
        origin + rot * grip * scale
    }
}

impl Actor {
    fn pose(&self, clips: &[Clip], p: &Hero, a: &AnimState, time: f32) -> Skeleton {
        let speed = a.smooth_vel.length();
        let run = ((speed - 3.5) / 2.).clamp(0., 1.);
        let amount = (speed / 1.25).min(1.);
        let phase = a.stride_phase / TAU;
        let local = Quat::from_rotation_y(p.yaw) * a.smooth_vel.extend(0.).xzy();
        let sideways = local.x.abs() / (local.x.abs() + local.z.abs()).max(0.01);
        let side = if local.x < 0. { 6 } else { 7 };
        let attack = (1. - p.attack / 0.22).clamp(0., 1.);
        let swing = (attack * PI).sin().max(0.);
        let item = equipment(p);
        let mut pose: Skeleton = Vec::with_capacity(self.joints.len());
        for (i, (name, parent, rest)) in self.joints.iter().enumerate() {
            let get = |c: usize, f, cycle| sample(&clips[c], self.tracks[c][i], f, cycle);
            let idle = get(0, time * 30. / 298. + (p.id % 17) as f32 * 0.09, true);
            let forward = get(1, phase, true).slerp(get(2, phase, true), run);
            let along = if local.z > 0. {
                get(8, phase, true)
            } else {
                forward
            };
            let gait = along.slerp(get(side, phase, true), sideways);
            let mut q = idle
                .slerp(gait, amount)
                .slerp(get(3, 0.5 - p.vel.y / 17.3, false), a.air_blend);
            let lower = name.contains("Leg") || name.contains("Foot") || name.contains("Toe");
            if item != 0 && name.starts_with("RightHand") && name != "RightHand" {
                q = get(4, 0.44, false);
            }
            if item == 1 && !lower && name != "Hips" {
                let ready = get(5, time * 30. / 76., true);
                if name.starts_with("Right") {
                    q = q.slerp(ready, 0.72 - 0.3 * amount);
                } else if name.starts_with("Spine") {
                    q = q.slerp(ready, 0.22);
                }
                q = q.slerp(get(4, attack, false), swing * 0.96);
            }
            if item == 2 && p.charge > 0. && !lower {
                q = q.slerp(
                    get(9, 0.14 + 0.48 * p.charge, false),
                    (p.charge * 4.).min(1.),
                );
            }
            if name == "Spine" {
                q *= Quat::from_rotation_x(-p.low * 1.7 - a.land_squash);
            }
            if name == "Head" {
                q = Quat::from_rotation_x(p.pitch * 0.75) * q
            }
            let (mut rotation, position) = if *parent < 0 {
                (q, *rest)
            } else {
                let parent = *parent as usize;
                let (r, x) = pose[parent];
                (r * q, x + r * (*rest - self.joints[parent].2))
            };
            // Aim constraints operate on the chain before its children inherit the rotation.
            if p.blocking || p.charge > 0. {
                let target = match name.as_str() {
                    "RightArm" => Some(vec3(0.35, -0.52, -0.78)),
                    "RightForeArm" if p.blocking => Some(vec3(-0.82, 0.5, -0.2)),
                    "RightForeArm" => Some(vec3(-0.45, 0.42, -0.8)),
                    "LeftArm" if p.charge > 0. => Some(vec3(-0.55, -0.5, -0.6)),
                    "LeftForeArm" if p.charge > 0. => Some(vec3(0.65, 0.6, p.charge - 0.45)),
                    _ => None,
                };
                if let Some(target) = target {
                    let axis = (self.joints[i + 1].2 - *rest).normalize();
                    rotation =
                        Quat::from_rotation_arc(rotation * axis, target.normalize()) * rotation;
                }
            }
            pose.push((rotation.normalize(), position));
        }
        pose
    }
}

impl Graphics {
    pub(super) fn draw_actor(&mut self, p: &Hero, a: &AnimState, t: f32, eye: Vec3) {
        let at = self.actors.draw(p, a, t, eye, None);
        self.toon.begin(eye, t, true);
        let item = equipment(p);
        let swing = (PI * p.attack / 0.22).sin();
        let rot = Quat::from_rotation_y(-p.yaw)
            * Quat::from_rotation_z(if p.blocking {
                1.26
            } else {
                -0.94 + 1.94 * swing
            })
            * Quat::from_rotation_x(if item == 2 { 0. } else { -0.43 - 1.25 * swing });
        self.weapon(at, rot, item, p.charge, 0.82);
        if item == 3 {
            self.line_to_float(at + rot * vec3(0., 0.82, -0.09), p)
        }
        if p.flash > 0.29 {
            for i in 0..10 {
                let angle = i as f32 * 2.4;
                let d = (0.5 - p.flash) * 3.;
                self.ball_tiny(
                    p.pos + Y * 1.14 + vec3(angle.sin(), angle.cos(), (angle * 2.).cos()) * d,
                    Vec3::splat(0.028),
                    if p.crit { GOLD } else { SNOW },
                );
            }
        }
    }

    pub(super) fn draw_hands(
        &mut self,
        p: &Hero,
        item: u8,
        eye: Vec3,
        t: f32,
        sway: f32,
    ) -> (Vec3, Quat) {
        let turn = Quat::from_rotation_y(-p.yaw) * Quat::from_rotation_x(p.pitch);
        let phase = 1. - (p.attack / 0.22).clamp(0., 1.);
        let swing = (phase * PI).sin();
        let fit = (screen_width() / screen_height().max(1.) / 1.45).min(1.);
        let offset = vec3(
            0.36 - 0.26 * swing + 0.022 * sway,
            -0.246 + 0.11 * swing - 0.023 * sway.abs() + 0.009 * (t * 2.7).sin(),
            -0.59 - p.charge * 0.18 - swing * 0.13,
        );
        let anchor = eye + turn * offset;
        let arm_anchor = eye + turn * vec3(offset.x * fit, offset.y, offset.z);
        let rot =
            turn * Quat::from_rotation_z(if p.blocking {
                1.23
            } else {
                0.18 + 1.18 * swing
            }) * Quat::from_rotation_x(-0.32 - swing * 0.93);
        let anim = self.anims.get(&p.id).copied().unwrap_or_default();
        self.actors.draw(p, &anim, t, eye, Some((arm_anchor, turn)));
        self.toon.begin(eye, t, true);
        self.weapon(
            anchor,
            rot,
            item,
            p.charge,
            if item == 1 { 0.64 } else { 0.54 },
        );
        (anchor, rot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_clips_are_animated_and_have_valid_rotations() {
        let clips: Vec<Clip> =
            serde_json::from_slice(include_bytes!("../../rigs/clips.json")).unwrap();
        assert_eq!(clips.len(), 10);
        for (names, frames) in clips {
            assert!(frames.len() > 2);
            assert!(frames.iter().any(|f| f != &frames[0]));
            for f in frames {
                assert_eq!(f.len(), names.len());
                assert!(f.iter().all(|q| q.is_normalized()));
            }
        }
    }

    #[test]
    fn skinned_characters_move_without_stretching_bones() {
        let clips: Vec<Clip> =
            serde_json::from_slice(include_bytes!("../../rigs/clips.json")).unwrap();
        for bytes in [
            include_bytes!("../../rigs/actor1.json").as_slice(),
            include_bytes!("../../rigs/actor2.json").as_slice(),
            include_bytes!("../../rigs/actor3.json").as_slice(),
            include_bytes!("../../rigs/actor4.json").as_slice(),
        ] {
            let (joints, parts): (Vec<Joint>, Vec<Surface>) =
                serde_json::from_slice(bytes).unwrap();
            for (name, points, faces) in parts {
                assert!(skin(&name).starts_with(b"\x89PNG"));
                assert_eq!(faces.len() % 3, 0);
                assert!(faces.iter().all(|corner| corner.0 < points.len()));
                for (_, _, ids, w) in points {
                    assert!(ids.iter().all(|id| *id < joints.len()));
                    assert!((w.iter().sum::<f32>() - 1.).abs() < 0.001);
                }
            }
            let index = |n: &str| joints.iter().position(|j| j.0 == n).unwrap();
            let tracks = clips
                .iter()
                .map(|c| {
                    joints
                        .iter()
                        .map(|j| c.0.iter().position(|s| *s == j.0))
                        .collect()
                })
                .collect();
            let actor = Actor {
                hand: index("RightHand"),
                elbow: index("RightForeArm"),
                knuckle: index("RightHandMiddle1"),
                parts: vec![],
                tracks,
                joints,
            };
            let mut p = Hero::new(1, String::new(), 0);
            let a = AnimState::default();
            let idle = actor.pose(&clips, &p, &a, 0.);
            p.attack = 0.11;
            let hit = actor.pose(&clips, &p, &a, 0.);
            assert!(idle[actor.hand].1.distance(hit[actor.hand].1) > 0.10);
            for (i, (_, parent, rest)) in actor.joints.iter().enumerate() {
                if *parent < 0 {
                    continue;
                }
                let j = *parent as usize;
                let length = rest.distance(actor.joints[j].2);
                assert!((length - hit[i].1.distance(hit[j].1)).abs() < 0.0001);
            }
        }
    }
}
