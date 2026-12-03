//! What to put at a "+": the picker. The pocket floats it over itself as
//! a sheet at its own size, grown out of the "+" as a card's panel grows
//! out of its card (`grow`), the pocket staying still under its veil, and
//! back into the "+" as it closes. In it, the search, then each place
//! and card as a tile, three across under its heading: the places first
//! (the chat, which only shows with the brain on, and "Wibble's choice",
//! the next card or what matters now), then every card any helper can
//! offer under its shelf (your apps, this Mac, little tools). A tile is
//! its module's icon on a chip beside its title, then what it reads now.
//! A card in the pocket already says so under its title, with a check,
//! its tile flat: put here, it moves here rather than shows twice. A
//! helper that is off turns on as its card is put (macOS asks for its
//! access then, never before). A search narrows the tiles, accents and
//! case aside. From the search the arrows move over the tiles (Up and
//! Down by rows, Left and Right in reading order) and Return picks; Esc
//! leaves it, then closes. The groups and the moves are pure ([`groups`],
//! [`step`], [`arrange`]) and tested.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::spot::{self, EditSpot, SpotLook, SpotRow};
use super::{EditData, EditWords, Target};
use crate::module::Shelf;
use crate::module::pocket::{CardId, Direction, Tile, place};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{PageScroll, Paragraph, Pebble, PebbleButton, Surface};
use crate::ui::pocket::grow::Pose;
use crate::ui::settings_page::text_box::{Key, TextBox};
use crate::ui::top_down::TopDownView;

/// The sheet's width: three tiles across.
pub const WIDTH: f64 = 588.0;
/// Inside the sheet, around what it holds; between its parts.
const PAD: f64 = space::PAGE_SIDE;
const GAP: f64 = space::M;
/// Tiles across, and between two, across and down.
pub const COLUMNS: usize = 3;
const TILE_GAP: f64 = space::PEBBLE_GAP;
/// A heading's band over its tiles; after a group's last row.
const HEADING: f64 = 28.0;
const AFTER: f64 = space::S;
/// The most the sheet is tall: past it, its tiles scroll.
const MOST: f64 = 600.0;
/// Round the tiles in their list: room for a ring and a shadow.
const BLEED: f64 = 4.0;

/// What a tile of the picker puts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Chat,
    Choice,
    Card(CardId),
}

impl Pick {
    /// The card it puts in a cell.
    pub fn card(&self) -> CardId {
        match self {
            Pick::Chat => CardId::chat(),
            Pick::Choice => CardId::choice(0),
            Pick::Card(card) => card.clone(),
        }
    }
}

/// A tile of the picker.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub pick: Pick,
    pub title: String,
    pub note: String,
    /// Its card (or the chat) is in the pocket already: put here, it
    /// moves here rather than shows twice.
    pub held: bool,
    /// The note says what the pick sets off (a helper turned on).
    pub warn: bool,
    /// The chat without the brain cannot be put.
    pub enabled: bool,
    pub icon: Option<Icon>,
    /// What its card reads now, for its preview.
    pub reading: Option<String>,
}

/// A heading and its tiles.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub title: String,
    pub entries: Vec<Entry>,
}

/// `text` without its case and its accents, to search in.
pub fn folded(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' | 'ì' => 'i',
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            'ñ' => 'n',
            '’' => '\'',
            other => other,
        })
        .collect()
}

/// The picker's tiles for `data`'s profile, those matching `query` (any
/// word of a title, a helper's name or what a card shows; all of them
/// when empty), under their headings; a heading without a tile is left
/// out.
pub fn groups(
    data: &EditData,
    words: &EditWords,
    query: &str,
    target: Option<Target>,
) -> Vec<Group> {
    let query = folded(query.trim());
    let matches =
        |texts: &[&str]| query.is_empty() || texts.iter().any(|text| folded(text).contains(&query));
    let profile = data.profile();
    let mut out = Vec::new();
    let mut places = Vec::new();
    // One entry for the conversation: put in a cell, its tile there (the
    // line going with it); with none shown, it comes back as the line.
    if matches(&[
        &words.chat,
        &words.chat_note,
        &words.field,
        &words.field_note,
    ]) {
        let has = profile.chat().is_some();
        let none = !has && !profile.ask_field;
        // Two by two at least: put there, does it find a place?
        let fits = none
            || target.is_none_or(|target| {
                place::put(
                    profile,
                    &CardId::chat(),
                    target.at(profile.grid),
                    target.grow(),
                    data.room,
                )
                .is_some()
            });
        places.push(Entry {
            pick: Pick::Chat,
            held: has,
            title: words.chat.clone(),
            note: if !data.brain {
                words.chat_brain.clone()
            } else if none {
                words.field_note.clone()
            } else if !fits {
                words.no_room_chat.clone()
            } else if has {
                words.comes_here.clone()
            } else {
                words.chat_note.clone()
            },
            warn: false,
            enabled: data.brain && fits,
            icon: Some(Icon::Chat),
            reading: None,
        });
    }
    if matches(&[&words.choice, &words.choice_note]) {
        places.push(Entry {
            pick: Pick::Choice,
            held: false,
            title: words.choice.clone(),
            note: words.choice_note.clone(),
            warn: false,
            enabled: true,
            icon: Some(Icon::Day),
            reading: None,
        });
    }
    if !places.is_empty() {
        out.push(Group {
            title: words.places.clone(),
            entries: places,
        });
    }
    let shelf_of = |module: &str| {
        data.shelves
            .iter()
            .find(|(each, _)| *each == module)
            .map(|(_, shelf)| *shelf)
    };
    for (index, shelf) in Shelf::ALL.iter().enumerate() {
        // A helper without a shelf goes with the little tools.
        let tools = *shelf == Shelf::Tools;
        let entries: Vec<Entry> = data
            .available
            .iter()
            .filter(|a| match shelf_of(a.module) {
                Some(each) => each == *shelf,
                None => tools,
            })
            .filter(|a| a.card.tile() == Tile::Card)
            .filter(|a| matches(&[&a.title, &a.from, &a.about]))
            .map(|a| {
                let held = profile.slot_of(&a.card);
                let off = held.is_some_and(|slot| profile.slots[slot].at.is_none());
                let held = held.is_some();
                let access = data
                    .permissions
                    .iter()
                    .find(|(module, _)| *module == a.module)
                    .map(|(_, what)| super::words::fill(&words.access, &[("what", what)]));
                let (note, warn) = if off {
                    (words.off_here.clone(), false)
                } else if held {
                    (words.comes_here.clone(), false)
                } else if !a.on {
                    let note = match &access {
                        Some(access) => format!("{} · {access}", words.turns_on),
                        None => words.turns_on.clone(),
                    };
                    (note, true)
                } else {
                    (a.about.clone(), false)
                };
                let reading = data
                    .offers
                    .iter()
                    .find(|o| o.card == a.card)
                    .map(|o| o.reading.clone())
                    .filter(|r| !r.is_empty());
                Entry {
                    pick: Pick::Card(a.card.clone()),
                    title: a.title.clone(),
                    note,
                    held,
                    warn,
                    enabled: true,
                    icon: data.icon_of(a.module),
                    reading,
                }
            })
            .collect();
        if !entries.is_empty() {
            out.push(Group {
                title: words.shelves.get(index).cloned().unwrap_or_default(),
                entries,
            });
        }
    }
    out
}

/// The tiles of `groups` in order, for the keys.
pub fn flat(groups: &[Group]) -> Vec<&Entry> {
    groups.iter().flat_map(|g| g.entries.iter()).collect()
}

/// The first tile that can be picked.
pub fn first(entries: &[&Entry]) -> usize {
    entries.iter().position(|e| e.enabled).unwrap_or(0)
}

/// What the tile of `entry` shows: its title; its mark when its card is
/// in the pocket already, then what putting it here does; else what
/// putting it sets off, or what it reads now, or what it is.
pub fn tile(entry: &Entry, words: &EditWords) -> SpotRow {
    let card = matches!(entry.pick, Pick::Card(_));
    let note = match &entry.reading {
        Some(reading) if card && !entry.held && !entry.warn => reading.clone(),
        _ => entry.note.clone(),
    };
    SpotRow {
        title: entry.title.clone(),
        note,
        warn: entry.warn,
        icon: entry.icon,
        hollow: !card,
        mark: if entry.held {
            words.held.clone()
        } else {
            String::new()
        },
    }
}

/// What VoiceOver says of a tile: its title, its mark, its note.
pub fn spoken(row: &SpotRow) -> String {
    [&row.title, &row.mark, &row.note]
        .into_iter()
        .filter(|text| !text.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

/// The tiles' rows, each a run of their places in reading order: groups
/// of `sizes` tiles laid `columns` across, each starting its own rows.
pub fn rows(sizes: &[usize], columns: usize) -> Vec<Vec<usize>> {
    let columns = columns.max(1);
    let mut out = Vec::new();
    let mut at = 0;
    for &size in sizes {
        let mut left = size;
        while left > 0 {
            let n = left.min(columns);
            out.push((at..at + n).collect());
            at += n;
            left -= n;
        }
    }
    out
}

/// Where the keys go from the tile `from` among tiles laid in `rows`
/// (`enabled`: which can be picked), `direction`: Left and Right in
/// reading order across the rows; Up and Down to the next row that way,
/// on the same column (the last of a shorter row) or the nearest tile on
/// it that can be picked. Past a tile that cannot be picked; staying put
/// at the edges.
pub fn step(enabled: &[bool], rows: &[Vec<usize>], from: usize, direction: Direction) -> usize {
    let can = |i: usize| enabled.get(i).copied().unwrap_or(false);
    match direction {
        Direction::Left => (0..from).rev().find(|i| can(*i)).unwrap_or(from),
        Direction::Right => (from + 1..enabled.len()).find(|i| can(*i)).unwrap_or(from),
        Direction::Up | Direction::Down => {
            let Some(row) = rows.iter().position(|r| r.contains(&from)) else {
                return from;
            };
            let column = rows[row].iter().position(|i| *i == from).unwrap_or(0);
            let next: Vec<usize> = if direction == Direction::Down {
                (row + 1..rows.len()).collect()
            } else {
                (0..row).rev().collect()
            };
            for r in next {
                let tiles = &rows[r];
                let mut near: Vec<(usize, usize)> = tiles
                    .iter()
                    .enumerate()
                    .map(|(c, i)| (c.abs_diff(column.min(tiles.len() - 1)), *i))
                    .collect();
                near.sort();
                if let Some((_, i)) = near.into_iter().find(|(_, i)| can(*i)) {
                    return i;
                }
            }
            from
        }
    }
}

/// A tile's width in a list `width` wide.
fn tile_width(width: f64) -> f64 {
    ((width - 2.0 * BLEED - (COLUMNS as f64 - 1.0) * TILE_GAP) / COLUMNS as f64)
        .floor()
        .max(1.0)
}

/// Where a list `width` wide lays groups of `sizes` tiles, the tiles
/// `heights` tall (in order), from its top down: each heading's top, each
/// tile's frame (a row as tall as its tallest tile), and its height.
pub fn arrange(sizes: &[usize], heights: &[f64], width: f64) -> (Vec<f64>, Vec<NSRect>, f64) {
    let tile_w = tile_width(width);
    let mut tops = Vec::new();
    let mut frames = Vec::new();
    let mut y = BLEED;
    let mut at = 0;
    for (index, &size) in sizes.iter().enumerate() {
        if index > 0 {
            y += AFTER;
        }
        tops.push(y);
        y += HEADING;
        let mut left = size;
        while left > 0 {
            let n = left.min(COLUMNS);
            let tall = heights[at..at + n].iter().copied().fold(0.0, f64::max);
            for column in 0..n {
                let x = BLEED + column as f64 * (tile_w + TILE_GAP);
                frames.push(NSRect::new(NSPoint::new(x, y), NSSize::new(tile_w, tall)));
            }
            at += n;
            left -= n;
            y += tall;
            if left > 0 {
                y += TILE_GAP;
            }
        }
    }
    (tops, frames, y + BLEED)
}

/// The picker, open on a "+": its sheet, which the pocket floats.
pub struct PickerView {
    /// The sheet's pebble, in the pocket's window: what grows.
    pub sheet: Retained<Pebble>,
    pub target: Target,
    /// Clips what it holds to the pebble while it grows.
    clip: Retained<NSView>,
    /// Its heading, its search and its tiles, at its final size, pinned
    /// to the pebble's top left.
    content: Retained<TopDownView>,
    title: Retained<Paragraph>,
    place: Retained<Paragraph>,
    close: Retained<PebbleButton>,
    search: Retained<TextBox>,
    list: PageScroll,
    empty: Retained<Paragraph>,
    headings: RefCell<Vec<Retained<Paragraph>>>,
    tiles: RefCell<Vec<Retained<EditSpot>>>,
    /// The groups shown, their rows, and the tile the keys are on.
    shown: RefCell<Vec<Group>>,
    rows: RefCell<Vec<Vec<usize>>>,
    active: Cell<usize>,
    data: RefCell<EditData>,
    words: Rc<EditWords>,
    pick: Rc<dyn Fn(Pick)>,
    /// Itself, weakly, for the closures it hands out.
    me: Weak<PickerView>,
    /// Its size once open, and the size it is laid out for now.
    size: Cell<NSSize>,
    laid: Cell<NSSize>,
}

impl PickerView {
    /// A picker for `target` (said `place`), putting what is picked with
    /// `pick`; its close pebble calls `close`.
    pub fn new(
        mtm: MainThreadMarker,
        target: Target,
        place: &str,
        data: &EditData,
        words: Rc<EditWords>,
        pick: Rc<dyn Fn(Pick)>,
        close: Rc<dyn Fn()>,
    ) -> Rc<PickerView> {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let sheet = Pebble::new(
            mtm,
            frame,
            PebbleSize::L,
            Variant::A,
            Token::Paper,
            Elevation::Floating,
        );
        sheet.set_label(&format!("{}, {place}", words.add_here));
        let clip = NSView::initWithFrame(NSView::alloc(mtm), frame);
        clip.setWantsLayer(true);
        if let Some(layer) = clip.layer() {
            layer.setMasksToBounds(true);
        }
        sheet.addSubview(&clip);
        let content = TopDownView::new(mtm, frame);
        clip.addSubview(&content);
        let title = Paragraph::new(
            mtm,
            &words.add_here,
            Role::Title.style().weight(500.0),
            Token::Ink,
            false,
        );
        let place = Paragraph::new(mtm, place, Role::Label.style(), Token::Ink2, false);
        let close_button = PebbleButton::icon_only(mtm, Icon::Close, &words.close);
        close_button.set_surface(Surface::Paper);
        close_button.set_action(move || close());
        let search = TextBox::one_line(mtm, 200.0, &words.search, &words.search, "");
        search.set_on_card();
        let list = PageScroll::new(mtm, frame);
        list.set_edge_fade(14.0);
        let empty = Paragraph::new(
            mtm,
            &words.nothing_found,
            Role::Small.style(),
            Token::Ink2,
            true,
        );
        list.document.addSubview(&empty);
        for view in [
            &*title as &NSView,
            &place,
            &close_button,
            &search,
            &list.view,
        ] {
            content.addSubview(view);
        }
        let view = Rc::new_cyclic(|me: &Weak<PickerView>| PickerView {
            sheet,
            target,
            clip,
            content,
            title,
            place,
            close: close_button,
            search,
            list,
            empty,
            headings: RefCell::new(Vec::new()),
            tiles: RefCell::new(Vec::new()),
            shown: RefCell::new(Vec::new()),
            rows: RefCell::new(Vec::new()),
            active: Cell::new(0),
            data: RefCell::new(data.clone()),
            words,
            pick,
            me: me.clone(),
            size: Cell::new(NSSize::new(0.0, 0.0)),
            laid: Cell::new(NSSize::new(0.0, 0.0)),
        });
        let weak = Rc::downgrade(&view);
        view.search.set_edited(move || {
            if let Some(view) = weak.upgrade() {
                view.refill(true);
            }
        });
        let weak = Rc::downgrade(&view);
        view.search.set_keys(move |key| {
            let Some(view) = weak.upgrade() else {
                return false;
            };
            view.key(key)
        });
        view.refill(true);
        view
    }

    /// The data changed (a card's reading, a helper turned on): the
    /// tiles follow, the search and the tile the keys are on kept.
    pub fn update(&self, data: &EditData) {
        if *self.data.borrow() == *data {
            return;
        }
        self.data.replace(data.clone());
        self.refill(false);
    }

    /// The keyboard in its search field.
    pub fn focus(&self) {
        self.search.focus();
    }

    /// Snapshots: `text` typed in the search.
    pub fn type_search(&self, text: &str) {
        self.search.type_text(text);
        self.refill(true);
    }

    /// A key the search let go of reaching the window (Esc left it): the
    /// arrows and Return still go over the tiles, the pocket under the
    /// veil takes none of them. True when it used it.
    pub fn window_key(&self, event: &NSEvent) -> bool {
        let held = NSEventModifierFlags::Command
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Shift;
        if event.modifierFlags().intersects(held) {
            return false;
        }
        let key = match event.keyCode() {
            123 => Key::Left,
            124 => Key::Right,
            125 => Key::Down,
            126 => Key::Up,
            36 | 76 => Key::Return,
            _ => return false,
        };
        self.key(key)
    }

    /// The arrows and Return, from the search or the window.
    fn key(&self, key: Key) -> bool {
        let shown = self.shown.borrow().clone();
        let entries = flat(&shown);
        if entries.is_empty() {
            return false;
        }
        let direction = match key {
            Key::Up => Direction::Up,
            Key::Down => Direction::Down,
            Key::Left => Direction::Left,
            Key::Right => Direction::Right,
            Key::Return => {
                if let Some(entry) = entries.get(self.active.get()).filter(|e| e.enabled) {
                    (self.pick)(entry.pick.clone());
                }
                return true;
            }
        };
        let enabled: Vec<bool> = entries.iter().map(|e| e.enabled).collect();
        let at = step(&enabled, &self.rows.borrow(), self.active.get(), direction);
        self.active.set(at);
        self.mark();
        self.reveal(at);
        true
    }

    /// The groups made again from the data and the search; `again`: the
    /// keys back on the first tile.
    fn refill(&self, again: bool) {
        let query = self.search.text();
        let groups = groups(&self.data.borrow(), &self.words, &query, Some(self.target));
        if again {
            self.active.set(first(&flat(&groups)));
        }
        let same_shape = {
            let shown = self.shown.borrow();
            shown.len() == groups.len()
                && shown
                    .iter()
                    .zip(&groups)
                    .all(|(a, b)| a.entries.len() == b.entries.len())
        };
        self.rows.replace(rows(
            &groups.iter().map(|g| g.entries.len()).collect::<Vec<_>>(),
            COLUMNS,
        ));
        self.shown.replace(groups);
        if !same_shape {
            self.build();
        } else {
            self.dress();
        }
        self.lay_list();
    }

    /// The headings and tiles made anew.
    fn build(&self) {
        let mtm = MainThreadMarker::new().expect("on the main thread");
        for view in self.headings.take() {
            view.removeFromSuperview();
        }
        for view in self.tiles.take() {
            view.removeFromSuperview();
        }
        let shown = self.shown.borrow();
        let mut headings = Vec::new();
        let mut tiles = Vec::new();
        let mut index = 0;
        for group in shown.iter() {
            let heading =
                Paragraph::new(mtm, &group.title, Role::Label.style(), Token::Ink2, false);
            self.list.document.addSubview(&heading);
            headings.push(heading);
            for entry in &group.entries {
                let tile = EditSpot::new(
                    mtm,
                    SpotLook::Pick {
                        active: false,
                        enabled: entry.enabled,
                    },
                );
                let weak = self.me.clone();
                let at = index;
                tile.set_action(move || {
                    if let Some(view) = weak.upgrade() {
                        view.pick_at(at);
                    }
                });
                self.list.document.addSubview(&tile);
                tiles.push(tile);
                index += 1;
            }
        }
        drop(shown);
        self.headings.replace(headings);
        self.tiles.replace(tiles);
        self.dress();
    }

    /// The tiles' words and which one the keys are on.
    fn dress(&self) {
        let shown = self.shown.borrow();
        let entries = flat(&shown);
        for (heading, group) in self.headings.borrow().iter().zip(shown.iter()) {
            heading.set_text(&group.title);
        }
        for (view, entry) in self.tiles.borrow().iter().zip(&entries) {
            let row = tile(entry, &self.words);
            view.set_label(&spoken(&row));
            view.set_row(row);
        }
        drop(shown);
        self.mark();
    }

    fn mark(&self) {
        let shown = self.shown.borrow();
        let entries = flat(&shown);
        let active = self.active.get();
        for (index, (view, entry)) in self.tiles.borrow().iter().zip(&entries).enumerate() {
            view.set_look(SpotLook::Pick {
                active: index == active,
                enabled: entry.enabled,
            });
        }
    }

    fn pick_at(&self, index: usize) {
        let shown = self.shown.borrow().clone();
        if let Some(entry) = flat(&shown).get(index).filter(|e| e.enabled) {
            (self.pick)(entry.pick.clone());
        }
    }

    /// The tile `index` scrolled into the list's view (with its heading
    /// over the first row of a group).
    fn reveal(&self, index: usize) {
        let tiles = self.tiles.borrow();
        let Some(tile) = tiles.get(index) else {
            return;
        };
        let frame = tile.frame();
        let top = self.list.offset();
        let shown = self.list.visible_height();
        if frame.origin.y - TILE_GAP < top {
            self.list.scroll_to(frame.origin.y - HEADING - BLEED);
        } else if frame.origin.y + frame.size.height + BLEED > top + shown {
            self.list
                .scroll_to(frame.origin.y + frame.size.height + BLEED - shown);
        }
    }

    /// The headings and tiles laid out in the list, as wide as it is.
    fn lay_list(&self) {
        let width = self.list.width().max(1.0);
        let tile_w = tile_width(width);
        let shown = self.shown.borrow();
        let heights: Vec<f64> = flat(&shown)
            .iter()
            .map(|entry| spot::pick_height(&tile(entry, &self.words), tile_w))
            .collect();
        let sizes: Vec<usize> = shown.iter().map(|g| g.entries.len()).collect();
        let (tops, frames, mut height) = arrange(&sizes, &heights, width);
        for (heading, top) in self.headings.borrow().iter().zip(&tops) {
            let h = heading.fit(width - 2.0 * BLEED - 4.0);
            heading.setFrameOrigin(NSPoint::new(BLEED + 2.0, top + HEADING - h - 6.0));
        }
        for (view, frame) in self.tiles.borrow().iter().zip(&frames) {
            view.setFrame(*frame);
        }
        let none = shown.is_empty();
        self.empty.setHidden(!none);
        if none {
            let h = self.empty.fit(width - 2.0 * BLEED - 4.0);
            self.empty
                .setFrameOrigin(NSPoint::new(BLEED + 2.0, BLEED + 8.0));
            height = h + 16.0 + 2.0 * BLEED;
        }
        self.list.finish(height);
    }

    /// Its heading laid out `width` wide: its title beside the close
    /// pebble, where it goes ("row 2, column 3") under it; returns where
    /// the search starts, from its top.
    fn head(&self, width: f64) -> f64 {
        let close = self.close.frame().size;
        let room = (width - 2.0 * PAD - close.width - GAP).max(80.0);
        let title_h = self.title.fit(room);
        let line = title_h.max(close.height);
        self.title
            .setFrameOrigin(NSPoint::new(PAD, PAD + ((line - title_h) / 2.0).round()));
        self.close.setFrameOrigin(NSPoint::new(
            width - PAD - close.width,
            PAD + ((line - close.height) / 2.0).round(),
        ));
        let place_h = self.place.fit(width - 2.0 * PAD);
        self.place
            .setFrameOrigin(NSPoint::new(PAD, PAD + line - 2.0));
        PAD + line - 2.0 + place_h + GAP
    }

    /// Where its list starts, from its top, laid out `width` wide.
    fn list_top(&self, width: f64) -> f64 {
        self.head(width) + self.search.box_height() + GAP - BLEED
    }

    /// The height it takes `width` wide, `room` at most: every tile with
    /// no search (typing never resizes it), up to [`MOST`]; past that its
    /// tiles scroll.
    pub fn fitted(&self, width: f64, room: f64) -> f64 {
        let list_w = width - 2.0 * PAD + 2.0 * BLEED;
        let all = groups(&self.data.borrow(), &self.words, "", Some(self.target));
        let heights: Vec<f64> = flat(&all)
            .iter()
            .map(|entry| spot::pick_height(&tile(entry, &self.words), tile_width(list_w)))
            .collect();
        let sizes: Vec<usize> = all.iter().map(|g| g.entries.len()).collect();
        let (_, _, list) = arrange(&sizes, &heights, list_w);
        let natural = self.list_top(width) + list + PAD - BLEED;
        natural.ceil().min(MOST).min(room).max(1.0)
    }

    /// Its size once open: what it holds laid out for it.
    pub fn set_size(&self, size: NSSize) {
        self.size.set(size);
        self.lay_out(size);
    }

    /// Its heading, its search and its tiles laid out for a sheet of
    /// `size`, the tiles scrolling when they need more.
    fn lay_out(&self, size: NSSize) {
        self.laid.set(size);
        self.content
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        let width = size.width;
        let inner = width - 2.0 * PAD;
        let y = self.head(width);
        let field = self.search.box_height();
        self.search
            .setFrame(NSRect::new(NSPoint::new(PAD, y), NSSize::new(inner, field)));
        let top = y + field + GAP - BLEED;
        self.list.view.setFrame(NSRect::new(
            NSPoint::new(PAD - BLEED, top),
            NSSize::new(
                inner + 2.0 * BLEED,
                (size.height - top - PAD + BLEED).max(1.0),
            ),
        ));
        self.lay_list();
    }

    /// Where the motion stands: the pebble's frame, what it holds laid
    /// out at its final size and pinned to its top left (clipped by it as
    /// it grows, so nothing in it moves or wraps again), faded as `pose`
    /// says.
    pub fn apply(&self, pose: &Pose) {
        self.sheet.setFrame(pose.frame);
        let size = pose.frame.size;
        self.clip
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        let full = self.size.get();
        if self.laid.get() != full {
            self.lay_out(full);
        }
        self.content
            .setFrameOrigin(NSPoint::new(0.0, size.height - self.laid.get().height));
        self.content.setAlphaValue(pose.content);
        self.sheet.setAlphaValue(pose.sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::pocket::{At, Available, Pocket, Profile, Size, Slot};

    fn available(module: &'static str, key: &'static str, title: &str, on: bool) -> Available {
        Available {
            card: CardId::parse(&format!("{module}/{key}")).unwrap(),
            module,
            from: title.to_string(),
            title: title.to_string(),
            about: format!("About {title}"),
            size: Size::ONE,
            on,
            chosen: false,
        }
    }

    fn data(brain: bool, slots: Vec<Slot>) -> EditData {
        let profile = Profile {
            id: "p".into(),
            slots,
            ..Profile::default()
        };
        EditData {
            pocket: Pocket {
                active: "p".into(),
                profiles: vec![profile],
                ..Pocket::default()
            },
            brain,
            available: vec![
                available("timer", "timer", "Minuteur", true),
                available("agenda", "next", "Agenda", false),
                available("battery", "battery", "Batterie", true),
                available("music", "music", "Musique", true),
                available("disk", "disk", "Disque", false),
            ],
            shelves: vec![
                ("timer", Shelf::Tools),
                ("agenda", Shelf::Apps),
                ("battery", Shelf::Mac),
                ("disk", Shelf::Advanced),
            ],
            permissions: vec![("agenda", "Votre calendrier".into())],
            ..EditData::default()
        }
    }

    fn words() -> EditWords {
        EditWords {
            chat: "Discussion".into(),
            chat_note: "2 × 2".into(),
            chat_brain: "Avec le cerveau".into(),
            choice: "Au choix".into(),
            choice_note: "Ce qui compte".into(),
            comes_here: "Vient ici".into(),
            turns_on: "S’allume".into(),
            access: "macOS demandera : {what}".into(),
            places: "Places".into(),
            shelves: vec![
                "Vos apps".into(),
                "Ce Mac".into(),
                "Petits outils".into(),
                "Avancé".into(),
            ],
            ..EditWords::default()
        }
    }

    fn titles(groups: &[Group]) -> Vec<(String, Vec<String>)> {
        groups
            .iter()
            .map(|g| {
                (
                    g.title.clone(),
                    g.entries.iter().map(|e| e.title.clone()).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn the_places_come_first_then_each_shelf_a_helper_without_one_last() {
        let groups = groups(&data(true, vec![]), &words(), "", None);
        assert_eq!(
            titles(&groups),
            vec![
                (
                    "Places".into(),
                    vec!["Discussion".into(), "Au choix".into()]
                ),
                ("Vos apps".into(), vec!["Agenda".into()]),
                ("Ce Mac".into(), vec!["Batterie".into()]),
                (
                    "Petits outils".into(),
                    vec!["Minuteur".into(), "Musique".into()]
                ),
                ("Avancé".into(), vec!["Disque".into()]),
            ]
        );
    }

    #[test]
    fn a_card_held_comes_here_a_helper_off_turns_on_and_says_its_access() {
        let timer = Slot::at(
            CardId::parse("timer/timer").unwrap(),
            At::new(0, 0),
            Size::ONE,
        );
        let groups = groups(&data(true, vec![timer]), &words(), "", None);
        let entries = flat(&groups);
        let of = |title: &str| entries.iter().find(|e| e.title == title).unwrap();
        assert_eq!(of("Minuteur").note, "Vient ici");
        assert!(of("Minuteur").held && !of("Minuteur").warn);
        assert!(!of("Batterie").held);
        let agenda = of("Agenda");
        assert_eq!(agenda.note, "S’allume · macOS demandera : Votre calendrier");
        assert!(agenda.warn);
        assert_eq!(of("Batterie").note, "About Batterie");
    }

    #[test]
    fn one_discussion_entry_the_line_when_nothing_shows() {
        let words = EditWords {
            field_note: "Une ligne".into(),
            ..words()
        };
        let talk = |data: &EditData| {
            groups(data, &words, "", None)
                .first()
                .and_then(|g| g.entries.iter().find(|e| e.pick == Pick::Chat).cloned())
        };
        // The field taken out, no chat: one entry, as the line.
        let mut out = data(true, vec![]);
        out.pocket.profiles[0].ask_field = false;
        let entry = talk(&out).expect("offered");
        assert_eq!(entry.note, "Une ligne");
        assert!(entry.enabled);
        let all = groups(&out, &words, "", None);
        let entries = flat(&all);
        assert_eq!(
            entries.iter().filter(|e| e.pick == Pick::Chat).count(),
            1,
            "never two entries for the conversation"
        );
    }

    #[test]
    fn the_chat_needs_the_brain_and_moves_when_held() {
        let off = groups(&data(false, vec![]), &words(), "", None);
        let chat = &off[0].entries[0];
        assert_eq!(chat.pick, Pick::Chat);
        assert!(!chat.enabled);
        assert_eq!(chat.note, "Avec le cerveau");
        let held = Slot::at(CardId::chat(), At::new(0, 0), Size::BIG);
        let on = groups(&data(true, vec![held]), &words(), "", None);
        assert!(on[0].entries[0].enabled && on[0].entries[0].held);
        assert_eq!(on[0].entries[0].note, "Vient ici");
        // The keys pass over a tile that cannot be picked.
        let entries = flat(&off);
        assert_eq!(first(&entries), 1);
        let enabled: Vec<bool> = entries.iter().map(|e| e.enabled).collect();
        let sizes: Vec<usize> = off.iter().map(|g| g.entries.len()).collect();
        let rows = rows(&sizes, COLUMNS);
        assert_eq!(step(&enabled, &rows, 1, Direction::Left), 1);
        assert_eq!(step(&enabled, &rows, 1, Direction::Right), 2);
        let last = entries.len() - 1;
        assert_eq!(step(&enabled, &rows, last, Direction::Right), last);
    }

    #[test]
    fn each_group_starts_its_rows() {
        assert_eq!(
            rows(&[2, 4, 1], 3),
            vec![vec![0, 1], vec![2, 3, 4], vec![5], vec![6]]
        );
        assert!(rows(&[], 3).is_empty());
    }

    #[test]
    fn the_arrows_go_over_the_tiles_by_rows_and_in_reading_order() {
        // Groups of 2, 4 and 1 tiles, three across.
        let rows = rows(&[2, 4, 1], 3);
        let all = [true; 7];
        let go = |from, direction| step(&all, &rows, from, direction);
        // Down: the same column on the next row, the last of a shorter
        // row, across the groups.
        assert_eq!(go(1, Direction::Down), 3);
        assert_eq!(go(3, Direction::Down), 5);
        assert_eq!(go(4, Direction::Down), 5);
        assert_eq!(go(5, Direction::Down), 6);
        assert_eq!(go(6, Direction::Down), 6, "the last row stays");
        // Up, the same way back.
        assert_eq!(go(6, Direction::Up), 5);
        assert_eq!(go(5, Direction::Up), 2);
        assert_eq!(go(4, Direction::Up), 1);
        assert_eq!(go(0, Direction::Up), 0, "the first row stays");
        // Left and Right in reading order, across the rows.
        assert_eq!(go(1, Direction::Right), 2);
        assert_eq!(go(2, Direction::Left), 1);
        assert_eq!(go(0, Direction::Left), 0);
        assert_eq!(go(6, Direction::Right), 6);
        // A tile that cannot be picked (the chat without the brain): the
        // nearest on its row that can, else the row past it.
        let mut no_chat = all;
        no_chat[0] = false;
        let go = |from, direction| step(&no_chat, &rows, from, direction);
        assert_eq!(go(2, Direction::Up), 1);
        assert_eq!(go(1, Direction::Left), 1);
        let mut lone = [true; 7];
        lone[5] = false;
        assert_eq!(step(&lone, &rows, 3, Direction::Down), 6);
    }

    #[test]
    fn the_tiles_go_three_across_under_their_heading_a_row_as_tall_as_its_tallest() {
        let width = 2.0 * BLEED + 3.0 * 100.0 + 2.0 * TILE_GAP;
        let (tops, frames, height) = arrange(&[2, 4], &[80.0, 96.0, 80.0, 80.0, 80.0, 70.0], width);
        assert_eq!(tops, vec![BLEED, BLEED + HEADING + 96.0 + AFTER]);
        assert_eq!(frames.len(), 6);
        // The first row: as tall as its tallest tile, 100 wide each.
        assert_eq!(frames[0].size, NSSize::new(100.0, 96.0));
        assert_eq!(frames[1].origin.x, BLEED + 100.0 + TILE_GAP);
        // The second group starts its own rows under its heading.
        assert_eq!(frames[2].origin, NSPoint::new(BLEED, tops[1] + HEADING));
        assert_eq!(frames[5].origin.x, BLEED);
        assert_eq!(frames[5].origin.y, tops[1] + HEADING + 80.0 + TILE_GAP);
        assert_eq!(height, frames[5].origin.y + 70.0 + BLEED);
    }

    #[test]
    fn a_tile_says_its_mark_and_what_putting_it_does_else_what_it_reads() {
        let timer = Slot::at(
            CardId::parse("timer/timer").unwrap(),
            At::new(0, 0),
            Size::ONE,
        );
        let mut data = data(true, vec![timer]);
        data.offers = vec![
            crate::ui::pocket_editor::Offer {
                card: CardId::parse("timer/timer").unwrap(),
                title: "Minuteur".into(),
                reading: "25:00".into(),
                urgency: 0,
            },
            crate::ui::pocket_editor::Offer {
                card: CardId::parse("battery/battery").unwrap(),
                title: "Batterie".into(),
                reading: "84 %".into(),
                urgency: 0,
            },
        ];
        let words = EditWords {
            held: "Dans la poche".into(),
            ..words()
        };
        let groups = groups(&data, &words, "", None);
        let entries = flat(&groups);
        let of = |title: &str| tile(entries.iter().find(|e| e.title == title).unwrap(), &words);
        // In the pocket already: its mark, then what putting it here does.
        let timer = of("Minuteur");
        assert_eq!(
            (timer.mark.as_str(), timer.note.as_str()),
            ("Dans la poche", "Vient ici")
        );
        assert_eq!(spoken(&timer), "Minuteur, Dans la poche, Vient ici");
        // On, not held: what it reads now, no mark.
        let battery = of("Batterie");
        assert_eq!((battery.mark.as_str(), battery.note.as_str()), ("", "84 %"));
        // Its helper off: what putting it sets off.
        let agenda = of("Agenda");
        assert!(agenda.warn && agenda.note.starts_with("S’allume"));
        // A place, not a card: its chip dashed.
        assert!(of("Au choix").hollow && !battery.hollow);
    }

    #[test]
    fn the_search_takes_no_account_of_case_or_accents() {
        let groups = groups(&data(true, vec![]), &words(), "BATTE", None);
        assert_eq!(
            titles(&groups),
            vec![("Ce Mac".into(), vec!["Batterie".into()])]
        );
        let groups = super::groups(&data(true, vec![]), &words(), "minuté", None);
        assert_eq!(flat(&groups)[0].title, "Minuteur");
        assert!(super::groups(&data(true, vec![]), &words(), "zzz", None).is_empty());
        assert_eq!(folded("Œuf Été Ça"), "œuf ete ca");
    }
}
