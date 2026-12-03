//! Every text the edit mode says, read once from the strings in the
//! user's language (`core.pocket.edit.*`, and the pocket's own names):
//! a text with a placeholder other than the creature's name keeps it for
//! the edit mode to fill ([`fill`]).

use crate::i18n::Tr;
use crate::module::pocket::{At, Grid, GridMode, Lead, Size, Tint};
use crate::ui::pocket::help::KeyLine;
pub use crate::ui::pocket_editor::words::fill;

/// The texts, as the edit mode uses them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditWords {
    /// "macOS will ask for {what}".
    pub access: String,
    /// "Add a column on the right, row {n}".
    pub add_column: String,
    pub add_here: String,
    /// "Add a row on top, column {n}".
    pub add_row: String,
    /// "Add a card, {place}".
    pub add_to: String,
    pub back: String,
    pub blocked: String,
    pub chat: String,
    pub chat_brain: String,
    pub chat_ghost: String,
    pub chat_note: String,
    pub chat_one: String,
    pub choice: String,
    pub choice_note: String,
    pub close: String,
    pub columns: String,
    pub comes_here: String,
    pub custom: String,
    pub done: String,
    pub empty: String,
    pub empty_about: String,
    /// "Editing the pocket {pocket}. Done to finish."
    pub entered: String,
    pub fewer_columns: String,
    pub fewer_rows: String,
    pub fixed_about: String,
    pub free_about: String,
    pub gauge: String,
    /// The Ask field, as the edit mode names it.
    pub field: String,
    /// Where it sits: its row in its bubble.
    pub field_at: String,
    /// "Under the cards", "Over the cards".
    pub field_ats: Vec<String>,
    /// It only shows with the brain on.
    pub field_brain: String,
    /// The conversation as a line (the Ask field), first of its sizes.
    pub field_line: String,
    /// The picker's note.
    pub field_note: String,
    /// The brain's settings, from its bubble.
    pub field_settings: String,
    pub ghost_choice: String,
    pub ghost_off: String,
    /// A ghost whose helper is on, with nothing to show yet.
    pub ghost_nothing: String,
    pub grid: String,
    /// "fixed {grid}", "free {grid}".
    pub grid_fixed: String,
    pub grid_free: String,
    pub grid_title: String,
    pub grows: String,
    /// A card in the pocket already, in the picker.
    pub held: String,
    pub icon: String,
    pub keys: String,
    pub keys_title: String,
    pub key_lines: Vec<KeyLine>,
    pub label: String,
    pub lead: String,
    /// "{card} in hand: let go where it goes".
    pub lifted: String,
    pub more_columns: String,
    pub more_rows: String,
    pub new_name: String,
    pub new_pocket: String,
    pub no_room: String,
    pub no_room_chat: String,
    pub nothing_found: String,
    pub off_here: String,
    /// "{n} off this screen: {names}".
    pub off_screen: String,
    pub only_urgent: String,
    pub opens: String,
    /// "row {row}, column {column}".
    pub place: String,
    pub places: String,
    pub pockets: String,
    /// "Back in its place: {card}".
    pub put_back: String,
    /// "Put down: {card}, {place}".
    pub put_down: String,
    pub remove: String,
    /// "Take out {card}".
    pub remove_card: String,
    /// "Takes out {cards}".
    pub removes: String,
    pub rename: String,
    pub reset: String,
    /// "Size of {card}: {size}. Drag to change it".
    pub resize_card: String,
    /// "This screen holds {grid}".
    pub room: String,
    pub rows: String,
    pub saved: String,
    pub search: String,
    /// "{helper} settings".
    pub settings_of: String,
    pub size: String,
    pub still: String,
    pub tag_urgent: String,
    /// "{card} in hand: the arrows move it...".
    pub taken: String,
    /// "{columns} columns, {rows} rows".
    pub template_cards: String,
    /// "{grid}, the chat as a tile".
    pub template_chat: String,
    pub templates: String,
    pub tidy: String,
    pub tidy_about: String,
    pub tint: String,
    pub too_big: String,
    pub turns_on: String,
    pub undo: String,
    pub urgency: String,
    /// The three least urgencies the place for what matters now takes.
    pub urgencies: Vec<String>,
    pub urgent: String,
    /// The shelves' headings, in `Shelf::ALL` order.
    pub shelves: Vec<String>,
    /// Each size's name in a grid, from the pocket's own.
    pub sizes: [String; 5],
    pub leads: Vec<String>,
    pub tints: Vec<String>,
    pub modes: Vec<String>,
    /// The chat templates' names, by id.
    pub templates_named: Vec<(&'static str, String)>,
}

impl EditWords {
    pub fn new(tr: &Tr) -> EditWords {
        let get = |key: &'static str| tr.with(key, &[]);
        // A text that keeps its placeholders for the edit mode to fill.
        let raw = |key: &'static str| tr.get(key).replace("{name}", tr.name());
        let key = |cap: &'static str, does: &'static str| KeyLine {
            cap: tr.get(cap).to_string(),
            does: tr.get(does).to_string(),
        };
        EditWords {
            access: raw("core.pocket.edit.access"),
            add_column: raw("core.pocket.edit.add_column"),
            add_here: get("core.pocket.edit.add_here"),
            add_row: raw("core.pocket.edit.add_row"),
            add_to: raw("core.pocket.edit.add_to"),
            back: get("core.pocket.edit.back"),
            blocked: get("core.pocket.edit.blocked"),
            chat: get("core.pocket.edit.chat"),
            chat_brain: get("core.pocket.edit.chat_brain"),
            chat_ghost: get("core.pocket.edit.chat_ghost"),
            chat_note: get("core.pocket.edit.chat_note"),
            chat_one: get("core.pocket.edit.chat_one"),
            choice: get("core.pocket.edit.choice"),
            choice_note: get("core.pocket.edit.choice_note"),
            close: get("core.pocket.edit.close"),
            columns: get("core.pocket.edit.columns"),
            comes_here: get("core.pocket.edit.comes_here"),
            custom: get("core.pocket.edit.custom"),
            done: get("core.pocket.edit.done"),
            empty: get("core.pocket.edit.empty"),
            empty_about: get("core.pocket.edit.empty_about"),
            entered: raw("core.pocket.edit.entered"),
            fewer_columns: get("core.pocket.edit.fewer_columns"),
            fewer_rows: get("core.pocket.edit.fewer_rows"),
            fixed_about: get("core.pocket.edit.fixed_about"),
            free_about: get("core.pocket.edit.free_about"),
            gauge: get("core.pocket.edit.gauge"),
            field: get("core.pocket.edit.field"),
            field_at: get("core.pocket.edit.field_at"),
            field_ats: crate::module::pocket::AskAt::ALL
                .iter()
                .map(|at| get(at.name_key()))
                .collect(),
            field_brain: get("core.pocket.edit.field_brain"),
            field_line: get("core.pocket.edit.field_line"),
            field_note: get("core.pocket.edit.field_note"),
            field_settings: get("core.pocket.edit.field_settings"),
            ghost_choice: get("core.pocket.edit.ghost_choice"),
            ghost_off: get("core.pocket.edit.ghost_off"),
            ghost_nothing: get("core.pocket.edit.ghost_nothing"),
            grid: get("core.pocket.edit.grid"),
            grid_fixed: raw("core.pocket.edit.grid_fixed"),
            grid_free: raw("core.pocket.edit.grid_free"),
            grid_title: get("core.pocket.edit.grid_title"),
            grows: get("core.pocket.edit.grows"),
            held: get("core.pocket.edit.held"),
            icon: get("core.pocket.edit.icon"),
            keys: get("core.pocket.edit.keys"),
            keys_title: get("core.pocket.keys.title"),
            key_lines: vec![
                key(
                    "core.pocket.edit.key.arrows",
                    "core.pocket.edit.keys.arrows",
                ),
                key(
                    "core.pocket.edit.key.return",
                    "core.pocket.edit.keys.return",
                ),
                key("core.pocket.edit.key.space", "core.pocket.edit.keys.space"),
                key("core.pocket.edit.key.grow", "core.pocket.edit.keys.grow"),
                key(
                    "core.pocket.edit.key.delete",
                    "core.pocket.edit.keys.delete",
                ),
                key("core.pocket.edit.key.undo", "core.pocket.edit.keys.undo"),
                key("core.pocket.edit.key.tab", "core.pocket.edit.keys.tab"),
                key(
                    "core.pocket.edit.key.rename",
                    "core.pocket.edit.keys.rename",
                ),
                key(
                    "core.pocket.edit.key.escape",
                    "core.pocket.edit.keys.escape",
                ),
                key("core.pocket.edit.key.help", "core.pocket.edit.keys.help"),
            ],
            label: get("core.pocket.edit.label"),
            lead: get("core.pocket.edit.lead"),
            lifted: raw("core.pocket.edit.lifted"),
            more_columns: get("core.pocket.edit.more_columns"),
            more_rows: get("core.pocket.edit.more_rows"),
            new_name: get("core.pocket.edit.new_name"),
            new_pocket: get("core.pocket.edit.new_pocket"),
            no_room: get("core.pocket.edit.no_room"),
            no_room_chat: get("core.pocket.edit.no_room_chat"),
            nothing_found: get("core.pocket.edit.nothing_found"),
            off_here: get("core.pocket.edit.off_here"),
            off_screen: raw("core.pocket.edit.off_screen"),
            only_urgent: get("core.pocket.edit.only_urgent"),
            opens: get("core.pocket.edit.opens"),
            place: raw("core.pocket.edit.place"),
            places: get("core.pocket.edit.places"),
            pockets: get("core.pocket.edit.pockets"),
            put_back: raw("core.pocket.edit.put_back"),
            put_down: raw("core.pocket.edit.put_down"),
            remove: get("core.pocket.edit.remove"),
            remove_card: raw("core.pocket.edit.remove_card"),
            removes: raw("core.pocket.edit.removes"),
            rename: get("core.pocket.edit.rename"),
            reset: get("core.pocket.edit.reset"),
            resize_card: raw("core.pocket.edit.resize_card"),
            room: raw("core.pocket.edit.room"),
            rows: get("core.pocket.edit.rows"),
            saved: get("core.pocket.edit.saved"),
            search: get("core.pocket.edit.search"),
            settings_of: raw("core.pocket.edit.settings_of"),
            size: get("core.pocket.edit.size"),
            still: get("core.pocket.edit.still"),
            tag_urgent: get("core.pocket.edit.tag_urgent"),
            taken: raw("core.pocket.edit.taken"),
            template_cards: raw("core.pocket.edit.template_cards"),
            template_chat: raw("core.pocket.edit.template_chat"),
            templates: get("core.pocket.edit.templates"),
            tidy: get("core.pocket.edit.tidy"),
            tidy_about: get("core.pocket.edit.tidy_about"),
            tint: get("core.pocket.edit.tint"),
            too_big: get("core.pocket.edit.too_big"),
            turns_on: get("core.pocket.edit.turns_on"),
            undo: get("core.pocket.edit.undo"),
            urgency: get("core.pocket.edit.urgency"),
            urgencies: vec![
                get("core.pocket.edit.urgency.1"),
                get("core.pocket.edit.urgency.2"),
                get("core.pocket.edit.urgency.3"),
            ],
            urgent: get("core.pocket.edit.urgent"),
            shelves: crate::module::Shelf::ALL
                .iter()
                .map(|shelf| get(shelf.title_key()))
                .collect(),
            sizes: [
                get("core.pocket.size.one"),
                get("core.pocket.size.wide"),
                get("core.pocket.size.tall"),
                get("core.pocket.size.big"),
                get("core.pocket.size.full"),
            ],
            leads: Lead::ALL.iter().map(|lead| lead.name(tr)).collect(),
            tints: Tint::ALL.iter().map(|tint| tint.name(tr)).collect(),
            modes: GridMode::ALL.iter().map(|mode| mode.name(tr)).collect(),
            templates_named: crate::module::pocket::template::TEMPLATES
                .iter()
                .filter(|t| t.name_key().is_some())
                .map(|t| (t.id, t.name(tr)))
                .collect(),
        }
    }

    /// "row 2, column 3" for the cell `at` (counted from one).
    pub fn place_of(&self, at: At) -> String {
        let row = (u32::from(at.row) + 1).to_string();
        let column = (u32::from(at.column) + 1).to_string();
        fill(&self.place, &[("row", &row), ("column", &column)])
    }

    /// The name of `size` in `grid`: one cell, wide, tall, big, full
    /// width, else "3 × 2".
    pub fn size_name(&self, size: Size, grid: Grid) -> String {
        let index = match size.name_key(grid) {
            Some("core.pocket.size.one") => Some(0),
            Some("core.pocket.size.wide") => Some(1),
            Some("core.pocket.size.tall") => Some(2),
            Some("core.pocket.size.big") => Some(3),
            Some("core.pocket.size.full") => Some(4),
            _ => None,
        };
        match index {
            Some(index) => self.sizes[index].clone(),
            None => Grid::any(size.columns, size.rows).label(),
        }
    }

    /// "free 3 × 2", "fixed 4 × 2".
    pub fn grid_is(&self, mode: GridMode, grid: Grid) -> String {
        let text = match mode {
            GridMode::Free => &self.grid_free,
            GridMode::Fixed => &self.grid_fixed,
        };
        fill(text, &[("grid", &grid.label())])
    }

    /// The name of the template `id`: its grid ("3 × 2") for a grid of
    /// cards.
    pub fn template_name(&self, id: &str, grid: Grid) -> String {
        self.templates_named
            .iter()
            .find(|(each, _)| *each == id)
            .map_or_else(|| grid.label(), |(_, name)| name.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, Tr};

    fn tr(lang: Lang) -> Tr {
        Tr::new(lang, &[&crate::i18n::core::STRINGS])
    }

    #[test]
    fn every_word_is_said_in_both_languages_and_keeps_its_placeholders() {
        for lang in [Lang::En, Lang::Fr] {
            let words = EditWords::new(&tr(lang));
            let all = format!("{words:?}");
            assert!(!all.contains("core.pocket"), "{lang:?}: {all}");
            assert!(!all.contains('\u{2014}'), "no em dash");
            assert!(words.place.contains("{row}") && words.place.contains("{column}"));
            assert!(words.room.contains("{grid}"));
            assert_eq!(words.urgencies.len(), 3);
            assert_eq!(words.shelves.len(), crate::module::Shelf::ALL.len());
            assert_eq!(words.key_lines.len(), 10);
            for (word, holds) in [
                (&words.lifted, "{card}"),
                (&words.taken, "{card}"),
                (&words.put_back, "{card}"),
                (&words.put_down, "{place}"),
                (&words.resize_card, "{size}"),
            ] {
                assert!(word.contains(holds), "{lang:?}: {word}");
            }
        }
        let fr = EditWords::new(&tr(Lang::Fr));
        assert_eq!(fr.place_of(At::new(2, 1)), "rangée 2, colonne 3");
        assert_eq!(fr.size_name(Size::BIG, Grid::any(3, 2)), "Grande");
        assert_eq!(
            fr.size_name(Size::full(4), Grid::any(4, 2)),
            "Pleine largeur"
        );
        assert_eq!(fr.size_name(Size::new(3, 2), Grid::any(4, 3)), "3 × 2");
        assert_eq!(fr.grid_is(GridMode::Free, Grid::any(3, 2)), "libre 3 × 2");
        assert_eq!(
            fr.template_name("chat_alone", Grid::any(2, 2)),
            "Discussion seule"
        );
        assert_eq!(fr.template_name("3x2", Grid::any(3, 2)), "3 × 2");
    }
}
