//! Online rooms are ephemeral. An invite contains a public endpoint ID,
//! a relay index and a separate 128-bit admission secret. Never log the invite.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use iroh::{endpoint::presets, Endpoint, EndpointAddr, EndpointId, RelayMode, RelayUrl};
use std::time::Duration;
use tokio::time::timeout;

pub const PREFIX: &str = "EV1-";
pub const ALPN: &[u8] = b"embervale/1";
pub const BAD_CODE: &str = "Invalid invite. Ask the host to copy it again.";
pub const NO_RELAY: &str = "Relay unavailable. Check your internet and retry.";
pub const EXPIRED: &str = "Room unreachable. Ask for a fresh invite.";
pub type Key = [u8; 16];

pub fn key() -> Result<Key, &'static str> {
    let mut secret = [0; 16];
    getrandom::fill(&mut secret).map_err(|_| "Could not create the invite key.")?;
    Ok(secret)
}

// Only relay URLs in the shipped list can be selected by an invite.
// The list is sorted to ensure that every installation uses the same index.
fn relays() -> Vec<RelayUrl> {
    let mut urls: Vec<_> = RelayMode::Default.relay_map().urls();
    urls.sort();
    urls
}
pub fn encode(addr: &EndpointAddr, key: Key) -> Result<String, &'static str> {
    let choices = relays();
    let index = addr
        .relay_urls()
        .find_map(|url| choices.iter().position(|u| u == url))
        .ok_or(NO_RELAY)?;
    let mut data = [0u8; 53];
    data[..32].copy_from_slice(addr.id.as_bytes());
    data[32] = index as u8;
    data[33..49].copy_from_slice(&key);
    let checksum = crc32fast::hash(&data[..49]).to_le_bytes();
    data[49..].copy_from_slice(&checksum);
    Ok(format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(data)))
}

pub fn decode(text: &str) -> Result<(EndpointAddr, Key), &'static str> {
    let s = text.trim().strip_prefix(PREFIX).ok_or(BAD_CODE)?;
    if s.len() != 71 {
        return Err(BAD_CODE);
    }
    let data = URL_SAFE_NO_PAD.decode(s).map_err(|_| BAD_CODE)?;
    if data.len() != 53 || data[49..] != crc32fast::hash(&data[..49]).to_le_bytes() {
        return Err(BAD_CODE);
    }
    let id = EndpointId::from_bytes(data[..32].try_into().unwrap()).map_err(|_| BAD_CODE)?;
    let relay = relays().get(data[32] as usize).cloned().ok_or(BAD_CODE)?;
    Ok((
        EndpointAddr::new(id).with_relay_url(relay),
        data[33..49].try_into().unwrap(),
    ))
}

// No global DNS publication, no UPnP port mapping. The invite carries the
// relay address. During the forced relay test both endpoints omit IP transports.
pub async fn endpoint(host: bool, relay_only: bool) -> Result<Endpoint, &'static str> {
    let mut builder = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Default);
    if host {
        builder = builder.alpns(vec![ALPN.to_vec()]);
    }
    if relay_only {
        builder = builder.clear_ip_transports();
    }
    let ep = timeout(Duration::from_secs(8), builder.bind())
        .await
        .map_err(|_| NO_RELAY)?
        .map_err(|_| NO_RELAY)?;
    timeout(Duration::from_secs(18), ep.online())
        .await
        .map_err(|_| NO_RELAY)?;
    Ok(ep)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invite_round_trips_without_ip_or_public_discovery() {
        let id = iroh::SecretKey::from_bytes(&[41; 32]).public();
        for relay in relays() {
            let addr = EndpointAddr::new(id).with_relay_url(relay);
            let secret = key().unwrap();
            let code = encode(&addr, secret).unwrap();
            assert_eq!(code.len(), 75);
            assert_eq!(decode(&format!("  {code}\n")).unwrap(), (addr, secret));
            assert!(decode(&code[..74]).is_err());
            let mut changed = code.into_bytes();
            changed[24] = if changed[24] == b'1' { b'2' } else { b'1' };
            assert!(decode(std::str::from_utf8(&changed).unwrap()).is_err());
        }
        assert!(decode("http://localhost").is_err());
        assert!(decode("EV1-127.0.0.1").is_err());
    }
}
