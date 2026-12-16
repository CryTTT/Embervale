//! Both transports use one bounded protocol. The host serializes each
//! snapshot once, even with multiple duels in progress.
use super::*;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const VERSION: &[u8; 4] = b"EV04";
pub const DENIED: u32 = 0;
pub const WRONG: u32 = u32::MAX;
pub const FULL: u32 = u32::MAX - 1;
const MAX_COMMAND: usize = 512;
const MAX_FRAME: usize = 60 * 1024;
const MAX_DECODED: usize = 128 * 1024;

fn invalid() -> std::io::Error {
    std::io::ErrorKind::InvalidData.into()
}

pub async fn write_cmd<W: AsyncWrite + Unpin>(out: &mut W, cmd: &Cmd) -> std::io::Result<()> {
    let mut packet = [0; MAX_COMMAND + 2];
    let len = postcard::to_slice(cmd, &mut packet[2..])
        .map_err(|_| invalid())?
        .len();
    packet[..2].copy_from_slice(&(len as u16).to_be_bytes());
    out.write_all(&packet[..len + 2]).await
}

pub async fn read_cmd<R: AsyncRead + Unpin>(input: &mut R) -> std::io::Result<Cmd> {
    let len = input.read_u16().await? as usize;
    if !(1..=MAX_COMMAND).contains(&len) {
        return Err(invalid());
    }
    let mut packet = [0; MAX_COMMAND];
    input.read_exact(&mut packet[..len]).await?;
    let cmd: Cmd = postcard::from_bytes(&packet[..len]).map_err(|_| invalid())?;
    if let Cmd::Controls(c) = &cmd {
        if ![c.x, c.z, c.yaw, c.pitch].iter().all(|n| n.is_finite()) {
            return Err(invalid());
        }
    }
    Ok(cmd)
}

pub fn snapshot(world: &World) -> std::io::Result<Vec<u8>> {
    let bytes = postcard::to_allocvec(world).map_err(|_| invalid())?;
    if bytes.len() > MAX_DECODED {
        return Err(invalid());
    }
    let block = lz4_flex::compress_prepend_size(&bytes);
    if block.len() > MAX_FRAME {
        return Err(invalid());
    }
    let mut output = Vec::with_capacity(block.len() + 2);
    output.extend_from_slice(&(block.len() as u16).to_be_bytes());
    output.extend_from_slice(&block);
    Ok(output)
}

fn decode(block: &[u8], id: u32) -> std::io::Result<World> {
    if !(5..=MAX_FRAME).contains(&block.len()) {
        return Err(invalid());
    }
    let bytes = u32::from_le_bytes(block[..4].try_into().unwrap()) as usize;
    if bytes > MAX_DECODED {
        return Err(invalid());
    }
    let data = lz4_flex::decompress_size_prepended(block).map_err(|_| invalid())?;
    let world: World = postcard::from_bytes(&data).map_err(|_| invalid())?;
    if world.p.len() > MAX_PLAYERS
        || world.get(id).is_none()
        || !world.time.is_finite()
        || world.chat.len() > 12
        || world.chat.iter().any(|line| line.len() > 480)
        || world.p.iter().any(|p| {
            p.slot >= 9
                || p.skin >= 4
                || p.mode >= MODES.len()
                || p.imode >= MODES.len()
                || p.input.slot >= 9
                || p.name.chars().count() > 14
                || p.bot
                || p.course.is_some_and(|i| i > crate::course::FINISH)
                || p.checkpoint > crate::course::FINISH
                || !p.pos.is_finite()
                || !p.vel.is_finite()
                || !p.kb.is_finite()
                || ![
                    p.yaw, p.pitch, p.gait, p.attack, p.flash, p.low, p.charge, p.elapsed,
                ]
                .iter()
                .all(|x| x.is_finite())
                || p.drop
                    .is_some_and(|(pos, slot, _, _)| slot >= 9 || !pos.is_finite())
                || p.gear.iter().any(|w| *w > 3)
        })
    {
        return Err(invalid());
    }
    Ok(world)
}

pub async fn read_world<R: AsyncRead + Unpin>(
    rd: &mut R,
    id: u32,
    scratch: &mut Vec<u8>,
) -> std::io::Result<World> {
    let n = rd.read_u16().await? as usize;
    if !(5..=MAX_FRAME).contains(&n) {
        return Err(invalid());
    }
    scratch.resize(n, 0);
    rd.read_exact(scratch).await?;
    decode(scratch, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_allow_empty_contacts_and_reject_out_of_bounds_slots() {
        let mut w = World::default();
        for i in 1..=MAX_PLAYERS as u32 {
            w.act(i, Cmd::Join("Rowan".to_owned(), i as usize));
        }
        w.act(1, Cmd::Talk("Good game!".to_owned()));
        w.act(1, Cmd::Duel(2, 0));
        w.act(2, Cmd::Accept);
        let packet = snapshot(&w).unwrap();
        assert_eq!(
            packet.len() - 2,
            u16::from_be_bytes(packet[..2].try_into().unwrap()) as usize
        );
        assert!(packet.len() < 3800);
        let copy = decode(&packet[2..], 1).unwrap();
        assert_eq!(copy.p.len(), MAX_PLAYERS);
        assert_eq!(copy.p[0].enemy, 2);
        assert_eq!(copy.chat, w.chat);
        assert!(decode(&packet[2..], 99).is_err());
        w.p[0].slot = 9;
        assert!(decode(&snapshot(&w).unwrap()[2..], 1).is_err());
        assert!(decode(&[255; 8], 1).is_err());
        assert!(decode(&[0; 3], 1).is_err());
    }
    #[tokio::test]
    async fn maximum_chat_and_bad_control_packet() {
        let (mut a, mut b) = tokio::io::duplex(1024);
        let chat = "🪶".repeat(100);
        write_cmd(&mut a, &Cmd::Talk(chat.clone())).await.unwrap();
        assert!(matches!(read_cmd(&mut b).await, Ok(Cmd::Talk(s)) if s==chat));
        write_cmd(
            &mut a,
            &Cmd::Controls(Input {
                yaw: f32::NAN,
                ..Default::default()
            }),
        )
        .await
        .unwrap();
        assert!(read_cmd(&mut b).await.is_err());
        a.write_u16(999).await.unwrap();
        assert!(read_cmd(&mut b).await.is_err());
    }
}
