//! The pebble over the creature's head.

use super::doing::Doing;
use super::{Attention, Creature};

/// What floats over its head, if anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overhead {
    Nothing,
    /// Something works for the user: three dots, the `dots`th one (1 to 3) swollen.
    Working {
        dots: u8,
    },
    /// Something waits for the user: `!`.
    Alert,
    /// Glowing from petting: hearts rising, at this frame.
    Hearts {
        frame: u8,
    },
    /// Dozing: z's rising, at this frame.
    Sleep {
        frame: u8,
    },
}

impl Overhead {
    /// The same pebble held still, for Reduce Motion: the first frame, all
    /// three dots.
    pub fn frozen(self) -> Overhead {
        match self {
            Overhead::Working { .. } => Overhead::Working { dots: 3 },
            Overhead::Hearts { .. } => Overhead::Hearts { frame: 0 },
            Overhead::Sleep { .. } => Overhead::Sleep { frame: 0 },
            still => still,
        }
    }
}

impl Creature {
    /// What floats over its head now: nothing while it is carried or
    /// hangs; `!` for the first moment of a chase or while something waits;
    /// dots while something works; hearts while it glows; z's while it dozes.
    pub fn overhead(&self, attention: Attention) -> Overhead {
        let rates = self.temperament.overhead_rates;
        let frame = |fps: f64| ((self.clock * fps).max(0.0) as u64 % 8) as u8;
        let startled = match self.doing {
            Doing::Hunt(hunt) => hunt.since < self.temperament.startle,
            Doing::Chase(chase) => chase.since < self.temperament.startle,
            Doing::Own(own) => own.startled(self.temperament.startle),
            _ => false,
        };
        match self.doing {
            Doing::Carried(_)
            | Doing::Hang(_)
            | Doing::Hide(_)
            | Doing::Backstage(_)
            | Doing::Entrance(_) => Overhead::Nothing,
            _ if startled || attention.waiting => Overhead::Alert,
            _ if attention.working => Overhead::Working {
                dots: ((self.clock * rates.dots).max(0.0) as u64 % 3 + 1) as u8,
            },
            _ if self.fondness.glowing() && self.body.grounded() => Overhead::Hearts {
                frame: frame(rates.hearts),
            },
            Doing::Doze(_) => Overhead::Sleep {
                frame: frame(rates.sleep),
            },
            _ => Overhead::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Overhead;

    #[test]
    fn a_frozen_pebble_stops_on_one_picture() {
        assert_eq!(
            Overhead::Working { dots: 1 }.frozen(),
            Overhead::Working { dots: 3 }
        );
        assert_eq!(
            Overhead::Hearts { frame: 5 }.frozen(),
            Overhead::Hearts { frame: 0 }
        );
        assert_eq!(
            Overhead::Sleep { frame: 2 }.frozen(),
            Overhead::Sleep { frame: 0 }
        );
        assert_eq!(Overhead::Alert.frozen(), Overhead::Alert);
        assert_eq!(Overhead::Nothing.frozen(), Overhead::Nothing);
    }
}
