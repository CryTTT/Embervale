//! Only resolved contacts produce feedback. The client replays a short
//! deterministic burst from a point in world space, including over the network.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Strike,
    Guard,
    Critical,
    Arrow,
    Rod,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Contact {
    pub point: Vec3,
    pub normal: Vec3,
    pub kind: Kind,
    pub age: f32,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub dealt: u32,
    pub landed: u32,
    pub guards: u32,
    pub crits: u32,
    pub arrows: u32,
    pub accurate: u32,
    pub interrupts: u32,
    pub longest: u16,
    // Horizontal separation at the accepted hit. Recording a distance
    // avoids confusing the post-impact gap with the actual attack range.
    #[serde(default)]
    pub received: Option<(Kind, u16)>,
}

pub(super) struct Knock {
    pub target: u32,
    pub heading: Vec3,
    pub damage: i32,
    pub sprint: Option<Vec3>,
    pub kind: Kind,
    pub at: Vec3,
}
impl World {
    pub(super) fn resolve(&mut self, hit: Knock) -> Option<(u32, u32)> {
        let i = self.at(hit.target)?;
        let attacker = self.get(self.p[i].enemy)?;
        let range_cm = ((attacker.pos - self.p[i].pos).xz().length() * 100.).round() as u16;
        let victim = &mut self.p[i];
        let was = victim.hp;
        let vulnerable = victim.flash <= 0.;
        let guarded = victim.blocking;
        let owner = victim.enemy;
        let kind = if guarded { Kind::Guard } else { hit.kind };
        if hit.kind == Kind::Rod {
            if !vulnerable || guarded {
                return None;
            }
            // A non-damaging interrupt uses the same discrete drag and
            // launch profile as a normal hit. Cancel momentum into the
            // contact so that a sprint cannot mask the whole reaction.
            let into = victim.vel.dot(hit.heading).min(0.);
            victim.vel -= hit.heading * into;
            victim.running = false;
            victim.sprint_delay = COMBAT_TICK;
            victim.launch_from_contact(hit.heading, None, self.launch);
        } else {
            victim.hit(
                hit.heading,
                hit.damage,
                hit.sprint,
                hit.kind == Kind::Critical,
                self.launch,
            );
            if victim.hp == was {
                return None;
            }
        }
        let damage = (was - victim.hp) as u32;
        if guarded {
            victim.score.guards = victim.score.guards.saturating_add(1);
        }
        // A snapshot includes only the most recent contact. Do not attach particles
        // to a retreating body or emit a full second shower on bonus damage.
        if vulnerable {
            victim.score.received = Some((hit.kind, range_cm));
            victim.contact = Some(Contact {
                point: hit.at,
                normal: -hit.heading,
                kind,
                age: 0.,
            });
        }
        let index = self.at(owner)?;
        let score = &mut self.p[index].score;
        score.dealt = score.dealt.saturating_add(damage);
        match hit.kind {
            Kind::Rod => {
                score.interrupts = score.interrupts.saturating_add(1);
                return None;
            }
            Kind::Arrow => score.accurate = score.accurate.saturating_add(1),
            Kind::Critical if !guarded => score.crits = score.crits.saturating_add(1),
            _ => {}
        }
        if vulnerable {
            score.landed = score.landed.saturating_add(1);
            Some((hit.target, owner))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stage() -> World {
        let mut w = World::default();
        for i in 1..=2 {
            w.act(i, Cmd::Join("Spar".into(), 0));
        }
        w.pair(1, 2, 0);
        w.p[0].pos = vec3(0., 0., 2.5);
        w.p[1].pos = Vec3::ZERO;
        w
    }
    #[test]
    fn missed_and_immune_clicks_spawn_no_contact() {
        let mut w = stage();
        let mut click = Input {
            attack: true,
            yaw: 1.8,
            ..Default::default()
        };
        w.act(1, Cmd::Controls(click));
        w.update(STEP);
        assert!(w.p[1].contact.is_none());
        click.yaw = 0.;
        click.pitch = -0.2;
        w.act(1, Cmd::Controls(click));
        w.update(STEP);
        let first = w.p[1].contact.unwrap();
        assert_eq!(first.kind, Kind::Strike);
        assert!((first.point.z - 0.4).abs() < 0.001);
        assert!((first.point.y - (1.62 - 2.1 * 0.2f32.tan())).abs() < 0.001);
        for _ in 0..12 {
            w.act(1, Cmd::Controls(click));
            w.update(STEP);
        }
        assert!(w.p[1].contact.unwrap().age > 0.09);
        assert_eq!(
            (
                w.p[0].score.landed,
                w.p[0].score.dealt,
                w.p[0].score.longest
            ),
            (1, 6, 1)
        );
        let packet = serde_json::to_vec(&w).unwrap();
        let remote: World = serde_json::from_slice(&packet).unwrap();
        assert_eq!(remote.p[0].score, w.p[0].score);
        assert_eq!(remote.p[1].contact.unwrap().point, first.point);
        for _ in 0..37 {
            w.update(STEP);
        }
        assert!(w.p[1].contact.is_none());
    }
    #[test]
    fn guard_and_interrupt_are_distinguishable_and_reset_on_rematch() {
        let mut w = stage();
        w.act(
            2,
            Cmd::Controls(Input {
                hold: true,
                ..Default::default()
            }),
        );
        w.act(
            1,
            Cmd::Controls(Input {
                attack: true,
                ..Default::default()
            }),
        );
        w.update(STEP);
        assert_eq!(w.p[1].contact.unwrap().kind, Kind::Guard);
        assert_eq!((w.p[1].score.guards, w.p[0].score.dealt), (1, 3));
        w.p[1].flash = 0.;
        w.p[1].blocking = false;
        w.resolve(Knock {
            target: 2,
            heading: -Vec3::Z,
            damage: 0,
            sprint: None,
            kind: Kind::Rod,
            at: Vec3::Y,
        });
        assert_eq!(w.p[1].contact.unwrap().kind, Kind::Rod);
        assert_eq!((w.p[0].score.interrupts, w.p[1].hp), (1, 97));
        w.p[1].hp = 0;
        w.update(STEP);
        w.act(1, Cmd::Rematch);
        w.act(2, Cmd::Rematch);
        assert!(w
            .p
            .iter()
            .all(|p| p.score == Score::default() && p.contact.is_none()));
    }
}
