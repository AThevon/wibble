//! The grids a pocket starts from, pure: the seven grids of cards, then
//! the chat on the right, on top, in the middle, alone (what the chat's
//! arrangements were). A template sets the grid and the chat's place; the
//! tiles there go to the first free places in reading order, down to
//! their least size, and what finds no room is said before ([`plan`]).

use super::place::{self, free_at};
use super::{At, CardId, Grid, Profile, Size, Slot, Tile};

/// A grid to start from, and where the chat goes in it, if anywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Template {
    /// Stable: "2x2", "chat_right"...
    pub id: &'static str,
    pub grid: Grid,
    pub chat: Option<(At, Size)>,
}

impl Template {
    const fn cards(id: &'static str, columns: u8, rows: u8) -> Template {
        Template {
            id,
            grid: Grid::any(columns, rows),
            chat: None,
        }
    }

    const fn chat(id: &'static str, grid: Grid, at: At, size: Size) -> Template {
        Template {
            id,
            grid,
            chat: Some((at, size)),
        }
    }

    /// The key of its name in the core's strings, for one with the chat;
    /// a grid of cards is named by its grid ("3 × 2").
    pub fn name_key(self) -> Option<&'static str> {
        match self.id {
            "chat_right" => Some("core.pocket.template.chat_right"),
            "chat_top" => Some("core.pocket.template.chat_top"),
            "chat_middle" => Some("core.pocket.template.chat_middle"),
            "chat_alone" => Some("core.pocket.template.chat_alone"),
            _ => None,
        }
    }

    /// Its name in the user's language.
    pub fn name(self, tr: &crate::i18n::Tr) -> String {
        self.name_key()
            .map_or_else(|| self.grid.label(), |key| tr.with(key, &[]))
    }

    /// The template saved as `id`.
    pub fn of(id: &str) -> Option<Template> {
        TEMPLATES.iter().find(|t| t.id == id.trim()).copied()
    }
}

/// Every template, the grids of cards first, smallest first.
pub const TEMPLATES: [Template; 11] = [
    Template::cards("2x1", 2, 1),
    Template::cards("2x2", 2, 2),
    Template::cards("2x3", 2, 3),
    Template::cards("3x2", 3, 2),
    Template::cards("3x3", 3, 3),
    Template::cards("4x2", 4, 2),
    Template::cards("4x3", 4, 3),
    Template::chat("chat_right", Grid::any(4, 2), At::new(2, 0), Size::BIG),
    Template::chat("chat_top", Grid::any(3, 3), At::new(0, 0), Size::new(3, 2)),
    Template::chat("chat_middle", Grid::any(4, 2), At::new(1, 0), Size::BIG),
    Template::chat("chat_alone", Grid::any(2, 2), At::new(0, 0), Size::BIG),
];

/// `profile`'s tiles in `template`: the chat at the template's place
/// (added when the profile has none), then the others in reading order,
/// each at the first free place where it fits, else at its least size;
/// a chat the template has no place for is one of them. The tiles kept,
/// at their new places, and those that find no room.
pub fn plan(profile: &Profile, template: &Template) -> (Vec<Slot>, Vec<Slot>) {
    let grid = template.grid;
    let mut kept: Vec<Slot> = Vec::new();
    let mut rest: Vec<Slot> = profile
        .slots
        .iter()
        .filter(|s| s.tile() != Tile::Chat)
        .cloned()
        .collect();
    rest.sort_by_key(|s| {
        let at = s.at.unwrap_or(At::new(u8::MAX, u8::MAX));
        (at.row, at.column)
    });
    let chat = profile.chat().map(|i| profile.slots[i].clone());
    match (template.chat, chat) {
        (Some((at, size)), chat) => kept.push(Slot {
            at: Some(at),
            size,
            ..chat.unwrap_or_else(|| Slot::new(CardId::chat()))
        }),
        (None, Some(chat)) => rest.push(chat),
        (None, None) => {}
    }
    let mut lost = Vec::new();
    let first = |kept: &[Slot], size: Size| {
        (0..grid.rows)
            .flat_map(|row| (0..grid.columns).map(move |column| At::new(column, row)))
            .find(|at| free_at(kept, *at, size, grid, None))
    };
    for mut slot in rest {
        let least = place::least(slot.tile());
        let spot = first(&kept, slot.size)
            .map(|at| (at, slot.size))
            .or_else(|| first(&kept, least).map(|at| (at, least)));
        match spot {
            Some((at, size)) => {
                slot.at = Some(at);
                slot.size = size;
                kept.push(slot);
            }
            None => lost.push(slot),
        }
    }
    (kept, lost)
}
