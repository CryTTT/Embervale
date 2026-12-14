//! One authoritative simulation serves all the matches in a room.
//! A slow reader only retains the latest snapshot, never a backlog of frames.
use super::*;
use std::{io, net::TcpListener, time::Instant};
use subtle::ConstantTimeEq;
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    sync::{mpsc, oneshot, watch},
    task::JoinSet,
    time::{timeout, MissedTickBehavior},
};

pub struct Host {
    // Dropping the menu's handle stops the listener, all matches and the room key.
    _stop: oneshot::Sender<()>,
    pub code: Option<Arc<Mutex<Option<String>>>>,
}

impl Host {
    pub fn is_online(&self) -> bool {
        self.code.is_some()
    }
    pub fn invite(&self) -> Option<String> {
        self.code.as_ref()?.lock().ok()?.clone()
    }
}

type Frames = watch::Receiver<Arc<Vec<u8>>>;
struct Registration {
    name: String,
    skin: usize,
    commands: mpsc::Receiver<Cmd>,
    start: oneshot::Sender<Option<(u32, Frames)>>,
}
struct Player {
    id: u32,
    commands: mpsc::Receiver<Cmd>,
    chat: Option<Instant>,
    challenge: Option<Instant>,
}

pub fn host(port: u16, launch: Launch) -> io::Result<(u16, Host)> {
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let (stop, end) = oneshot::channel();
    runtime().spawn(async move {
        let Ok(listener) = tokio::net::TcpListener::from_std(listener) else {
            return;
        };
        let (new, joins) = mpsc::channel(MAX_PLAYERS);
        let mut tasks = JoinSet::new();
        let accept = async {
            while let Ok((socket, _)) = listener.accept().await {
                while tasks.try_join_next().is_some() {}
                if tasks.len() >= MAX_PLAYERS + 8 {
                    continue;
                }
                let _ = socket.set_nodelay(true);
                let (rx, tx) = socket.into_split();
                tasks.spawn(session(rx, tx, [0; 16], new.clone()));
            }
        };
        tokio::select! {_=end=>{},_=accept=>{},_=simulate(launch,joins)=>{}}
    });
    Ok((
        port,
        Host {
            _stop: stop,
            code: None,
        },
    ))
}

pub(super) fn online(launch: Launch, name: String, skin: usize, relay_only: bool) -> (Host, Link) {
    let (stop, mut end) = oneshot::channel();
    let shared = Arc::new(Mutex::new(None));
    let code = shared.clone();
    let (link, mut client) = new_link(Route::Host);
    runtime().spawn(async move {
        let opening = async {
            let key = invite::key()?;
            let endpoint = invite::endpoint(true, relay_only).await?;
            let ticket = invite::encode(&endpoint.addr(), key)?;
            Ok::<_, &'static str>((key, endpoint, ticket))
        };
        let result = tokio::select! {_= &mut end=>return,result=opening=>result};
        let (key, endpoint, ticket) = match result {
            Ok(data) => data,
            Err(message) => {
                client.latest.fail(message);
                return;
            }
        };
        *code.lock().unwrap() = Some(ticket);
        let (new, joins) = mpsc::channel(MAX_PLAYERS);
        // The local host uses the identical command and snapshot pipeline.
        // No LAN listener or public TCP port is opened for an internet room.
        let (host, player) = tokio::io::duplex(65536);
        let (rx, tx) = tokio::io::split(host);
        let (read, write) = tokio::io::split(player);
        let mut tasks = JoinSet::new();
        tasks.spawn(session(rx, tx, key, new.clone()));
        let accept = async {
            while let Some(incoming) = endpoint.accept().await {
                while tasks.try_join_next().is_some() {}
                if tasks.len() >= MAX_PLAYERS + 8 {
                    incoming.refuse();
                    continue;
                }
                let new = new.clone();
                tasks.spawn(async move {
                    let accept = async {
                        let conn = incoming.await.ok()?;
                        let (tx, rx) = conn.accept_bi().await.ok()?;
                        Some((conn, tx, rx))
                    };
                    if let Ok(Some((conn, tx, rx))) = timeout(Duration::from_secs(12), accept).await
                    {
                        session(rx, tx, key, new).await;
                        // Give the acknowledgement time to reach a rejected client.
                        let _ = timeout(Duration::from_millis(500), conn.closed()).await;
                    }
                });
            }
        };
        let play = client.run(read, write, name, skin, key, None);
        tokio::select! {
            _=end=>{},
            _=accept=>{},
            _=simulate(launch,joins)=>{},
            _=play=>{},
        }
        drop(tasks);
        endpoint.close().await;
    });
    (
        Host {
            _stop: stop,
            code: Some(shared),
        },
        link,
    )
}

async fn session<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    mut rd: R,
    mut wr: W,
    key: invite::Key,
    new: mpsc::Sender<Registration>,
) {
    let handshake = async {
        let mut version = [0; 4];
        rd.read_exact(&mut version).await.ok()?;
        if version != *wire::VERSION {
            let _ = wr.write_u32(wire::WRONG).await;
            return None;
        }
        let mut challenge = [0; 16];
        rd.read_exact(&mut challenge).await.ok()?;
        if !bool::from(challenge.ct_eq(&key)) {
            let _ = wr.write_u32(wire::DENIED).await;
            return None;
        }
        let Cmd::Join(name, skin) = wire::read_cmd(&mut rd).await.ok()? else {
            return None;
        };
        let (input, commands) = mpsc::channel(96);
        let (start, joined) = oneshot::channel();
        new.send(Registration {
            name,
            skin,
            commands,
            start,
        })
        .await
        .ok()?;
        let Some((id, frames)) = joined.await.ok()? else {
            let _ = wr.write_u32(wire::FULL).await;
            return None;
        };
        wr.write_u32(id).await.ok()?;
        Some((input, frames))
    };
    let Ok(Some((input, mut frames))) = timeout(Duration::from_secs(8), handshake).await else {
        let _ = wr.shutdown().await;
        return;
    };
    let incoming = async {
        let mut since = Instant::now();
        let mut count = 0;
        loop {
            let Ok(Ok(cmd)) = timeout(Duration::from_secs(14), wire::read_cmd(&mut rd)).await
            else {
                break;
            };
            if since.elapsed() >= Duration::from_secs(1) {
                count = 0;
                since = Instant::now()
            }
            count += 1;
            if count > 320 || matches!(cmd, Cmd::Practice(..) | Cmd::Bot(_) | Cmd::Join(..)) {
                break;
            }
            if input.try_send(cmd).is_err() {
                break;
            }
        }
    };
    let outgoing = async {
        while frames.changed().await.is_ok() {
            let packet = frames.borrow_and_update().clone();
            if !matches!(
                timeout(Duration::from_secs(6), wr.write_all(&packet)).await,
                Ok(Ok(()))
            ) {
                break;
            }
        }
    };
    tokio::select! {_=incoming=>{},_=outgoing=>{}}
}

fn allow(last: &mut Option<Instant>, now: Instant, ms: u64) -> bool {
    if last.is_some_and(|v| now.saturating_duration_since(v) < Duration::from_millis(ms)) {
        return false;
    }
    *last = Some(now);
    true
}

fn unique_name(world: &World, name: &str, id: u32) -> String {
    let base: String = name
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_')
        .take(14)
        .collect();
    let base = if base.is_empty() {
        format!("Guest{id}")
    } else {
        base
    };
    let mut candidate = base.clone();
    let mut n = 2;
    while world
        .p
        .iter()
        .any(|p| p.name.eq_ignore_ascii_case(&candidate))
    {
        let suffix = n.to_string();
        candidate = base.chars().take(14 - suffix.len()).collect::<String>() + &suffix;
        n += 1;
    }
    candidate
}

async fn simulate(launch: Launch, mut joins: mpsc::Receiver<Registration>) {
    let mut w = World {
        launch,
        ..Default::default()
    };
    let mut clients: Vec<Player> = Vec::new();
    let mut id = 0;
    let (frames, _) = watch::channel(Arc::new(vec![]));
    let mut timer = tokio::time::interval(Duration::from_millis(4));
    timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut prev = Instant::now();
    let mut acc = 0.;
    let mut ticks = 0;
    loop {
        timer.tick().await;
        let now = Instant::now();
        clients.retain_mut(|p| {
            if p.commands.is_closed() {
                w.remove(p.id);
                return false;
            }
            for _ in 0..16 {
                let Ok(cmd) = p.commands.try_recv() else {
                    break;
                };
                match &cmd {
                    Cmd::Talk(_) if !allow(&mut p.chat, now, 450) => continue,
                    Cmd::Duel(..) if !allow(&mut p.challenge, now, 800) => continue,
                    _ => w.act(p.id, cmd),
                }
            }
            true
        });
        while let Ok(reg) = joins.try_recv() {
            if clients.len() >= MAX_PLAYERS {
                let _ = reg.start.send(None);
                continue;
            }
            id += 1;
            if reg.start.send(Some((id, frames.subscribe()))).is_err() {
                continue;
            }
            let name = unique_name(&w, &reg.name, id);
            w.act(id, Cmd::Join(name, reg.skin));
            clients.push(Player {
                id,
                commands: reg.commands,
                chat: None,
                challenge: None,
            });
        }
        acc += (now - prev).as_secs_f32().min(0.1);
        prev = now;
        while acc >= STEP {
            w.update(STEP);
            acc -= STEP;
            ticks += 1;
        }
        if ticks >= 3 {
            ticks %= 3;
            if !clients.is_empty() {
                let Ok(blob) = wire::snapshot(&w) else { return };
                frames.send_replace(Arc::new(blob));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_names_and_flood_control() {
        let mut w = World::default();
        w.act(1, Cmd::Join("Rowan".to_string(), 0));
        assert_eq!(unique_name(&w, "Rowan", 3), "Rowan2");
        let t = Instant::now();
        let mut last = None;
        assert!(allow(&mut last, t, 450));
        assert!(!allow(&mut last, t + Duration::from_millis(300), 450));
        assert!(allow(&mut last, t + Duration::from_millis(451), 450));
    }
}
