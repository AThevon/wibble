//! What a reading of the startup disk says: pure, tested without a Mac.

/// The startup disk's room, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Space {
    /// What can still be used, counting what macOS would clear for it
    /// (as the Finder shows it).
    pub(crate) free: u64,
    pub(crate) total: u64,
}

impl Space {
    /// The free share, 0 to 100.
    pub(crate) fn percent_free(self) -> f64 {
        if self.total == 0 {
            return 100.0;
        }
        (self.free.min(self.total) as f64 / self.total as f64) * 100.0
    }
}

/// How the disk is doing, in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Room {
    Plenty,
    Filling,
    AlmostFull,
}

/// The room left for a warning under `warn` percent free: almost full
/// under it, filling up under twice as much (at most 10 points more).
pub(crate) fn room(space: Space, warn: u32) -> Room {
    let free = space.percent_free();
    let warn = f64::from(warn);
    if free < warn {
        Room::AlmostFull
    } else if free < warn + warn.min(10.0) {
        Room::Filling
    } else {
        Room::Plenty
    }
}

/// Once warned, the warning is ready again only above `warn` plus this
/// many points, so a disk that hovers at the line is not warned again and
/// again.
pub(crate) const REARM_POINTS: f64 = 2.0;

/// Whether the warning may play again for `space`.
pub(crate) fn rearms(space: Space, warn: u32) -> bool {
    space.percent_free() >= f64::from(warn) + REARM_POINTS
}

/// A size's unit, as people write it (powers of 1000, as the Finder).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Mb,
    Gb,
    Tb,
}

/// `bytes` as a figure and its unit: "212" GB, "4.2" GB, "1.8" TB, "640"
/// MB; with `comma`, a decimal comma.
pub(crate) fn size(bytes: u64, comma: bool) -> (String, Unit) {
    let b = bytes as f64;
    let (value, unit) = if b < 1e9 {
        (b / 1e6, Unit::Mb)
    } else if b < 1e12 {
        (b / 1e9, Unit::Gb)
    } else {
        (b / 1e12, Unit::Tb)
    };
    (figure(value, unit != Unit::Mb, comma), unit)
}

/// A figure with one decimal under 10 (when `decimals` and it is not
/// round), else whole.
fn figure(value: f64, decimals: bool, comma: bool) -> String {
    let tenths = (value * 10.0).round() / 10.0;
    let text = if decimals && tenths < 10.0 && tenths.fract() != 0.0 {
        format!("{tenths:.1}")
    } else {
        format!("{}", value.round() as u64)
    };
    if comma { text.replace('.', ",") } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1_000_000_000;

    fn space(free: u64, total: u64) -> Space {
        Space { free, total }
    }

    #[test]
    fn the_room_follows_the_warning_line() {
        let total = 500 * GB;
        assert_eq!(room(space(212 * GB, total), 10), Room::Plenty);
        assert_eq!(room(space(100 * GB, total), 10), Room::Plenty, "20 %");
        assert_eq!(room(space(99 * GB, total), 10), Room::Filling);
        assert_eq!(room(space(50 * GB, total), 10), Room::Filling, "10 %");
        assert_eq!(room(space(49 * GB, total), 10), Room::AlmostFull);
        assert_eq!(room(space(0, total), 10), Room::AlmostFull);
        // At 5 %: filling under 10 %; at 20 %: under 30 %.
        assert_eq!(room(space(45 * GB, total), 5), Room::Filling);
        assert_eq!(room(space(24 * GB, total), 5), Room::AlmostFull);
        assert_eq!(room(space(140 * GB, total), 20), Room::Filling);
        assert_eq!(room(space(150 * GB, total), 20), Room::Plenty);
        assert_eq!(room(space(99 * GB, total), 20), Room::AlmostFull);
    }

    #[test]
    fn the_warning_waits_for_a_little_more_room_before_it_is_ready_again() {
        let total = 100 * GB;
        assert!(!rearms(space(9 * GB, total), 10));
        assert!(!rearms(space(11 * GB, total), 10), "just above the line");
        assert!(rearms(space(12 * GB, total), 10));
    }

    #[test]
    fn an_odd_reading_never_divides_by_zero() {
        assert_eq!(space(0, 0).percent_free(), 100.0);
        assert_eq!(space(9, 5).percent_free(), 100.0, "never above the whole");
    }

    #[test]
    fn sizes_read_like_the_finder_writes_them() {
        assert_eq!(size(212_400_000_000, false), ("212".into(), Unit::Gb));
        assert_eq!(size(4_230_000_000, false), ("4.2".into(), Unit::Gb));
        assert_eq!(size(4_230_000_000, true), ("4,2".into(), Unit::Gb));
        assert_eq!(size(5_000_000_000, false), ("5".into(), Unit::Gb));
        assert_eq!(size(9_960_000_000, false), ("10".into(), Unit::Gb));
        assert_eq!(size(994_660_000_000, false), ("995".into(), Unit::Gb));
        assert_eq!(size(1_800_000_000_000, true), ("1,8".into(), Unit::Tb));
        assert_eq!(size(640_400_000, false), ("640".into(), Unit::Mb));
        assert_eq!(size(0, false), ("0".into(), Unit::Mb));
    }
}
