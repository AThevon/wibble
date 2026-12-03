//! Talking: the reply's characters become a backlog of syllables (one per
//! 4 to 5 characters) played 6 to 8 a second, each an open-close of the
//! mouth with a shape of its own, and a bob of the antenna (contract 5).
//! A reply arrives in whole blocks, so the backlog is capped: it chatters
//! for a few seconds per block, it does not read the reply aloud.

use crate::creature::face::MouthShape;

use super::rng::Rng;

const CHARS_PER_SYLLABLE: f32 = 4.5;
/// At most this many seconds of syllables wait.
const MAX_BACKLOG_SECONDS: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Syllable {
    length: f32,
    open: f32,
    shape: MouthShape,
    age: f32,
}

/// The mouth this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouth {
    /// 0 .. 1; zero when silent.
    pub open: f32,
    pub shape: MouthShape,
    /// A syllable started this frame (the antenna bobs).
    pub started: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Talk {
    backlog: f32,
    syllable: Option<Syllable>,
    rate: f32,
}

impl Talk {
    /// `chars` arrived this tick (`None`: no reply streaming).
    pub fn update(&mut self, chars: Option<u32>, dt: f32, rng: &mut Rng) -> Mouth {
        match chars {
            Some(chars) => {
                if self.rate <= 0.0 {
                    self.rate = rng.range(6.0, 8.0);
                }
                self.backlog += chars as f32 / CHARS_PER_SYLLABLE;
                self.backlog = self.backlog.min(MAX_BACKLOG_SECONDS * self.rate);
            }
            None => {
                self.backlog = 0.0;
                self.rate = 0.0;
            }
        }
        let mut started = false;
        if let Some(s) = &mut self.syllable {
            s.age += dt;
            if s.age >= s.length {
                self.syllable = None;
            }
        }
        if self.syllable.is_none() && self.backlog >= 1.0 {
            self.backlog -= 1.0;
            let pick = rng.next();
            let shape = if pick < 0.45 {
                MouthShape::OpenSmile
            } else if pick < 0.8 {
                MouthShape::O
            } else {
                MouthShape::Smile
            };
            // A short pause now and then, as between words.
            let pause = if rng.chance(0.18) { 1.6 } else { 1.0 };
            self.syllable = Some(Syllable {
                length: pause / self.rate.max(1.0),
                open: rng.range(0.45, 0.95),
                shape,
                age: 0.0,
            });
            started = true;
        }
        match self.syllable {
            Some(s) => {
                // Open fast, close softer, inside the syllable's first 80%.
                let p = (s.age / (s.length * 0.8)).clamp(0.0, 1.0);
                let curve = (std::f32::consts::PI * p.powf(0.7)).sin().max(0.0);
                Mouth {
                    open: s.open * curve,
                    shape: s.shape,
                    started,
                }
            }
            None => Mouth::default(),
        }
    }

    #[cfg(test)]
    pub fn is_talking(&self) -> bool {
        self.syllable.is_some() || self.backlog >= 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_of_text_becomes_a_few_seconds_of_syllables() {
        let mut talk = Talk::default();
        let mut rng = Rng::new(9);
        let dt = 1.0 / 30.0;
        let mut syllables = 0;
        let mut open = 0.0f32;
        let mut mouth = talk.update(Some(45), dt, &mut rng);
        for _ in 0..90 {
            syllables += mouth.started as u32;
            open = open.max(mouth.open);
            mouth = talk.update(Some(0), dt, &mut rng);
        }
        assert!((9..=11).contains(&syllables), "{syllables}");
        assert!(open > 0.4);
        assert!(!talk.is_talking());
        // A huge block is capped.
        talk.update(Some(5000), dt, &mut rng);
        let mut frames = 0;
        while talk.is_talking() && frames < 1000 {
            talk.update(Some(0), dt, &mut rng);
            frames += 1;
        }
        assert!(frames < 30 * 9, "{frames}");
    }

    #[test]
    fn it_stops_when_the_reply_ends() {
        let mut talk = Talk::default();
        let mut rng = Rng::new(9);
        talk.update(Some(400), 1.0 / 30.0, &mut rng);
        talk.update(None, 1.0 / 30.0, &mut rng);
        let mut mouth = Mouth::default();
        for _ in 0..10 {
            mouth = talk.update(None, 1.0 / 30.0, &mut rng);
        }
        assert_eq!(mouth.open, 0.0);
    }
}
