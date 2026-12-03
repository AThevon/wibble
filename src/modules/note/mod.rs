//! One short sticky note, shown on its card in the pocket (its first
//! line) and written in the panel the card opens in place. Saved in its
//! settings, so it is there after a restart. No thread, no permission.

mod strings;

#[cfg(test)]
mod tests;

use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::i18n::{Strings, Tr};
use crate::module::{
    Block, Card, Control, ControlKey, Host, Icon, Input, Module, Page, Panel, Part, Section,
    SheetSize, Shelf, Status, StickyNote, Tile, Tone, Value,
};

/// "Keep a sticky note": the card and its panel.
const ON: ControlKey = ControlKey::new("on");
/// The note itself.
const TEXT: ControlKey = ControlKey::new("text");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("note");

/// The longest note kept, in characters.
pub(crate) const MAX_CHARS: usize = 280;
/// The card's reading holds about two lines of a column...
const READING_CHARS: usize = 32;
/// ...and its detail about two more, smaller.
const DETAIL_CHARS: usize = 52;
/// The editor's height, in lines.
/// The sticky note's sheet, in points.
const SHEET: (f64, f64) = (296.0, 280.0);

/// The note's settings: the switch and the note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct NotePrefs {
    pub(crate) on: bool,
    pub(crate) text: String,
}

impl Default for NotePrefs {
    fn default() -> Self {
        Self {
            on: true,
            text: String::new(),
        }
    }
}

pub struct Note {
    prefs: NotePrefs,
}

impl Note {
    pub fn new() -> Self {
        Self {
            prefs: NotePrefs::default(),
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the sticky note was not saved: {why}");
                let text = host.tr().with("note.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }
}

impl Default for Note {
    fn default() -> Self {
        Self::new()
    }
}

/// The note as it is kept: trimmed, at most `MAX_CHARS` characters.
pub(crate) fn tidy(text: &str) -> String {
    let kept: String = text.trim().chars().take(MAX_CHARS).collect();
    kept.trim_end().to_string()
}

/// The note on its card: its first line as the reading (cut between words
/// with an ellipsis when it is long), the lines after it as the detail
/// (on one line, a dot between them, every run of spaces as one), an
/// ellipsis when there is more still.
pub(crate) fn on_card(text: &str) -> Option<(String, Option<String>)> {
    let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut lines = text.lines().skip_while(|line| line.trim().is_empty());
    let first = flat(lines.next()?);
    let reading = shortened(&first, READING_CHARS);
    let rest = lines
        .map(flat)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        // The dot stays at the end of a line, never starts one.
        .join("\u{a0}· ");
    let detail = (!rest.is_empty()).then(|| shortened(&rest, DETAIL_CHARS));
    Some((reading, detail))
}

/// `text` whole if it holds in `max` characters, else cut between words
/// before them with an ellipsis.
fn shortened(text: &str, max: usize) -> String {
    match split(text, max - 1) {
        (all, None) => all.to_string(),
        (start, Some(_)) => format!("{start}…"),
    }
}

/// `text` cut before its word that would pass `max` characters, and what
/// is left, if anything; a word longer than `max` is cut inside.
fn split(text: &str, max: usize) -> (&str, Option<&str>) {
    let Some((end, _)) = text.char_indices().nth(max) else {
        return (text, None);
    };
    let cut = if text[end..].starts_with(' ') {
        end
    } else {
        text[..end].rfind(' ').filter(|&at| at > 0).unwrap_or(end)
    };
    let (head, tail) = text.split_at(cut);
    (
        head.trim_end(),
        Some(tail.trim_start()).filter(|t| !t.is_empty()),
    )
}

impl Module for Note {
    fn id(&self) -> &'static str {
        "note"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("note.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<NotePrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("note.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
    }

    fn poll(&mut self, _host: &mut dyn Host, _now: Instant) {}

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                if on == self.prefs.on {
                    return;
                }
                self.prefs.on = on;
            }
            (TEXT, Value::Text(text)) => {
                let text = tidy(&text);
                if text == self.prefs.text {
                    return;
                }
                self.prefs.text = text;
                self.save(host);
                host.changed(Part::Cards);
                return;
            }
            _ => return,
        }
        self.save(host);
        host.changed(Part::Settings);
        host.changed(Part::Cards);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("note.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.get("note.on_about").to_string()),
        }];
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Note,
            shelf: Shelf::Tools,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("note.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ]
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("note.title").to_string(),
            about: tr.get("note.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        let (reading, detail) = on_card(&self.prefs.text).unwrap_or_else(|| {
            (
                tr.get("note.empty").to_string(),
                Some(tr.get("note.invite").to_string()),
            )
        });
        vec![Card {
            art: Default::default(),
            key: CARD,
            title: tr.get("note.title").to_string(),
            reading,
            detail,
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        }]
    }

    /// A card placed big: the lines of its text after the first (the
    /// card's reading), each on a line of its own.
    fn card_more(&self, _key: ControlKey, _tr: &Tr) -> Vec<Block> {
        if !self.prefs.on {
            return Vec::new();
        }
        let rest: Vec<&str> = self
            .prefs
            .text
            .lines()
            .skip_while(|line| line.trim().is_empty())
            .skip(1)
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        if rest.is_empty() {
            return Vec::new();
        }
        vec![Block::Say(rest.join("\n"))]
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        // The sheet is the note itself: a sticky note of its own size.
        self.prefs.on.then(|| Panel {
            size: SheetSize::of(SHEET.0, SHEET.1),
            title: tr.get("note.title").to_string(),
            blocks: vec![Block::Note(StickyNote {
                key: TEXT,
                label: tr.get("note.title").to_string(),
                hint: tr.get("note.hint").to_string(),
                value: self.prefs.text.clone(),
                max: MAX_CHARS,
                clear: tr.get("note.clear").to_string(),
            })],
            per_card: Vec::new(),
        })
    }
}
