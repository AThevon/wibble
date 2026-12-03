//! What the battery says, from the properties macOS gives (`probe.rs` turns
//! IOKit's dictionaries into [`Props`]): pure, tested without a Mac.

use std::collections::BTreeMap;

/// A property value, as far as the battery needs one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Raw {
    Int(i64),
    Bool(bool),
    Text(String),
    Dict(Props),
}

pub(crate) type Props = BTreeMap<String, Raw>;

fn int(props: &Props, key: &str) -> Option<i64> {
    match props.get(key)? {
        Raw::Int(n) => Some(*n),
        _ => None,
    }
}

fn flag(props: &Props, key: &str) -> Option<bool> {
    match props.get(key)? {
        Raw::Bool(b) => Some(*b),
        Raw::Int(n) => Some(*n != 0),
        _ => None,
    }
}

fn text<'a>(props: &'a Props, key: &str) -> Option<&'a str> {
    match props.get(key)? {
        Raw::Text(t) => Some(t),
        _ => None,
    }
}

/// The battery right now, from IOPowerSources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Level {
    /// 0 to 100.
    pub(crate) percent: u8,
    /// On the charger (AC power).
    pub(crate) plugged: bool,
    pub(crate) charging: bool,
    /// Full, as macOS says.
    pub(crate) charged: bool,
    /// Minutes until empty on battery, or until full while charging, when
    /// macOS has an estimate.
    pub(crate) minutes: Option<u32>,
}

/// How worn the battery is, from the IORegistry's `AppleSmartBattery`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wear {
    pub(crate) cycles: Option<u32>,
    /// What it holds when full, in percent of what it held new.
    pub(crate) health: Option<u8>,
}

/// One reading of a Mac with a battery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Battery {
    pub(crate) level: Level,
    pub(crate) wear: Wear,
}

/// The internal battery among the power sources' descriptions; `None` on
/// a Mac without one (a UPS does not count).
pub(crate) fn level(sources: &[Props]) -> Option<Level> {
    let battery = sources.iter().find(|ps| {
        text(ps, "Type") == Some("InternalBattery") && flag(ps, "Is Present") != Some(false)
    })?;
    let current = int(battery, "Current Capacity")?;
    let max = int(battery, "Max Capacity")
        .filter(|&m| m > 0)
        .unwrap_or(100);
    let percent = (current * 100 / max).clamp(0, 100) as u8;
    let plugged = text(battery, "Power Source State") == Some("AC Power");
    let charging = flag(battery, "Is Charging").unwrap_or(false);
    let charged = flag(battery, "Is Charged").unwrap_or(false);
    let estimate = |key: &str| {
        int(battery, key)
            .filter(|&m| m > 0)
            .and_then(|m| u32::try_from(m).ok())
    };
    let minutes = if charging {
        estimate("Time to Full Charge")
    } else if !plugged {
        estimate("Time to Empty")
    } else {
        None
    };
    Some(Level {
        percent,
        plugged,
        charging,
        charged,
        minutes,
    })
}

/// A capacity in mAh, at the top of `AppleSmartBattery` (older macOS) or in
/// its `BatteryData` (newer).
fn capacity(smart: &Props, key: &str) -> Option<i64> {
    let nested = match smart.get("BatteryData") {
        Some(Raw::Dict(data)) => int(data, key),
        _ => None,
    };
    int(smart, key).or(nested).filter(|&mah| mah > 0)
}

/// Cycles and health from `AppleSmartBattery`'s properties. Health is the
/// nominal full charge over the design capacity, as System Settings shows
/// it; an implausible ratio (a half-read battery) is left out.
pub(crate) fn wear(smart: &Props) -> Wear {
    let cycles = int(smart, "CycleCount").and_then(|c| u32::try_from(c).ok());
    let full = capacity(smart, "NominalChargeCapacity").or(capacity(smart, "AppleRawMaxCapacity"));
    let health = match (full, capacity(smart, "DesignCapacity")) {
        (Some(full), Some(design)) => {
            let ratio = (full * 100 + design / 2) / design;
            (10..=150).contains(&ratio).then(|| ratio.min(100) as u8)
        }
        _ => None,
    };
    Wear { cycles, health }
}

/// What the card says under the level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Full,
    Charging,
    /// Plugged in but not charging (macOS holds it, to spare the battery).
    Resting,
    OnBattery,
    /// On battery, under the low mark.
    Low,
}

/// Under this, on battery, the battery is low: a gentle notice.
pub(crate) const LOW: u8 = 20;
/// Under this it wants the pocket's free place a little more.
pub(crate) const VERY_LOW: u8 = 10;

pub(crate) fn state(level: &Level) -> State {
    if level.plugged {
        if level.charging {
            State::Charging
        } else if level.charged || level.percent >= 100 {
            State::Full
        } else {
            State::Resting
        }
    } else if level.charging {
        State::Charging
    } else if level.percent < LOW {
        State::Low
    } else {
        State::OnBattery
    }
}

/// Minutes as hours and minutes: `(3, 10)` for 190.
pub(crate) fn hours_minutes(minutes: u32) -> (u32, u32) {
    (minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(entries: &[(&str, Raw)]) -> Props {
        entries
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect()
    }

    fn text(t: &str) -> Raw {
        Raw::Text(t.to_string())
    }

    fn internal(percent: i64, state: &str, charging: bool) -> Props {
        props(&[
            ("Type", text("InternalBattery")),
            ("Is Present", Raw::Bool(true)),
            ("Current Capacity", Raw::Int(percent)),
            ("Max Capacity", Raw::Int(100)),
            ("Power Source State", text(state)),
            ("Is Charging", Raw::Bool(charging)),
            ("Time to Empty", Raw::Int(190)),
            ("Time to Full Charge", Raw::Int(40)),
        ])
    }

    #[test]
    fn on_battery_it_says_the_time_left() {
        let level = level(&[internal(82, "Battery Power", false)]).unwrap();
        assert_eq!(
            level,
            Level {
                percent: 82,
                plugged: false,
                charging: false,
                charged: false,
                minutes: Some(190),
            }
        );
        assert_eq!(state(&level), State::OnBattery);
        assert_eq!(hours_minutes(190), (3, 10));
    }

    #[test]
    fn charging_it_says_the_time_to_full() {
        let level = level(&[internal(55, "AC Power", true)]).unwrap();
        assert!(level.plugged && level.charging);
        assert_eq!(level.minutes, Some(40));
        assert_eq!(state(&level), State::Charging);
    }

    #[test]
    fn an_estimate_still_being_made_is_no_estimate() {
        let mut battery = internal(60, "Battery Power", false);
        battery.insert("Time to Empty".to_string(), Raw::Int(-1));
        assert_eq!(level(&[battery]).unwrap().minutes, None);
        let plugged = level(&[internal(80, "AC Power", false)]).unwrap();
        assert_eq!(
            plugged.minutes, None,
            "nothing to count down on the charger"
        );
        assert_eq!(state(&plugged), State::Resting);
    }

    #[test]
    fn full_on_the_charger_reads_full() {
        let mut battery = internal(100, "AC Power", false);
        battery.insert("Is Charged".to_string(), Raw::Bool(true));
        assert_eq!(state(&level(&[battery]).unwrap()), State::Full);
        assert_eq!(
            state(&level(&[internal(100, "AC Power", false)]).unwrap()),
            State::Full
        );
    }

    #[test]
    fn under_twenty_on_battery_is_low() {
        assert_eq!(
            state(&level(&[internal(19, "Battery Power", false)]).unwrap()),
            State::Low
        );
        assert_eq!(
            state(&level(&[internal(19, "AC Power", false)]).unwrap()),
            State::Resting,
            "never low on the charger"
        );
    }

    #[test]
    fn a_ups_or_nothing_is_no_battery() {
        let ups = props(&[("Type", text("UPS")), ("Current Capacity", Raw::Int(90))]);
        assert_eq!(level(&[ups]), None);
        assert_eq!(level(&[]), None);
        let mut gone = internal(50, "AC Power", false);
        gone.insert("Is Present".to_string(), Raw::Bool(false));
        assert_eq!(level(&[gone]), None);
    }

    #[test]
    fn capacities_in_mah_give_a_level_too() {
        let battery = props(&[
            ("Type", text("InternalBattery")),
            ("Current Capacity", Raw::Int(2500)),
            ("Max Capacity", Raw::Int(5000)),
        ]);
        assert_eq!(level(&[battery]).unwrap().percent, 50);
    }

    #[test]
    fn wear_comes_from_the_battery_data_on_newer_macs() {
        let data = props(&[
            ("DesignCapacity", Raw::Int(6075)),
            ("NominalChargeCapacity", Raw::Int(5172)),
            ("AppleRawMaxCapacity", Raw::Int(5022)),
        ]);
        let smart = props(&[
            ("CycleCount", Raw::Int(513)),
            ("BatteryData", Raw::Dict(data)),
        ]);
        assert_eq!(
            wear(&smart),
            Wear {
                cycles: Some(513),
                health: Some(85),
            }
        );
    }

    #[test]
    fn wear_reads_the_top_level_on_older_macs() {
        let smart = props(&[
            ("CycleCount", Raw::Int(12)),
            ("DesignCapacity", Raw::Int(4000)),
            ("AppleRawMaxCapacity", Raw::Int(4100)),
        ]);
        assert_eq!(wear(&smart).health, Some(100), "a new battery tops at 100");
        let odd = props(&[
            ("DesignCapacity", Raw::Int(4000)),
            ("NominalChargeCapacity", Raw::Int(5)),
        ]);
        assert_eq!(wear(&odd), Wear::default(), "implausible, left out");
    }
}
