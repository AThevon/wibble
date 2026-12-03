//! Whether a Focus is on, from the files that tell, and when that changes:
//! pure functions, tested without a Mac.

use serde_json::Value;

/// Where the answer came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seen {
    /// The file a Shortcuts automation writes.
    Signal,
    /// macOS's own Focus database.
    Database,
    /// Both.
    Both,
    /// Neither could be read.
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Reading {
    /// `None` when nothing tells.
    pub(crate) on: Option<bool>,
    pub(crate) seen: Seen,
}

/// Reads the signal file's text and the Focus database's, as found (`None`
/// for a file missing or unreadable). A Focus is on when either says so: the
/// file turns it on for the Focuses macOS does not record, and its `off`
/// does not hide one turned on by hand that the database shows.
pub(crate) fn reading(signal: Option<&str>, database: Option<&str>) -> Reading {
    let signal = signal.and_then(parse_signal);
    let database = database.and_then(parse_assertions);
    let seen = match (signal, database) {
        (Some(_), Some(_)) => Seen::Both,
        (Some(_), None) => Seen::Signal,
        (None, Some(_)) => Seen::Database,
        (None, None) => Seen::Nothing,
    };
    let on = match (signal, database) {
        (None, None) => None,
        (signal, database) => Some(signal == Some(true) || database == Some(true)),
    };
    Reading { on, seen }
}

/// `on` or `off` (any case, spaces around); anything else tells nothing.
pub(crate) fn parse_signal(text: &str) -> Option<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "on" | "1" | "true" => Some(true),
        "off" | "0" | "false" | "" => Some(false),
        _ => None,
    }
}

/// macOS's `Assertions.json`: a Focus turned on by hand is a record in one
/// of `data[].storeAssertionRecords`. `None` when the file is not that.
pub(crate) fn parse_assertions(text: &str) -> Option<bool> {
    let json: Value = serde_json::from_str(text).ok()?;
    let data = json.get("data")?.as_array()?;
    Some(data.iter().any(|entry| {
        entry
            .get("storeAssertionRecords")
            .and_then(|records| records.as_array())
            .is_some_and(|records| !records.is_empty())
    }))
}

/// macOS's Focus as last read.
#[derive(Debug, Default)]
pub(super) struct Watch {
    on: bool,
}

impl Watch {
    /// A reading: `Some(on)` when the Focus turned on or off, `None` when
    /// it stays as it was or nothing tells.
    pub(super) fn read(&mut self, on: Option<bool>) -> Option<bool> {
        let on = on.filter(|&on| on != self.on)?;
        self.on = on;
        Some(on)
    }

    /// Whether macOS's Focus is on, as last read.
    pub(super) fn is_on(&self) -> bool {
        self.on
    }

    /// Watching stops: what was read is forgotten.
    pub(super) fn stop(&mut self) {
        self.on = false;
    }
}
