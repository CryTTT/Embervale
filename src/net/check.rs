//! Executable checks exercise the real sockets and the exact shipping protocol.
//! Internet checks explicitly disable local paths on BOTH endpoints.
use super::*;
use std::{thread, time::Instant};

fn wait(link: &Link, limit: u64, stage: &str, ready: impl Fn(u32, &World) -> bool) -> (u32, World) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(limit) {
        if let Some(msg) = link.poll() {
            let (id, world) = msg.unwrap_or_else(|e| panic!("{stage}: {e}"));
            if ready(id, &world) {
                return (id, world);
            }
        }
        thread::sleep(Duration::from_millis(3));
    }
    panic!("Timed out waiting for {stage}");
}

pub fn check() {
    let low = thread::spawn(|| direct(Launch::Low));
    let classic = direct(Launch::Classic);
    let low = low.join().unwrap();
    std::fs::write("network-test.txt",format!("Two direct clients passed both host profiles. Peak heights: Low {low:.3}, Classic {classic:.3}. Parkour, chat, challenge, accept, movement, hits, contact points, scores, rematch and disconnect passed.")).unwrap();
}

fn direct(launch: Launch) -> f32 {
    let (port, _host) = host(0, launch).unwrap();
    let a = connect(format!("127.0.0.1:{port}"), "Rowan".into(), 0);
    let b = connect(format!("localhost:{port}"), "Fox".into(), 3);
    exercise(a, b, launch, false).0
}

pub fn check_internet(relay_only: bool) {
    let (host, a) = server::online(Launch::Low, "Rowan".into(), 0, relay_only);
    wait(&a, 32, "online host", |_, _| true);
    let code = host.invite().expect("No room invite");
    let b = join(&code, "Fox".into(), 3, relay_only).unwrap();
    let (height, route) = exercise(a, b, Launch::Low, relay_only);
    drop(host);
    let text=format!("Internet room passed. Direct IP paths disabled on both endpoints: {relay_only}. Guest path: {}. Lift: {height:.3} m. Verified parkour, chat, challenges, movement, hits, victory, rematch and disconnect. No invite recorded.",route.label());
    std::fs::write(
        if relay_only {
            "internet-test.txt"
        } else {
            "online-test.txt"
        },
        text,
    )
    .unwrap();
}

fn exercise(a: Link, b: Link, launch: Launch, force_relay: bool) -> (f32, Route) {
    let (x, wa) = wait(&a, 35, "first player", |_, _| true);
    let (y, wb) = wait(&b, 48, "second player", |_, _| true);
    assert_eq!((wa.launch, wb.launch), (launch, launch));
    assert_ne!(x, y);
    a.send(Cmd::Queue(0));
    a.send(Cmd::Course);
    wait(&b, 6, "queued runner", |_, w| {
        w.get(x).is_some_and(|p| p.course == Some(0) && p.queue)
    });
    b.send(Cmd::Talk("Ready?".into()));
    wait(&a, 6, "guest chat", |_, w| {
        w.chat.iter().any(|v| v.contains("Fox  Ready?"))
    });
    a.send(Cmd::Talk("Hello".into()));
    a.send(Cmd::Duel(y, 2));
    wait(&b, 6, "duel invitation", |_, w| {
        w.get(y).unwrap().invite == x && w.chat.iter().any(|v| v.contains("Rowan  Hello"))
    });
    b.send(Cmd::Accept);
    wait(&a, 6, "accepted duel", |_, w| w.get(x).unwrap().enemy == y);
    let mut first = None;
    let mut remote = None;
    let mut peak = 0_f32;
    let mut last = Instant::now();
    let mut final_score = None;
    let mut lost = false;
    let begin = Instant::now();
    while begin.elapsed() < Duration::from_secs(38) {
        if let Some(msg) = a.poll() {
            let (_, w) = msg.expect("host disconnected");
            let me = w.get(x).unwrap();
            assert!(me.course.is_none());
            let q = w.get(y).expect("guest disappeared");
            peak = peak.max(q.pos.y);
            if first.is_none() {
                first = q.contact.map(|v| v.point)
            }
            let d = q.pos - me.pos;
            if me.result == 1 {
                final_score = Some(me.score)
            }
            a.send(Cmd::Controls(Input {
                z: if d.length() > 2.4 { 1. } else { 0. },
                yaw: d.x.atan2(-d.z),
                attack: true,
                sprint: true,
                ..Default::default()
            }));
        }
        if let Some(msg) = b.poll() {
            let (_, w) = msg.expect("guest disconnected");
            let q = w.get(y).unwrap();
            if remote.is_none() {
                remote = q.contact.map(|v| v.point)
            }
            if q.result == -1 {
                if let Some(score) = final_score {
                    assert_eq!(w.get(x).unwrap().score, score);
                    assert!(score.dealt >= 100 && score.landed >= 12);
                    lost = true;
                    break;
                }
            }
        }
        if last.elapsed() >= Duration::from_millis(25) {
            b.send(Cmd::Controls(Input::default()));
            last = Instant::now();
        }
        thread::sleep(Duration::from_millis(3));
    }
    assert!(lost, "Both clients must agree on the winner");
    assert!(first.is_some());
    assert_eq!(
        first, remote,
        "Both clients must agree on the contact point"
    );
    a.send(Cmd::Rematch);
    wait(&b, 6, "rematch offer", |_, w| {
        w.get(x).unwrap().rematch && w.get(y).unwrap().result == -1
    });
    b.send(Cmd::Rematch);
    for link in [&a, &b] {
        wait(link, 6, "rematch", |_, w| {
            [x, y].iter().all(|&id| {
                w.get(id).is_some_and(|p| {
                    p.elapsed < 3.
                        && p.hp == 100
                        && p.result == 0
                        && p.mode == 2
                        && p.score == Score::default()
                        && !p.rematch
                })
            })
        });
    }
    assert!(if launch == Launch::Low {
        peak > 0.23 && peak < 0.29
    } else {
        peak > 1.0
    });
    let route = b.route();
    if force_relay {
        assert!(
            matches!(route, Route::Relay(_)),
            "Unexpected path: {route:?}"
        )
    }
    drop(b);
    wait(&a, 9, "disconnect and forfeit", |_, w| {
        w.get(y).is_none() && w.get(x).unwrap().result == 1
    });
    (peak, route)
}
