//! A small deterministic generator: the same scenes give the same frames.

/// xorshift64*.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }

    /// Uniform in 0 .. 1.
    pub fn next(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.next() < p
    }

    /// Stirs in `value` (the scene's tick), so a replayed scene draws alike.
    pub fn mix(&mut self, value: u64) {
        self.0 ^= value.wrapping_mul(0xD6E8_FEB8_6659_FD93);
        if self.0 == 0 {
            self.0 = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_stay_in_range_and_repeat() {
        let (mut a, mut b) = (Rng::new(3), Rng::new(3));
        for _ in 0..1000 {
            let x = a.next();
            assert!((0.0..1.0).contains(&x));
            assert_eq!(x, b.next());
            let r = a.range(2.0, 4.0);
            b.range(2.0, 4.0);
            assert!((2.0..=4.0).contains(&r));
        }
    }
}
