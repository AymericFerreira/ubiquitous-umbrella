use rand_chacha::{
    rand_core::{Rng, SeedableRng},
    ChaCha8Rng,
};

/// A source of uniform random numbers.
///
/// The generator behind it is private, so shapes do not depend on it.
pub struct Uniform(ChaCha8Rng);

impl Uniform {
    /// Each stream of a seed gives its own independent sequence.
    pub(crate) fn new(seed: u64, stream: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        rng.set_stream(stream);
        Self(rng)
    }

    /// Returns a number from 0 (included) to 1 (excluded).
    #[inline]
    pub fn unit(&mut self) -> f64 {
        // An f64 holds 53 exact bits, so keep the top 53 of the 64.
        const SCALE: f64 = 1.0 / (1u64 << 53) as f64;
        (self.0.next_u64() >> 11) as f64 * SCALE
    }

    /// Returns a number from `low` to `high`.
    #[inline]
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }
}
