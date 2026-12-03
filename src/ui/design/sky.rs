//! The sky follows the hour: four phases, each three flat bands (never a
//! gradient), crossfaded over [`CROSSFADE`] when the phase changes.

/// How long the bands crossfade into the next phase's, in seconds.
pub const CROSSFADE: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkyPhase {
    /// 21 h to 5 h.
    Night = 0,
    /// 6 h to 8 h.
    Dawn = 1,
    /// 9 h to 16 h.
    Day = 2,
    /// 17 h to 20 h.
    Dusk = 3,
}

impl SkyPhase {
    pub const ALL: [SkyPhase; 4] = [
        SkyPhase::Night,
        SkyPhase::Dawn,
        SkyPhase::Day,
        SkyPhase::Dusk,
    ];

    /// The phase at `hour`, 0 to 23 (wrapped past 23).
    pub fn at_hour(hour: u32) -> SkyPhase {
        match hour % 24 {
            6..=8 => SkyPhase::Dawn,
            9..=16 => SkyPhase::Day,
            17..=20 => SkyPhase::Dusk,
            _ => SkyPhase::Night,
        }
    }

    /// The phase on the Mac's clock now.
    pub fn now() -> SkyPhase {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        crate::daytime::of(now).map_or(SkyPhase::Day, |time| SkyPhase::at_hour(time.hour))
    }

    /// The hour this phase starts at.
    pub fn starts_at(self) -> u32 {
        match self {
            SkyPhase::Night => 21,
            SkyPhase::Dawn => 6,
            SkyPhase::Day => 9,
            SkyPhase::Dusk => 17,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SkyPhase::Night => "night",
            SkyPhase::Dawn => "dawn",
            SkyPhase::Day => "day",
            SkyPhase::Dusk => "dusk",
        }
    }
}

/// Seconds from `minutes_of_day` (0 to 1439, local) to the next phase
/// change, to time the crossfade without polling.
pub fn seconds_to_next_phase(minutes_of_day: u32, seconds: u32) -> u32 {
    let now = minutes_of_day.min(24 * 60 - 1) * 60 + seconds.min(59);
    SkyPhase::ALL
        .iter()
        .map(|phase| {
            let start = phase.starts_at() * 3600;
            (start + 24 * 3600 - now - 1) % (24 * 3600) + 1
        })
        .min()
        .unwrap_or(3600)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hour_falls_in_the_phase_master_gives_it() {
        let expected = [
            (0, SkyPhase::Night),
            (5, SkyPhase::Night),
            (6, SkyPhase::Dawn),
            (8, SkyPhase::Dawn),
            (9, SkyPhase::Day),
            (16, SkyPhase::Day),
            (17, SkyPhase::Dusk),
            (20, SkyPhase::Dusk),
            (21, SkyPhase::Night),
            (23, SkyPhase::Night),
            (24, SkyPhase::Night),
        ];
        for (hour, phase) in expected {
            assert_eq!(SkyPhase::at_hour(hour), phase, "{hour} h");
        }
        // Each phase starts at the first hour that maps to it.
        for phase in SkyPhase::ALL {
            assert_eq!(SkyPhase::at_hour(phase.starts_at()), phase);
            assert_ne!(SkyPhase::at_hour(phase.starts_at() + 23), phase);
        }
    }

    #[test]
    fn the_next_change_is_the_next_phase_start() {
        // 8:59:30 -> 9:00 is 30 s away.
        assert_eq!(seconds_to_next_phase(8 * 60 + 59, 30), 30);
        // Right at 9:00 the next change is dusk, at 17:00.
        assert_eq!(seconds_to_next_phase(9 * 60, 0), 8 * 3600);
        // 23:00 -> 6:00 the next morning.
        assert_eq!(seconds_to_next_phase(23 * 60, 0), 7 * 3600);
    }
}
