//! The random numbers of the analysis: xoshiro256++ seeded through SplitMix64.
//!
//! The halves of the test for reproducibility are drawn from a seed, so an analysis is the
//! same on every platform and in every run.

/// A stream of xoshiro256++.
#[derive(Debug, Clone)]
pub struct Stream {
    state: [u64; 4],
}

impl Stream {
    /// The stream of a seed, its state filled by SplitMix64.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut z = seed;
        let mut next = || {
            z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            x ^ (x >> 31)
        };
        Self {
            state: [next(), next(), next(), next()],
        }
    }

    /// The next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        let s = &mut self.state;
        let result = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// A uniform integer below `n`, without bias (the multiplication of Lemire).
    ///
    /// # Panics
    ///
    /// If `n` is zero.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "a draw below zero");
        let mut m = u128::from(self.next_u64()) * u128::from(n);
        if (m as u64) < n {
            let threshold = n.wrapping_neg() % n;
            while (m as u64) < threshold {
                m = u128::from(self.next_u64()) * u128::from(n);
            }
        }
        (m >> 64) as u64
    }

    /// A uniform double of `[0, 1)`.
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// A standard normal double (Box-Muller).
    pub fn normal(&mut self) -> f64 {
        let u = 1.0 - self.uniform();
        let v = self.uniform();
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }

    /// A random subset of `k` of the indices below `n`, ascending (the first `k` of a
    /// shuffle of Fisher and Yates).
    ///
    /// # Panics
    ///
    /// If `k` exceeds `n`.
    pub fn subset(&mut self, n: usize, k: usize, scratch: &mut Vec<u32>) -> Vec<u32> {
        assert!(k <= n, "a subset larger than its set");
        scratch.clear();
        scratch.extend(0..n as u32);
        for i in 0..k {
            let j = i + self.below((n - i) as u64) as usize;
            scratch.swap(i, j);
        }
        // ascending: the marks of the drawn indices in the order of the indices, which
        // costs a pass over the set where a sort costs more
        let mut drawn = vec![false; n];
        for i in &scratch[..k] {
            drawn[*i as usize] = true;
        }
        let mut subset = vec![0; k + 1];
        let mut at = 0;
        for (i, drawn) in drawn.iter().enumerate() {
            // without a branch on the mark, which is a coin
            subset[at] = i as u32;
            at += usize::from(*drawn);
        }
        subset.truncate(k);
        subset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_gives_the_same_stream() {
        let (mut a, mut b) = (Stream::new(7), Stream::new(7));
        assert_eq!(a.next_u64(), b.next_u64());
        assert_ne!(Stream::new(8).next_u64(), Stream::new(7).next_u64());
    }

    #[test]
    fn a_subset_is_ascending_and_distinct() {
        let mut stream = Stream::new(1);
        let mut scratch = Vec::new();
        let subset = stream.subset(100, 50, &mut scratch);
        assert_eq!(subset.len(), 50);
        assert!(subset.windows(2).all(|w| w[0] < w[1]));
        assert!(subset.iter().all(|i| *i < 100));
        // every index is in a half about half of the time
        let mut counts = [0u32; 10];
        for _ in 0..2000 {
            for i in stream.subset(10, 5, &mut scratch) {
                counts[i as usize] += 1;
            }
        }
        assert!(counts.iter().all(|c| (900..1100).contains(c)), "{counts:?}");
    }
}
