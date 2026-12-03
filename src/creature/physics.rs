//! Physics the behaviour and the motion engine share, in meters and seconds.
//! Multiply by the footprint's points per meter (times the size) for points.

/// Pull of gravity on the creature, m/s^2.
pub const GRAVITY: f64 = 16.5;
/// Speed of the slow float at the top of a hoop leap, m/s (Adrien's 120 pt/s at 150 pt/m).
pub const HOOP_HANG_SPEED: f64 = 0.8;
/// Share of gravity during that float (Adrien's factor, unchanged).
pub const HOOP_HANG_GRAVITY: f64 = 0.45;
