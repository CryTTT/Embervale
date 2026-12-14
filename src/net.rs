//! Online invites use authenticated, encrypted QUIC. An explicit LAN/direct
//! mode remains available on TCP. Neither transport can supply a player pose.
use crate::game::*;
use std::{
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    runtime::{Builder, Runtime},
    sync::{mpsc, oneshot},
    time::timeout,
};

mod check;
mod invite;
mod server;
mod wire;
pub use check::{check, check_internet};
pub use server::{host, Host};

pub const PORT: u16 = 39815;
const MAX_PLAYERS: usize = 16;
const DISCONNECTED: &str = "Disconnected. The host may have closed the room.";
const INCOMPATIBLE: &str = "Different versions. Get the same GitHub release.";
const UNREACHABLE: &str = "Can't reach that server. Check its address.";
const BAD_KEY: &str = "Invite rejected. Ask the host to copy it again.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Host,
    Lan,
    Direct(u32),
    Relay(u32),
    Connecting,
}
impl Route {
    pub fn label(self) -> String {
        match self {
            Self::Host => "Host".into(),
            Self::Lan => "LAN".into(),
            Self::Direct(ms) => format!("Direct · {ms} ms"),
            Self::Relay(ms) => format!("Relay · {ms} ms"),
            Self::Connecting => "Connecting".into(),
        }
    }
}
type Update = Result<(u32, World), String>;
#[derive(Clone)]
struct Shared {
    last: Arc<Mutex<Option<Update>>>,
    route: Arc<Mutex<Route>>,
}
impl Shared {
    fn fail(&self, why: &str) {
        *self.last.lock().unwrap() = Some(Err(why.to_owned()));
    }
}
pub struct Link {
    tx: mpsc::Sender<Cmd>,
    latest: Shared,
    _stop: oneshot::Sender<()>,
}
impl Link {
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.try_send(cmd);
    }
    pub fn poll(&self) -> Option<Update> {
        self.latest.last.lock().unwrap().take()
    }
    pub fn route(&self) -> Route {
        *self.latest.route.lock().unwrap()
    }
}

struct Client {
    commands: mpsc::Receiver<Cmd>,
    latest: Shared,
    end: oneshot::Receiver<()>,
}

fn new_link(route: Route) -> (Link, Client) {
    let (tx, commands) = mpsc::channel(128);
    let (stop, end) = oneshot::channel();
    let latest = Shared {
        last: Arc::default(),
        route: Arc::new(Mutex::new(route)),
    };
    (
        Link {
            tx,
            latest: latest.clone(),
            _stop: stop,
        },
        Client {
            commands,
            latest,
            end,
        },
    )
}

fn runtime() -> &'static Runtime {
    static NETWORK: OnceLock<Runtime> = OnceLock::new();
    NETWORK.get_or_init(|| {
        Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .thread_name("embervale-net")
            .build()
            .expect("Start Embervale network")
    })
}

pub fn online(launch: Launch, name: String, skin: usize) -> (Host, Link) {
    server::online(launch, name, skin, false)
}

pub fn valid_invite(code: &str) -> bool {
    invite::decode(code).is_ok()
}

pub fn join_invite(code: &str, name: String, skin: usize) -> Result<Link, &'static str> {
    join(code, name, skin, false)
}
fn join(code: &str, name: String, skin: usize, relay_only: bool) -> Result<Link, &'static str> {
    let (addr, key) = invite::decode(code)?;
    let (link, mut client) = new_link(Route::Connecting);
    runtime().spawn(async move {
        let open = async {
            let ep = invite::endpoint(false, relay_only).await?;
            let remote = async {
                let conn = ep
                    .connect(addr, invite::ALPN)
                    .await
                    .map_err(|_| invite::EXPIRED)?;
                let (tx, rx) = conn.open_bi().await.map_err(|_| invite::EXPIRED)?;
                Ok::<_, &'static str>((conn, tx, rx))
            };
            let (conn, tx, rx) = timeout(Duration::from_secs(16), remote)
                .await
                .map_err(|_| invite::EXPIRED)??;
            Ok::<_, &'static str>((ep, conn, tx, rx))
        };
        let opened = tokio::select! {_= &mut client.end=>return,r=open=>r};
        match opened {
            Ok((ep, conn, tx, rx)) => {
                client.run(rx, tx, name, skin, key, Some(&conn)).await;
                conn.close(0u32.into(), b"left");
                ep.close().await;
            }
            Err(why) => client.latest.fail(why),
        }
    });
    Ok(link)
}

fn address(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty()
        || s.len() > 255
        || s.starts_with(invite::PREFIX)
        || s.contains('/')
        || s.chars().any(char::is_whitespace)
    {
        return None;
    }
    if let Ok(ip) = s.parse::<std::net::IpAddr>() {
        return Some(std::net::SocketAddr::new(ip, PORT).to_string());
    }
    if s.starts_with('[') && s.ends_with(']') {
        return Some(format!("{s}:{PORT}"));
    }
    if let Some((host, port)) = s.rsplit_once(':') {
        if host.is_empty() || port.parse::<u16>().unwrap_or(0) == 0 {
            return None;
        }
        return Some(s.to_owned());
    }
    Some(format!("{s}:{PORT}"))
}

pub fn connect(addr: String, name: String, skin: usize) -> Link {
    let (link, mut client) = new_link(Route::Lan);
    runtime().spawn(async move {
        let Some(addr) = address(&addr) else {
            client.latest.fail("Enter an IP address or host name.");
            return;
        };
        let open = timeout(Duration::from_secs(6), tokio::net::TcpStream::connect(addr));
        let socket = tokio::select! {_= &mut client.end=>return,s=open=>s};
        let Ok(Ok(socket)) = socket else {
            client.latest.fail(UNREACHABLE);
            return;
        };
        let _ = socket.set_nodelay(true);
        let (rx, tx) = socket.into_split();
        client.run(rx, tx, name, skin, [0; 16], None).await;
    });
    link
}

impl Client {
    async fn run<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
        &mut self,
        mut rd: R,
        mut wr: W,
        name: String,
        skin: usize,
        key: invite::Key,
        connection: Option<&iroh::endpoint::Connection>,
    ) {
        let handshake = async {
            wr.write_all(wire::VERSION).await?;
            wr.write_all(&key).await?;
            wire::write_cmd(&mut wr, &Cmd::Join(name, skin)).await?;
            rd.read_u32().await
        };
        let status = tokio::select! {
            _=&mut self.end=>return,
            result=timeout(Duration::from_secs(10),handshake)=>result,
        };
        let id = match status {
            Ok(Ok(wire::DENIED)) => return self.latest.fail(BAD_KEY),
            Ok(Ok(wire::FULL)) => return self.latest.fail("This room is full. Try again later."),
            Ok(Ok(wire::WRONG)) => return self.latest.fail(INCOMPATIBLE),
            Ok(Ok(id)) => id,
            _ => return self.latest.fail(DISCONNECTED),
        };
        let out = async {
            while let Some(cmd) = self.commands.recv().await {
                if wire::write_cmd(&mut wr, &cmd).await.is_err() {
                    break;
                }
            }
        };
        let input = async {
            let mut scratch = Vec::with_capacity(2048);
            loop {
                let received = timeout(
                    Duration::from_secs(12),
                    wire::read_world(&mut rd, id, &mut scratch),
                )
                .await;
                let Ok(Ok(world)) = received else { break };
                if let Some(conn) = connection {
                    if let Some(path) = conn.paths().iter().find(|p| p.is_selected()) {
                        let ms = path.rtt().as_millis().min(9999) as u32;
                        *self.latest.route.lock().unwrap() = if path.is_relay() {
                            Route::Relay(ms)
                        } else {
                            Route::Direct(ms)
                        };
                    }
                }
                *self.latest.last.lock().unwrap() = Some(Ok((id, world)));
            }
        };
        tokio::select! {_=&mut self.end=>return,_=out=>{},_=input=>{}}
        self.latest.fail(DISCONNECTED);
    }
}

#[test]
fn addresses_remain_explicitly_separate_from_invites() {
    assert_eq!(address("localhost").unwrap(), "localhost:39815");
    assert_eq!(
        address("demo.example.org:443").unwrap(),
        "demo.example.org:443"
    );
    assert_eq!(address("::1").unwrap(), "[::1]:39815");
    assert!(address("EV1-broken").is_none());
    assert!(address("https://example.invalid").is_none());
}
