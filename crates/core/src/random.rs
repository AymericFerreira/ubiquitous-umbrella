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

    /// Returns other numbers of the same stream, far after the ones that all
    /// the points use. Each place in the stream has its own detour.
    ///
    /// A point that needs more numbers than usual takes them from here. Then
    /// the next points keep their places.
    pub(crate) fn detour(&self) -> Self {
        self.detour_before(0)
    }

    /// Returns the detour of an earlier place: the one before the last `count`
    /// numbers.
    pub(crate) fn detour_before(&self, count: usize) -> Self {
        // A stream has 2^64 blocks of 16 words. A block of points uses far
        // fewer than 2^32 of them. So detour n starts at block n * 2^32, and
        // the next detour is too far to be reached.
        let used = self.0.get_word_pos() / 2 - count as u128;
        let mut rng = self.0.clone();
        rng.set_word_pos(used << 36);
        Self(rng)
    }

    /// Returns 64 random bits.
    pub(crate) fn bits(&mut self) -> u64 {
        self.0.next_u64()
    }

    /// Returns a number from 0 (included) to 1 (excluded).
    #[inline]
    pub fn unit(&mut self) -> f64 {
        to_unit(self.0.next_u64())
    }

    /// Returns the next `N` numbers.
    #[inline]
    pub(crate) fn units<const N: usize>(&mut self) -> [f64; N] {
        std::array::from_fn(|_| self.unit())
    }

    /// Fills `out` with the next numbers. This is faster than one by one.
    pub(crate) fn fill(&mut self, out: &mut [f64]) {
        let mut bytes = [0; 8 * 64];
        for out in out.chunks_mut(64) {
            let bytes = &mut bytes[..8 * out.len()];
            self.0.fill_bytes(bytes);
            for (number, bits) in out.iter_mut().zip(bytes.as_chunks().0) {
                *number = to_unit(u64::from_le_bytes(*bits));
            }
        }
    }

    /// Returns a number from `low` to `high`.
    #[inline]
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }
}

/// Turns 64 random bits into a number from 0 (included) to 1 (excluded).
#[inline]
fn to_unit(bits: u64) -> f64 {
    // An f64 holds 53 exact bits, so keep the top 53 of the 64.
    const SCALE: f64 = 1.0 / (1u64 << 53) as f64;
    (bits >> 11) as f64 * SCALE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detours_have_their_own_numbers() {
        let mut random = Uniform::new(1, 5);
        let mut seen = Vec::new();
        for _ in 0..100 {
            let mut detour = random.detour();
            // The first number of a stream is at the place of detour 0.
            if !seen.is_empty() {
                seen.extend((0..100).map(|_| detour.unit()));
            }
            seen.push(random.unit());
        }
        let mut straight = Uniform::new(1, 5);
        assert!(seen.iter().step_by(101).all(|u| *u == straight.unit()));
        seen.sort_by(f64::total_cmp);
        assert!(seen.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn filling_is_the_same_as_one_by_one() {
        let [mut one, mut many] = [(); 2].map(|()| Uniform::new(1, 5));
        for count in [1, 3, 0, 64, 65, 31, 500] {
            let mut numbers = vec![0.0; count];
            many.fill(&mut numbers);
            assert!(numbers.iter().all(|u| *u == one.unit()));
            assert_eq!(many.detour().unit(), one.detour().unit());
        }
    }

    #[test]
    fn earlier_places_have_the_same_detour() {
        let mut random = Uniform::new(1, 5);
        random.fill(&mut [0.0; 61]);
        let mut expected = random.detour();
        random.fill(&mut [0.0; 99]);
        let mut found = random.detour_before(99);
        assert_eq!(found.units::<9>(), expected.units::<9>());
    }
}
