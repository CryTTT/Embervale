//! End-effector constraints for the baked local-space rig. Everything is
//! measured from this actor's own bind pose, so the four body types can share
//! contact points without stretching a wrist, ankle or forearm.
use super::*;
use crate::graphics::action::ramp;

impl Actor {
    pub(super) fn joint(&self, name: &str) -> usize {
        self.joints
            .iter()
            .position(|j| j.0 == name)
            .expect("required humanoid joint")
    }

    // The bake traverses the skeleton depth first. Stop at the next sibling.
    fn rotate_subtree(&self, pose: &mut Skeleton, joint: usize, turn: Quat) {
        let pivot = pose[joint].1;
        for (i, (q, p)) in pose.iter_mut().enumerate().skip(joint) {
            if i != joint && self.joints[i].1 < joint as i32 {
                break;
            }
            *q = (turn * *q).normalize();
            *p = pivot + turn * (*p - pivot);
        }
    }

    fn solve_limb(&self, pose: &mut Skeleton, end: usize, goal: Vec3, bend: Vec3, weight: f32) {
        if weight <= 0.0001 {
            return;
        }
        let mid = self.joints[end].1 as usize;
        let base = self.joints[mid].1 as usize;
        let [a, b, c] = [pose[base].1, pose[mid].1, pose[end].1];
        let (upper, lower) = ((a - b).length(), (b - c).length());
        let delta = c.lerp(goal, weight.clamp(0., 1.)) - a;
        let Some(axis) = delta.try_normalize() else {
            return;
        };
        // Law of cosines with a small bend left at full extension.
        let reach = delta
            .length()
            .clamp((upper - lower).abs() + 0.001, upper + lower - 0.001);
        let aim = (reach * reach + upper * upper - lower * lower) / (2. * reach);
        let out = (upper * upper - aim * aim).max(0.).sqrt();
        let reject = |v: Vec3| (v - axis * v.dot(axis)).normalize_or_zero();
        let current = reject(b - a);
        let preferred = reject(bend);
        let normal = current
            .lerp(preferred, weight)
            .try_normalize()
            .unwrap_or(preferred);
        if normal.length_squared() < 0.5 {
            return;
        }
        let middle = a + axis * aim + normal * out;
        let pivot = Quat::from_rotation_arc((b - a).normalize(), (middle - a).normalize());
        self.rotate_subtree(pose, base, pivot);
        let v = (pose[end].1 - pose[mid].1).normalize();
        let target = (a + axis * reach - pose[mid].1).normalize();
        self.rotate_subtree(pose, mid, Quat::from_rotation_arc(v, target));
    }

    pub(super) fn ground_feet(&self, pose: &mut Skeleton, a: &AnimState, p: &Hero, motion: Vec3) {
        let speed = motion.xz().length();
        let move_weight = ramp(speed, 0.06, 1.3);
        let sprint = ramp(speed, 2.7, 5.6);
        let dir = motion.xz().normalize_or_zero();
        let dist = TAU / cadence(speed);
        let step = (0.64 + 0.12 * sprint) * (1. - 0.38 * dir.x.abs());
        let plant = (step / dist).min(0.47);
        let lead = (1. - move_weight) * if equipment(p) != 0 { 0.118 } else { 0.035 };
        let pressure = (1. - a.air_blend)
            * if p.impact_time > 0. {
                0.1
            } else {
                0.35 + 0.65 * a.action.traction
            };
        let ready = ramp(a.action.guard, 0., 1.);
        for (name, sign, center) in [("RightFoot", 1., 0.665), ("LeftFoot", -1., 0.165)] {
            let foot = self.joint(name);
            // A planted foot moves backward in local space by precisely the
            // distance the body advances. Only the return phase lifts the heel.
            let u = (a.stride_phase / TAU - center + 0.5 * plant).rem_euclid(1.);
            let v = ((u - plant) / (1. - plant)).clamp(0., 1.);
            let contact = u <= plant;
            let sweep = if contact {
                dist * (0.5 * plant - u)
            } else {
                dist * plant * (ramp(v, 0.06, 0.91) - 0.5) - 0.046 * (TAU * v).sin()
            };
            let lift = if contact {
                0.
            } else {
                (PI * v).sin().max(0.) * (0.102 + 0.19 * sprint)
            };
            let rest = self.joints[foot].2;
            let stance = rest.x + sign * (0.036 + ready * 0.038 + 0.04 * dir.x.abs());
            let stride = dir * sweep * move_weight;
            let ankle = vec3(
                sign * ((stance + stride.x) * sign).max(0.038),
                rest.y + lift * move_weight,
                rest.z + stride.y + sign * lead,
            );
            let mut goal = ankle.lerp(pose[foot].1, if contact { 0. } else { 0.12 * move_weight });
            // Keep left and right lanes separate even on the crossover frame
            // of the source strafe animation.
            goal.x = sign * (sign * goal.x).max(0.053);
            self.solve_limb(pose, foot, goal, vec3(sign * 0.19, -0.1, -1.), pressure);
            // Level a loaded sole. Unloaded feet keep the source clip's roll.
            let sole = if contact {
                1.
            } else {
                1. - ramp(v, 0., 0.21) + ramp(v, 0.77, 1.)
            };
            let flat = (1. - move_weight) + sole * move_weight;
            let rot = pose[foot].0;
            let level = Quat::from_rotation_y(-0.105 * sign);
            self.rotate_subtree(
                pose,
                foot,
                rot.slerp(level, flat * pressure) * rot.inverse(),
            );
        }
    }

    // A backward step has a leading heel and a trailing toe, even when
    // movement input is zero. Place the first foot along the force vector,
    // keep the knees apart and bring the other foot down during recovery.
    pub(super) fn recover(&self, pose: &mut Skeleton, hit: Reaction, cut: f32, item: u8) {
        if hit.weight < 0.0001 {
            return;
        }
        let u = hit.travel;
        let float = pulse(u, 0.45, 1.);
        let reach = ramp(u, 0.085, 0.84);
        for (name, sign) in [("RightFoot", 1.), ("LeftFoot", -1.)] {
            let ankle = self.joint(name);
            let rest = self.joints[ankle].2;
            let lead = hit.plant * sign > 0.;
            let along = if lead {
                -0.04 + 0.335 * reach
            } else {
                -0.235 + 0.108 * reach
            };
            let lift = if lead {
                0.102 * pulse(u, 0.26, 0.88)
            } else {
                0.188 * pulse(u, 0.58, 1.)
            };
            let step = hit.local * along;
            let foot = vec3(
                sign * (rest.x.abs() + 0.050 + 0.026 * float + step.x * sign).max(0.076),
                rest.y + lift,
                step.y + rest.z + sign * 0.021,
            );
            self.solve_limb(pose, ankle, foot, vec3(sign * 0.21, -0.08, -1.), hit.weight);
            let roll = if lead {
                0.11 * float - 0.21 * pulse(u, 0.82, 1.)
            } else {
                -0.52 * float
            };
            let intended = Quat::from_rotation_y(-sign * 0.145) * Quat::from_rotation_x(roll);
            let q = pose[ankle].0;
            self.rotate_subtree(pose, ankle, q.slerp(intended, hit.weight) * q.inverse());
        }
        // The off hand counterbalances the step. Keep a bow draw intact
        // and give an ongoing counterattack priority over this adjustment.
        let chest = pose[self.joint("Spine2")].1;
        if item != 2 {
            let target = chest
                + vec3(
                    -0.38 - 0.21 * float,
                    -0.105 + 0.24 * float - 0.15 * hit.catch,
                    -0.225 - 0.115 * hit.lean.y,
                );
            self.solve_limb(
                pose,
                self.joint("LeftHand"),
                target,
                vec3(-0.91, -1., 0.31),
                hit.weight * 0.84,
            );
            let hand = chest
                + vec3(
                    0.27 + 0.14 * float,
                    0.058 - 0.14 * hit.catch,
                    -0.29 + 0.055 * hit.local.y,
                );
            self.solve_limb(
                pose,
                self.hand,
                hand,
                vec3(0.84, -1., 0.39),
                hit.weight * 0.79 * (1. - cut),
            );
        }
    }

    pub(super) fn arms(&self, pose: &mut Skeleton, a: &AnimState, p: &Hero) {
        let item = equipment(p);
        if item == 0 && a.build.is_none() {
            return;
        }
        let l = self.joint("LeftHand");
        let r = self.hand;
        let stroke = a.action.cut(p, a.init);
        let guard = a.action.guard;
        let speed = (a.smooth_vel.length() / 5.6).min(1.);
        let aim = Quat::from_rotation_x(p.pitch.clamp(-1.2, 1.2) * 0.76);
        let shoulder = pose[self.joint("Spine2")].1;
        let grip = |delta: Vec3| shoulder + aim * delta;
        let right_bend = vec3(0.76, -1., 0.34);
        let left_bend = vec3(-0.68, -1., 0.37);
        if let Some((_, push)) = a.build {
            let reach = vec3(
                0.34 - 0.08 * push,
                -0.21 + 0.036 * speed * a.stride_phase.cos() + 0.09 * push,
                -0.32 - 0.19 * push,
            );
            let target = shoulder + I.slerp(aim, 0.25 + 0.5 * push) * reach;
            self.solve_limb(pose, r, target, right_bend, 0.94);
        } else if item == 2 {
            let hold = a.action.aim;
            let extend = grip(vec3(-0.09, 0.122, -0.55));
            let low = grip(vec3(-0.38, -0.32, -0.25));
            self.solve_limb(pose, l, low.lerp(extend, hold), left_bend, 0.91);
            let string = pose[l].1 + aim * vec3(0.043, 0., 0.23 + 0.34 * a.action.draw);
            self.solve_limb(pose, r, string, vec3(1., 0., 0.73), hold);
        } else if item == 1 {
            let tilt = (a.stride_phase).cos() * speed;
            let neutral = grip(vec3(0.31, -0.16 + tilt * 0.041, -0.27 - tilt * 0.06));
            let guard_pos = grip(vec3(0.11, -0.006, -0.38));
            let cross = grip(stroke.pose.wrist);
            let target = neutral.lerp(guard_pos, guard).lerp(cross, stroke.weight);
            let weight = (0.62 + guard * 0.26 - speed * 0.18) * (1. - a.air_blend * 0.43);
            self.solve_limb(
                pose,
                r,
                target,
                right_bend,
                weight + stroke.weight * (0.96 - weight),
            );
            let counter = grip(vec3(
                -0.29 - stroke.force * 0.12,
                -0.24 + stroke.weight * 0.13,
                -0.21 + stroke.weight * 0.21 - stroke.pose.wrist.x * stroke.weight * 0.28,
            ));
            self.solve_limb(
                pose,
                l,
                counter,
                left_bend,
                0.47 * (1. - speed) + 0.32 * stroke.weight,
            );
        } else if item == 3 {
            let cast = grip(vec3(
                0.27,
                -0.18 + stroke.wind * 0.26,
                -0.28 - stroke.force * 0.24,
            ));
            self.solve_limb(pose, r, cast, right_bend, 0.86);
        }
    }
}
