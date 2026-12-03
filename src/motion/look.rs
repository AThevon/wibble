//! L: where it looks. Eyes lead (saccades of about 60 ms), the crown
//! follows 0.15 s behind (up to 12 degrees of yaw and 8 of pitch), the body
//! last (up to 10 degrees); the pupils stay within 0.6 of the lens and the
//! eyes cross when the pointer comes within 0.15 m of the face (docs/creature.md).
//! Blinks every 2 to 6 seconds, 4 to 5 frames long, one in five doubled.

use glam::{Vec2, Vec3};

use super::rng::Rng;
use super::spring::Spring;

/// The middle of the eyes, creature space (rest).
pub const EYES: Vec3 = Vec3::new(0.0, 0.600, 0.17);
const GAZE_LIMIT: f32 = 0.6;
const CROWN_YAW: f32 = 12.0 * std::f32::consts::PI / 180.0;
const CROWN_PITCH: f32 = 8.0 * std::f32::consts::PI / 180.0;
const BODY_YAW: f32 = 10.0 * std::f32::consts::PI / 180.0;
const CROSS_DISTANCE: f32 = 0.15;

/// What the look layer reads each frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct LookInput {
    /// The pointer in creature space (meters, on the screen's plane).
    pub pointer: Option<Vec3>,
    /// The pointer's speed, m/s.
    pub pointer_speed: f32,
    /// Pointer moves under this speed are ignored (focus mode: 200 pt/s).
    pub min_speed: f32,
    /// Gaze follows slowly (a call).
    pub slow: bool,
    /// Lids heavy, blinks slowed twice (drowsy).
    pub drowsy: bool,
    /// Something it should look at instead of the pointer (creature space).
    pub focus: Option<Vec3>,
    /// No blink starts (its "coucou" back from hiding, eyes on you): one
    /// under way finishes, the next comes a little after.
    pub hold_blink: bool,
}

/// What the look layer gives the pose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LookOutput {
    /// Pupils, -0.6 .. 0.6 each.
    pub gaze: Vec2,
    /// Crown yaw and pitch (radians, pitch up positive).
    pub crown: Vec2,
    pub body_yaw: f32,
    /// Each eye turned inward, radians.
    pub cross: f32,
    /// The upper lid closed this much by a blink, 0 .. 1.
    pub blink: f32,
}

/// How long after a hold the next blink waits, at least.
const HELD_BLINK: f32 = 0.6;

pub struct Look {
    gaze: Spring<Vec2>,
    crown: Spring<Vec2>,
    body: Spring<f32>,
    cross: Spring<f32>,
    fixation: Vec2,
    micro: Vec2,
    next_saccade: f32,
    next_micro: f32,
    interest: f32,
    /// Seconds into a blink, if blinking, and whether another follows.
    blink: Option<(f32, f32, bool)>,
    next_blink: f32,
}

impl Look {
    pub fn new() -> Self {
        Self {
            gaze: Spring::new(Vec2::ZERO, 14.0, 1.0),
            crown: Spring::new(Vec2::ZERO, 3.0, 0.9),
            body: Spring::new(0.0, 1.2, 1.0),
            cross: Spring::new(0.0, 6.0, 1.0),
            fixation: Vec2::ZERO,
            micro: Vec2::ZERO,
            next_saccade: 1.0,
            next_micro: 0.4,
            interest: 0.0,
            blink: None,
            next_blink: 2.5,
        }
    }

    /// Direction angles (yaw toward +X, pitch up) from the eyes to `p`.
    fn angles(p: Vec3) -> Vec2 {
        let d = p - EYES;
        let depth = d.z.max(0.12);
        Vec2::new(d.x.atan2(depth), d.y.atan2(depth))
    }

    pub fn update(&mut self, input: &LookInput, dt: f32, rng: &mut Rng) -> LookOutput {
        let moving = input.pointer.is_some() && input.pointer_speed > input.min_speed.max(0.08);
        if moving {
            self.interest = 2.5;
        } else {
            self.interest = (self.interest - dt).max(0.0);
        }
        // A pointer near the face holds the eyes too.
        let near = input
            .pointer
            .is_some_and(|p| (p - EYES).length() < 0.9 && input.min_speed <= 0.2);
        let target_point = input.focus.or(if self.interest > 0.0 || near {
            input.pointer
        } else {
            None
        });
        self.next_saccade -= dt;
        self.next_micro -= dt;
        let mut jump = 0.0;
        match target_point {
            Some(p) => {
                let a = Self::angles(p);
                if (a - self.fixation).length() > 0.02 {
                    jump = (a - self.fixation).length();
                }
                self.fixation = a;
                if self.next_micro <= 0.0 {
                    // Fixational micro-saccades: the eyes never lock dead.
                    self.micro = Vec2::new(rng.range(-0.035, 0.035), rng.range(-0.025, 0.025));
                    self.next_micro = rng.range(0.35, 0.9);
                }
            }
            None if self.next_saccade <= 0.0 => {
                let old = self.fixation;
                self.fixation = if rng.chance(0.4) {
                    // Back to the user.
                    Vec2::new(rng.range(-0.05, 0.05), rng.range(-0.04, 0.06))
                } else {
                    Vec2::new(rng.range(-0.45, 0.45), rng.range(-0.18, 0.3))
                };
                jump = (self.fixation - old).length();
                self.micro = Vec2::ZERO;
                self.next_saccade = rng.range(1.5, 4.0);
            }
            None => {}
        }
        let aim = self.fixation + self.micro;
        let gaze_target = (aim / 0.9).clamp(Vec2::splat(-GAZE_LIMIT), Vec2::splat(GAZE_LIMIT));
        self.gaze.follow(
            self.gaze.value,
            gaze_target,
            Vec2::ZERO,
            1.0,
            dt,
            1.0 / 240.0,
        );
        let crown_target = Vec2::new(
            (self.fixation.x * 0.4).clamp(-CROWN_YAW, CROWN_YAW),
            (self.fixation.y * 0.35).clamp(-CROWN_PITCH, CROWN_PITCH),
        );
        self.crown.hz = if input.slow { 0.8 } else { 3.0 };
        self.crown.follow(
            self.crown.value,
            crown_target,
            Vec2::ZERO,
            1.0,
            dt,
            1.0 / 240.0,
        );
        let body_target = (self.fixation.x * 0.22).clamp(-BODY_YAW, BODY_YAW);
        self.body.hz = if input.slow { 0.4 } else { 1.2 };
        self.body
            .follow(self.body.value, body_target, 0.0, 1.0, dt, 1.0 / 240.0);
        let cross_target = target_point
            .map(|p| {
                let d = (p - EYES).length();
                (1.0 - d / CROSS_DISTANCE).clamp(0.0, 1.0) * 0.14
            })
            .unwrap_or(0.0);
        self.cross
            .follow(self.cross.value, cross_target, 0.0, 1.0, dt, 1.0 / 240.0);
        if jump > 0.5 && self.blink.is_none() && !input.hold_blink && rng.chance(0.3) {
            // A big glance often comes with a blink.
            self.next_blink = 0.0;
        }
        if input.hold_blink {
            self.next_blink = self.next_blink.max(HELD_BLINK);
        }
        let blink = self.blink(input.drowsy, dt, rng);
        LookOutput {
            gaze: self
                .gaze
                .value
                .clamp(Vec2::splat(-GAZE_LIMIT), Vec2::splat(GAZE_LIMIT)),
            crown: self.crown.value,
            body_yaw: self.body.value,
            cross: self.cross.value,
            blink,
        }
    }

    fn blink(&mut self, drowsy: bool, dt: f32, rng: &mut Rng) -> f32 {
        self.next_blink -= dt;
        if self.blink.is_none() && self.next_blink <= 0.0 {
            let length = rng.range(4.0, 5.0) / 30.0 * if drowsy { 1.6 } else { 1.0 };
            self.blink = Some((0.0, length, rng.chance(0.2)));
            let slow = if drowsy { 2.0 } else { 1.0 };
            self.next_blink = rng.range(2.0, 6.0) * slow;
        }
        let Some((t, length, double)) = &mut self.blink else {
            return 0.0;
        };
        *t += dt;
        let p = *t / *length;
        if p >= 1.0 {
            let again = *double;
            self.blink = None;
            if again {
                self.blink = Some((-0.06, rng.range(4.0, 5.0) / 30.0, false));
            }
            return 0.0;
        }
        if p < 0.0 {
            return 0.0;
        }
        // Quick to close (40%), slower to open.
        if p < 0.4 {
            let x = p / 0.4;
            x * x * (3.0 - 2.0 * x)
        } else {
            let x = 1.0 - (p - 0.4) / 0.6;
            x * x * (3.0 - 2.0 * x)
        }
    }
}

impl Default for Look {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(look: &mut Look, input: LookInput, seconds: f32, dt: f32) -> (LookOutput, f32) {
        let mut rng = Rng::new(1);
        let mut out = LookOutput::default();
        let mut blinks = 0.0f32;
        for _ in 0..(seconds / dt) as usize {
            out = look.update(&input, dt, &mut rng);
            blinks = blinks.max(out.blink);
        }
        (out, blinks)
    }

    #[test]
    fn the_eyes_follow_a_moving_pointer_within_the_lens() {
        let mut look = Look::new();
        let input = LookInput {
            pointer: Some(Vec3::new(3.0, 0.6, 0.45)),
            pointer_speed: 1.0,
            ..LookInput::default()
        };
        let (out, _) = run(&mut look, input, 1.0, 1.0 / 30.0);
        assert!((out.gaze.x - GAZE_LIMIT).abs() < 0.05, "{:?}", out.gaze);
        assert!(out.crown.x > 0.0 && out.crown.x <= CROWN_YAW + 1e-4);
        assert!(out.body_yaw > 0.0 && out.body_yaw <= BODY_YAW + 1e-4);
    }

    #[test]
    fn the_eyes_cross_on_a_pointer_at_the_face() {
        let mut look = Look::new();
        let input = LookInput {
            pointer: Some(EYES + Vec3::new(0.0, 0.0, 0.05)),
            pointer_speed: 1.0,
            ..LookInput::default()
        };
        let (out, _) = run(&mut look, input, 1.0, 1.0 / 60.0);
        assert!(out.cross > 0.05, "{}", out.cross);
    }

    #[test]
    fn a_held_blink_never_starts_even_on_a_big_glance() {
        let mut look = Look::new();
        let mut rng = Rng::new(7);
        let held = LookInput {
            hold_blink: true,
            ..LookInput::default()
        };
        let mut blinks = 0.0f32;
        for i in 0..600 {
            // A glance from side to side every half second.
            let x = if (i / 15) % 2 == 0 { 3.0 } else { -3.0 };
            let input = LookInput {
                focus: Some(Vec3::new(x, 0.6, 0.45)),
                ..held
            };
            blinks = blinks.max(look.update(&input, 1.0 / 30.0, &mut rng).blink);
        }
        assert_eq!(blinks, 0.0);
    }

    #[test]
    fn it_blinks_now_and_then_at_any_frame_rate() {
        for dt in [1.0 / 120.0, 1.0 / 30.0] {
            let mut look = Look::new();
            let (_, blink) = run(&mut look, LookInput::default(), 12.0, dt);
            assert!(blink > 0.5, "dt {dt}: {blink}");
        }
    }
}
