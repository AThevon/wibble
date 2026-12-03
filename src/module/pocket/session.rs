//! The edit mode's undo, pure: the pocket as it was on entry and before
//! each gesture, until Done. Annuler goes back one gesture, "Tout
//! remettre" back to the entry (itself undoable); both are a
//! [`PocketEdit::Restore`](super::PocketEdit) of a snapshot, so the
//! change is saved as any other. It also keeps the rows and columns its
//! gestures added to the grid ([`Grown`]): those go back as soon as they
//! are empty again; undone, they are what they were before the gesture.

use super::place::Grown;
use super::{Pocket, Profile};

/// The most gestures kept to undo.
pub const MOST: usize = 80;

/// The pocket's profiles and the one in use, as they were.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub profiles: Vec<Profile>,
    pub active: String,
}

impl Snapshot {
    pub fn of(pocket: &Pocket) -> Snapshot {
        Snapshot {
            profiles: pocket.profiles.clone(),
            active: pocket.active.clone(),
        }
    }

    /// Whether `pocket` is as it was.
    pub fn is(&self, pocket: &Pocket) -> bool {
        self.profiles == pocket.profiles && self.active == pocket.active
    }
}

/// One stay in the edit mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    entry: Snapshot,
    /// Before each gesture, the latest last, with what had been added to
    /// the grid then.
    before: Vec<(Snapshot, Grown)>,
    /// The rows and columns the gestures added to the grid in use.
    grown: Grown,
}

impl Session {
    /// The edit mode entered with `pocket`.
    pub fn begin(pocket: &Pocket) -> Session {
        Session {
            entry: Snapshot::of(pocket),
            before: Vec::new(),
            grown: Grown::default(),
        }
    }

    /// `pocket` as it is before a gesture; the oldest forgotten past
    /// [`MOST`]. Not twice the same: a gesture that changed nothing (a
    /// tile taken and put down where it was) is not one to undo.
    pub fn record(&mut self, pocket: &Pocket) {
        if self.before.last().is_some_and(|(last, _)| last.is(pocket)) {
            return;
        }
        self.before.push((Snapshot::of(pocket), self.grown));
        if self.before.len() > MOST {
            self.before.remove(0);
        }
    }

    /// The last gesture recorded forgotten when `pocket` is as it was
    /// before it: it changed nothing.
    pub fn settle(&mut self, pocket: &Pocket) {
        if self.before.last().is_some_and(|(last, _)| last.is(pocket)) {
            self.before.pop();
        }
    }

    /// The pocket before the last gesture, to restore; `None` with
    /// nothing to undo.
    pub fn undo(&mut self) -> Option<Snapshot> {
        let (snapshot, grown) = self.before.pop()?;
        self.grown = grown;
        Some(snapshot)
    }

    /// The rows and columns the gestures added to the grid in use.
    pub fn grown(&self) -> Grown {
        self.grown
    }

    /// What the gestures added to the grid, now (`Grown::default()` once
    /// the grid is set by hand, a template taken, another pocket used).
    pub fn set_grown(&mut self, grown: Grown) {
        self.grown = grown;
    }

    /// How many gestures can be undone.
    pub fn count(&self) -> usize {
        self.before.len()
    }

    /// The pocket on entry.
    pub fn entry(&self) -> &Snapshot {
        &self.entry
    }

    /// "Tout remettre": `pocket` recorded first (so it can be undone),
    /// then the pocket on entry, to restore; `None` when it is as it was
    /// on entry (nothing to put back, nothing recorded).
    pub fn reset(&mut self, pocket: &Pocket) -> Option<Snapshot> {
        if self.entry.is(pocket) {
            return None;
        }
        self.record(pocket);
        self.grown = Grown::default();
        Some(self.entry.clone())
    }

    /// Whether `pocket` differs from the one on entry.
    pub fn changed(&self, pocket: &Pocket) -> bool {
        !self.entry.is(pocket)
    }
}
