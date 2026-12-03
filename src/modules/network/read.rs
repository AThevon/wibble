//! What a reading of the network says, from the raw counters the system
//! calls give (`probe.rs`): pure, tested without a Mac.

/// One interface's byte counters (`if_data`): they wrap at `u32::MAX`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Counter {
    pub(crate) name: String,
    pub(crate) down: u32,
    pub(crate) up: u32,
}

/// Whether an interface's traffic counts: Wi-Fi and Ethernet (`en0`,
/// `en1`...). Not the loopback, nor what rides on them (VPN tunnels, the
/// bridge, AirDrop's link), which would count the same bytes twice.
pub(crate) fn counted(name: &str) -> bool {
    name.strip_prefix("en")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Bytes a second, coming in and going out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rates {
    pub(crate) down: f64,
    pub(crate) up: f64,
}

/// Faster than this is no wrap but a counter that started again (an
/// interface gone and back): 2 gigabits a second, more than Wi-Fi gives a
/// Mac (a 10 gigabit Ethernet link at full speed reads as 0 for a sample).
const MOST: f64 = 2.5e8;

/// The rates between two readings `secs` apart, over the interfaces in
/// both; `None` when no time passed.
pub(crate) fn rates(before: &[Counter], after: &[Counter], secs: f64) -> Option<Rates> {
    if secs <= 0.0 || !secs.is_finite() {
        return None;
    }
    let delta = |was: u32, now: u32| {
        let moved = f64::from(now.wrapping_sub(was));
        if moved > MOST * secs { 0.0 } else { moved }
    };
    let (mut down, mut up) = (0.0, 0.0);
    for now in after {
        if let Some(was) = before.iter().find(|was| was.name == now.name) {
            down += delta(was.down, now.down);
            up += delta(was.up, now.up);
        }
    }
    Some(Rates {
        down: down / secs,
        up: up / secs,
    })
}

/// Under this, both ways, the line is quiet: a few background pings.
const QUIET: f64 = 2_000.0;

impl Rates {
    pub(crate) fn quiet(self) -> bool {
        self.down < QUIET && self.up < QUIET
    }
}

/// A rate's unit, in powers of 1000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Kb,
    Mb,
    Gb,
}

/// `bytes` a second as a figure and its unit: "80" KB/s, "1.2" MB/s, "24"
/// MB/s; with `comma`, a decimal comma.
pub(crate) fn rate(bytes: f64, comma: bool) -> (String, Unit) {
    let bytes = bytes.max(0.0);
    // Rounded first, so 999.7 KB/s reads as 1 MB/s.
    let (value, unit) = if (bytes / 1e3).round() < 1000.0 {
        (bytes / 1e3, Unit::Kb)
    } else if (bytes / 1e6 * 10.0).round() / 10.0 < 1000.0 {
        (bytes / 1e6, Unit::Mb)
    } else {
        (bytes / 1e9, Unit::Gb)
    };
    let tenths = (value * 10.0).round() / 10.0;
    let text = if unit != Unit::Kb && tenths < 10.0 && tenths.fract() != 0.0 {
        format!("{tenths:.1}")
    } else {
        format!("{}", value.round() as u64)
    };
    (if comma { text.replace('.', ",") } else { text }, unit)
}

/// One reading: whether the Mac can reach the internet, and the rates
/// since the reading before (none for the first).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sample {
    pub(crate) online: bool,
    pub(crate) rates: Option<Rates>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counter(name: &str, down: u32, up: u32) -> Counter {
        Counter {
            name: name.to_string(),
            down,
            up,
        }
    }

    #[test]
    fn wifi_and_ethernet_count_the_rest_does_not() {
        for name in ["en0", "en1", "en12"] {
            assert!(counted(name), "{name}");
        }
        for name in [
            "lo0", "utun3", "bridge0", "awdl0", "llw0", "en", "enx", "anpi0",
        ] {
            assert!(!counted(name), "{name}");
        }
    }

    #[test]
    fn rates_come_from_counter_deltas_over_the_time() {
        let before = [counter("en0", 1_000, 500), counter("en1", 0, 0)];
        let after = [counter("en0", 2_401_000, 160_500), counter("en1", 0, 0)];
        let r = rates(&before, &after, 2.0).unwrap();
        assert_eq!(r.down, 1_200_000.0);
        assert_eq!(r.up, 80_000.0);
        assert!(!r.quiet());
        assert_eq!(rates(&before, &after, 0.0), None);
    }

    #[test]
    fn a_wrapped_counter_still_counts_and_a_new_one_waits() {
        let before = [counter("en0", u32::MAX - 999, 10)];
        let after = [counter("en0", 1_000, 10), counter("en5", 9_999, 9_999)];
        let r = rates(&before, &after, 1.0).unwrap();
        assert_eq!(r.down, 2_000.0, "across the wrap");
        assert_eq!(r.up, 0.0, "en5 was not there before");
        // A counter that started again is not a burst of 4 GB.
        let before = [counter("en0", 3_000_000_000, 0)];
        let after = [counter("en0", 5_000, 0)];
        assert_eq!(rates(&before, &after, 2.0).unwrap().down, 0.0);
    }

    #[test]
    fn a_few_pings_are_quiet() {
        let r = Rates {
            down: 1_500.0,
            up: 300.0,
        };
        assert!(r.quiet());
        assert!(
            !Rates {
                down: 0.0,
                up: 2_500.0
            }
            .quiet()
        );
    }

    #[test]
    fn rates_read_like_people_write_them() {
        assert_eq!(rate(80_400.0, false), ("80".into(), Unit::Kb));
        assert_eq!(rate(300.0, false), ("0".into(), Unit::Kb));
        assert_eq!(rate(999_700.0, false), ("1".into(), Unit::Mb));
        assert_eq!(rate(1_234_000.0, false), ("1.2".into(), Unit::Mb));
        assert_eq!(rate(1_234_000.0, true), ("1,2".into(), Unit::Mb));
        assert_eq!(rate(2_000_000.0, false), ("2".into(), Unit::Mb));
        assert_eq!(rate(24_400_000.0, false), ("24".into(), Unit::Mb));
        assert_eq!(rate(1_100_000_000.0, false), ("1.1".into(), Unit::Gb));
        assert_eq!(rate(-5.0, false), ("0".into(), Unit::Kb));
    }
}
