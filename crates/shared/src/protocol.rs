//! Client <-> server protocol. Binary (postcard) messages carried in binary
//! WebSocket frames: same transport on desktop, mobile and later the web.

use serde::{Deserialize, Serialize};

use crate::Pos;
use crate::ids::{PlayerId, PlayerSecret, SessionId, WorldId};

/// Bump on every incompatible protocol change.
pub const PROTOCOL_VERSION: u32 = 1;
/// Default WebSocket port.
pub const DEFAULT_PORT: u16 = 7878;
/// LAN discovery UDP port.
pub const DISCOVERY_PORT: u16 = 7879;
/// LAN discovery packet prefix.
pub const DISCOVERY_MAGIC: &[u8; 8] = b"NEONFRG1";
/// State broadcast rate (Hz).
pub const TICK_HZ: u32 = 15;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ClientMsg {
    Hello {
        version: u32,
        secret: PlayerSecret,
        name: String,
    },
    /// Current player position. Movement is client-authoritative for now; the
    /// server clamps speed.
    State {
        pos: Pos,
        heading: f32,
    },
    Ping(u64),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldInfo {
    pub id: WorldId,
    pub name: String,
    pub seed: u64,
    /// Playable world radius.
    pub radius: f32,
}

/// Unique structure marking a player's original spawn point.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Monument {
    pub owner: PlayerId,
    pub owner_name: String,
    pub pos: Pos,
    /// Shape seed: makes every monument unique.
    pub seed: u64,
    /// Creation time (UNIX seconds).
    pub created_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PlayerSnapshot {
    pub session: SessionId,
    pub id: PlayerId,
    pub name: String,
    pub pos: Pos,
    pub heading: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ServerMsg {
    Welcome {
        world: WorldInfo,
        session: SessionId,
        you: PlayerId,
        pos: Pos,
        /// True if this is the player's first time in this world.
        first_visit: bool,
    },
    Rejected(String),
    /// Full monument list, sent on arrival.
    Monuments(Vec<Monument>),
    MonumentAdded(Monument),
    /// Connected players' states.
    Players(Vec<PlayerSnapshot>),
    /// The server rejected a move: authoritative position.
    Correction {
        pos: Pos,
    },
    Pong(u64),
}

pub fn encode<T: Serialize>(msg: &T) -> Result<Vec<u8>, postcard::Error> {
    postcard::to_stdvec(msg)
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Option<T> {
    postcard::from_bytes(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let m = ClientMsg::Hello { version: PROTOCOL_VERSION, secret: PlayerSecret(42), name: "x".into() };
        let b = encode(&m).unwrap();
        let back: ClientMsg = decode(&b).unwrap();
        assert!(matches!(back, ClientMsg::Hello { version: PROTOCOL_VERSION, .. }));
    }
}
