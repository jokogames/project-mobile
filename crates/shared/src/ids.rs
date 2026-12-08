//! Identities.
//!
//! A player owns a *secret* (generated once on their device, never displayed) and a
//! public id derived from it. The public id is global: it does not depend on any
//! world, which is what will later let a player travel between worlds hosted by
//! different servers (federation) while keeping their identity. The secret is meant
//! to become a signing key pair; the current format is deliberately minimal.

use serde::{Deserialize, Serialize};

use crate::rng::{hash_seed, mix64};

/// Player's local secret, used as simple authentication with a server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlayerSecret(pub u128);

/// Stable, global (cross-world) public id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u64);

/// World instance id. Random 64-bit, hence unique across servers, so a remote world
/// can one day be referenced (portals, federation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldId(pub u64);

/// Network session id, valid for one connection.
pub type SessionId = u32;

impl PlayerSecret {
    pub fn public_id(&self) -> PlayerId {
        let lo = self.0 as u64;
        let hi = (self.0 >> 64) as u64;
        PlayerId(hash_seed(&[lo, hi, 0x1D]))
    }
}

impl PlayerId {
    /// Player's own hue (0..360): their color in every world.
    pub fn hue(&self) -> f32 {
        (mix64(self.0 ^ 0xC010) % 3600) as f32 / 10.0
    }

    /// Readable default name, e.g. "Pilote-7F3A".
    pub fn default_name(&self) -> String {
        format!("Pilote-{:04X}", (self.0 >> 48) as u16)
    }

    pub fn short(&self) -> String {
        format!("{:016x}", self.0)
    }
}
