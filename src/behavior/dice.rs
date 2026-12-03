//! Seeded chance, so a run can be replayed: a splitmix64 stream.

/// The creature's dice. The same seed gives the same throws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dice(u64);

/// The stream's increment (the golden ratio's fraction, in 64 bits).
const STEP: u64 = 0x9e37_79b9_7f4a_7c15;
/// splitmix64's two mixing multipliers.
const MIX: [u64; 2] = [0xbf58_476d_1ce4_e5b9, 0x94d0_49bb_1331_11eb];

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed)
    }

    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(STEP);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(MIX[0]);
        z = (z ^ (z >> 27)).wrapping_mul(MIX[1]);
        z ^ (z >> 31)
    }

    /// In 0 .. 1.
    pub fn unit(&mut self) -> f64 {
        // The top 53 bits: every value a double holds evenly.
        (self.roll() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// In `lo .. hi`.
    pub fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// In the range `(lo, hi)`.
    pub(crate) fn within(&mut self, range: (f64, f64)) -> f64 {
        self.between(range.0, range.1)
    }

    /// True with probability `p`.
    pub fn odds(&mut self, p: f64) -> bool {
        self.unit() < p
    }

    /// One of `weighted`, by weight; `None` when nothing weighs.
    pub fn pick<'a, T>(&mut self, weighted: &'a [(T, f64)]) -> Option<&'a T> {
        let total: f64 = weighted.iter().map(|(_, w)| w.max(0.0)).sum();
        if total <= 0.0 || !total.is_finite() {
            return None;
        }
        let mut left = self.unit() * total;
        let mut last = None;
        for (item, weight) in weighted {
            if *weight <= 0.0 {
                continue;
            }
            last = Some(item);
            if left < *weight {
                return Some(item);
            }
            left -= weight;
        }
        // Rounding left a hair over: the last that weighs.
        last
    }
}

#[cfg(test)]
mod tests {
    use super::Dice;

    #[test]
    fn the_same_seed_throws_the_same() {
        let (mut a, mut b) = (Dice::new(42), Dice::new(42));
        for _ in 0..50 {
            assert_eq!(a.unit().to_bits(), b.unit().to_bits());
        }
        assert_ne!(Dice::new(1).unit(), Dice::new(2).unit());
    }

    #[test]
    fn throws_stay_in_their_range() {
        let mut dice = Dice::new(7);
        for _ in 0..1000 {
            let u = dice.unit();
            assert!((0.0..1.0).contains(&u));
            let b = dice.between(2.0, 3.0);
            assert!((2.0..3.0).contains(&b));
        }
    }

    #[test]
    fn picks_follow_the_weights_and_skip_the_weightless() {
        let mut dice = Dice::new(3);
        let options = [('a', 3.0), ('b', 1.0), ('c', 0.0)];
        let mut count = [0usize; 3];
        for _ in 0..4000 {
            match dice.pick(&options) {
                Some('a') => count[0] += 1,
                Some('b') => count[1] += 1,
                _ => count[2] += 1,
            }
        }
        assert_eq!(count[2], 0);
        assert!((2800..3200).contains(&count[0]), "{count:?}");
        assert_eq!(dice.pick::<char>(&[]), None);
        assert_eq!(dice.pick(&[('x', 0.0)]), None);
        let even = (0..1000).filter(|_| dice.odds(0.5)).count();
        assert!((430..570).contains(&even), "{even}");
    }
}
