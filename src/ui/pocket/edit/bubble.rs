//! A tile's settings, in a bubble beside it (the side with room, else
//! over the grid): a card's size, what it shows first, its colour, its
//! icon, its gauge, whether it opens with the pocket, its helper's
//! settings and taking it out; a tile "Wibble's choice" its size,
//! whether it is the place for what matters now, what comes there and
//! whether it shows only that; the chat its size; the Ask field
//! ([`super::FIELD`]) where it sits, a chat tile in its place, the
//! brain's settings while the brain is off. A choice of several
//! values opens its options stacked in the bubble, a back pebble over
//! them. Which rows, which options and the change each makes are pure
//! ([`rows`], [`choices`], [`chosen_edit`], [`toggled`]) and tested.

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::FIELD;
use super::pop::{GAP, PAD, PopShell};
use super::{EditData, EditWords};
use crate::module::pocket::{AskAt, Grid, GridMode, Lead, PocketEdit, Size, Tile, Tint, place};
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, PageScroll, Paragraph, PebbleButton, SettingsRow, Surface, Toggle,
};
use crate::ui::pocket_editor::options::{Opt, OptionList};
use crate::ui::pocket_editor::schematic::Glyph;

/// A line of the bubble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Size,
    Lead,
    Tint,
    Icon,
    Gauge,
    Opens,
    /// "Timer settings": the helper's page in the big window.
    Settings,
    Urgent,
    Urgency,
    OnlyUrgent,
    /// The chat's: the one conversation.
    Conversation,
    /// The Ask field's: under the cards or over them.
    At,
    /// The Ask field's while the brain is off: it shows with it, and the
    /// way to its settings.
    Brain,
    Remove,
}

/// What the bubble shows: its rows, or the options of one of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Main,
    Size,
    Lead,
    Tint,
    Urgency,
    /// Where the Ask field sits.
    At,
}

/// The rows of the tile at `slot` ([`FIELD`]: the Ask field's).
pub fn rows(data: &EditData, slot: usize) -> Vec<Row> {
    if slot == FIELD {
        // The conversation's size (a line, or a tile of the grid) needs
        // the brain: a tile is a chat.
        return if data.brain {
            vec![Row::Size, Row::At, Row::Remove]
        } else {
            vec![Row::At, Row::Brain, Row::Remove]
        };
    }
    let Some(tile) = data.slot(slot) else {
        return Vec::new();
    };
    match tile.tile() {
        Tile::Card => vec![
            Row::Size,
            Row::Lead,
            Row::Tint,
            Row::Icon,
            Row::Gauge,
            Row::Opens,
            Row::Settings,
            Row::Remove,
        ],
        Tile::Choice if tile.urgent => vec![
            Row::Size,
            Row::Urgent,
            Row::Urgency,
            Row::OnlyUrgent,
            Row::Remove,
        ],
        Tile::Choice => vec![Row::Size, Row::Urgent, Row::Remove],
        Tile::Chat => vec![Row::Size, Row::Conversation, Row::Remove],
    }
}

/// The page a row opens, for a row of several values.
pub fn opens(row: Row) -> Option<Page> {
    match row {
        Row::Size => Some(Page::Size),
        Row::Lead => Some(Page::Lead),
        Row::Tint => Some(Page::Tint),
        Row::Urgency => Some(Page::Urgency),
        Row::At => Some(Page::At),
        _ => None,
    }
}

/// The grid the tile's sizes are counted in: the grid drawn.
fn grid_of(data: &EditData) -> Grid {
    data.solved.grid
}

/// Every size the tile can take, whatever its size now. In a fixed grid,
/// what fits it; in a free one, what the screen lets the grid grow to
/// (a chat up to all of it, a card's sizes in a grid of two by two at
/// least, its full width that of the grid drawn).
pub fn sizes(data: &EditData, tile: Tile) -> Vec<Size> {
    let drawn = grid_of(data);
    if data.profile().mode != GridMode::Free {
        return place::allowed(tile, drawn);
    }
    let room = data.room.within(Grid::MOST.columns, Grid::MOST.rows);
    let grid = match tile {
        Tile::Chat => room,
        Tile::Card | Tile::Choice => Grid::any(
            drawn.columns.max(2).min(room.columns.max(drawn.columns)),
            drawn.rows.max(2).min(room.rows.max(drawn.rows)),
        ),
    };
    place::allowed(tile, grid)
}

/// The conversation's sizes, the line (the Ask field) first: what the
/// size page of the chat's tile and of the Ask field lists.
fn talk_opts(data: &EditData, words: &EditWords) -> (Vec<Opt>, Vec<Size>) {
    let tiles = sizes(data, Tile::Chat);
    let mut opts = vec![Opt::new(words.field_line.clone()).glyph(Glyph::Line)];
    let (columns, rows) = tiles
        .iter()
        .fold((2, 2), |(c, r), s| (s.columns.max(c), s.rows.max(r)));
    opts.extend(tiles.iter().map(|size| {
        Opt::new(Grid::any(size.columns, size.rows).label()).glyph(Glyph::SizeIn {
            size: *size,
            columns,
            rows,
        })
    }));
    (opts, tiles)
}

/// The options of `page` for the tile at `slot`, and the one it has.
pub fn choices(
    data: &EditData,
    words: &EditWords,
    slot: usize,
    page: Page,
) -> (Vec<Opt>, Option<usize>) {
    if page == Page::At {
        return (
            words.field_ats.iter().map(Opt::new).collect(),
            Some(data.profile().ask_at.index()),
        );
    }
    if page == Page::Size && slot == FIELD {
        return (talk_opts(data, words).0, Some(0));
    }
    let Some(tile) = data.slot(slot) else {
        return (Vec::new(), None);
    };
    let grid = grid_of(data);
    match page {
        Page::Main => (Vec::new(), None),
        Page::Size if tile.tile() == Tile::Chat => {
            let (opts, tiles) = talk_opts(data, words);
            (
                opts,
                tiles.iter().position(|s| *s == tile.size).map(|i| i + 1),
            )
        }
        Page::Size => {
            let sizes = sizes(data, tile.tile());
            let opts = sizes
                .iter()
                .map(|size| {
                    let name = words.size_name(*size, grid);
                    let label = Grid::any(size.columns, size.rows).label();
                    // Its cells under its name, never the same words twice.
                    let note = (name != label).then_some(label);
                    Opt::new(name).note(note).glyph(Glyph::Size(*size))
                })
                .collect();
            (opts, sizes.iter().position(|size| *size == tile.size))
        }
        Page::Lead => (
            words.leads.iter().map(Opt::new).collect(),
            Lead::ALL.iter().position(|lead| *lead == tile.lead),
        ),
        Page::Tint => (
            Tint::ALL
                .iter()
                .zip(&words.tints)
                .map(|(tint, name)| Opt::new(name).glyph(Glyph::Tint(*tint)))
                .collect(),
            Tint::ALL.iter().position(|tint| *tint == tile.tint),
        ),
        Page::Urgency => (
            words.urgencies.iter().map(Opt::new).collect(),
            Some(usize::from(data.profile().urgency.clamp(1, 3)) - 1),
        ),
        Page::At => (Vec::new(), None),
    }
}

/// The change choosing the `index`th option of `page` makes.
pub fn chosen_edit(data: &EditData, slot: usize, page: Page, index: usize) -> Option<PocketEdit> {
    let profile = data.profile;
    if page == Page::At {
        return Some(PocketEdit::AskAt(profile, AskAt::at(index)?));
    }
    if page == Page::Size && slot == FIELD {
        // A tile size: the chat's tile where a card would go, the line
        // gone with it.
        let size = *sizes(data, Tile::Chat).get(index.checked_sub(1)?)?;
        return Some(PocketEdit::ChatAt {
            profile,
            size,
            room: data.room,
        });
    }
    let tile = data.slot(slot)?;
    let edit = match page {
        Page::Main => return None,
        Page::Size if tile.tile() == Tile::Chat => match index.checked_sub(1) {
            // The line: the tile out, the Ask field on, in one gesture.
            None => PocketEdit::BarForChat(profile),
            Some(i) => PocketEdit::SizeOf {
                profile,
                slot,
                size: *sizes(data, Tile::Chat).get(i)?,
                room: data.room,
            },
        },
        Page::Size => PocketEdit::SizeOf {
            profile,
            slot,
            size: *sizes(data, tile.tile()).get(index)?,
            room: data.room,
        },
        Page::Lead => PocketEdit::LeadOf {
            profile,
            slot,
            lead: *Lead::ALL.get(index)?,
        },
        Page::Tint => PocketEdit::TintOf {
            profile,
            slot,
            tint: *Tint::ALL.get(index)?,
        },
        Page::Urgency => PocketEdit::Urgency(profile, u8::try_from(index + 1).ok()?.min(3)),
        Page::At => return None,
    };
    Some(edit)
}

/// What a button row of the Ask field's bubble does: the chat put in its
/// place, or the field taken out.
pub fn field_edit(data: &EditData, row: Row) -> Option<PocketEdit> {
    let profile = data.profile;
    match row {
        Row::Remove => Some(PocketEdit::AskField(profile, false)),
        _ => None,
    }
}

/// Whether a row's switch is on.
pub fn is_on(data: &EditData, slot: usize, row: Row) -> bool {
    let Some(tile) = data.slot(slot) else {
        return false;
    };
    match row {
        Row::Icon => tile.icon,
        Row::Gauge => tile.gauge,
        Row::Opens => data.profile().open.as_ref() == Some(&tile.card),
        Row::Urgent => tile.urgent,
        Row::OnlyUrgent => tile.only_urgent,
        _ => false,
    }
}

/// The change a row's switch turned `on` makes.
pub fn toggled(data: &EditData, slot: usize, row: Row, on: bool) -> Option<PocketEdit> {
    let tile = data.slot(slot)?;
    let profile = data.profile;
    let edit = match row {
        Row::Icon => PocketEdit::IconOf {
            profile,
            slot,
            icon: on,
        },
        Row::Gauge => PocketEdit::GaugeOf {
            profile,
            slot,
            gauge: on,
        },
        Row::Opens => PocketEdit::Open(profile, on.then(|| tile.card.clone())),
        Row::Urgent => PocketEdit::ChoiceOf {
            profile,
            slot,
            urgent: on,
            only_urgent: false,
        },
        Row::OnlyUrgent => PocketEdit::ChoiceOf {
            profile,
            slot,
            urgent: true,
            only_urgent: on,
        },
        _ => return None,
    };
    Some(edit)
}

/// What a row says, and the value a row of several values shows.
fn row_words(data: &EditData, words: &EditWords, slot: usize, row: Row) -> (String, String) {
    let tile = data.slot(slot);
    let grid = grid_of(data);
    let value = |page: Page| {
        let (opts, chosen) = choices(data, words, slot, page);
        chosen
            .and_then(|i| opts.get(i))
            .map(|opt| opt.title.clone())
            .unwrap_or_default()
    };
    match row {
        Row::Size if slot == FIELD => (words.size.clone(), words.field_line.clone()),
        Row::Size => (
            words.size.clone(),
            tile.map(|t| match t.tile() {
                // A chat's tile by its cells: its sizes have no names.
                Tile::Chat => Grid::any(t.size.columns, t.size.rows).label(),
                _ => words.size_name(t.size, grid),
            })
            .unwrap_or_default(),
        ),
        Row::Lead => (words.lead.clone(), value(Page::Lead)),
        Row::Tint => (words.tint.clone(), value(Page::Tint)),
        Row::Urgency => (words.urgency.clone(), value(Page::Urgency)),
        Row::Icon => (words.icon.clone(), String::new()),
        Row::Gauge => (words.gauge.clone(), String::new()),
        Row::Opens => (words.opens.clone(), String::new()),
        Row::Urgent => (words.urgent.clone(), String::new()),
        Row::OnlyUrgent => (words.only_urgent.clone(), String::new()),
        Row::Conversation => (
            if data.brain {
                words.chat_one.clone()
            } else {
                words.chat_brain.clone()
            },
            String::new(),
        ),
        Row::Settings => {
            let module = tile
                .map(|t| t.card.module().to_string())
                .unwrap_or_default();
            let name = data.module_name(&module);
            (
                super::words::fill(&words.settings_of, &[("helper", &name)]),
                String::new(),
            )
        }
        Row::At => (words.field_at.clone(), value(Page::At)),
        Row::Brain => (words.field_brain.clone(), String::new()),
        Row::Remove => (words.remove.clone(), String::new()),
    }
}

/// What the bubble's controls call.
#[derive(Clone)]
pub struct BubbleCalls {
    pub edit: Rc<dyn Fn(PocketEdit)>,
    /// Another page of the bubble.
    pub page: Rc<dyn Fn(Page)>,
    pub settings_of: Rc<dyn Fn(&'static str)>,
    pub close: Rc<dyn Fn()>,
}

/// A tile's bubble.
pub struct BubbleView {
    pub shell: PopShell,
    pub slot: usize,
    pub page: Page,
    /// What is under its heading, scrolling when the room is short.
    scroll: PageScroll,
    parts: Vec<Retained<NSView>>,
    rows: Vec<Retained<SettingsRow>>,
    list: Option<OptionList>,
    note: Option<Retained<Paragraph>>,
    /// The option chosen brought into sight, once.
    revealed: std::cell::Cell<bool>,
}

impl BubbleView {
    /// The bubble of the tile at `slot`, showing `page`.
    pub fn new(
        mtm: MainThreadMarker,
        data: &EditData,
        words: &EditWords,
        slot: usize,
        page: Page,
        calls: BubbleCalls,
    ) -> BubbleView {
        let close = Rc::clone(&calls.close);
        let shell = PopShell::new(mtm, &words.close, move || close());
        let (title, place) = match data.slot(slot) {
            _ if slot == FIELD => (words.field.clone(), String::new()),
            Some(tile) => (
                data.title_of(&tile.card, words),
                tile.at.map(|at| words.place_of(at)).unwrap_or_default(),
            ),
            None => (String::new(), String::new()),
        };
        shell.set_title(&title, &place);
        let scroll = PageScroll::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(200.0, 100.0)),
        );
        scroll.set_edge_fade(14.0);
        shell.body.addSubview(&scroll.view);
        let doc = scroll.document.clone();
        let mut parts: Vec<Retained<NSView>> = Vec::new();
        let mut rows = Vec::new();
        let mut list = None;
        let mut note = None;
        if page == Page::Main {
            for row in super::bubble::rows(data, slot) {
                let (label, value) = row_words(data, words, slot, row);
                let control: Option<Retained<NSView>> = match row {
                    Row::Size | Row::Lead | Row::Tint | Row::Urgency | Row::At => {
                        let button = PebbleButton::new(
                            mtm,
                            ButtonKind::Tab,
                            ButtonContent {
                                label: value.clone(),
                                ..Default::default()
                            },
                        );
                        button.set_surface(Surface::Paper);
                        button.set_trailing_icon(Some(Icon::Chevron));
                        button.set_spoken(Some(&format!("{label}, {value}")));
                        let go = Rc::clone(&calls.page);
                        if let Some(target) = opens(row) {
                            button.set_action(move || go(target));
                        }
                        fit_button(&button);
                        Some(Retained::into_super(button))
                    }
                    Row::Icon | Row::Gauge | Row::Opens | Row::Urgent | Row::OnlyUrgent => {
                        let toggle = Toggle::new(mtm, &label, is_on(data, slot, row));
                        let edit = Rc::clone(&calls.edit);
                        let data = data.clone();
                        toggle.set_action(move |on| {
                            if let Some(change) = toggled(&data, slot, row, on) {
                                edit(change);
                            }
                        });
                        Some(Retained::into_super(toggle))
                    }
                    Row::Settings | Row::Remove => None,
                    Row::Brain => {
                        // It shows with the brain on: said, and the way
                        // there.
                        let line =
                            Paragraph::new(mtm, &label, Role::Small.style(), Token::Ink2, true);
                        note = Some(line.clone());
                        doc.addSubview(&line);
                        let button = PebbleButton::new(
                            mtm,
                            ButtonKind::Tab,
                            ButtonContent {
                                label: words.field_settings.clone(),
                                icon: Some(Icon::External),
                                ..Default::default()
                            },
                        );
                        button.set_surface(Surface::Paper);
                        let settings = Rc::clone(&calls.settings_of);
                        button.set_action(move || settings("brain"));
                        fit_button(&button);
                        doc.addSubview(&button);
                        parts.push(Retained::into_super(button));
                        continue;
                    }
                    Row::Conversation => {
                        let line =
                            Paragraph::new(mtm, &label, Role::Small.style(), Token::Ink2, true);
                        note = Some(line.clone());
                        doc.addSubview(&line);
                        continue;
                    }
                };
                match row {
                    Row::Settings | Row::Remove => {
                        let remove = row == Row::Remove;
                        let icon = if remove { Icon::Minus } else { Icon::External };
                        let button = PebbleButton::new(
                            mtm,
                            ButtonKind::Tab,
                            ButtonContent {
                                label: label.clone(),
                                icon: Some(icon),
                                ..Default::default()
                            },
                        );
                        button.set_surface(Surface::Paper);
                        if slot == FIELD {
                            if let Some(change) = field_edit(data, row) {
                                let edit = Rc::clone(&calls.edit);
                                button.set_action(move || edit(change.clone()));
                            }
                        } else if remove {
                            let edit = Rc::clone(&calls.edit);
                            let profile = data.profile;
                            button
                                .set_action(move || edit(PocketEdit::RemoveCard { profile, slot }));
                        } else if let Some(module) = data
                            .slot(slot)
                            .and_then(|t| module_id(data, t.card.module()))
                        {
                            let settings = Rc::clone(&calls.settings_of);
                            button.set_action(move || settings(module));
                        }
                        fit_button(&button);
                        doc.addSubview(&button);
                        parts.push(Retained::into_super(button));
                    }
                    _ => {
                        let line = SettingsRow::new(mtm, &label, "", control.as_deref());
                        doc.addSubview(&line);
                        rows.push(line);
                    }
                }
            }
        } else {
            let back = PebbleButton::new(
                mtm,
                ButtonKind::Tab,
                ButtonContent {
                    label: words.back.clone(),
                    icon: Some(Icon::Back),
                    ..Default::default()
                },
            );
            back.set_surface(Surface::Paper);
            let go = Rc::clone(&calls.page);
            back.set_action(move || go(Page::Main));
            fit_button(&back);
            doc.addSubview(&back);
            parts.push(Retained::into_super(back));
            let (label, _) = match page {
                Page::Size => row_words(data, words, slot, Row::Size),
                Page::Lead => row_words(data, words, slot, Row::Lead),
                Page::Tint => row_words(data, words, slot, Row::Tint),
                Page::At => row_words(data, words, slot, Row::At),
                _ => row_words(data, words, slot, Row::Urgency),
            };
            let mut options = OptionList::new(mtm, &label, Surface::Paper);
            let (opts, chosen) = choices(data, words, slot, page);
            options.set_options(opts);
            options.select(chosen);
            let edit = Rc::clone(&calls.edit);
            let data = data.clone();
            options.set_action(move |index| {
                if let Some(change) = chosen_edit(&data, slot, page, index) {
                    edit(change);
                }
            });
            doc.addSubview(&options.view);
            list = Some(options);
        }
        BubbleView {
            shell,
            slot,
            page,
            scroll,
            parts,
            rows,
            list,
            note,
            revealed: std::cell::Cell::new(false),
        }
    }

    /// Laid out `width` wide; returns its size.
    pub fn fit(&self, width: f64, most: f64) -> NSSize {
        let inner = width - 2.0 * PAD;
        let top = self.shell.head(width);
        // In the scroll's document, from its top.
        let mut y = 0.0;
        if self.page == Page::Main {
            for row in &self.rows {
                let h = row.fit(inner);
                row.setFrameOrigin(NSPoint::new(0.0, y));
                y += h;
            }
            if let Some(note) = &self.note {
                let h = note.fit(inner);
                note.setFrameOrigin(NSPoint::new(0.0, y + 4.0));
                y += h + GAP;
            }
            y += GAP / 2.0;
            for part in &self.parts {
                let size = part.frame().size;
                part.setFrameOrigin(NSPoint::new(0.0, y));
                y += size.height + GAP / 2.0;
            }
        } else {
            for part in &self.parts {
                let size = part.frame().size;
                part.setFrameOrigin(NSPoint::new(0.0, y));
                y += size.height + GAP;
            }
            if let Some(list) = &self.list {
                let room = (most - top - PAD).max(80.0);
                let mut h = list.fit(inner);
                // Longer than the room: it scrolls, its rows clear of the
                // scroller.
                if y + h > room {
                    h = list.fit(inner - SCROLLER_GUTTER);
                }
                list.view.setFrameOrigin(NSPoint::new(0.0, y));
                y += h + GAP;
            }
        }
        let whole = (y - GAP / 2.0).max(0.0);
        let shown = whole.min((most - top - PAD).max(80.0)).ceil();
        self.scroll.view.setFrame(NSRect::new(
            NSPoint::new(PAD, top),
            NSSize::new(inner, shown),
        ));
        self.scroll.finish(whole);
        // The option chosen in sight when the page opens.
        if !self.revealed.replace(true)
            && let Some(list) = &self.list
            && let Some(row) = list.rows().iter().find(|row| row.is_selected())
        {
            let at = list.view.frame().origin.y + row.frame().origin.y;
            let bottom = at + row.frame().size.height;
            if bottom > shown {
                self.scroll.scroll_to(bottom - shown + GAP);
            }
        }
        self.shell.finish(width, top + shown + PAD)
    }
}

/// A module's id as the core knows it, `'static`.
fn module_id(data: &EditData, module: &str) -> Option<&'static str> {
    data.available
        .iter()
        .find(|a| a.module == module)
        .map(|a| a.module)
}

fn fit_button(button: &PebbleButton) {
    button.setFrameSize(NSSize::new(
        button.fitting_width(),
        ButtonKind::Tab.view_height(),
    ));
}

/// Room left on the right of a list that scrolls, for the scroller.
const SCROLLER_GUTTER: f64 = 14.0;

/// The least a pop beside its tile is wide, the least one over or under
/// it is tall: less, it goes elsewhere.
pub const NARROWEST: f64 = 280.0;
pub const SHORTEST: f64 = 160.0;

/// Where a pop goes about its tile, and how big it may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopSpot {
    pub side: Side,
    /// As wide as this, as tall as `most` at most.
    pub width: f64,
    pub most: f64,
}

/// A side of a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Above,
    Below,
}

/// Where a pop `full` wide goes about `tile` within `bounds` (y-up),
/// never past them (the case never grows for it) and never over the tile
/// while there is room elsewhere: on its right, else its left, at full
/// width; else over or under it (where there is more room), as tall as
/// that room; else beside it on the wider side, narrower, over its
/// neighbours; else against the edge on that side, over as little of it
/// as can be.
pub fn spot_for(full: f64, tile: NSRect, bounds: NSRect, gap: f64) -> PopSpot {
    let full = full.min(bounds.size.width);
    let right = bounds.origin.x + bounds.size.width - (tile.origin.x + tile.size.width + gap);
    let left = tile.origin.x - gap - bounds.origin.x;
    let above = bounds.origin.y + bounds.size.height - (tile.origin.y + tile.size.height + gap);
    let below = tile.origin.y - gap - bounds.origin.y;
    let tall = bounds.size.height;
    let beside = |side: Side, width: f64| PopSpot {
        side,
        width,
        most: tall,
    };
    if right >= full {
        return beside(Side::Right, full);
    }
    if left >= full {
        return beside(Side::Left, full);
    }
    if above.max(below) >= SHORTEST {
        let (side, most) = if above >= below {
            (Side::Above, above)
        } else {
            (Side::Below, below)
        };
        return PopSpot {
            side,
            width: full,
            most,
        };
    }
    if right.max(left) >= NARROWEST {
        return if right >= left {
            beside(Side::Right, right)
        } else {
            beside(Side::Left, left)
        };
    }
    // Room nowhere: against the edge on the wider side, over as little
    // of the tile as can be.
    if right >= left {
        beside(Side::Right, full)
    } else {
        beside(Side::Left, full)
    }
}

/// The frame of a pop `size` big at `spot` about `tile` within `bounds`:
/// beside it, its top at the tile's top; over or under it, centred on it;
/// kept inside.
pub fn frame_for(spot: PopSpot, size: NSSize, tile: NSRect, bounds: NSRect, gap: f64) -> NSRect {
    let centred = tile.origin.x + (tile.size.width - size.width) / 2.0;
    let x = match spot.side {
        Side::Right => tile.origin.x + tile.size.width + gap,
        Side::Left => tile.origin.x - gap - size.width,
        Side::Above | Side::Below => centred,
    };
    let top = tile.origin.y + tile.size.height;
    let y = match spot.side {
        Side::Above => top + gap,
        Side::Below => tile.origin.y - gap - size.height,
        Side::Right | Side::Left => top - size.height,
    };
    let max_x = bounds.origin.x + bounds.size.width - size.width;
    let max_y = bounds.origin.y + bounds.size.height - size.height;
    let x = x.min(max_x).max(bounds.origin.x);
    let y = y.min(max_y).max(bounds.origin.y);
    NSRect::new(NSPoint::new(x.round(), y.round()), size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::pocket::{At, CardId, Pocket, Profile, Size, Slot, Solved};

    fn data(slots: Vec<Slot>) -> EditData {
        let profile = Profile {
            id: "p".into(),
            grid: Grid::any(3, 2),
            slots,
            urgency: 2,
            ..Profile::default()
        };
        EditData {
            pocket: Pocket {
                active: "p".into(),
                profiles: vec![profile],
                ..Pocket::default()
            },
            solved: Solved {
                grid: Grid::any(3, 2),
                ..Solved::default()
            },
            room: Grid::any(4, 3),
            ..EditData::default()
        }
    }

    fn card(at: (u8, u8)) -> Slot {
        Slot::at(
            CardId::parse("timer/timer").unwrap(),
            At::new(at.0, at.1),
            Size::ONE,
        )
    }

    #[test]
    fn each_kind_of_tile_has_its_own_rows() {
        let choice = Slot::at(CardId::choice(0), At::new(1, 0), Size::ONE);
        let urgent = Slot {
            urgent: true,
            ..Slot::at(CardId::choice(1), At::new(2, 0), Size::ONE)
        };
        let chat = Slot::at(CardId::chat(), At::new(0, 1), Size::BIG);
        let d = data(vec![card((0, 0)), choice, urgent, chat]);
        assert_eq!(
            rows(&d, 0),
            vec![
                Row::Size,
                Row::Lead,
                Row::Tint,
                Row::Icon,
                Row::Gauge,
                Row::Opens,
                Row::Settings,
                Row::Remove
            ]
        );
        assert_eq!(rows(&d, 1), vec![Row::Size, Row::Urgent, Row::Remove]);
        assert_eq!(
            rows(&d, 2),
            vec![
                Row::Size,
                Row::Urgent,
                Row::Urgency,
                Row::OnlyUrgent,
                Row::Remove
            ]
        );
        assert_eq!(rows(&d, 3), vec![Row::Size, Row::Conversation, Row::Remove]);
        assert!(rows(&d, 9).is_empty());
    }

    #[test]
    fn the_ask_field_has_its_own_rows_and_changes() {
        let mut d = data(vec![card((0, 0))]);
        d.brain = true;
        assert_eq!(rows(&d, FIELD), vec![Row::Size, Row::At, Row::Remove]);
        d.brain = false;
        assert_eq!(rows(&d, FIELD), vec![Row::At, Row::Brain, Row::Remove]);
        assert_eq!(opens(Row::At), Some(Page::At));
        let words = EditWords {
            field_ats: vec!["En bas".into(), "En haut".into()],
            ..EditWords::default()
        };
        let (opts, chosen) = choices(&d, &words, FIELD, Page::At);
        assert_eq!(opts.len(), 2);
        assert_eq!(chosen, Some(0), "under the cards by default");
        assert_eq!(
            chosen_edit(&d, FIELD, Page::At, 1),
            Some(PocketEdit::AskAt(0, AskAt::Top))
        );
        assert_eq!(chosen_edit(&d, FIELD, Page::At, 5), None);
        assert_eq!(
            field_edit(&d, Row::Remove),
            Some(PocketEdit::AskField(0, false))
        );
        assert_eq!(field_edit(&d, Row::Brain), None);
    }

    #[test]
    fn the_conversation_has_one_choice_of_size_the_line_first() {
        let words = EditWords {
            field_line: "Ligne".into(),
            ..EditWords::default()
        };
        // From the Ask field: the line, then every tile size at once.
        let mut d = data(vec![card((0, 0))]);
        d.brain = true;
        let (opts, chosen) = choices(&d, &words, FIELD, Page::Size);
        let titles: Vec<&str> = opts.iter().map(|o| o.title.as_str()).collect();
        // A free grid the screen lets grow to 4 × 3: every chat size in it.
        assert_eq!(
            titles,
            [
                "Ligne", "2 × 2", "2 × 3", "3 × 2", "3 × 3", "4 × 2", "4 × 3"
            ]
        );
        assert_eq!(chosen, Some(0), "the line, from the field");
        assert!(opts.iter().all(|o| o.note.is_none()), "no words twice");
        assert_eq!(chosen_edit(&d, FIELD, Page::Size, 0), None, "already");
        assert_eq!(
            chosen_edit(&d, FIELD, Page::Size, 5),
            Some(PocketEdit::ChatAt {
                profile: 0,
                size: Size::new(4, 2),
                room: Grid::any(4, 3),
            })
        );
        assert_eq!(row_words(&d, &words, FIELD, Row::Size).1, "Ligne");
        // From the chat's tile: the same list, its size chosen, the line
        // swapping it for the field in one gesture.
        let chat = Slot::at(CardId::chat(), At::new(0, 0), Size::new(3, 2));
        let d = EditData {
            brain: true,
            ..data(vec![chat])
        };
        let (tile_opts, chosen) = choices(&d, &words, 0, Page::Size);
        assert_eq!(tile_opts.len(), opts.len());
        assert_eq!(chosen, Some(3));
        assert_eq!(
            chosen_edit(&d, 0, Page::Size, 0),
            Some(PocketEdit::BarForChat(0))
        );
        assert_eq!(
            chosen_edit(&d, 0, Page::Size, 5),
            Some(PocketEdit::SizeOf {
                profile: 0,
                slot: 0,
                size: Size::new(4, 2),
                room: Grid::any(4, 3),
            })
        );
        assert_eq!(row_words(&d, &words, 0, Row::Size).1, "3 × 2");
    }

    #[test]
    fn a_tiles_sizes_do_not_depend_on_its_size_now() {
        let words = EditWords::default();
        // A chat 2 × 2 in a pocket drawn 2 × 2 that may grow to 5 × 4:
        // every size up to that, not only the next one.
        let chat = |size| Slot::at(CardId::chat(), At::new(0, 0), size);
        let small = EditData {
            room: Grid::MOST,
            solved: Solved {
                grid: Grid::any(2, 2),
                ..Solved::default()
            },
            ..data(vec![chat(Size::new(2, 2))])
        };
        let mut big = small.clone();
        big.pocket.profiles[0].slots = vec![chat(Size::new(4, 2))];
        big.solved.grid = Grid::any(4, 2);
        let list = |d: &EditData| choices(d, &words, 0, Page::Size).0.len();
        assert_eq!(list(&small), list(&big));
        // The line and the twelve tiles from 2 × 2 to 5 × 4.
        assert_eq!(list(&small), 1 + 4 * 3);
        // A fixed grid: what fits it.
        let mut fixed = small.clone();
        fixed.pocket.profiles[0].mode = GridMode::Fixed;
        assert_eq!(list(&fixed), 2);
    }

    #[test]
    fn the_sizes_are_the_tiles_own_the_chosen_one_marked() {
        let words = EditWords::default();
        let d = data(vec![card((0, 0))]);
        let (opts, chosen) = choices(&d, &words, 0, Page::Size);
        // One cell, wide, tall, big, the grid's full width.
        assert_eq!(opts.len(), 5);
        assert_eq!(chosen, Some(0));
        assert_eq!(
            chosen_edit(&d, 0, Page::Size, 3),
            Some(PocketEdit::SizeOf {
                profile: 0,
                slot: 0,
                size: Size::BIG,
                room: Grid::any(4, 3),
            })
        );
        assert_eq!(
            chosen_edit(&d, 0, Page::Urgency, 2),
            Some(PocketEdit::Urgency(0, 3))
        );
        assert_eq!(chosen_edit(&d, 0, Page::Size, 9), None);
    }

    #[test]
    fn a_switch_turned_makes_its_change() {
        let d = data(vec![card((0, 0))]);
        assert!(is_on(&d, 0, Row::Icon));
        assert!(!is_on(&d, 0, Row::Opens));
        assert_eq!(
            toggled(&d, 0, Row::Opens, true),
            Some(PocketEdit::Open(0, CardId::parse("timer/timer")))
        );
        assert_eq!(
            toggled(&d, 0, Row::Opens, false),
            Some(PocketEdit::Open(0, None))
        );
        assert_eq!(
            toggled(&d, 0, Row::OnlyUrgent, true),
            Some(PocketEdit::ChoiceOf {
                profile: 0,
                slot: 0,
                urgent: true,
                only_urgent: true
            })
        );
        assert_eq!(toggled(&d, 0, Row::Size, true), None);
    }

    #[test]
    fn a_pop_goes_where_it_leaves_its_tile_seen() {
        let bounds = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(800.0, 500.0));
        let size = NSSize::new(300.0, 200.0);
        let tile = NSRect::new(NSPoint::new(20.0, 300.0), NSSize::new(196.0, 100.0));
        let spot = spot_for(300.0, tile, bounds, 8.0);
        assert_eq!(
            (spot.side, spot.width, spot.most),
            (Side::Right, 300.0, 500.0)
        );
        assert_eq!(
            frame_for(spot, size, tile, bounds, 8.0).origin,
            NSPoint::new(224.0, 200.0)
        );
        let tile = NSRect::new(NSPoint::new(560.0, 300.0), NSSize::new(196.0, 100.0));
        let spot = spot_for(300.0, tile, bounds, 8.0);
        assert_eq!(spot.side, Side::Left);
        assert_eq!(frame_for(spot, size, tile, bounds, 8.0).origin.x, 252.0);
        // Too narrow beside: under it, as tall as the room there.
        let narrow = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(420.0, 600.0));
        let tile = NSRect::new(NSPoint::new(16.0, 340.0), NSSize::new(190.0, 100.0));
        let spot = spot_for(300.0, tile, narrow, 8.0);
        assert_eq!((spot.side, spot.most), (Side::Below, 332.0));
        let frame = frame_for(spot, NSSize::new(300.0, 300.0), tile, narrow, 8.0);
        assert!(frame.origin.y + frame.size.height <= tile.origin.y);
        // No room over or under: beside on the wider side, narrower, over
        // the neighbour, never over the tile.
        let short = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(520.0, 300.0));
        let tile = NSRect::new(NSPoint::new(16.0, 100.0), NSSize::new(200.0, 100.0));
        let spot = spot_for(320.0, tile, short, 8.0);
        assert_eq!((spot.side, spot.width), (Side::Right, 296.0));
        let frame = frame_for(spot, NSSize::new(296.0, 280.0), tile, short, 8.0);
        assert!(frame.origin.x >= tile.origin.x + tile.size.width);
        // Narrower still: against the edge on the wider side.
        let tight = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(440.0, 300.0));
        let spot = spot_for(320.0, tile, tight, 8.0);
        assert_eq!((spot.side, spot.width), (Side::Right, 320.0));
        let frame = frame_for(spot, NSSize::new(320.0, 280.0), tile, tight, 8.0);
        assert_eq!(frame.origin.x, 120.0);
        // Never past the bounds.
        let low = NSRect::new(NSPoint::new(20.0, 10.0), NSSize::new(196.0, 60.0));
        let spot = spot_for(300.0, low, bounds, 8.0);
        assert_eq!(frame_for(spot, size, low, bounds, 8.0).origin.y, 0.0);
    }
}
