//! Whether the user is there to see an alert: not when the session is
//! locked, the display asleep, or the keyboard, mouse and trackpad still
//! for long. An alert waits for their return, then plays whole. No
//! permission: macOS tells any app these three, and nothing of what was
//! typed. A pure state machine fed with what was read, and the reading.

use std::ffi::c_void;

use objc2_core_foundation::{CFBoolean, CFString, CFType};
use objc2_core_graphics::{CGDisplayIsAsleep, CGMainDisplayID, CGSessionCopyCurrentDictionary};

/// Below this idle time, someone away is back, in seconds.
const BACK_UNDER: f64 = 10.0;

/// What was read of the user's presence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    /// Seconds since the last keyboard, mouse or trackpad input.
    pub idle: f64,
    /// The session is locked (the login window, the screen saver's lock).
    pub locked: bool,
    /// The main display is asleep.
    pub asleep: bool,
}

/// Whether the user is away, from one look to the next.
#[derive(Debug)]
pub(super) struct Away {
    /// Idle seconds that make the user away; 0 never does.
    after: u64,
    away: bool,
    /// Away with the session locked or the display asleep, not only a
    /// still keyboard.
    out: bool,
}

impl Away {
    pub(super) fn new(after: u64) -> Away {
        Away {
            after,
            away: false,
            out: false,
        }
    }

    /// Whether the user is away now. There, before the first look.
    pub(super) fn is_away(&self) -> bool {
        self.away
    }

    /// Whether they are away for sure: the session was locked or the
    /// display asleep since they were last there. Someone who only
    /// stopped typing may be reading.
    pub(super) fn is_out(&self) -> bool {
        self.away && self.out
    }

    /// Takes a look: away once the session is locked, the display asleep
    /// or the input idle for long; back once none is so and the input
    /// was touched a moment ago.
    pub(super) fn read(&mut self, look: Look) {
        let out = look.locked || look.asleep;
        let gone = out || (self.after > 0 && look.idle >= self.after as f64);
        if gone {
            self.away = true;
            self.out |= out;
        } else if self.away && look.idle < BACK_UNDER {
            self.away = false;
            self.out = false;
        }
    }
}

/// A look at the Mac now; `None` when the idle time cannot be read.
pub(super) fn look() -> Option<Look> {
    let idle = crate::modules::presence::idle_seconds()?;
    Some(Look {
        idle,
        locked: session_locked(),
        asleep: CGDisplayIsAsleep(CGMainDisplayID()),
    })
}

/// Whether the session's dictionary says the screen is locked. The key
/// is not a documented one: without it, the session counts as open, and
/// the idle time alone says who is away.
fn session_locked() -> bool {
    let Some(session) = CGSessionCopyCurrentDictionary() else {
        return false;
    };
    let key = CFString::from_static_str("CGSSessionScreenIsLocked");
    let key: *const CFString = &*key;
    // SAFETY: the key is a live CFString, as the dictionary's keys are.
    let value = unsafe { session.value(key.cast::<c_void>()) };
    if value.is_null() {
        return false;
    }
    // SAFETY: a CF dictionary's value is a CF object, alive as long as
    // `session`, which outlives this borrow.
    let value = unsafe { &*value.cast::<CFType>() };
    value
        .downcast_ref::<CFBoolean>()
        .is_some_and(CFBoolean::as_bool)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(idle: f64) -> Look {
        Look {
            idle,
            locked: false,
            asleep: false,
        }
    }

    #[test]
    fn there_until_the_input_is_still_for_long_back_at_a_touch() {
        let mut away = Away::new(300);
        assert!(!away.is_away(), "there before the first look");
        away.read(look(299.0));
        assert!(!away.is_away());
        away.read(look(300.0));
        assert!(away.is_away());
        // Still for a minute less is not back: a touch is.
        away.read(look(60.0));
        assert!(away.is_away());
        away.read(look(2.0));
        assert!(!away.is_away());
    }

    #[test]
    fn a_locked_session_or_a_display_asleep_is_away_at_once() {
        let mut away = Away::new(300);
        away.read(Look {
            locked: true,
            ..look(1.0)
        });
        assert!(away.is_away());
        // Unlocked: back at the touch that unlocked it.
        away.read(look(1.0));
        assert!(!away.is_away());
        away.read(Look {
            asleep: true,
            ..look(1.0)
        });
        assert!(away.is_away());
        // Moving the pointer on the lock screen is not being back.
        away.read(Look {
            locked: true,
            ..look(0.5)
        });
        assert!(away.is_away());
    }

    #[test]
    fn a_still_keyboard_is_not_away_for_sure_a_lock_is() {
        let mut away = Away::new(300);
        away.read(look(400.0));
        assert!(away.is_away() && !away.is_out(), "maybe reading");
        // Then the display sleeps: gone for sure, until a touch.
        away.read(Look {
            asleep: true,
            ..look(900.0)
        });
        assert!(away.is_out());
        away.read(look(900.0));
        assert!(away.is_out(), "awake again is not back");
        away.read(look(1.0));
        assert!(!away.is_away() && !away.is_out());
        // Locked while at the keyboard: out at once.
        away.read(Look {
            locked: true,
            ..look(0.0)
        });
        assert!(away.is_out());
    }

    #[test]
    fn with_no_idle_time_set_only_the_lock_and_the_sleep_count() {
        let mut away = Away::new(0);
        away.read(look(36_000.0));
        assert!(!away.is_away());
        away.read(Look {
            asleep: true,
            ..look(36_000.0)
        });
        assert!(away.is_away());
        away.read(look(36_000.0));
        assert!(away.is_away(), "not back before a touch");
        away.read(look(3.0));
        assert!(!away.is_away());
    }
}
