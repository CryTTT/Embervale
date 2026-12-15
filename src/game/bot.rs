//! Practice rivals only produce normal control packets. They observe the fight on a
//! delayed clock, then use the same movement, aim ray, item rules and damage as clients.
use super::*;
use std::collections::VecDeque;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Rookie,
    #[default]
    Duelist,
    Veteran,
    Pro,
}

impl Difficulty {
    pub const ALL: [Self; 4] = [Self::Rookie, Self::Duelist, Self::Veteran, Self::Pro];
    pub fn label(self) -> &'static str {
        match self {
            Self::Rookie => "Rookie",
            Self::Duelist => "Duelist",
            Self::Veteran => "Veteran",
            Self::Pro => "Pro",
        }
    }
    pub fn melee_limit(self) -> f32 {
        match self {
            Self::Rookie => 2.48,
            Self::Duelist => 2.64,
            Self::Veteran => 2.84,
            Self::Pro => 2.90,
        }
    }
    pub fn tell(self) -> f32 {
        match self {
            Self::Rookie => 0.202,
            Self::Duelist => 0.174,
            Self::Veteran => 0.141,
            Self::Pro => 0.133,
        }
    }
    fn recovery(self) -> f32 {
        match self {
            Self::Rookie => 0.210,
            Self::Duelist => 0.19,
            Self::Veteran => 0.139,
            Self::Pro => 0.137,
        }
    }
    fn tuning(self) -> Tuning {
        match self {
            Self::Rookie => Tuning {
                delay: 0.28,
                turn: 3.7,
                precision: 0.067,
                predict: 0.12,
                click: 0.57,
                draw_pause: 1.04,
            },
            Self::Duelist => Tuning {
                delay: 0.236,
                turn: 4.1,
                precision: 0.06,
                predict: 0.32,
                click: 0.42,
                draw_pause: 0.86,
            },
            Self::Veteran => Tuning {
                delay: 0.186,
                turn: 5.2,
                precision: 0.043,
                predict: 0.52,
                click: 0.31,
                draw_pause: 0.62,
            },
            Self::Pro => Tuning {
                delay: 0.176,
                turn: 6.4,
                precision: 0.036,
                predict: 0.643,
                click: 0.302,
                draw_pause: 0.495,
            },
        }
    }
}

struct Tuning {
    delay: f32,
    turn: f32,
    precision: f32,
    predict: f32,
    click: f32,
    draw_pause: f32,
}

// No access to future inputs, item hotkeys or mouse events.
#[derive(Clone, Copy, Debug)]
struct Observation {
    time: f32,
    pos: Vec3,
    motion: Vec3,
    weapon: u8,
    draw: f32,
    low: f32,
    hurt: f32,
    blocking: bool,
    swinging: bool,
}
impl Observation {
    fn see(p: &Hero, time: f32) -> Self {
        Self {
            time,
            pos: p.pos,
            motion: p.vel + p.kb,
            weapon: p.weapon(),
            draw: p.charge,
            low: p.low,
            hurt: p.flash,
            blocking: p.blocking,
            swinging: p.attack > 0.,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Brain {
    level: Difficulty,
    seed: u32,
    history: VecDeque<Observation>,
    strafe: f32,
    switch_at: f32,
    next_click: f32,
    strike_at: Option<f32>,
    warning: f32,
    break_until: f32,
    flank_until: f32,
    next_rod: f32,
    rod_until: f32,
    next_draw: f32,
    next_jump: f32,
    reset_until: f32,
    block_until: f32,
    feint_until: f32,
    dodge_until: f32,
    last_draw: f32,
    expected_draw: f32,
    approach_until: f32,
    range_until: f32,
    last_hurt: f32,
    last_combo: u16,
    draw_goal: f32,
    cast_opening: bool,
    distance_bias: f32,
}

impl Brain {
    pub(super) fn new(level: Difficulty, seed: u32) -> Self {
        let mut bot = Self {
            level,
            seed: seed.max(1),
            history: VecDeque::with_capacity(16),
            strafe: 1.,
            switch_at: 0.,
            next_click: 0.,
            strike_at: None,
            warning: 0.,
            break_until: 0.,
            flank_until: 0.,
            next_rod: 0.,
            rod_until: 0.,
            next_draw: 0.,
            next_jump: 0.,
            reset_until: 0.,
            block_until: 0.,
            feint_until: 0.,
            dodge_until: 0.,
            last_draw: 0.,
            expected_draw: 1.,
            approach_until: 0.,
            range_until: 0.,
            last_hurt: 0.,
            last_combo: 0,
            draw_goal: 1.,
            cast_opening: false,
            distance_bias: 0.,
        };
        bot.strafe = if bot.rand() < 0.5 { 1. } else { -1. };
        bot.cast_opening = bot.rand() < 0.48;
        bot.distance_bias = bot.rand() * 0.35;
        bot
    }

    // Per-round deterministic choices let the same fight be replayed by the tests.
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }

    fn decide(&mut self, me: &Hero, target: &Hero, dt: f32, launch: Launch) -> Input {
        let tuning = self.level.tuning();
        let rookie = self.level == Difficulty::Rookie;
        let duelist = self.level == Difficulty::Duelist;
        let veteran = self.level == Difficulty::Veteran;
        let expert = matches!(self.level, Difficulty::Veteran | Difficulty::Pro);
        let pro = self.level == Difficulty::Pro;
        let t = me.elapsed;
        self.warning = 0.;
        let stagger = me.flash > 0.5 - self.level.recovery();
        if stagger {
            self.strike_at = None;
            self.block_until = 0.;
        }
        if self.history.back().is_none_or(|s| t - s.time >= 1. / 48.) {
            self.history.push_back(Observation::see(target, t));
        }
        while self
            .history
            .get(1)
            .is_some_and(|s| s.time <= t - tuning.delay)
        {
            self.history.pop_front();
        }
        let seen = self.history[0];
        if t < tuning.delay {
            return Input {
                yaw: me.yaw,
                pitch: me.pitch,
                ..Default::default()
            };
        }
        let age = t - seen.time;
        // Extrapolate briefly, discount the quickly decaying knockback impulse.
        let velocity = seen.motion.xz().clamp_length_max(6.4).extend(0.).xzy();
        let off = seen.pos + velocity * age * tuning.predict - me.pos;
        let dist = off.xz().length().max(0.1);
        let bow_threat = seen.weapon == 2;
        let incoming = seen.draw > 0.53 && self.last_draw <= 0.53;
        // The release can fall between two observations when the shooter
        // immediately starts drawing again.
        let released = seen.draw + 0.09 < self.last_draw;
        // A visible draw and release reveal the rival's cadence. Unlike the
        // human player, the bot observes these events on a delayed clock.
        if released {
            self.expected_draw = (self.last_draw + 0.018).clamp(0.15, 1.);
        }
        if expert && bow_threat && (seen.draw > 0.1 || released) {
            self.approach_until = t + 1.65;
        }
        // Do not keep charging a retreating archer. The longer air time on
        // Classic also makes a direct charge through full shots a poor trade.
        let retreat = velocity.xz().dot(off.xz() / dist) > 0.39 && seen.hurt == 0.;
        if expert
            && bow_threat
            && seen.draw > 0.10
            && dist > 6.6
            && (retreat || (pro && launch == Launch::Classic) || self.expected_draw < 0.72)
        {
            self.range_until = t + 2.65;
        }
        if !bow_threat {
            self.range_until = 0.;
        }
        // Against repeated low-power shots, trade from outside their
        // effective range. A full draw is faster and much harder to sidestep.
        let bow_limit = if pro && retreat { 30. } else { 21. };
        let counter = expert
            && dist < bow_limit
            && me.mode == 0
            && bow_threat
            && t < self.approach_until
            && t < self.range_until
            && dist > 5.2;
        let rush = me.mode == 0 && t < self.approach_until && !counter;
        self.last_draw = seen.draw;
        if (t >= self.switch_at && t >= self.dodge_until) || (expert && incoming) {
            self.strafe = -self.strafe;
            self.switch_at = t + if rookie {
                1.0 + self.rand() * 1.4
            } else if duelist {
                0.87 + self.rand() * 0.89
            } else if veteran {
                0.61 + self.rand() * 0.60
            } else {
                0.44 + self.rand() * 0.54
            };
            if expert && incoming {
                self.dodge_until = t + 0.39;
            }
        }
        if expert && bow_threat && released {
            let flight =
                (dist / (20. * self.expected_draw * (self.expected_draw + 2.)).max(9.)).min(0.88);
            self.dodge_until = t + (flight - age + 0.055).max(0.05);
        }
        let hit = me.combo > self.last_combo;
        self.last_combo = me.combo;
        // Do not chain perfectly timed attacks without a chance to reset.
        if hit && me.combo >= if expert { 3 } else { 2 } {
            let relief = if pro {
                0.68
            } else if veteran {
                0.85
            } else {
                1.05
            };
            self.break_until = t + relief + 0.16 * self.rand();
            self.next_click = self.next_click.max(self.break_until);
            self.strike_at = None;
        }
        if hit && !rookie {
            // Release forward to hold spacing instead of driving into a counter
            // during the first tick after a connected sprint hit.
            self.reset_until = t + if pro { 0.058 } else { 0.095 };
            if expert && !bow_threat && dist < 3.3 {
                self.block_until = t + 0.105;
            }
        }
        if self.last_hurt < me.flash && expert {
            if !bow_threat && velocity.length_squared() < 0.64 && seen.swinging {
                // Circle a stationary defender. Do not repeatedly walk into a
                // fixed crosshair, or flip the strafe on every single impact.
                if t >= self.flank_until {
                    self.flank_until = t + 0.62;
                    self.switch_at = t + 1.05;
                }
            } else {
                self.strafe = -self.strafe;
                self.switch_at = t + 0.42;
                if dist < 4. && !bow_threat {
                    self.feint_until = t + 0.095;
                }
            }
        }
        self.last_hurt = me.flash;
        let use_bow = me.mode == 1
            || counter
            || (me.mode == 0
                && !rush
                && (!bow_threat || dist < bow_limit)
                && ((me.weapon() == 2 && me.charge > 0. && dist > 5.6)
                    || (t < 1.5 && self.cast_opening && dist > 8.8 && self.next_draw == 0.)
                    || (t >= self.next_draw && dist > if pro { 13.0 } else { 16.0 })));
        let rod_range = (4.05..7.2).contains(&dist);
        if me.mode == 0
            && expert
            && !use_bow
            && t >= self.next_rod
            && rod_range
            && !bow_threat
            && !seen.blocking
            && seen.hurt <= 0.08
            && me.rod_delay <= 0.
        {
            self.rod_until = t + (dist / 20.).min(0.32);
            self.next_rod = t + (if pro { 1.9 } else { 3.25 }) + self.rand() * 1.04;
        }
        let rod = me.mode == 0 && !use_bow && dist > 3.55 && t < self.rod_until;
        let slot = if rod {
            2
        } else if use_bow && me.mode == 0 {
            1
        } else {
            0
        };

        let flight = if use_bow {
            let power = self.draw_goal * (self.draw_goal + 2.) / 3.;
            dist / (ARROW_SPEED * power).max(12.) * (1. + dist * 0.0018)
        } else if rod {
            dist / 18.
        } else {
            0.
        };
        let lead = if pro && retreat && counter {
            // Give a runner in open space more lead. A change of direction
            // will still beat the prediction because observations are delayed.
            0.90
        } else {
            tuning.predict
        };
        let mut aim = off + velocity * flight * lead;
        aim.y += 1.16 - seen.low - (me.eye().y - me.pos.y);
        if use_bow {
            aim.y += 10. * flight * flight;
        }
        if rod {
            aim.y += 8. * flight * flight - 1.25 * flight;
        }
        let phase = t * 4.5 + self.distance_bias * 18.;
        let error = tuning.precision * (0.65 * phase.sin() + 0.5 * (phase * 1.73).cos());
        let yaw = aim.x.atan2(-aim.z) + error;
        let pitch = aim.y.atan2(aim.xz().length()) + tuning.precision * 0.55 * (t * 3.7).cos();
        let delta = yaw - me.yaw;
        let turn = delta.sin().atan2(delta.cos());
        let committed = self.strike_at.is_some_and(|when| when - t < 0.095);
        let turn_speed = tuning.turn * dt * if committed { 0.40 } else { 1. };
        let change = turn.clamp(-turn_speed, turn_speed);
        let facing = me.yaw + change;
        let mut c = Input {
            slot,
            yaw: facing,
            pitch: me.pitch + (pitch - me.pitch).clamp(-turn_speed, turn_speed),
            ..Default::default()
        };
        let aligned = (turn - change).abs() < 0.24;

        if use_bow {
            let can_draw = t >= self.next_draw;
            c.hold = can_draw && (me.charge < self.draw_goal || !aligned);
            if can_draw && !c.hold && me.charge > 0. {
                self.next_draw = t + tuning.draw_pause + self.rand() * 0.13;
                self.draw_goal = if expert && dist < 7. {
                    0.56 + 0.2 * self.rand()
                } else {
                    1.
                };
            }
            c.z = if dist < 7.5 {
                -1.
            } else if dist > 15. {
                1.
            } else {
                0.
            };
            c.x = self.strafe
                * if rookie {
                    0.4
                } else if duelist {
                    0.55
                } else if veteran {
                    0.76
                } else {
                    0.92
                };
            if counter {
                c.z = if dist < 14. {
                    -0.65
                } else if dist > 18. {
                    1.
                } else {
                    0.
                };
            }
            if expert
                && (incoming
                    || (can_draw && me.charge < 0.03 && dist > 8.)
                    || (counter && seen.draw > 0.25 && me.charge < 0.48))
                && t >= self.next_jump
            {
                c.jump = true;
                self.next_jump = t + 1.37 + self.rand() * 1.15;
            }
        } else {
            let reset = t < self.reset_until;
            let circle = dist < 4.6;
            let dodge = expert && bow_threat && (seen.draw > 0.22 || self.dodge_until > t);
            let push = dist > self.level.melee_limit() - 0.58 + self.distance_bias * 0.58
                || (bow_threat && dist > 1.72);
            c.z = if reset {
                0.
            } else if t < self.feint_until || dist < 1.58 {
                -1.
            } else if push {
                1.
            } else {
                0.
            };
            c.x = self.strafe
                * if rookie {
                    0.29
                } else if duelist {
                    if circle {
                        0.46
                    } else {
                        0.18
                    }
                } else if circle || dodge {
                    if veteran {
                        0.76
                    } else {
                        0.78
                    }
                } else if rod {
                    0.37
                } else {
                    0.53
                };
            if rush && bow_threat {
                let release_in = self.expected_draw - seen.draw - age;
                let crossing = dist > 6.2 && (release_in < 0.18 || t < self.dodge_until);
                if crossing {
                    self.switch_at = self.switch_at.max(t + 0.16);
                }
                if dist > 3.45 {
                    c.x = self.strafe * if crossing { 1. } else { 0.22 };
                    c.z = 1.;
                }
                if release_in <= 0.03 && release_in >= -0.12 && seen.draw > 0.15 && dist < 6.2 {
                    self.block_until = self.block_until.max(t + 0.11);
                }
            }
            if expert && dist < 3.9 && seen.hurt > age + 0.20 && !bow_threat {
                // After a launch, keep the target just within the next approach.
                c.z = if dist < 2.95 { -0.85 } else { 0. };
            }
            if expert && !rod && t >= self.next_jump && me.pos.y < 0.01 && !reset {
                let closing = dist > 4.5 && dist < 6.0 && !bow_threat;
                if (rush
                    && dist > 5.8
                    && dist < 10.5
                    && (self.expected_draw < 0.8 || seen.draw > 0.48))
                    || (closing && self.rand() < 0.16)
                {
                    c.jump = true;
                    self.next_jump = t + 1.65 + self.rand();
                } else if closing {
                    self.next_jump = t + 0.65;
                }
            }
            // Begin a visible swing from delayed observations. A miss stays a
            // miss even if the target comes back into range during the recovery.
            let closing = (me.vel + me.kb - velocity)
                .dot(forward(facing))
                .clamp(0., 7.);
            let ready = dist <= self.level.melee_limit() + closing * self.level.tell() * 0.72;
            let commit_guard = rush
                && pro
                && bow_threat
                && t < self.block_until
                && seen.draw + age > self.expected_draw + 0.004
                && me.flash <= 0.
                && dist < 5.8;
            if rod {
                c.hold = aligned;
            } else if !commit_guard
                && !stagger
                && self.strike_at.is_none()
                && ready
                && aligned
                && t >= self.next_click
                && (!rookie || t % 2.85 < 1.32)
            {
                self.strike_at = Some(t + self.level.tell());
                self.next_click = t + tuning.click * (0.89 + self.rand() * 0.32);
            }
            if !rod && !c.attack && self.strike_at.is_none() {
                if pro
                    && !bow_threat
                    && seen.swinging
                    && dist < 3.1
                    && t < self.next_click - 0.065
                    && (t * 1.37 + self.distance_bias).fract() < 0.30
                {
                    self.block_until = self.block_until.max(t + 0.027);
                }
                if expert
                    && (released && dist < 5.8
                        || !bow_threat && seen.swinging && dist < 3.4 && seen.hurt > age + 0.12)
                {
                    self.block_until = self.block_until.max(t + 0.069);
                }
                c.hold = t < self.block_until;
            }
        }
        // Turn away from a wall before movement is clamped. Project the steering
        // correction onto the same WASD basis a human uses.
        let f = forward(facing);
        let r = forward(facing + std::f32::consts::FRAC_PI_2);
        let desired = f * c.z + r * c.x;
        if !rookie {
            let edge = me.pos.xz().abs().max_element();
            if edge > ARENA_LIMIT - 1.85 {
                let inward = -me.pos.xz().normalize_or_zero().extend(0.).xzy();
                if desired.dot(inward) < 0.12 {
                    self.strafe = if r.dot(inward) > 0. { 1. } else { -1. };
                    let steer = desired + inward * (1.2 - desired.dot(inward));
                    c.x = steer.dot(r).clamp(-1., 1.);
                    c.z = steer.dot(f).clamp(-1., 1.);
                }
            }
        }
        if !aligned && turn.abs() > 1.2 {
            c.z = 0.;
        }
        if rush && dist < 3.55 && bow_threat && me.running && !c.attack {
            c.z = 0.; // Drop sprint once, to keep a stationary archer within reach.
        }
        if let Some(when) = self.strike_at {
            c.slot = 0;
            c.hold = false;
            c.jump = false;
            c.x *= if pro { 0.64 } else { 0.48 };
            if t + 0.00001 >= when {
                c.attack = true;
                self.strike_at = None;
            } else {
                self.warning = (1. - (when - t) / self.level.tell()).clamp(0.001, 1.);
            }
        }
        if t < self.break_until && !use_bow {
            c.z = if dist < 2.6 { -0.38 } else { 0. };
            c.x *= 0.43;
            c.hold = false;
            c.jump = false;
        }
        if stagger && !use_bow {
            c.attack = false;
            c.hold = false;
            c.jump = false;
            c.z = if dist > 2.05 && t >= self.break_until && aligned {
                if rookie {
                    0.72
                } else if duelist {
                    0.68
                } else {
                    1.
                }
            } else {
                0.
            };
            c.x *= if pro { 0.25 } else { 0.34 };
        }
        if t < self.flank_until && !use_bow && !bow_threat && t >= self.break_until {
            c.x = self.strafe;
            c.z = if dist > 2.45 { 0.69 } else { 0. };
            c.hold = false;
        }
        // Near the player, walk on easier levels. Explicitly leave the
        // sprint state before entering the final approach.
        let walk_in = (rookie && dist < 5.) || (duelist && dist < 4.0);
        if walk_in && me.running {
            c.z = 0.;
        }
        c.sprint = c.z > 0. && !c.hold && !walk_in && !(rush && dist < 3.7);
        c
    }
}

impl World {
    pub fn set_practice_level(&mut self, id: u32, level: Difficulty) -> bool {
        let Some(owner) = self.get(id) else {
            return false;
        };
        let Some(j) = self.at(owner.enemy) else {
            return false;
        };
        let p = &mut self.p[j];
        if !p.bot || p.enemy != id || p.result != 0 || p.level == level {
            return false;
        }
        p.level = level;
        p.windup = 0.;
        p.strike = None;
        let mut brain = Brain::new(level, p.id.wrapping_mul(2654435761) ^ self.time.to_bits());
        brain.next_click = p.elapsed + level.tuning().delay;
        p.brain = Some(Box::new(brain));
        true
    }

    // Collect intents before applying them to preserve simultaneous trades.
    pub(super) fn drive_bots(&mut self, dt: f32) {
        let mut controls = Vec::new();
        for i in 0..self.p.len() {
            let p = &self.p[i];
            if !p.bot || p.waiting || p.result != 0 || p.enemy == 0 {
                continue;
            }
            let Some(j) = self.at(p.enemy) else { continue };
            let mut brain = self.p[i]
                .brain
                .take()
                .unwrap_or_else(|| Box::new(Brain::new(self.p[i].level, self.p[i].id)));
            let c = brain.decide(&self.p[i], &self.p[j], dt, self.launch);
            self.p[i].windup = brain.warning;
            self.p[i].brain = Some(brain);
            controls.push((self.p[i].id, c));
        }
        for (id, c) in controls {
            self.act(id, Cmd::Controls(c));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy)]
    enum Drill {
        Still,
        FixedClicks,
        TrackClicks,
        Casual,
        Strafe,
        ForwardClicks,
        FullBow,
        KiteBow,
        QuickBow,
        BowDuel,
        Adaptive,
    }

    #[derive(Default, Debug)]
    struct Stats {
        wins: i32,
        losses: i32,
        elapsed: f32,
        remaining: i32,
        combo: u16,
        casts: usize,
        guards: usize,
        switches: usize,
        strafes: usize,
        sprint_hits: usize,
        jumps: usize,
        hits: usize,
        avg_distance: f32,
    }
    fn spar(mode: usize, level: Difficulty, seed: u32) -> World {
        let mut w = World::default();
        w.time = seed as f32 * 0.138647;
        w.act(1, Cmd::Join("Guest".into(), 0));
        w.act(1, Cmd::Practice(mode, level));
        w.act(
            1,
            Cmd::Controls(Input {
                z: 1.,
                ..Default::default()
            }),
        );
        w
    }

    fn run(level: Difficulty, drill: Drill, launch: Launch, seeds: u32) -> Stats {
        let mode = match drill {
            Drill::BowDuel => 1,
            Drill::FixedClicks | Drill::TrackClicks | Drill::ForwardClicks | Drill::Casual => 2,
            _ => 0,
        };
        let mut stats = Stats::default();
        for seed in 1..=seeds {
            let mut w = spar(mode, level, seed);
            w.launch = launch;
            let mut last = 0.;
            let mut last_sprint = false;
            let mut steps = 0.;
            let mut sum = 0.;
            let mut previous = 0;
            let mut reset = 0;
            let mut observations = VecDeque::new();
            let mut look_angle = 0.0_f32;
            for tick in 0..120 * 75 {
                let p = &w.p[0];
                let q = &w.p[1];
                let d = q.pos - p.pos;
                let range = d.xz().length();
                let angle = d.x.atan2(-d.z);
                let mut c = Input {
                    yaw: angle,
                    pitch: ((d.y - 0.48) / range.max(0.1)).atan(),
                    ..Default::default()
                };
                match drill {
                    Drill::Still => {}
                    Drill::Casual | Drill::Strafe => {
                        // A slower reaction and 5-6 clicks per second. Track the
                        // opponent's previous pose without perfect frame-by-frame aim.
                        let advanced = matches!(drill, Drill::Strafe);
                        let skill = (seed % 8) as f32 / 7.;
                        observations.push_back(q.pos);
                        let delay = if advanced { 14 } else { 24 } + (5. - skill * 5.) as usize;
                        if observations.len() > delay {
                            observations.pop_front();
                        }
                        let d = observations[0] - p.pos;
                        let target = d.x.atan2(-d.z)
                            + (0.045 + (1. - skill) * 0.06)
                                * (tick as f32 * 0.039 + seed as f32).sin();
                        let diff = target - look_angle;
                        let step = if advanced { 0.057 } else { 0.037 };
                        look_angle += diff.sin().atan2(diff.cos()).clamp(-step, step);
                        c.yaw = look_angle;
                        c.pitch = if advanced {
                            ((d.y - 0.46) / d.xz().length().max(0.3)).atan()
                        } else {
                            -0.11
                        };
                        c.attack = (tick + seed as i32) % (if advanced { 19 } else { 24 }) == 0;
                        c.z = if range > 2.2 { 1. } else { 0. };
                        c.sprint = advanced || range > 4.;
                        if advanced {
                            c.x = if tick % 164 < 82 { 0.74 } else { -0.74 };
                        }
                    }
                    Drill::FixedClicks | Drill::TrackClicks | Drill::ForwardClicks => {
                        c.attack = tick % 8 == 0;
                        if matches!(drill, Drill::FixedClicks) {
                            c.yaw = 0.;
                            c.pitch = -0.04;
                        }
                        if matches!(drill, Drill::ForwardClicks) {
                            c.z = 1.;
                            c.sprint = true;
                        }
                    }
                    Drill::Adaptive => {
                        if p.combo > previous {
                            reset = 8;
                        }
                        previous = p.combo;
                        c.attack = tick % 9 == 0;
                        c.z = if reset > 0 {
                            reset -= 1;
                            0.
                        } else if range > 2.3 {
                            1.
                        } else {
                            -0.65
                        };
                        c.x = if tick % 145 < 67 { 0.56 } else { -0.56 };
                        c.sprint = true;
                        c.hold = !c.attack && q.flash > 0.34;
                    }
                    Drill::FullBow | Drill::QuickBow | Drill::BowDuel | Drill::KiteBow => {
                        if matches!(drill, Drill::KiteBow) {
                            c.z = -1.;
                            c.x = if tick % 210 < 105 { 0.85 } else { -0.85 };
                        }
                        c.slot = if mode == 1 { 0 } else { 1 };
                        let quick = matches!(drill, Drill::QuickBow);
                        c.hold = if quick {
                            tick % 61 < 60
                        } else {
                            tick % 121 < 120
                        };
                        let seconds = range / if quick { 25. } else { 60. };
                        c.pitch = ((d.y - 0.48 + seconds * seconds * 10.) / range).atan();
                    }
                }
                let old = q.slot;
                let was_guard = q.blocking;
                let was_cast = q.float.is_some();
                let old_velocity = q.vel.y;
                let hp = p.hp;
                w.act(1, Cmd::Controls(c));
                w.update(STEP);
                let q = &w.p[1];
                if seed == 1
                    && level == Difficulty::Pro
                    && matches!(drill, Drill::TrackClicks | Drill::QuickBow | Drill::FullBow)
                    && tick < 120 * 10
                    && tick % 12 == 0
                    && std::env::var_os("EMBER_TRACE_DUEL").is_some()
                {
                    println!("{drill:?} {:.1}s d{:.1} hp{}:{} slot{} strafe{:.1} fwd{:.1} spr{} guard{} click{:.2} flash{:.2} qkb{:.1} charge{:.2}",
                        q.elapsed,range,w.p[0].hp,q.hp,q.slot,q.input.x,q.input.z,q.running as i32,q.blocking as i32,q.attack,q.flash,q.kb.length(),w.p[0].charge);
                }
                steps += 1.;
                sum += range;
                stats.casts += (!was_cast && q.float.is_some()) as usize;
                stats.guards += (!was_guard && q.blocking) as usize;
                stats.switches += (q.slot != old) as usize;
                stats.jumps += (q.vel.y > 8. && old_velocity <= 0. && q.impact_time == 0.) as usize;
                if q.input.x * last < 0. {
                    stats.strafes += 1;
                }
                last = q.input.x;
                if w.p[0].hp < hp {
                    stats.hits += 1;
                    stats.sprint_hits += (last_sprint || q.spent) as usize;
                }
                last_sprint = q.running;
                stats.combo = stats.combo.max(q.combo);
                if q.result != 0 {
                    break;
                }
            }
            stats.avg_distance += sum / steps;
            stats.wins += (w.p[1].result == 1) as i32;
            stats.losses += (w.p[1].result == -1) as i32;
            stats.remaining += w.p[1].hp - w.p[0].hp;
            stats.elapsed += w.p[1].elapsed;
        }
        stats.elapsed /= seeds as f32;
        stats.avg_distance /= seeds as f32;
        stats.remaining /= seeds as i32;
        stats
    }

    #[test]
    fn changing_level_preserves_round_and_never_changes_a_human() {
        let mut w = spar(2, Difficulty::Pro, 4);
        for _ in 0..144 {
            w.update(STEP);
        }
        w.p[1].hp = 73;
        let before = (w.p[1].hp, w.p[1].pos, w.p[1].elapsed);
        assert!(w.set_practice_level(1, Difficulty::Duelist));
        assert_eq!(w.p[1].level, Difficulty::Duelist);
        assert_eq!((w.p[1].hp, w.p[1].pos, w.p[1].elapsed), before);
        w.p[1].bot = false;
        assert!(!w.set_practice_level(1, Difficulty::Rookie));
    }
    #[test]
    fn each_sword_hit_is_preceded_by_a_visible_windup_and_uses_the_current_range() {
        for level in Difficulty::ALL {
            let mut w = spar(2, level, 3);
            w.act(1, Cmd::Controls(Input::default()));
            let mut shown = 0.;
            let mut count = 0;
            for _ in 0..120 * 55 {
                let prev = w.p[0].hp;
                w.update(STEP);
                if w.p[0].hp < prev {
                    let (_, cm) = w.p[0].score.received.expect("Missing reach readout");
                    let d = (w.p[0].pos - w.p[1].pos).xz().length();
                    assert!(d <= level.melee_limit() + 0.0001 && d < REACH);
                    let hit=w.p[0].contact.expect("confirmed impact");
                    let ray=w.p[1].eye().distance(hit.point);
                    assert!(ray<=REACH && (ray*100.-cm as f32).abs()<=0.51);
                    assert!(
                        shown + STEP >= level.tell(),
                        "{level:?} hit before windup {shown}"
                    );
                    count += 1;
                }
                if w.p[1].windup > 0. {
                    shown += STEP;
                } else {
                    shown = 0.;
                }
                if w.p[0].result != 0 {
                    break;
                }
            }
            assert!(count >= 10, "{level:?} cannot punish a stationary target");
        }
    }
    #[test]
    fn practice_ladder() {
        let mut last = [-110; 2];
        for level in Difficulty::ALL {
            for drill in [Drill::Casual, Drill::Strafe] {
                let s = run(level, drill, Launch::Low, 20);
                println!("{level:?} {drill:?}: {}W {}L, bot health margin {}, {:.1}s, peak combo {}, landed {:.1}",s.wins,s.losses,s.remaining,s.elapsed,s.combo,s.hits as f32/20.);
                assert!(s.elapsed > 5. && s.wins + s.losses >= 18);
                let i = matches!(drill, Drill::Strafe) as usize;
                assert!(
                    s.remaining > last[i] + 5,
                    "lost progression for {level:?} {drill:?}"
                );
                last[i] = s.remaining;
                match level {
                    Difficulty::Rookie => assert!(s.losses >= 17),
                    Difficulty::Duelist => assert!(s.losses >= 14 && s.remaining <= -18),
                    Difficulty::Veteran => assert!(s.losses >= 7),
                    Difficulty::Pro => assert!(s.wins >= 3 && s.losses >= 1),
                }
            }
        }
    }

    #[test]
    fn rematch_restores_the_selected_practice_level_and_fair_start() {
        for level in Difficulty::ALL {
            let mut w = spar(0, level, 7);
            w.p[0].result = 1;
            w.p[1].result = -1;
            w.act(1, Cmd::Rematch);
            let p = &w.p[0];
            let q = &w.p[1];
            assert!(q.waiting && q.bot && q.level == level);
            assert_eq!(p.gear, q.gear);
            assert_eq!(p.hp, q.hp);
            assert_eq!(p.pos, -q.pos);
            let pos = q.pos;
            for _ in 0..240 {
                w.update(STEP);
            }
            assert_eq!(w.p[1].pos, pos);
            w.act(
                1,
                Cmd::Controls(Input {
                    z: 1.,
                    ..Default::default()
                }),
            );
            for _ in 0..90 {
                w.update(STEP);
            }
            assert_ne!(w.p[1].pos, pos);
            // Only the server stores observation and tactical history.
            let state = serde_json::to_string(&w).unwrap();
            assert!(!state.contains("history"));
            let client: World = serde_json::from_str(&state).unwrap();
            assert_eq!(client.p[1].level, level);
            assert!(client.p[1].brain.is_none());
        }
    }

    #[test]
    fn pro_against_spacing_drills() {
        for launch in [Launch::Low, Launch::Classic] {
            for drill in [
                Drill::TrackClicks,
                Drill::ForwardClicks,
                Drill::QuickBow,
                Drill::KiteBow,
                Drill::FullBow,
                Drill::BowDuel,
                Drill::Adaptive,
            ] {
                let s = run(Difficulty::Pro, drill, launch, 16);
                println!(
                    "{launch:?} {drill:?}: {}W {}L {:+} HP in {:.1}s, combo {}, {} attacks landed",
                    s.wins, s.losses, s.remaining, s.elapsed, s.combo, s.hits
                );
                // Perfect pre-aim at 15 CPS should beat a shorter sword at the
                // edge of range. Test counterplay without requiring a win by reach.
                assert!(
                    s.wins + s.losses >= 14,
                    "Unfinished {launch:?} {drill:?}: {s:?}"
                );
                if matches!(
                    drill,
                    Drill::BowDuel | Drill::QuickBow | Drill::FullBow | Drill::KiteBow
                ) {
                    assert!(
                        s.hits >= 16 && s.switches + s.strafes > 0,
                        "Pro {launch:?} {drill:?}: {s:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn compare_practice_levels() {
        for difficulty in Difficulty::ALL {
            for drill in [
                Drill::Still,
                Drill::FixedClicks,
                Drill::TrackClicks,
                Drill::ForwardClicks,
                Drill::FullBow,
                Drill::QuickBow,
                Drill::BowDuel,
                Drill::Adaptive,
            ] {
                let s = run(difficulty, drill, Launch::Low, 8);
                println!("{} {drill:?}: {}W {}L hp diff {}, {:.1}s, best combo {}, casts {}, guard {}, sprints {} / {} hits jumps {}",
                  difficulty.label(),s.wins,s.losses,s.remaining,s.elapsed,s.combo,s.casts,s.guards,s.sprint_hits,s.hits,s.jumps);
                assert!(s.avg_distance.is_finite() && (s.hits > 0 || s.losses == 8));
                if difficulty == Difficulty::Pro {
                    if matches!(drill, Drill::Still | Drill::FixedClicks) {
                        assert!(s.wins >= 5, "Pro {drill:?}: {s:?}");
                    }
                    if matches!(drill, Drill::Adaptive) {
                        assert!(s.casts > 0 && s.guards > 0 && s.strafes > 0 && s.sprint_hits > 0);
                    }
                }
                if difficulty == Difficulty::Rookie
                    && matches!(drill, Drill::TrackClicks | Drill::QuickBow)
                {
                    assert!(s.losses >= 5, "Rookie {drill:?}: {s:?}");
                }
            }
        }
    }
}
