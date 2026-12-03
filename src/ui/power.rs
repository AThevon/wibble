//! What the Mac says of its power: Low Power Mode, and how hot it runs.
//!
//! Both are read once and kept fresh by the notices `NSProcessInfo` posts
//! when they change, so asking costs nothing on a tick. `WIBBLE_THERMAL`
//! (`serious` or `critical`) stands in for a hot Mac when trying things out.

use std::ptr::NonNull;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use block2::RcBlock;
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSNotificationName, NSProcessInfo,
    NSProcessInfoPowerStateDidChangeNotification, NSProcessInfoThermalState,
    NSProcessInfoThermalStateDidChangeNotification,
};

/// How hot the Mac runs, as far as the app acts on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Thermal {
    /// Nominal or fair: nothing to do.
    Cool,
    /// Serious: macOS asks apps to do less.
    Serious,
    /// Critical: as little as possible.
    Critical,
}

impl Thermal {
    fn of(state: NSProcessInfoThermalState) -> Self {
        if state >= NSProcessInfoThermalState::Critical {
            Thermal::Critical
        } else if state >= NSProcessInfoThermalState::Serious {
            Thermal::Serious
        } else {
            Thermal::Cool
        }
    }

    /// From a name (`serious`, `critical`), as `WIBBLE_THERMAL` gives it.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "cool" | "nominal" | "fair" => Some(Thermal::Cool),
            "serious" => Some(Thermal::Serious),
            "critical" => Some(Thermal::Critical),
            _ => None,
        }
    }

    fn from_code(code: u8) -> Self {
        match code {
            2 => Thermal::Critical,
            1 => Thermal::Serious,
            _ => Thermal::Cool,
        }
    }

    fn code(self) -> u8 {
        match self {
            Thermal::Cool => 0,
            Thermal::Serious => 1,
            Thermal::Critical => 2,
        }
    }
}

/// The Mac's power state now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Power {
    /// macOS Low Power Mode is on.
    pub low_power: bool,
    pub thermal: Thermal,
}

static LOW_POWER: AtomicBool = AtomicBool::new(false);
static THERMAL: AtomicU8 = AtomicU8::new(0);
static WATCHING: Once = Once::new();

/// The power state, as last told by macOS (asked the first time).
pub fn now() -> Power {
    WATCHING.call_once(watch);
    Power {
        low_power: LOW_POWER.load(Ordering::Relaxed),
        thermal: Thermal::from_code(THERMAL.load(Ordering::Relaxed)),
    }
}

/// Reads both from `NSProcessInfo`.
fn read() {
    let info = NSProcessInfo::processInfo();
    LOW_POWER.store(info.isLowPowerModeEnabled(), Ordering::Relaxed);
    let thermal = crate::env::var("THERMAL")
        .and_then(|name| Thermal::from_name(&name))
        .unwrap_or_else(|| Thermal::of(info.thermalState()));
    THERMAL.store(thermal.code(), Ordering::Relaxed);
}

/// Reads them now, and again each time macOS says one changed, for as long
/// as the app runs.
fn watch() {
    read();
    let center = NSNotificationCenter::defaultCenter();
    let block = RcBlock::new(|_: NonNull<NSNotification>| read());
    // SAFETY: both names are constants Foundation defines.
    let names: [&NSNotificationName; 2] = unsafe {
        [
            NSProcessInfoPowerStateDidChangeNotification,
            NSProcessInfoThermalStateDidChangeNotification,
        ]
    };
    for name in names {
        // SAFETY: no object filter, no queue (the block runs where the
        // notice is posted), and the block only reads the process info and
        // writes atomics, safe on any thread.
        let token = unsafe {
            center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &block)
        };
        // Watched until the app quits: the observer is never removed.
        std::mem::forget(token);
    }
}

#[cfg(test)]
mod tests {
    use objc2_foundation::NSProcessInfoThermalState;

    use super::Thermal;

    #[test]
    fn only_serious_and_critical_count() {
        assert_eq!(
            Thermal::of(NSProcessInfoThermalState::Nominal),
            Thermal::Cool
        );
        assert_eq!(Thermal::of(NSProcessInfoThermalState::Fair), Thermal::Cool);
        assert_eq!(
            Thermal::of(NSProcessInfoThermalState::Serious),
            Thermal::Serious
        );
        assert_eq!(
            Thermal::of(NSProcessInfoThermalState::Critical),
            Thermal::Critical
        );
        assert!(Thermal::Critical > Thermal::Serious);
    }

    #[test]
    fn a_state_keeps_through_its_code_and_reads_from_its_name() {
        for thermal in [Thermal::Cool, Thermal::Serious, Thermal::Critical] {
            assert_eq!(Thermal::from_code(thermal.code()), thermal);
        }
        assert_eq!(Thermal::from_name(" Serious "), Some(Thermal::Serious));
        assert_eq!(Thermal::from_name("critical"), Some(Thermal::Critical));
        assert_eq!(Thermal::from_name("hot"), None);
    }
}
