//! The pocket's edit mode: the pocket edited in place, in its own window
//! (docs/design.md, the edit mode). It stays open until Done (or Esc); a
//! click elsewhere only nudges it. Every gesture is a `PocketEdit` sent
//! at once, so it is saved as it is made; the session keeps the pocket as
//! it was before each one, for Undo and "Put it all back"
//! (`module::pocket::session`).
//!
//! What it draws (`frame`): a `paper2` tray under the grid, so its marks
//! read on any desktop; a "+" on every free cell and, in a free grid
//! while the screen holds more, the crown of "+" over the top and along
//! the right edge (`cells`); each tile's dashed outline and its remove
//! badge, its card live but its buttons off (a click selects it: its
//! settings in a bubble, `bubble`); the bar over it all (`bar`: the
//! pockets, Done, the grid, Tidy, Undo, "Put it all back", the keys, what
//! the screen holds); the picker of what to put in a cell (`picker`, a
//! sheet the pocket floats over itself out of the "+") and the grid's
//! popover (`grid_pop`). Its motion is in `look`, its words in
//! `words`, the pure parts of a tile's drag in `drag`, of the grip, the
//! landings and the keys in `gesture`. What is pure lives in its own
//! modules and is tested.
//!
//! Its gestures (`frame`'s hands): a tile pressed and moved past a few
//! points lifts and follows the pointer, the others making room on
//! springs where it would land (a landing taken once it has been the
//! nearest a moment), a hollow under where it lands; let go, it is put
//! there (`Place`), or home when carried off the pocket. A tile's grip
//! dragged shows the span it snaps to, the others pushed; let go, it
//! takes that size (`SizeOf`). The keys move among the tiles and the
//! "+", Space takes a tile and the arrows move it, Shift and an arrow
//! resize, Delete takes it out, F2 renames the pocket in use.

pub mod bar;
pub mod bubble;
pub mod cells;
pub mod drag;
pub mod frame;
pub mod gesture;
pub mod grid_pop;
pub mod look;
pub mod picker;
pub mod pop;
pub mod spot;
pub mod words;

use std::rc::Rc;

use crate::module::pocket::{
    At, Available, CardId, Grid, Pocket, PocketEdit, Profile, Size, Slot, Solved, Tile,
};
use crate::module::{ControlKey, Input, Shelf};
use crate::ui::design::icons::Icon;
use crate::ui::pocket_editor::Offer;

pub use cells::Target;
pub use frame::EditFrame;
pub use gesture::Key;
pub use words::EditWords;

/// The Ask field's place among the tiles in a bubble or a mark: it has
/// no slot, it is edited like a tile.
pub const FIELD: usize = usize::MAX;

/// What the core hands the edit mode at each render.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditData {
    pub pocket: Pocket,
    /// The profile edited: the one in use.
    pub profile: usize,
    /// Each profile's name, in the user's language.
    pub names: Vec<String>,
    /// How the pocket draws the profile now, in the edit mode.
    pub solved: Solved,
    /// What this screen holds for the grid (as outside the edit mode: its
    /// bar and its tray take no row from the grid, the case may come
    /// down over the head while it is edited; the crown shows only while
    /// the grid is smaller than this).
    pub room: Grid,
    /// The profile edited brought into the grid this screen draws it in,
    /// when that is smaller than its own ([`Self::refit`]): the places the
    /// gestures work with. A gesture sends it first (`PocketEdit::Fit`).
    pub fitted: Option<Profile>,
    /// A module holds a conversation (the brain is on).
    pub brain: bool,
    /// Every card offered now, in pocket order.
    pub offers: Vec<Offer>,
    /// Every card any module can offer, in pocket order.
    pub available: Vec<Available>,
    /// Each module's heading on the Services page.
    pub shelves: Vec<(&'static str, Shelf)>,
    /// Each module's icon.
    pub icons: Vec<(&'static str, Icon)>,
    /// The macOS permission a module needs, in a few words.
    pub permissions: Vec<(&'static str, String)>,
    /// Each module's main switch: what turns it on or off.
    pub switches: Vec<(&'static str, ControlKey)>,
}

impl EditData {
    /// The profile edited, as the edit mode draws and edits it: brought
    /// into the grid this screen holds when that is smaller.
    pub fn profile(&self) -> &Profile {
        self.fitted.as_ref().unwrap_or_else(|| self.saved())
    }

    /// The profile edited, as it is saved.
    pub fn saved(&self) -> &Profile {
        let last = self.pocket.profiles.len().saturating_sub(1);
        &self.pocket.profiles[self.profile.min(last)]
    }

    /// [`Self::fitted`] for the pocket and the room as they are now.
    pub fn refit(&mut self) {
        self.fitted = crate::module::pocket::fit_to(self.saved(), self.room);
    }

    /// The tiles of the profile edited that this screen has no room for.
    pub fn off_screen(&self) -> Vec<usize> {
        self.profile()
            .slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.at.is_none())
            .map(|(index, _)| index)
            .collect()
    }

    /// Whether a module is on now.
    pub fn is_on(&self, module: &str) -> bool {
        self.available
            .iter()
            .find(|a| a.module == module)
            .is_none_or(|a| a.on)
    }

    /// The profile's tile at `slot`.
    pub fn slot(&self, slot: usize) -> Option<&Slot> {
        self.profile().slots.get(slot)
    }

    /// What a card is called: its catalogue's title.
    pub fn title_of(&self, card: &CardId, words: &EditWords) -> String {
        match card.tile() {
            Tile::Chat => words.chat.clone(),
            Tile::Choice => words.choice.clone(),
            Tile::Card => self
                .available
                .iter()
                .find(|a| a.card == *card)
                .map(|a| a.title.clone())
                .or_else(|| {
                    self.offers
                        .iter()
                        .find(|o| o.card == *card)
                        .map(|o| o.title.clone())
                })
                .unwrap_or_else(|| {
                    // A helper this build does not know: its id, said as
                    // a name.
                    let id = card.module();
                    let mut chars = id.chars();
                    chars.next().map_or_else(String::new, |first| {
                        first.to_uppercase().chain(chars).collect()
                    })
                }),
        }
    }

    /// The name of a card's module ("Timer"), for its settings' link.
    pub fn module_name(&self, module: &str) -> String {
        self.available
            .iter()
            .find(|a| a.module == module)
            .map_or_else(|| module.to_string(), |a| a.from.clone())
    }

    /// A module's icon.
    pub fn icon_of(&self, module: &str) -> Option<Icon> {
        self.icons
            .iter()
            .find(|(each, _)| *each == module)
            .map(|(_, icon)| *icon)
    }

    /// The names of `slots`, joined: what a change would take out.
    pub fn names_of(&self, slots: &[Slot], words: &EditWords) -> String {
        slots
            .iter()
            .map(|slot| self.title_of(&slot.card, words))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// What the edit mode calls.
#[derive(Clone)]
pub struct EditHandlers {
    /// A change, sent to the `creature` module (saved at once).
    pub edit: Rc<dyn Fn(PocketEdit)>,
    /// The edit mode ended (Done, Esc, the pocket put away): the core
    /// draws the pocket as it shows again.
    pub done: Rc<dyn Fn()>,
    /// A card's helper's settings ("Timer settings" in its bubble).
    pub settings_of: Rc<dyn Fn(&'static str)>,
    /// An input to a module: a helper the edit mode turned on with its
    /// card turned off again when the card is undone.
    pub input: Rc<dyn Fn(&'static str, Input)>,
}

/// What is open over the edit mode, one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pop {
    /// What to put at a "+" (or the crown's, its row or column shown).
    Picker(Target),
    /// The settings of the tile at this slot ([`FIELD`]: of the Ask
    /// field).
    Bubble(usize),
    /// The grid: free or fixed, the templates, its size by hand.
    Grid,
    /// The keys.
    Help,
}

/// What Esc does in the edit mode, in this order: the keys put away, a
/// pop closed, a tile the keys took put back where it was, else the edit
/// mode ends (keeping what was done).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escape {
    Help,
    Pop,
    Taken,
    End,
}

/// What Esc does with the keys shown or not, a pop open or not, a tile
/// taken or not.
pub fn escape(help: bool, pop: bool, taken: bool) -> Escape {
    if help {
        Escape::Help
    } else if pop {
        Escape::Pop
    } else if taken {
        Escape::Taken
    } else {
        Escape::End
    }
}

/// A moment of the edit mode drawn for the snapshots, its motion still.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditPose {
    /// `t` seconds into the shiver as it begins.
    Shiver(f64),
    /// Calm: nothing moving.
    Calm,
    /// `t` seconds into the nudge of a click elsewhere.
    Nudge(f64),
    /// The tile at this slot selected, its settings open.
    Bubble(usize),
    /// The same, on one of its pages (its sizes...).
    BubblePage(usize, bubble::Page),
    /// The picker open on this "+".
    Picker(Target),
    /// The grid's popover open.
    Grid,
    /// The keys shown.
    Help,
    /// The tile at this slot pressed and lifted, not moved yet.
    Lift(usize),
    /// The tile at this slot dragged over the landing `at`, its dwell
    /// passed: the others made room.
    DragTo { slot: usize, at: At },
    /// The tile dragged let go.
    Drop,
    /// The grip of the tile at this slot dragged to ask for `size`.
    Grip { slot: usize, size: Size },
    /// The keys on the tile at this slot, then these pressed.
    Keys(usize, &'static [Key]),
    /// The name of the pocket at this place being written.
    Rename(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_puts_the_keys_away_then_a_pop_then_a_tile_taken_then_ends() {
        assert_eq!(escape(true, true, true), Escape::Help);
        assert_eq!(escape(false, true, true), Escape::Pop);
        assert_eq!(escape(false, false, true), Escape::Taken);
        assert_eq!(escape(false, false, false), Escape::End);
    }
}
