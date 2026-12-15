//! Sky Trail uses the same top plane, edges and bottom as the physics deck.
//! All decoration stays within that footprint, leaving the edges readable.
use super::*;
use crate::course::*;

impl Graphics {
    pub(super) fn trail(&mut self, step: usize, time: f32) {
        let origin = deck(step).top();
        for i in 0..=FINISH {
            let d = deck(i);
            let top = d.top();
            let size = d.size();
            let gate = i % INTERVAL == 0;
            let next = i == step + 1;
            let near = top.distance_squared(origin) < 18. * 18.;
            let timber = !gate && (i / INTERVAL % 3 != 2 || i % 3 == 0);
            let metal = if gate {
                0xe3aa51
            } else if next {
                0x82e4ca
            } else {
                0x645745
            };
            if !near && !gate {
                self.masonry(d.center(), size, I, if timber { 4. } else { 3. }, 0.89);
                continue;
            }
            let cap = if timber { 0.11 } else { 0.14 };
            let stone = size.y - cap;
            self.masonry(
                top - Y * (cap + stone * 0.5),
                vec3(size.x, stone, size.z),
                I,
                3.,
                0.77,
            );
            self.block_box(
                top - Y * (cap + 0.038),
                vec3(size.x + 0.008, 0.069, size.z + 0.008),
                metal,
            );
            if timber {
                let along_x = size.x > size.z;
                let span = if along_x { size.z } else { size.x };
                let boards = (span / 0.29).round().max(3.) as usize;
                for j in 0..boards {
                    let w = span / boards as f32;
                    let off = w * (j as f32 + 0.5) - span * 0.5;
                    let (c, s) = if along_x {
                        (Vec3::Z * off, vec3(size.x, cap, w))
                    } else {
                        (Vec3::X * off, vec3(w, cap, size.z))
                    };
                    self.masonry(
                        top + c - Y * cap * 0.5,
                        s,
                        I,
                        4.,
                        1.04 + 0.079 * ((i + j * 3) % 4) as f32,
                    );
                }
            } else {
                self.masonry(
                    top - Y * cap * 0.5,
                    vec3(size.x, cap, size.z),
                    I,
                    3.,
                    if gate { 1.30 } else { 1.16 },
                );
            }
            if gate || near {
                let edge = if next || gate { metal } else { 0x92714a };
                let w = if gate { 0.075 } else { 0.037 };
                for sign in [-1., 1.] {
                    self.block_box(
                        top + vec3((size.x - w) * 0.5 * sign, -0.013, 0.),
                        vec3(w, 0.032, size.z),
                        edge,
                    );
                    self.block_box(
                        top + vec3(0., -0.013, (size.z - w) * 0.5 * sign),
                        vec3(size.x - 2. * w, 0.032, w),
                        edge,
                    );
                    if gate {
                        self.block_box(
                            top + vec3((size.x * 0.5 - 0.27) * sign, 0.005, 0.),
                            vec3(0.21, 0.013, size.z - 0.22),
                            0x64291d,
                        );
                        self.block_box(
                            top + vec3(0., 0.005, (size.z * 0.5 - 0.27) * sign),
                            vec3(size.x - 0.58, 0.013, 0.21),
                            0x64291d,
                        );
                    }
                }
            }
            if i < FINISH && near {
                let dir = (deck(i + 1).top() - top).xz().normalize().extend(0.).xzy();
                let side = dir.cross(Y);
                let span = (size.x.min(size.z) * 0.29).min(0.51);
                let tip = top + Y * 0.017 + dir * (span * 0.62);
                let tone = if next {
                    0xb3ffda
                } else if gate {
                    GOLD
                } else {
                    0xeee1b9
                };
                for sign in [-1., 1.] {
                    let end = tip - dir * span * 0.92 + side * (span * 0.75 * sign);
                    self.rod(tip, end, 0.031, tone);
                    if gate {
                        self.rod(tip - dir * 0.28, end - dir * 0.28, 0.027, tone);
                    }
                }
            }
            if gate {
                // A recessed sigil and a brass lantern beneath the gate
                // replace solid-looking posts in the player's flight path.
                self.masonry(top - Y * 0.90, vec3(2.10, 0.36, 2.10), I, 3., 0.77);
                self.block_box(top - Y * 1.105, vec3(1.59, 0.13, 1.59), 0x7e5a36);
                self.add(
                    GEM,
                    top - Y * 1.51,
                    vec3(0.23, 0.46, 0.23),
                    Quat::from_rotation_y(time * 0.45),
                    GOLD,
                );
            }
        }
    }
}
