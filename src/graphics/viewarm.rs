//! A stable first-person skin in grip space. Body clips should never roll
//! the palm independently of the object it holds. The palm is rigid with
//! the hilt. The cuff blends into an elbow outside the camera frustum.
use super::*;
use crate::graphics::{action::ramp, choreography::READY};

struct ArmVertex {
    offset: Vec3,
    normal: Vec3,
    sleeve: f32,
}
pub(super) struct ViewArm {
    wrist: Vec3,
    sections: Vec<Vec<ArmVertex>>,
}

fn back() -> Vec3 {
    vec3(0.18, -0.34, 0.93).normalize()
}

impl ViewArm {
    pub fn bind(model: &Actor, clips: &[Clip]) -> Self {
        let mut p = Hero::new(1, String::new(), 0);
        p.gear[0] = 1;
        p.pitch = 0.;
        let pose = model.pose(clips, &p, &AnimState::default(), 0.);
        let wrist = pose[model.hand].1;
        // The original actors have very different wrist rests. Establish
        // the grip from the finger row, not the roll of the body animation.
        let length = wrist.distance(pose[model.knuckle].1);
        let scale = (0.117 / length).clamp(0.91, 1.24);
        let palm = Quat::from_mat3(&Mat3::from_cols(-Vec3::Z, Vec3::X, -Y));
        let basis =
            READY.rotation() * Quat::from_rotation_y(0.48) * Quat::from_rotation_x(0.56) * palm;
        let to_camera = basis * pose[model.hand].0.inverse();
        let sleeve = Quat::from_rotation_arc((pose[model.elbow].1 - wrist).normalize(), back());
        let rest = basis * vec3(-length + 0.017, 0.030, 0.002) * scale;
        let mut sections = Vec::new();
        for part in &model.parts {
            for section in &part.arm {
                let mut points = Vec::with_capacity(section.corners.len());
                for &(id, _, _) in &section.corners {
                    let (pos, normal, bones, weights) = part.points[id];
                    let (mut x, mut n) = (Vec3::ZERO, Vec3::ZERO);
                    for (bone, w) in bones.into_iter().zip(weights) {
                        if w == 0. {
                            break;
                        }
                        let (r, b) = pose[bone];
                        x += (b + r * (pos - model.joints[bone].2)) * w;
                        n += r * normal * w;
                    }
                    let s = model.joints[model.hand].2.x - pos.x;
                    let weight = ramp(s, -0.025, 0.067);
                    let align = to_camera.slerp(sleeve, weight);
                    points.push(ArmVertex {
                        offset: rest + align * (x - wrist) * scale,
                        normal: align * n,
                        sleeve: weight,
                    });
                }
                sections.push(points);
            }
        }
        Self {
            wrist: rest,
            sections,
        }
    }
}

impl Actors {
    pub(super) fn draw_view_arm(
        &mut self,
        p: &Hero,
        eye: Vec3,
        view: Quat,
        grip: Vec3,
        rotation: Quat,
        fit: f32,
    ) {
        let skin = p.skin.min(self.models.len() - 1);
        let model = &self.models[skin];
        let arm = &self.view_arms[skin];
        let hand = rotation * READY.rotation().inverse();
        let wrist = grip + hand * arm.wrist;
        let forearm = hand * arm.wrist.normalize_or_zero();
        let elbow = vec3(
            0.41 + 0.37 * (wrist.x - 0.32) + 0.095 * forearm.x,
            -0.54 + 0.15 * (wrist.y + 0.24) + 0.086 * forearm.y,
            -0.20 + 0.26 * (wrist.z + 0.55) + 0.064 * forearm.z,
        );
        let delta = elbow - wrist;
        let axis = delta.normalize_or_zero();
        let follow = Quat::from_rotation_arc(back(), axis);
        let cuff = follow * Quat::from_axis_angle(back(), 0.23 * hand.to_scaled_axis().dot(back()));
        let extent = (delta.length() - 0.30).max(0.);
        self.shader.set_uniform("Eye", eye);
        self.shader
            .set_uniform("Metal", [0.84f32, 0.16, 0.58, 0.05][skin]);
        self.shader
            .set_uniform("Hit", pulse(0.5 - p.flash, 0.028, 0.135) * 0.18);
        gl_use_material(&self.shader);
        let mesh = &mut self.scratch;
        let mut parts = arm.sections.iter();
        for part in &model.parts {
            mesh.texture = Some(part.texture.clone());
            for section in &part.arm {
                mesh.vertices.clear();
                mesh.indices.clone_from(&section.indices);
                let corners = parts.next().expect("matching arm skin");
                for (v, &(_, u, t)) in corners.iter().zip(&section.corners) {
                    let local = v.offset - arm.wrist;
                    let distal = local.dot(back()).max(0.);
                    let sleeve = wrist + cuff * local + axis * extent * (distal / 0.30).min(1.5);
                    let mut pos = (grip + hand * v.offset).lerp(sleeve, v.sleeve);
                    let norm = (hand * v.normal)
                        .lerp(cuff * v.normal, v.sleeve)
                        .normalize_or_zero();
                    pos.x *= fit;
                    mesh.vertices.push(vtx(
                        eye + view * pos * 0.21,
                        vec2(u, t),
                        WHITE,
                        view * norm,
                        0.,
                    ));
                }
                draw_mesh(mesh);
            }
        }
        gl_use_default_material();
    }
}
