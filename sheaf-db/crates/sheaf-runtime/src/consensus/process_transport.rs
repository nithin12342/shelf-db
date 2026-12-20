// Timestamp: 2026-12-20_20-31-53 +05:30
// consensus/process_transport.rs - one-host process transport for gluing claims (F13).

use super::named::BoundaryClaim;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};

/// A listener that receives boundary claims from another process on this host.
pub struct ProcessClaimServer {
    listener: TcpListener,
}

impl ProcessClaimServer {
    pub fn bind<A: ToSocketAddrs>(addr: A) -> Result<Self, String> {
        let listener = TcpListener::bind(addr).map_err(|e| e.to_string())?;
        Ok(Self { listener })
    }

    pub fn local_addr(&self) -> Result<std::net::SocketAddr, String> {
        self.listener.local_addr().map_err(|e| e.to_string())
    }

    /// Accept one connection and read exactly `count` boundary claims.
    pub fn accept_claims(&self, count: usize) -> Result<Vec<BoundaryClaim>, String> {
        let (mut stream, _) = self.listener.accept().map_err(|e| e.to_string())?;
        let mut claims = Vec::with_capacity(count);
        for _ in 0..count {
            let mut len = [0u8; 4];
            stream.read_exact(&mut len).map_err(|e| e.to_string())?;
            let size = u32::from_le_bytes(len) as usize;
            if size > 1 << 20 {
                return Err("claim frame exceeds 1 MiB".into());
            }
            let mut frame = vec![0u8; size];
            stream.read_exact(&mut frame).map_err(|e| e.to_string())?;
            claims.push(decode_claim(&frame)?);
        }
        Ok(claims)
    }
}

/// Connect to a claim server and send `claims` as length-prefixed frames.
pub fn send_claims<A: ToSocketAddrs>(addr: A, claims: &[BoundaryClaim]) -> Result<(), String> {
    let mut stream = TcpStream::connect(addr).map_err(|e| e.to_string())?;
    for claim in claims {
        let frame = encode_claim(claim);
        let len = u32::try_from(frame.len()).map_err(|_| "claim too large")?;
        stream.write_all(&len.to_le_bytes()).map_err(|e| e.to_string())?;
        stream.write_all(&frame).map_err(|e| e.to_string())?;
    }
    stream.flush().map_err(|e| e.to_string())
}

fn encode_claim(claim: &BoundaryClaim) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&claim.value.to_le_bytes());
    for text in [&claim.shard, &claim.cell] {
        let bytes = text.as_bytes();
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    out
}

fn decode_claim(bytes: &[u8]) -> Result<BoundaryClaim, String> {
    if bytes.len() < 8 {
        return Err("claim frame truncated".into());
    }
    let value = i64::from_le_bytes(bytes[..8].try_into().unwrap());
    let mut at = 8usize;
    let mut read_text = || -> Result<String, String> {
        if at + 4 > bytes.len() {
            return Err("claim text length truncated".into());
        }
        let len = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        at += 4;
        if at + len > bytes.len() {
            return Err("claim text truncated".into());
        }
        let text = String::from_utf8(bytes[at..at + len].to_vec()).map_err(|e| e.to_string())?;
        at += len;
        Ok(text)
    };
    let shard = read_text()?;
    let cell = read_text()?;
    if at != bytes.len() {
        return Err("claim frame has trailing bytes".into());
    }
    Ok(BoundaryClaim::new(&shard, &cell, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claims_round_trip_over_a_real_socket() {
        let server = ProcessClaimServer::bind("127.0.0.1:0").expect("bind");
        let addr = server.local_addr().expect("addr");
        let claims = vec![BoundaryClaim::new("shard-a", "edge-1", 7), BoundaryClaim::new("shard-b", "edge-1", 7)];
        let expected = claims.clone();
        let handle = std::thread::spawn(move || server.accept_claims(expected.len()).expect("accept"));
        send_claims(addr, &claims).expect("send");
        assert_eq!(handle.join().expect("join"), claims);
    }
}
