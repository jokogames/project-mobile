//! Code shared by server and client: network protocol, identities, deterministic
//! world generation and spawn placement rules.
//!
//! Anything that must produce the same result on both sides (or on two different
//! servers, with world federation in mind) lives here.

pub mod ids;
pub mod protocol;
pub mod rng;
pub mod spawn;
pub mod sync;
pub mod worldgen;

/// 2D position on the world plane (x, z when rendered). A plain array on purpose,
/// so the protocol is not tied to a `glam` version.
pub type Pos = [f32; 2];

pub fn dist2(a: Pos, b: Pos) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}
