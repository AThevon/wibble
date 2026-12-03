//! Every text the editor says, read once from the strings in the user's
//! language (`core.editor.*` and the pocket's own names, `core.pocket.*`).

use crate::i18n::Tr;
use crate::module::pocket::{Density, Position};

/// The texts, as the editor uses them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub name: String,
    pub name_hint: String,
    /// "Pocket {n}", `{n}` left to fill.
    pub new_name: String,
    pub reset: String,
    pub delete: String,
    pub layout: String,
    pub edit_pocket: String,
    pub edit_pocket_title: String,
    pub needs_brain: String,
    pub density: String,
    pub position: String,
    pub ask_field: String,
    pub opening: String,
    pub opens_on: String,
    pub opens_on_cards: String,
    pub shortcut: String,
    pub shortcut_cards: String,
    pub shortcut_taken: String,
    pub shortcut_keys: String,
    pub shortcut_listening: String,
    pub shortcut_refused: String,
    pub shortcut_change: String,
    pub space: String,
    pub densities: Vec<String>,
    pub positions: Vec<String>,
    pub rename: String,
    pub new_pocket: String,
    pub ask_opens: String,
    pub ask_opens_about: String,
}

/// `text` with `{key}` filled with `value` (the other placeholders kept).
pub fn fill(text: &str, args: &[(&str, &str)]) -> String {
    let mut out = text.to_string();
    for (key, value) in args {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out
}

impl Words {
    pub fn new(tr: &Tr) -> Words {
        let get = |key: &'static str| tr.with(key, &[]);
        // Texts that keep a placeholder for the editor to fill.
        let raw = |key: &'static str| tr.get(key).replace("{name}", tr.name());
        Words {
            name: get("core.editor.name"),
            name_hint: get("core.editor.name_hint"),
            new_name: raw("core.editor.new_name"),
            reset: get("core.editor.reset"),
            delete: get("core.editor.delete"),
            layout: get("core.editor.layout"),
            edit_pocket: get("core.editor.edit_pocket"),
            edit_pocket_title: get("core.editor.edit_pocket_title"),
            needs_brain: get("core.editor.needs_brain"),
            density: get("core.editor.density"),
            position: get("core.editor.position"),
            ask_field: get("core.editor.ask_field"),
            opening: get("core.editor.opening"),
            opens_on: get("core.editor.opens_on"),
            opens_on_cards: get("core.editor.opens_on_cards"),
            shortcut: get("core.editor.shortcut"),
            shortcut_cards: get("core.editor.shortcut_cards"),
            shortcut_taken: get("core.editor.shortcut_taken"),
            shortcut_keys: get("core.editor.shortcut_keys"),
            shortcut_listening: get("core.editor.shortcut_listening"),
            shortcut_refused: get("core.editor.shortcut_refused"),
            shortcut_change: get("core.editor.shortcut_change"),
            space: get("core.pocket.space"),
            densities: Density::ALL.iter().map(|d| d.name(tr)).collect(),
            positions: Position::ALL.iter().map(|p| p.name(tr)).collect(),
            rename: get("core.editor.rename"),
            new_pocket: get("core.editor.new_pocket"),
            ask_opens: get("core.editor.ask_opens"),
            ask_opens_about: get("core.editor.ask_opens_about"),
        }
    }
}
