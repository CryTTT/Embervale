//! Mixamo bind-space animation. Skinning is local to rendering, never sent over the network.
use super::*;
use macroquad::miniquad::Comparison;
#[path = "stance.rs"]
mod stance;
#[path = "viewarm.rs"]
mod viewarm;

type Joint = (String, i32, Vec3);
type Point = (Vec3, Vec3, [usize; 4], [f32; 4]);
type Corner = (usize, f32, f32);
type Surface = (String, Vec<Point>, Vec<Corner>);
type Clip = (Vec<String>, Vec<Vec<Quat>>);
type Skeleton = Vec<(Quat, Vec3)>;

// Index UV seams once when loading a model. The shadow and colour passes
// can then share exactly the same skinned positions, even across multiple
// players wearing the same outfit.
struct Section {
    corners: Vec<Corner>,
    indices: Vec<u16>,
}
fn sections(faces: &[Corner]) -> Vec<Section> {
    faces
        .chunks(4950)
        .map(|chunk| {
            let mut corners = Vec::new();
            let mut ids = HashMap::new();
            let mut indices = Vec::with_capacity(chunk.len());
            for &(index, u, v) in chunk {
                let key = (index, u.to_bits(), v.to_bits());
                let id = *ids.entry(key).or_insert_with(|| {
                    let id = corners.len() as u16;
                    corners.push((index, u, v));
                    id
                });
                indices.push(id);
            }
            Section { corners, indices }
        })
        .collect()
}
struct Part {
    texture: Texture2D,
    points: Vec<Point>,
    faces: Vec<Section>,
    arm: Vec<Section>,
    left: Vec<Section>,
}
#[derive(Default)]
struct SkinFrame {
    points: Vec<Vec<(Vec3, Vec3)>>,
    grip: Vec3,
    // Maps a world-oriented forearm to the camera-space first-person hand.
    arm_alignment: Quat,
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
    view_arms: Vec<viewarm::ViewArm>,
    clips: Vec<Clip>,
    shader: Material,
    scratch: Mesh,
    frames: HashMap<u32, SkinFrame>,
}

fn baked(name: &str) -> Option<&'static [u8]> {
    include!(concat!(env!("OUT_DIR"), "/skins.rs"))
}
fn skin(name: &str) -> &'static [u8] {
    baked(name).expect("Missing diffuse skin")
}
// Macroquad batches draw calls. A combined atlas keeps per-surface colour,
// tangent normals and specular strength together through deferred submission.
fn material(name: &str) -> Texture2D {
    let mut map =
        Image::from_file_with_format(skin(name), Some(ImageFormat::Png)).expect("Actor texture");
    if let Some(detail) = baked(&format!("detail_{name}")) {
        let packed =
            Image::from_file_with_format(detail, Some(ImageFormat::Png)).expect("Surface data");
        assert_eq!((map.width, map.height), (packed.width, packed.height));
        map.bytes.extend_from_slice(&packed.bytes);
    } else {
        map.bytes
            .extend([128, 128, 255, 92].repeat(map.width as usize * map.height as usize));
    }
    map.height *= 2;
    let texture = Texture2D::from_image(&map);
    surface(&texture, false);
    texture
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

impl Actors {
    pub(super) fn new() -> Self {
        let clips: Vec<Clip> =
            serde_json::from_slice(include_bytes!("../../rigs/clips.json")).unwrap();
        let models: Vec<Actor> = [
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
                let texture = material(&name);
                let sleeve = |hand: &str, elbow: &str| {
                    faces
                        .chunks_exact(3)
                        .filter(|tri| {
                            tri.iter().all(|&(i, _, _)| {
                                let name = &joints[points[i].2[0]].0;
                                name.starts_with(hand) || name == elbow
                            })
                        })
                        .flatten()
                        .copied()
                        .collect::<Vec<_>>()
                };
                let arm = sleeve("RightHand", "RightForeArm");
                let left = sleeve("LeftHand", "LeftForeArm");
                parts.push(Part {
                    points,
                    faces: sections(&faces),
                    texture,
                    arm: sections(&arm),
                    left: sections(&left),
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
        let view_arms = models
            .iter()
            .map(|model| viewarm::ViewArm::bind(model, &clips))
            .collect();
        let shader = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 120
 attribute vec3 position;
 attribute vec4 normal;
 attribute vec2 texcoord;
 uniform mat4 Projection;
 uniform mat4 Model;
 varying vec3 P;
 varying vec3 N;
 varying vec2 uv;
 void main(){P=position; N=normal.xyz;uv=texcoord;gl_Position=Projection*Model*vec4(P,1.0);}
 "#,
                fragment: &super::shadow::fragment(include_str!("skin.frag")),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    ..Default::default()
                },
                textures: vec!["SunDepth".into()],
                uniforms: vec![
                    UniformDesc::new("Eye", UniformType::Float3),
                    UniformDesc::new("SunMap", UniformType::Float3),
                    UniformDesc::new("FireRadius", UniformType::Float1),
                    UniformDesc::new("Hit", UniformType::Float1),
                    UniformDesc::new("Metal", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        Self {
            models,
            view_arms,
            clips,
            shader,
            scratch: blank(),
            frames: HashMap::new(),
        }
    }

    pub(super) fn sun(&self, map: Texture2D, spec: Vec3) {
        self.shader.set_texture("SunDepth", map);
        self.shader.set_uniform("SunMap", spec);
        self.shader.set_uniform("FireRadius", KEEP_RADIUS - 1.24);
    }

    pub(super) fn retain(&mut self, world: &World) {
        self.frames.retain(|id, _| world.get(*id).is_some());
    }

    fn prepare(&mut self, p: &Hero, anim: &AnimState, t: f32) -> Vec3 {
        let actor = &self.models[p.skin.min(3)];
        let pose = actor.pose(&self.clips, p, anim, t);
        let frame = self.frames.entry(p.id).or_default();
        frame.points.resize_with(actor.parts.len(), Vec::new);
        let mut floor = f32::INFINITY;
        for (part, positions) in actor.parts.iter().zip(&mut frame.points) {
            positions.resize(part.points.len(), (Vec3::ZERO, Vec3::ZERO));
            for ((point, normal, ids, weights), dest) in part.points.iter().zip(positions) {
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
        // The bow belongs in the support hand. The drawing hand follows the string.
        let bow = equipment(p) == 2;
        let (hand, knuckle, elbow, side) = if bow {
            (
                actor.joint("LeftHand"),
                actor.joint("LeftHandMiddle1"),
                actor.joint("LeftForeArm"),
                -1.,
            )
        } else {
            (actor.hand, actor.knuckle, actor.elbow, 1.)
        };
        let wrist = pose[hand].1;
        let grip = wrist.lerp(pose[knuckle].1, 0.8);
        let root = Quat::from_rotation_y(-p.yaw);
        let lift = (-floor).clamp(-0.055, 0.055) * (1. - anim.air_blend);
        let origin = p.pos + Y * lift;
        frame.grip = origin + root * grip;
        let axis = (wrist - pose[elbow].1).normalize();
        frame.arm_alignment =
            Quat::from_rotation_arc(axis, vec3(-0.18 * side, 0.34, -0.93).normalize())
                * root.inverse();
        for positions in &mut frame.points {
            for (x, n) in positions {
                *x = origin + root * *x;
                *n = root * *n;
            }
        }
        let at = frame.grip;
        self.submit(p, None, true);
        at
    }

    fn submit(&mut self, p: &Hero, first: Option<(Vec3, Quat)>, casting: bool) {
        let actor = &self.models[p.skin.min(3)];
        let frame = &self.frames[&p.id];
        let mesh = &mut self.scratch;
        for (part, positions) in actor.parts.iter().zip(&frame.points) {
            let pieces = if first.is_some() {
                if equipment(p) == 2 {
                    &part.left
                } else {
                    &part.arm
                }
            } else {
                &part.faces
            };
            mesh.texture = if casting {
                None
            } else {
                Some(part.texture.clone())
            };
            for section in pieces {
                mesh.vertices.clear();
                mesh.indices.clear();
                mesh.indices.extend_from_slice(&section.indices);
                for &(index, u, v) in &section.corners {
                    let (mut x, mut n) = positions[index];
                    if let Some((target, rot)) = first {
                        let forearm = rot * (x - frame.grip);
                        // Extend only the sleeve past the near plane. Fingers stay fixed to the grip.
                        let elbow = ((forearm.length() - 0.125) / 0.145).clamp(0., 1.);
                        x = target + forearm * (0.265 + 0.085 * elbow * elbow);
                        n = rot * n;
                    }
                    mesh.vertices.push(vtx(x, vec2(u, v), WHITE, n, 0.));
                }
                draw_mesh(mesh);
            }
        }
    }
    fn draw(&mut self, p: &Hero, eye: Vec3, first: Option<(Vec3, Quat)>) -> Vec3 {
        let frame = &self.frames[&p.id];
        let first =
            first.map(|(anchor, turn)| (eye + (anchor - eye) * 0.21, turn * frame.arm_alignment));
        let grip = frame.grip;
        self.shader.set_uniform("Eye", eye);
        self.shader
            .set_uniform("Metal", [0.84f32, 0.16, 0.58, 0.05][p.skin.min(3)]);
        self.shader
            .set_uniform("Hit", pulse(0.5 - p.flash, 0.028, 0.135) * 0.23);
        gl_use_material(&self.shader);
        self.submit(p, first, false);
        gl_use_default_material();
        grip
    }
}

// Local axes: positive Z is behind the player, positive X is their right.
#[derive(Default, Clone, Copy)]
struct Reaction {
    lean: Vec2,
    twist: f32,
    brace: f32,
    catch: f32,
    weight: f32,
    local: Vec2,
    plant: f32,
    travel: f32,
}
fn pulse(t: f32, peak: f32, end: f32) -> f32 {
    let x = (t / peak).min((end - t) / (end - peak)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}
impl Reaction {
    fn new(p: &Hero, a: &AnimState) -> Self {
        if a.hit_strength <= 0. {
            return Self::default();
        }
        let t = a.hit_age;
        let flight = a.hit_flight.max(0.21);
        let d = (Quat::from_rotation_y(p.yaw) * a.hit_direction).xz();
        let strength = a.hit_strength;
        let kick = pulse(t, 0.071, 0.257);
        let catch = pulse(t - flight + 0.082, 0.132, 0.306);
        let recovery = pulse(t - 0.12, 0.14, flight + 0.05);
        let weight =
            action::ramp(t, 0., 0.089) * (1. - action::ramp(t, flight + 0.035, flight + 0.253));
        let sign = if d.x.abs() > 0.12 {
            d.x.signum()
        } else if p.id % 2 == 0 {
            1.
        } else {
            -1.
        };
        Self {
            lean: d * strength * (kick - 0.30 * recovery - 0.42 * catch),
            twist: sign * strength * (pulse(t, 0.105, 0.357) - 0.36 * recovery),
            brace: strength * (0.69 * pulse(t, 0.128, flight + 0.04) + 0.86 * catch),
            catch: strength * catch,
            local: d,
            plant: a.catch_side,
            weight: weight * strength.min(1.),
            travel: (t / flight).clamp(0., 1.),
        }
    }
    fn rotation(self, name: &str) -> Quat {
        let pitch = self.lean.y;
        let side = self.lean.x;
        let (x, y, z) = match name {
            "Hips" => (-0.035 * self.brace, -0.136 * self.twist, 0.05 * side),
            "Spine" => (
                0.16 * pitch - 0.092 * self.brace,
                0.14 * self.twist,
                -0.165 * side,
            ),
            "Spine2" => (0.118 * pitch, 0.126 * self.twist, -0.128 * side),
            "Neck" => (
                0.12 * pitch - 0.14 * self.brace,
                -0.075 * self.twist,
                -0.09 * side,
            ),
            "RightArm" => (0.18 * self.brace, 0., 0.18 * self.brace),
            "LeftArm" => (0.14 * self.brace, 0., -0.22 * self.brace),
            "RightUpLeg" => (0.29 * self.brace, 0., 0.10 * self.brace),
            "LeftUpLeg" => (-0.06 * self.brace, 0., -0.09 * self.brace),
            "RightLeg" => (-0.44 * self.brace, 0., 0.),
            "LeftLeg" => (-0.12 * self.brace, 0., 0.),
            _ => return I,
        };
        Quat::from_rotation_z(z) * Quat::from_rotation_y(y) * Quat::from_rotation_x(x)
    }
}

impl Actor {
    fn pose(&self, clips: &[Clip], p: &Hero, a: &AnimState, time: f32) -> Skeleton {
        let reaction = Reaction::new(p, a);
        let speed = a.smooth_vel.length();
        let run = ((speed - 3.5) / 2.).clamp(0., 1.);
        let amount = (speed / 1.25).min(1.);
        let phase = a.stride_phase / TAU;
        let local = Quat::from_rotation_y(p.yaw) * a.smooth_vel.extend(0.).xzy();
        let sideways = local.x.abs() / (local.x.abs() + local.z.abs()).max(0.01);
        let side = if local.x < 0. { 6 } else { 7 };
        let stroke = a.action.cut(p, a.init);
        let lean = Quat::from_rotation_y(p.yaw) * a.action.lean.extend(0.).xzy();
        let guard = a.action.guard;
        let weight_shift = phase * TAU;
        let item = equipment(p);
        let mut pose: Skeleton = Vec::with_capacity(self.joints.len());
        for (i, (name, parent, rest)) in self.joints.iter().enumerate() {
            let get = |c: usize, f, cycle| sample(&clips[c], self.tracks[c][i], f, cycle);
            let idle = get(0, time * 30. / 298. + (p.id % 17) as f32 * 0.09, true);
            let forward = get(1, phase, true).slerp(get(2, phase, true), run);
            let along = if local.z > 0. {
                get(8, phase + 0.46, true)
            } else {
                forward
            };
            let gait = along.slerp(get(side, phase + 0.335, true), sideways);
            let mut q = idle
                .slerp(gait, amount)
                .slerp(get(3, 0.5 - p.vel.y / 17.3, false), a.air_blend);
            let lower = name.contains("Leg") || name.contains("Foot") || name.contains("Toe");
            if item == 2 && name.starts_with("LeftHand") && name != "LeftHand" {
                q = get(9, 0.68, false);
            }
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
                q = q.slerp(
                    get(4, 0.045 + stroke.travel * 0.92, false),
                    stroke.weight * 0.96,
                );
            }
            if item == 2 && a.action.aim > 0. && !lower {
                q = q.slerp(get(9, 0.14 + 0.57 * a.action.draw, false), a.action.aim);
            }
            if name == "Spine" {
                q = Quat::from_rotation_x(
                    lean.z - p.low * 1.32 - a.land_squash * 1.16 - guard * 0.06,
                ) * Quat::from_rotation_y(
                    (a.yaw_vel * 0.019).clamp(-0.14, 0.14) + 0.11 * stroke.sign * stroke.wind,
                ) * Quat::from_rotation_z(-lean.x)
                    * q;
            }
            if name == "Spine2" {
                q = Quat::from_rotation_x((p.pitch * 0.23).clamp(-0.24, 0.25)) * q;
            }
            if name == "Head" {
                q = Quat::from_rotation_x(p.pitch * 0.75) * q
            }
            // Keep the finger chain closed throughout a cut. Mixing the open
            // fingers of a locomotion clip into the grip used to free the
            // thumb, particularly on the unarmoured archer.
            if item == 1 && name.starts_with("RightHand") && name != "RightHand" {
                if let Some(suffix) = name.strip_prefix("RightHandThumb") {
                    let rest = vec3(0.77, -0.45, -0.45).normalize();
                    let bind = |d: Vec3| Quat::from_rotation_arc(rest, d.normalize());
                    let a = bind(vec3(0.40, -0.91, -0.09));
                    let b = bind(vec3(0.81, -0.47, 0.36));
                    let c = bind(vec3(0.72, 0.05, 0.69));
                    q = match suffix {
                        "1" => a,
                        "2" => a.inverse() * b,
                        "3" => b.inverse() * c,
                        _ => I,
                    };
                } else {
                    q = Quat::from_rotation_z(match name.as_bytes().last() {
                        Some(b'1') => -1.27,
                        Some(b'2') => -1.45,
                        Some(b'3') => -0.79,
                        _ => 0.,
                    });
                }
            }
            q = reaction.rotation(name) * q;
            let (rotation, position) = if *parent < 0 {
                let planted = 1. - a.air_blend;
                let roll = weight_shift.sin() * 0.028 * amount;
                let step =
                    0.07 * amount + 0.035 * run + 0.022 * amount * (weight_shift * 2. - 0.5).sin();
                let settle = a.land_squash + p.low + guard * 0.038;
                let mut hips = vec3(roll, -step - 0.035 - settle, 0.055 * guard) * planted;
                let shift = reaction.local * (0.069 * reaction.weight + 0.047 * reaction.catch);
                hips += vec3(
                    shift.x + reaction.plant * 0.039 * reaction.catch,
                    -0.090 * reaction.weight - 0.061 * reaction.catch,
                    shift.y,
                );
                (q, *rest + hips)
            } else {
                let parent = *parent as usize;
                let (r, x) = pose[parent];
                (r * q, x + r * (*rest - self.joints[parent].2))
            };
            pose.push((rotation.normalize(), position));
        }
        self.ground_feet(&mut pose, a, p, local);
        self.arms(&mut pose, a, p);
        self.recover(&mut pose, reaction, stroke.weight, item);
        pose
    }
}

impl Graphics {
    pub(super) fn cast_actor(&mut self, p: &Hero, a: &AnimState, t: f32) {
        let at = self.actors.prepare(p, a, t);
        self.equipped(p, a, at);
    }
    pub(super) fn draw_actor(&mut self, p: &Hero, a: &AnimState, t: f32, eye: Vec3) {
        let at = self.actors.draw(p, eye, None);
        self.toon.begin(eye, t, true);
        self.equipped(p, a, at);
    }
    fn equipped(&mut self, p: &Hero, a: &AnimState, at: Vec3) {
        if let Some((kind, push)) = a.build {
            crate::build::Sandbox::carry(self, at, p.yaw, kind, push);
            return;
        }
        let item = equipment(p);
        let stroke = a.action.cut(p, a.init);
        let grip = Quat::from_rotation_y(-p.yaw);
        let turn = Quat::from_rotation_x(p.pitch.clamp(-1.18, 1.18));
        let ready = Quat::from_rotation_z(-0.58 + 0.045 * a.yaw_vel - 0.57 * stroke.wind)
            * Quat::from_rotation_x(
                -0.58 + 0.96 * stroke.wind + 0.038 * a.stride_phase.cos() * a.smooth_vel.length(),
            );
        let guard = Quat::from_rotation_z(1.1) * Quat::from_rotation_x(-0.18);
        let cut = stroke.pose.rotation();
        let local = if item == 2 {
            turn * Quat::from_rotation_z(
                0.38 * (1. - a.action.aim) + 0.035 + 0.07 * a.action.release,
            )
        } else if item == 3 {
            Quat::from_rotation_x(-0.34 + 0.83 * stroke.wind - 1.24 * stroke.force)
        } else {
            I.slerp(turn, 0.42) * ready.slerp(guard, a.action.guard).slerp(cut, stroke.weight)
        };
        let recoil = Reaction::new(p, a);
        let deflect = Quat::from_rotation_z(-0.22 * recoil.brace - 0.255 * recoil.twist)
            * Quat::from_rotation_x(0.38 * recoil.lean.y - 0.14 * recoil.catch);
        let rot = grip * I.slerp(deflect, 1. - stroke.weight) * local;
        self.weapon(at, rot, item, a.action.draw, 0.82);
        if item == 3 {
            self.line_to_float(at + rot * vec3(0., 0.82, -0.09), p)
        }
    }

    pub(super) fn draw_hands(
        &mut self,
        p: &Hero,
        item: u8,
        eye: Vec3,
        t: f32,
        sway: f32,
        build_stroke: Option<f32>,
    ) -> (Vec3, Quat) {
        let turn = Quat::from_rotation_y(-p.yaw) * Quat::from_rotation_x(p.pitch);
        let fit = (screen_width() / screen_height().max(1.) / 1.45).min(1.);
        let anim = self.anims.get(&p.id).copied().unwrap_or_default();
        let act = anim.action;
        let stroke = act.cut(p, anim.init);
        let hit = Reaction::new(p, &anim);
        let lag = vec3(-anim.yaw_vel * 0.004, -anim.land_squash * 0.34, 0.);
        let bob = vec3(
            0.018 * sway,
            -0.018 * sway.abs() + 0.004 * (t * 2.7).sin(),
            0.,
        );
        let recoil = vec3(hit.lean.x * 0.052, -hit.brace * 0.046, hit.lean.y * 0.048);
        let (offset, local) = if let Some(push) = build_stroke {
            // The wood, rope or stone block is fitted to the palm just as
            // the sword is. Carry the gait through its frame so the hand and
            // held block move together while walking and sprinting.
            let pace =
                (anim.smooth_vel.length() / 4.8).clamp(0., 1.) * (1. - anim.air_blend * 0.45);
            let stride = anim.stride_phase.sin() * pace;
            (
                vec3(
                    0.36 - push * 0.084 + 0.046 * stride,
                    -0.298 - push * 0.045 + 0.038 * anim.stride_phase.cos() * pace,
                    -0.62 - push * 0.14 + 0.035 * stride,
                ),
                Quat::from_rotation_z(0.085 * stride)
                    * Quat::from_rotation_y(0.48 + 0.065 * stride)
                    * Quat::from_rotation_x(0.08 - push * 0.32),
            )
        } else if item == 2 {
            let offset = vec3(
                -0.355 + 0.18 * act.aim,
                -0.244 + 0.125 * act.aim,
                -0.65 - 0.145 * act.aim + 0.045 * act.release,
            );
            let tilt = 0.21 - 0.12 * act.aim + 0.12 * act.release;
            (
                offset,
                Quat::from_rotation_z(tilt) * Quat::from_rotation_x(0.13 * act.release),
            )
        } else if item == 3 {
            (
                vec3(
                    0.31,
                    -0.274 + 0.06 * stroke.wind,
                    -0.59 - 0.12 * stroke.force,
                ),
                Quat::from_rotation_z(0.16)
                    * Quat::from_rotation_x(-0.38 - 1.03 * stroke.force + 0.65 * stroke.wind),
            )
        } else {
            let pose = act.view();
            (pose.hand, pose.rotation())
        };
        let offset = offset + bob + lag + recoil;
        let anchor = eye + turn * offset;
        let arm_anchor = eye + turn * vec3(offset.x * fit, offset.y, offset.z);
        let rot = turn * Quat::from_rotation_z(0.13 * hit.twist) * local;
        if item == 1 {
            self.actors
                .draw_view_arm(p, eye, turn, offset, turn.inverse() * rot, fit);
        } else {
            self.actors.draw(p, eye, Some((arm_anchor, turn)));
        }
        self.toon.begin(eye, t, true);
        self.weapon(
            anchor,
            rot,
            item,
            act.draw,
            if item == 1 { 0.64 } else { 0.54 },
        );
        (anchor, rot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit_is_directional_and_recovers_without_playing_a_jump() {
        let mut p = Hero::new(1, String::new(), 0);
        p.yaw = 0.;
        p.pos = Vec3::ZERO;
        let mut a = AnimState::default();
        a.step(&p, 1. / 60.);
        p.flash = 0.43;
        p.kb = Vec3::X * 8.;
        p.pos = vec3(0.18, 0.24, 0.);
        p.impact_time = 0.025;
        a.step(&p, 1. / 60.);
        let reaction = Reaction::new(&p, &a);
        assert!(reaction.lean.x > 0.9 && reaction.lean.y.abs() < 0.01);
        assert_eq!(a.air_blend, 0.);
        assert_eq!(a.smooth_vel, Vec2::ZERO);
        p.flash = 0.;
        a.hit_age = a.hit_flight + 0.32;
        let end = Reaction::new(&p, &a);
        assert_eq!(end.rotation("Spine"), I);
        p.impact_time = 0.;
        a.step(&p, 1. / 60.);
        assert!(a.air_blend > 0.);
    }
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
            let right = actor.joint("RightFoot");
            let left = actor.joint("LeftFoot");
            for launch in [0.258, 0.542, 0.658] {
                for dir in [Vec3::Z, -Vec3::Z, Vec3::X, -Vec3::X] {
                    let mut h = Hero::new(1, "Test".into(), 0);
                    h.yaw = 0.;
                    h.gear[0] = 1;
                    let mut a = AnimState {
                        hit_flight: launch,
                        hit_direction: dir,
                        hit_strength: 1.,
                        catch_side: if dir.x != 0. { dir.x } else { dir.z },
                        init: true,
                        action: action::Action::rested(),
                        ..Default::default()
                    };
                    let mut difference = 0.0f32;
                    for frame in 1..60 {
                        let age = frame as f32 / 60.;
                        a.hit_age = age;
                        h.impact_time = if age < launch { 0.02 } else { 0. };
                        let pose = actor.pose(&clips, &h, &a, age);
                        assert!(
                            pose[left].1.x < pose[right].1.x,
                            "crossed recovery feet {dir:?} {frame}"
                        );
                        difference = difference.max((pose[left].1.y - pose[right].1.y).abs());
                        for (i, (_, parent, rest)) in actor.joints.iter().enumerate() {
                            if *parent < 0 {
                                continue;
                            }
                            let j = *parent as usize;
                            assert!(pose[i].0.is_normalized() && pose[i].1.is_finite());
                            let len = rest.distance(actor.joints[j].2);
                            assert!((len - pose[i].1.distance(pose[j].1)).abs() < 0.0001);
                        }
                    }
                    assert!(
                        difference > 0.09,
                        "missing recoil step {dir:?} {difference}"
                    );
                }
            }
            for dir in [
                Vec2::X,
                -Vec2::X,
                Vec2::Y,
                -Vec2::Y,
                vec2(-1., -1.).normalize(),
            ] {
                let mut a = AnimState {
                    action: action::Action::rested(),
                    init: true,
                    ..Default::default()
                };
                p.pos = Vec3::ZERO;
                p.yaw = 0.;
                p.vel = dir.extend(0.).xzy() * 4.3;
                a.smooth_vel = p.vel.xz();
                let mut anchor = None;
                for frame in 0..72 {
                    let u = frame as f32 / 72.;
                    a.stride_phase = u * TAU;
                    let pose = actor.pose(&clips, &p, &a, u);
                    assert!(
                        pose[left].1.x < pose[right].1.x,
                        "feet crossed {dir:?} {frame} {:?} {:?}",
                        pose[left].1,
                        pose[right].1
                    );
                    for (i, (_, parent, rest)) in actor.joints.iter().enumerate() {
                        if *parent < 0 {
                            continue;
                        }
                        let j = *parent as usize;
                        assert!(pose[i].0.is_normalized());
                        let length = rest.distance(actor.joints[j].2);
                        assert!((length - pose[i].1.distance(pose[j].1)).abs() < 0.0001);
                    }
                    if (0.625..0.705).contains(&u) {
                        let world = pose[right].1.xz() + dir * u * TAU / cadence(4.3);
                        let start = *anchor.get_or_insert(world);
                        assert!(
                            world.distance(start) < 0.069,
                            "stance foot slid {dir:?} {}",
                            world.distance(start)
                        );
                    }
                }
            }
        }
    }
}
