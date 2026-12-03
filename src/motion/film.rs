//! M: the soap film in the hole. The clips say how much of the hole it
//! covers and in which mode; this adds the bulge spring (2.2 Hz, damping
//! 0.25: it lags the most and jiggles last), the idle fidget (a film forms,
//! wobbles and pops), the flash tint, and the pop: a film never fades, it
//! pops, over about 4 frames, with droplets.

use glam::{Vec2, Vec3};

use crate::creature::face::FilmMode;
use crate::creature::frame::{FilmPop, FilmState};

use super::rng::Rng;
use super::spring::Spring;

/// Seconds a pop shows (the renderer's dissolve runs on its age).
pub const POP_SECONDS: f32 = 0.14;
/// How long the film it keeps taut takes to form, seconds.
const TAUT_SECONDS: f32 = 0.35;
/// A film this big pops rather than shrinks away.
const POPS_ABOVE: f32 = 0.3;
/// The flash tint, seconds: up, held, fading.
const FLASH_RISE: f32 = 4.0 / 30.0;
const FLASH_HOLD: f32 = 10.0 / 30.0;
const FLASH_FADE: f32 = 15.0 / 30.0;
const FLASH_SECONDS: f32 = FLASH_RISE + FLASH_HOLD + FLASH_FADE;

/// What the film layer reads each frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct FilmInput {
    /// The clips' coverage, bulge and mode (decoded from `ctrl_film`).
    pub coverage: f32,
    pub bulge: f32,
    pub mode: FilmMode,
    /// How much the M layer is on (0: the film is the clip's alone).
    pub weight: f32,
    /// A push on the film: the body's squash speed, an impact.
    pub push: f32,
    /// A clip event said "pop" this frame.
    pub pop_now: bool,
    /// A clip event said "flash" this frame, in this colour.
    pub flash_now: Option<Vec3>,
    /// It expects something through its window: a film is kept taut on it,
    /// which pops once it no longer does.
    pub taut: bool,
    pub damp: f32,
}

/// The film's own state, and the events of this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FilmOutput {
    pub state: FilmState,
    /// It popped this frame (the animator spawns the droplets).
    pub popped: bool,
}

pub struct Film {
    bulge: Spring<f32>,
    shown: f32,
    pop: Option<(Vec2, f32, f32)>,
    flash: Option<(Vec3, f32)>,
    fidget: Option<f32>,
    fidget_length: f32,
    /// How far the film it keeps taut has formed, 0 .. 1.
    taut: f32,
}

impl Film {
    pub fn new() -> Self {
        Self {
            bulge: Spring::new(0.0, 2.2, 0.25),
            shown: 0.0,
            pop: None,
            flash: None,
            fidget: None,
            fidget_length: 2.0,
            taut: 0.0,
        }
    }

    /// Starts the idle fidget: a film forms, wobbles, pops.
    pub fn fidget(&mut self, rng: &mut Rng) {
        if self.fidget.is_none() && self.pop.is_none() {
            self.fidget = Some(0.0);
            self.fidget_length = rng.range(1.6, 2.6);
        }
    }

    /// Kicks the bulge (a knock on the glass, a landing).
    pub fn kick(&mut self, speed: f32) {
        self.bulge.kick(speed);
    }

    fn fidget_coverage(&mut self, dt: f32) -> f32 {
        let Some(t) = &mut self.fidget else {
            return 0.0;
        };
        *t += dt;
        let t = *t;
        let form = 0.7;
        let coverage = if t < form {
            let x = t / form;
            0.9 * x * x * (3.0 - 2.0 * x)
        } else if t < self.fidget_length {
            0.9
        } else {
            self.fidget = None;
            0.0
        };
        if (form..form + dt.max(1e-3)).contains(&t) {
            // Just formed: it wobbles.
            self.bulge.kick(-2.0);
        }
        coverage
    }

    pub fn update(&mut self, input: &FilmInput, dt: f32, rng: &mut Rng) -> FilmOutput {
        let fidget = self.fidget_coverage(dt);
        if input.taut {
            if self.taut == 0.0 {
                // It tightens with a quiver.
                self.bulge.kick(-1.6);
            }
            self.taut = (self.taut + dt / TAUT_SECONDS).min(1.0);
        } else {
            self.taut = 0.0;
        }
        let taut = 0.9 * self.taut * self.taut * (3.0 - 2.0 * self.taut);
        let target = input
            .coverage
            .max(fidget * input.weight.max(0.5))
            .max(taut)
            .clamp(0.0, 1.0);
        let mut popped = false;
        if let Some((_, age, _)) = &mut self.pop {
            *age += dt;
            if *age >= POP_SECONDS {
                self.pop = None;
                self.shown = target;
            }
        }
        let wants_pop = input.pop_now || (target < self.shown - 0.05 && self.shown >= POPS_ABOVE);
        if self.pop.is_none() {
            if wants_pop && self.shown >= 0.15 {
                let angle = rng.range(0.0, std::f32::consts::TAU);
                let r = rng.range(0.15, 0.4);
                let origin = Vec2::new(0.5 + r * angle.cos(), 0.5 + r * angle.sin());
                self.pop = Some((origin, 0.0, self.shown));
                self.fidget = None;
                popped = true;
            } else {
                self.shown = target;
            }
        }
        if let Some(color) = input.flash_now {
            self.flash = Some((color, 0.0));
        }
        if let Some((_, age)) = &mut self.flash {
            *age += dt;
            if *age > FLASH_SECONDS {
                self.flash = None;
            }
        }
        let push = input.push * input.weight;
        self.bulge.kick(push);
        self.bulge.follow(
            self.bulge.value,
            input.bulge,
            0.0,
            input.damp.max(1.0),
            dt,
            1.0 / 240.0,
        );
        let (coverage, pop) = match self.pop {
            Some((origin, age, coverage)) => (coverage, Some(FilmPop { origin, age })),
            None => (self.shown, None),
        };
        let mut mode = input.mode;
        let flash = match (self.flash, mode) {
            (Some((color, age)), _) => {
                mode = FilmMode::Flash;
                // Up in 4 frames, held 10, gone over 15: long enough to
                // read the berry's colour; it fades to the film's white,
                // never to a dark film.
                let rise = (age / FLASH_RISE).clamp(0.0, 1.0);
                let fade = 1.0 - ((age - FLASH_RISE - FLASH_HOLD) / FLASH_FADE).clamp(0.0, 1.0);
                Some(Vec3::ONE.lerp(color, rise.min(fade)))
            }
            (None, FilmMode::Flash) => Some(Vec3::ONE),
            _ => None,
        };
        FilmOutput {
            state: FilmState {
                coverage,
                bulge: self.bulge.value.clamp(-1.0, 1.0),
                mode,
                pop,
                flash,
            },
            popped,
        }
    }
}

impl Default for Film {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(coverage: f32) -> FilmInput {
        FilmInput {
            coverage,
            weight: 1.0,
            damp: 1.0,
            ..FilmInput::default()
        }
    }

    #[test]
    fn a_film_that_goes_away_pops() {
        let mut film = Film::new();
        let mut rng = Rng::new(2);
        for _ in 0..10 {
            film.update(&input(0.8), 1.0 / 30.0, &mut rng);
        }
        let out = film.update(&input(0.0), 1.0 / 30.0, &mut rng);
        assert!(out.popped);
        assert_eq!(out.state.coverage, 0.8, "it holds while it pops");
        let mut out = out;
        for _ in 0..10 {
            out = film.update(&input(0.0), 1.0 / 30.0, &mut rng);
        }
        assert_eq!(out.state.coverage, 0.0);
        assert!(out.state.pop.is_none());
    }

    #[test]
    fn a_small_film_just_shrinks() {
        let mut film = Film::new();
        let mut rng = Rng::new(2);
        film.update(&input(0.1), 1.0 / 30.0, &mut rng);
        let out = film.update(&input(0.0), 1.0 / 30.0, &mut rng);
        assert!(!out.popped);
    }

    #[test]
    fn the_fidget_forms_a_film_then_pops_it() {
        let mut film = Film::new();
        let mut rng = Rng::new(5);
        film.fidget(&mut rng);
        let (mut peak, mut popped) = (0.0f32, false);
        for _ in 0..120 {
            let out = film.update(&input(0.0), 1.0 / 30.0, &mut rng);
            peak = peak.max(out.state.coverage);
            popped |= out.popped;
        }
        assert!(peak > 0.8 && popped);
    }

    #[test]
    fn a_flash_tints_then_fades() {
        let mut film = Film::new();
        let mut rng = Rng::new(5);
        let out = film.update(
            &FilmInput {
                flash_now: Some(Vec3::new(1.0, 0.1, 0.3)),
                ..input(0.6)
            },
            1.0 / 30.0,
            &mut rng,
        );
        assert_eq!(out.state.mode, FilmMode::Flash);
        assert!(out.state.flash.is_some());
        let mut out = out;
        for _ in 0..40 {
            out = film.update(&input(0.6), 1.0 / 30.0, &mut rng);
        }
        assert!(out.state.flash.is_none());
    }
}
