//! Small deterministic, portable PRNG (SplitMix64).
//! The world must be identical on every platform and server, so no
//! implementation-dependent RNG is used.

#[derive(Clone, Debug)]
pub struct Rng(u64);

pub const fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Combines several values into one seed.
pub fn hash_seed(parts: &[u64]) -> u64 {
    parts.iter().fold(0x5EED_u64, |acc, p| mix64(acc ^ mix64(*p)))
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(mix64(seed))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix64(self.0)
    }

    /// Uniform float in [0, 1).
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.f32()
    }

    /// Uniform integer in [min, max] (inclusive).
    pub fn range_u32(&mut self, min: u32, max: u32) -> u32 {
        min + (self.next_u64() % (max - min + 1) as u64) as u32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }
}
