//! The local hour and minute of a moment, in the user's time zone, read
//! through libc (`localtime_r`, `mktime`) so daylight saving is the
//! system's own; and [`Moment`], a clock that keeps counting while the Mac
//! sleeps, for deadlines.

use std::ops::{Add, Sub};
use std::sync::Mutex;
use std::time::{Duration, Instant, UNIX_EPOCH};

/// A wall-clock time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Daytime {
    pub hour: u32,
    pub minute: u32,
}

/// Local hour and minute of a Unix time (`localtime_r`).
pub fn of(at: u64) -> Option<Daytime> {
    let when = libc::time_t::try_from(at).ok()?;
    let mut fields = blank_fields();
    // SAFETY: both pointers name live locals for the whole call;
    // `localtime_r` writes only into `fields` and keeps neither pointer.
    let written = unsafe { libc::localtime_r(&when, &mut fields) };
    if written.is_null() {
        return None;
    }
    Some(Daytime {
        hour: u32::try_from(fields.tm_hour).ok()?,
        minute: u32::try_from(fields.tm_min).ok()?,
    })
}

/// A local calendar day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    /// 1 to 31.
    pub day: u32,
}

/// The local day of a Unix time (`localtime_r`).
pub fn date_of(at: u64) -> Option<Date> {
    let when = libc::time_t::try_from(at).ok()?;
    let mut fields = blank_fields();
    // SAFETY: as in `of`: both pointers name live locals for the call.
    let written = unsafe { libc::localtime_r(&when, &mut fields) };
    if written.is_null() {
        return None;
    }
    Some(Date {
        year: fields.tm_year + 1900,
        month: u32::try_from(fields.tm_mon + 1).ok()?,
        day: u32::try_from(fields.tm_mday).ok()?,
    })
}

/// The local day of the week of a Unix time, 0 for Sunday to 6 for
/// Saturday (`localtime_r`).
pub fn weekday_of(at: u64) -> Option<u32> {
    let when = libc::time_t::try_from(at).ok()?;
    let mut fields = blank_fields();
    // SAFETY: as in `of`: both pointers name live locals for the call.
    let written = unsafe { libc::localtime_r(&when, &mut fields) };
    if written.is_null() {
        return None;
    }
    u32::try_from(fields.tm_wday).ok()
}

/// A Unix time from a local date and time (`mktime`), for tests.
pub fn timestamp(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> Option<u64> {
    let in_range = (1..=12).contains(&month) && (1..=31).contains(&day) && hour < 24 && minute < 60;
    if !in_range {
        return None;
    }
    let mut fields = blank_fields();
    fields.tm_year = year - 1900;
    fields.tm_mon = month as i32 - 1;
    fields.tm_mday = day as i32;
    fields.tm_hour = hour as i32;
    fields.tm_min = minute as i32;
    // Let the zone rules say whether summer time applies on that date.
    fields.tm_isdst = -1;
    // SAFETY: `fields` is a live, fully initialised `tm`; `mktime` only
    // normalises it in place.
    let unix = unsafe { libc::mktime(&mut fields) };
    if unix < 0 {
        return None;
    }
    u64::try_from(unix).ok()
}

/// Seconds since the Unix epoch now (0 if the clock is before 1970).
pub fn now_secs() -> u64 {
    UNIX_EPOCH.elapsed().map_or(0, |since| since.as_secs())
}

/// A moment on a clock that keeps counting while the Mac sleeps:
/// `CLOCK_MONOTONIC_RAW` (`mach_continuous_time`). `std::time::Instant`
/// does not on macOS (`CLOCK_UPTIME_RAW`): a deadline on it is pushed back
/// by every sleep, a 25-minute timer with the lid closed for 50 minutes
/// ending 50 minutes late. This one never goes back and never moves with
/// the wall clock (a time zone or a clock set by hand).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment(Duration);

impl Moment {
    /// Now.
    pub fn now() -> Moment {
        let mut now = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `now` is a live local the call only writes into.
        let status = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC_RAW, &mut now) };
        if status != 0 {
            return Moment(Duration::ZERO);
        }
        let secs = u64::try_from(now.tv_sec).unwrap_or(0);
        let nanos = u32::try_from(now.tv_nsec).unwrap_or(0);
        Moment(Duration::new(secs, nanos))
    }

    /// The moment `instant` names, `instant` being near now (the time of
    /// this tick, or one a test makes up). Both clocks are read together
    /// once and kept as an anchor, so two instants a minute apart are two
    /// moments a minute apart to the nanosecond; the anchor is taken again
    /// when the clocks drifted apart, which is the Mac having slept.
    pub fn of(instant: Instant) -> Moment {
        /// More drift than reading two clocks makes: a sleep.
        const SLEPT: Duration = Duration::from_millis(50);
        static ANCHOR: Mutex<Option<(Instant, Moment)>> = Mutex::new(None);
        let (now, moment) = (Instant::now(), Moment::now());
        let mut anchor = ANCHOR.lock().unwrap_or_else(|e| e.into_inner());
        let (at, then) = match *anchor {
            Some((at, then))
                if moment
                    .saturating_duration_since(then)
                    .saturating_sub(now.saturating_duration_since(at))
                    < SLEPT =>
            {
                (at, then)
            }
            _ => {
                *anchor = Some((now, moment));
                (now, moment)
            }
        };
        match instant.checked_duration_since(at) {
            Some(after) => then + after,
            None => then - at.saturating_duration_since(instant),
        }
    }

    /// How long after `earlier` this is (zero when it is not after).
    pub fn saturating_duration_since(self, earlier: Moment) -> Duration {
        self.0.saturating_sub(earlier.0)
    }
}

impl Add<Duration> for Moment {
    type Output = Moment;
    fn add(self, length: Duration) -> Moment {
        Moment(self.0.saturating_add(length))
    }
}

impl Sub<Duration> for Moment {
    type Output = Moment;
    fn sub(self, length: Duration) -> Moment {
        Moment(self.0.saturating_sub(length))
    }
}

fn blank_fields() -> libc::tm {
    // SAFETY: `tm` is a C struct of integers and one pointer (`tm_zone`),
    // for which all zero bits are a valid value (a null zone name).
    unsafe { std::mem::zeroed() }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Daytime, Moment, now_secs, of, timestamp};

    #[test]
    fn a_moment_moves_on_with_the_instants_while_awake() {
        let (a, start) = (Moment::now(), Instant::now());
        assert!(a > Moment(Duration::ZERO));
        std::thread::sleep(Duration::from_millis(20));
        let b = Moment::now();
        let gone = b.saturating_duration_since(a);
        assert!(gone >= Duration::from_millis(20) && gone < Duration::from_secs(2));
        assert_eq!(a.saturating_duration_since(b), Duration::ZERO);
        // An instant ahead or behind maps to a moment as far ahead or behind.
        let ahead = Moment::of(start + Duration::from_secs(600));
        let ahead = ahead.saturating_duration_since(Moment::now());
        assert!(ahead > Duration::from_secs(599) && ahead <= Duration::from_secs(600));
        let behind = Moment::now().saturating_duration_since(Moment::of(start));
        assert!(behind >= Duration::from_millis(20) && behind < Duration::from_secs(2));
        assert_eq!(a + Duration::from_secs(5) - Duration::from_secs(5), a);
        // Instants a minute apart are moments exactly a minute apart.
        let t = Instant::now();
        let (x, y) = (Moment::of(t), Moment::of(t + Duration::from_secs(60)));
        assert_eq!(y.saturating_duration_since(x), Duration::from_secs(60));
    }

    #[test]
    fn a_local_time_reads_back_as_itself() {
        // Mid-month mornings and evenings, far from any summer time switch.
        for (month, hour, minute) in [(1, 7, 5), (4, 12, 0), (7, 23, 59), (11, 0, 30)] {
            let at = timestamp(2026, month, 14, hour, minute).expect("a valid date");
            assert_eq!(of(at), Some(Daytime { hour, minute }), "month {month}");
        }
    }

    #[test]
    fn a_minute_later_is_sixty_seconds_later() {
        let early = timestamp(2026, 3, 10, 9, 41).unwrap();
        let late = timestamp(2026, 3, 10, 9, 42).unwrap();
        assert_eq!(late - early, 60);
    }

    #[test]
    fn impossible_dates_give_nothing() {
        assert_eq!(timestamp(2026, 0, 1, 0, 0), None);
        assert_eq!(timestamp(2026, 13, 1, 0, 0), None);
        assert_eq!(timestamp(2026, 6, 0, 0, 0), None);
        assert_eq!(timestamp(2026, 6, 1, 24, 0), None);
        assert_eq!(timestamp(2026, 6, 1, 8, 60), None);
    }

    #[test]
    fn now_is_after_this_was_written() {
        assert!(now_secs() > 1_790_000_000);
        assert!(of(now_secs()).is_some_and(|t| t.hour < 24 && t.minute < 60));
    }
}
