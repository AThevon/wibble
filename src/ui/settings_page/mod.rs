//! The Settings page: the modules' sections, drawn from their data on the
//! pages of the groups the core arranged (`module::Group`, `module::Page`),
//! one page at a time across the whole width beside the detail view's nav
//! (`terrarium::nav`, which [`SettingsPage::nav`] feeds).
//!
//! A page: a back pebble when it is reached in place (a service's page
//! from its tile, the memories from Memory), its title as a heading, the
//! line that says what it is for, the problems of its modules if any,
//! then each section in turn: its title as a smaller heading when the
//! page holds several, its main switch alone on its card, and under it,
//! only while that switch is on, one card with the other controls (all
//! of them on one card without a main switch). The Services page is its
//! tiles under their shelves' headings ("Your apps", "This Mac", "Little
//! tools", [`tile`]); a tile opens its module's page in place, a tile
//! turned off may be turned on from where it is. Another page replaces
//! the page at once, scrolled to its top: no fade, no scroll under the
//! eyes.
//!
//! Down a card, one row per control, in order: its title, its explanation
//! (`about`), the control at its end (a switch, a text box of one line, a
//! choice of more than two options as its value, which opens a sheet of
//! its options stacked one per line, [`sheet`]; a link's chevron, a
//! fold's), or under it (a choice of two, its options stacked one per
//! line as on the pocket's page; the theme swatches; a text box on a row
//! too narrow to keep it whole at the end). A fold hides the rows it holds
//! until it is opened. A text box's "Saved." goes under it, lined up with
//! its text, in room the row always keeps, so nothing moves when it shows.
//! A `Say` is a note of its own; the `Press` right after it join it and
//! make it a state line (its text in `ink`, its lone button filled unless
//! another note of the card has several), their buttons at its end when
//! every note's buttons on the card fit there, else under it. Other
//! `Press` buttons sit under the row before them when their key's id
//! starts with that row's, else they make a row of their own.
//!
//! What the page shows is first turned into plain data (the entries, each
//! with its pane of [`Row`]s or its tiles; pure, tested). An entry is
//! known by its page (and its module, on a service's page), so the
//! selection holds across renders and languages; a selection gone falls
//! back to the page it was reached from, else to the first page. A new
//! render of the same shapes updates the views in place, so a switch just
//! flipped keeps sliding and a text box keeps its focus; a section's main
//! switch's card keeps its views while the options card under it comes
//! and goes. A text box's "Saved." shows at once, and stays across a new
//! render until another page is chosen.
//!
//! The keyboard: Esc closes a choice's sheet (the keyboard goes back to
//! its row's value), else goes back from a page reached in place (to the
//! tile it came from). VoiceOver is told when the page changes.
//!
//! A section may name a pane the core draws itself (`Control::Pane`): in
//! its place in the pane, that view instead of its cards. The page owns
//! the view (the pocket's editor, [`SettingsPage::pocket_editor`], shown
//! on each page of the Pocket group as that page's part); the core fills it.

pub mod bubble;
pub mod portrait;
pub mod scene;
pub mod sheet;
pub mod swatches;
pub mod text_box;
pub mod tile;
pub mod touches;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, Message};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityLayoutChangedNotification, NSAccessibilityNotificationName,
    NSAccessibilityPostNotification, NSAutoresizingMaskOptions, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::i18n::Tr;
use crate::module::{
    Band, Bubble, Choice, Control, ControlKey, CorePane, Drawings, Group, Input, KindOption, Link,
    Page, PickStyle, Scene, Section, Shelf, Status, Value,
};
use crate::ui::design::Icon;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::card::CardContent;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, Card, PageScroll, Paragraph, PebbleButton, SettingsRow, Surface,
    Toggle,
};
use crate::ui::pocket_editor::options::{Opt, OptionList};
use crate::ui::pocket_editor::schematic::Glyph;
use crate::ui::pocket_editor::{Choose, PageHooks, PocketEditor};
use crate::ui::top_down::TopDownView;
use bubble::BubbleRow;
use portrait::KindsView;
use scene::SceneView;
use sheet::Sheet;
use swatches::ThemeSwatches;
use text_box::TextBox;
use tile::{IconChip, ServiceTile, StateDot, TileContent};

/// How far an AppKit label draws its text in from its edge.
const LABEL_INSET: f64 = 2.0;
/// A choice's sheet fading as the user puts it away.
const SHEET_FADE: f64 = 0.14;
/// The pane: above its heading, under it, between its cards, at its end.
const PANE_TOP: f64 = space::L + space::XS;
const HEADING_GAP: f64 = space::L;
const ABOUT_GAP: f64 = space::XS;
const CARD_GAP: f64 = space::L;
/// Between a service's chip and its page's title.
const CHIP_GAP: f64 = space::S + space::XXS;
/// Under the back pebble, over the heading.
const BACK_GAP: f64 = space::S;
/// Above a section's heading, and under it.
const SECTION_GAP: f64 = space::XL;
const SECTION_HEADING_GAP: f64 = space::S;
const PANE_BOTTOM: f64 = space::XL;
/// The heading: the display face, smaller (22 / 27, 500).
const HEADING_SIZE: (f64, f64) = (22.0, 27.0);
/// The dot before a problem, and the gap after it.
const DOT: f64 = space::DOT;
const DOT_GAP: f64 = space::S;
/// Between a row and what goes under it, and between buttons.
const UNDER_GAP: f64 = space::S;
const BUTTON_GAP: f64 = space::S;
/// Above and below a note's text, and between it and a button at its end.
const ROW_PAD: f64 = space::S + space::XXS;
const ROW_GAP: f64 = space::L;
/// The notes' buttons go at their end while they take at most this share
/// of the row, on every note of the card.
const END_SHARE: f64 = 0.45;
/// A text box of one line sits at its row's end this wide, as a switch
/// does; on a row where that is more than [`END_SHARE`] of it, under the
/// title, as wide.
const LINE_BOX: f64 = 200.0;
/// Between a text box and its "Saved.".
const SAVED_GAP: f64 = space::XS;
/// Between a link's dot of state and its chevron.
const LINK_DOT_GAP: f64 = space::S;
/// The tiles: the narrowest a tile gets before a column goes (its words
/// whole, in French too), the most columns, the gap between two.
const TILE_MIN: f64 = 250.0;
const TILE_COLUMNS: usize = 3;
const TILE_GAP: f64 = space::PEBBLE_GAP;

/// What the user's side sends: the module, and what was done.
pub type SendInput = Rc<dyn Fn(&'static str, Input)>;

/// One group of the page as the core arranged it.
pub struct SettingsGroup<'a> {
    pub group: Group,
    /// "Wibble", "Pocket", "Services", "Privacy".
    pub label: String,
    pub pages: Vec<PlacedPage<'a>>,
}

/// One page of a group as the core arranged it.
pub struct PlacedPage<'a> {
    pub page: Page,
    /// Its title and what it is for, in the user's language.
    pub title: String,
    pub about: String,
    /// What every module gave it, in registry order.
    pub sections: Vec<Placed<'a>>,
}

pub struct Placed<'a> {
    pub module: &'static str,
    pub section: &'a Section,
    /// The module's problem (given with its first section): drawn on the
    /// pane of each of its entries.
    pub problem: Option<&'a str>,
}

/// What one module gave the page: its id, its problem, its sections.
pub struct Given<'a> {
    pub module: &'static str,
    pub problem: Option<&'a str>,
    pub sections: &'a [Section],
}

/// The page's groups in nav order, each with its pages that hold
/// something, in order, each with the sections of every module of `given`
/// in its order (the registry's). A module's problem is given once, with
/// its first section on the page; a page nobody fills, and a group
/// without one, are left out. The core's arrangement, and the snapshots'.
pub fn arrange<'a>(given: &[Given<'a>], tr: &Tr) -> Vec<SettingsGroup<'a>> {
    let mut told = vec![false; given.len()];
    let mut groups = Vec::new();
    for group in Group::ALL {
        let mut pages = Vec::new();
        for &page in group.pages() {
            let mut placed = Vec::new();
            for (i, module) in given.iter().enumerate() {
                for section in module.sections.iter().filter(|s| s.page == page) {
                    let problem = if told[i] {
                        None
                    } else {
                        told[i] = true;
                        module.problem
                    };
                    placed.push(Placed {
                        module: module.module,
                        section,
                        problem,
                    });
                }
            }
            if !placed.is_empty() {
                pages.push(PlacedPage {
                    page,
                    title: tr.with(page.title_key(), &[]),
                    about: page
                        .about_key()
                        .map(|key| tr.with(key, &[]))
                        .unwrap_or_default(),
                    sections: placed,
                });
            }
        }
        if !pages.is_empty() {
            groups.push(SettingsGroup {
                group,
                label: tr.with(group.title_key(), &[]),
                pages,
            });
        }
    }
    groups
}

/// A page of the settings: its page, and on a service's page the module
/// whose section it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntryId {
    pub page: Page,
    pub module: Option<&'static str>,
}

impl EntryId {
    /// The entry of a whole page.
    pub fn page(page: Page) -> EntryId {
        EntryId { page, module: None }
    }

    /// Where `link` goes.
    pub fn of_link(link: Link) -> EntryId {
        match link {
            Link::Page(page) => EntryId::page(page),
            Link::Service(module) => EntryId {
                page: Page::Services,
                module: Some(module),
            },
        }
    }
}

/// One page, with its pane, as data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub id: EntryId,
    pub title: String,
    /// In the nav: not a page reached in place ([`Page::parent`], a
    /// service's page).
    pub listed: bool,
    /// Its back pebble, on a page reached in place.
    pub back: Option<Back>,
    /// On a page of tiles: its tiles under their shelves' headings.
    pub shelves: Vec<ShelfItems>,
    pub pane: Pane,
}

/// Where a page reached in place goes back to, and that page's title.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Back {
    pub to: EntryId,
    pub title: String,
}

/// A shelf of tiles: its heading and its tiles, as data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShelfItems {
    pub shelf: Shelf,
    pub title: String,
    pub tiles: Vec<TileItem>,
}

/// A tile, as data: its module, what it shows, and its main switch while
/// that is off (the tile turns it on).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TileItem {
    pub module: &'static str,
    pub content: TileContent,
    pub turn_on: Option<ControlKey>,
}

/// What the pane shows for an entry, as data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pane {
    pub title: String,
    /// What it is for: the page's line, a service's permission.
    pub about: String,
    /// A service's page: its icon beside the title, and its state under
    /// the line, with its dot and in words.
    pub service: Option<(Icon, Status, String)>,
    /// The problems of its modules, above its cards.
    pub problems: Vec<String>,
    pub sections: Vec<PaneSection>,
}

impl Pane {
    /// The pane the core draws in it, if a section names one.
    pub fn core(&self) -> Option<CorePane> {
        self.sections.iter().find_map(|s| s.core)
    }
}

/// One section of a pane, as data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PaneSection {
    pub module: &'static str,
    /// Its title, over it when the pane holds several.
    pub heading: Option<String>,
    /// The main switch, on its own card.
    pub main: Option<Row>,
    /// The other controls, on the card under it: all of them without a
    /// main switch, none while it is off.
    pub options: Vec<Row>,
    /// The pane the core draws instead, if the section names one.
    pub core: Option<CorePane>,
}

/// A group of pages, as data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EntryGroup {
    pub group: Group,
    pub label: String,
    pub entries: Vec<Entry>,
}

/// A group as the nav lists it: its name, its pages and their titles
/// (those reached in place left out).
#[derive(Clone, Debug, PartialEq)]
pub struct NavItem {
    pub group: Group,
    pub title: String,
    pub pages: Vec<(Page, String)>,
}

/// One row of a card, as data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub module: &'static str,
    /// Empty for a note.
    pub title: String,
    /// The explanation under the title, or a note's text.
    pub about: String,
    pub body: Body,
    /// Its buttons: under it, or at its end for a note when they fit.
    pub presses: Vec<(ControlKey, String)>,
    /// The fold of its card it is under (their order on the card), hidden
    /// until it is opened.
    pub folded: Option<u8>,
    /// The bubble of what its switch makes Wibble do, shown once as the
    /// pointer comes over it.
    pub bubble: Option<Bubble>,
}

/// What a row holds besides its text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Body {
    Note,
    Switch {
        key: ControlKey,
        on: bool,
    },
    Segments {
        key: ControlKey,
        options: Vec<String>,
        chosen: Option<usize>,
    },
    /// One row with the option chosen at its end, opening a sheet.
    Choice {
        key: ControlKey,
        options: Vec<String>,
        chosen: Option<usize>,
        drawings: Drawings,
    },
    Swatches {
        key: ControlKey,
        chosen: Option<usize>,
    },
    /// Options that each say what they are and where they stand, one
    /// per line; none chosen while `chosen` is `None`.
    Stated {
        key: ControlKey,
        options: Vec<Choice>,
        chosen: Option<usize>,
    },
    /// The kinds of wibble, one per line with their portraits.
    Kinds {
        key: ControlKey,
        options: Vec<KindOption>,
        chosen: Option<usize>,
    },
    /// A text box of `lines` (1: at the row's end; more: under the title).
    Write {
        key: ControlKey,
        hint: String,
        value: String,
        lines: u8,
        /// What is typed shows as dots (`Control::Secret`).
        secret: bool,
        /// The most characters it takes, 0 for no limit.
        max: usize,
    },
    /// A way to another page, a dot of state before its chevron when it
    /// has one (a permission's line).
    Link {
        to: Link,
        dot: Option<Status>,
    },
    /// One thing to do: its small button at the row's end.
    Action {
        key: ControlKey,
        button: String,
    },
    /// The line that opens the rows under it (`index`: its order on the
    /// card).
    Fold {
        index: u8,
    },
    /// A little scene the core draws, across the card.
    Scene(Scene),
    /// A line of code or a path, in the fixed-width face.
    Code,
}

impl Row {
    fn note(module: &'static str, text: &str) -> Row {
        Row {
            module,
            title: String::new(),
            about: text.to_string(),
            body: Body::Note,
            presses: Vec::new(),
            folded: None,
            bubble: None,
        }
    }

    /// The id its buttons share, for the `Press` that follow.
    fn key_id(&self) -> Option<&'static str> {
        match &self.body {
            Body::Switch { key, .. }
            | Body::Segments { key, .. }
            | Body::Choice { key, .. }
            | Body::Swatches { key, .. }
            | Body::Kinds { key, .. }
            | Body::Stated { key, .. }
            | Body::Write { key, .. }
            | Body::Action { key, .. } => Some(key.id),
            Body::Note => self.presses.first().map(|(key, _)| key.id),
            Body::Link { .. } | Body::Fold { .. } | Body::Scene(_) | Body::Code => None,
        }
    }

    /// A `Say` still without a button.
    fn is_bare_note(&self) -> bool {
        self.body == Body::Note && !self.about.is_empty() && self.presses.is_empty()
    }

    /// What views it needs, without the values that change in place (on,
    /// chosen, written, explained): two renders of the same shapes keep
    /// their views.
    pub fn shape(&self) -> String {
        let body = match &self.body {
            Body::Note => "note".to_string(),
            Body::Switch { key, .. } => format!("switch {key:?}"),
            Body::Segments { key, options, .. } => format!("segments {key:?} {options:?}"),
            Body::Choice { key, options, .. } => format!("choice {key:?} {options:?}"),
            Body::Swatches { key, .. } => format!("swatches {key:?}"),
            // Their words change in place; their count and which have a
            // line under their name make their height.
            Body::Stated { key, options, .. } => {
                let notes: Vec<_> = options.iter().map(|o| o.note.is_some()).collect();
                format!("stated {key:?} {notes:?}")
            }
            Body::Kinds { key, options, .. } => {
                let ids: Vec<_> = options.iter().map(|o| o.kind).collect();
                format!("kinds {key:?} {ids:?}")
            }
            Body::Write {
                key,
                hint,
                lines,
                secret,
                max,
                ..
            } => format!("write {key:?} {hint:?} {lines} {secret} {max}"),
            Body::Link { to, dot } => format!("link {to:?} {dot:?}"),
            Body::Action { key, button } => format!("action {key:?} {button:?}"),
            Body::Fold { index } => format!("fold {index}"),
            Body::Scene(_) => "scene".to_string(),
            Body::Code => "code".to_string(),
        };
        let presses: Vec<&str> = self.presses.iter().map(|(_, t)| t.as_str()).collect();
        format!(
            "{} {:?} {body} {presses:?} {:?} {:?}",
            self.module, self.title, self.folded, self.bubble
        )
    }

    /// A note of one button: a state and the one thing to do about it,
    /// the button filled. Not a titled one (`Control::State`): its title
    /// is what stands out, its buttons stay quiet.
    fn lone_button(&self) -> bool {
        self.body == Body::Note && self.title.is_empty() && self.presses.len() == 1
    }
}

/// Whether the notes' buttons go at their end on a card `width` wide:
/// each note's buttons (`widths`, theirs with the gaps) take at most
/// [`END_SHARE`] of it. One placement for the whole card.
pub(crate) fn buttons_at_end(widths: &[f64], width: f64) -> bool {
    widths.iter().all(|w| *w <= END_SHARE * width)
}

/// The words the page says of tiles: their permission, their state,
/// their shelves, the button that turns one on.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TileWords {
    pub no_permission: String,
    pub on: String,
    pub off: String,
    pub waiting: String,
    pub shelves: Vec<(Shelf, String)>,
    pub turn_on: String,
    /// The bands' headings ([`Band`]), for those that have one.
    pub bands: Vec<(Band, String)>,
}

impl TileWords {
    fn status(&self, status: Status) -> &str {
        match status {
            Status::On => &self.on,
            Status::Off => &self.off,
            Status::Waiting => &self.waiting,
        }
    }

    fn band(&self, band: Band) -> Option<String> {
        self.bands
            .iter()
            .find(|(each, _)| *each == band)
            .map(|(_, title)| title.clone())
    }

    fn shelf(&self, shelf: Shelf) -> String {
        self.shelves
            .iter()
            .find(|(each, _)| *each == shelf)
            .map(|(_, title)| title.clone())
            .unwrap_or_default()
    }
}

/// The groups, their pages and panes, from what the core arranged: a page
/// of tiles is its tiles, and each of its sections a page of its own,
/// reached in place.
pub(crate) fn entries_of(groups: &[SettingsGroup<'_>], words: &TileWords) -> Vec<EntryGroup> {
    // Each module's problem, for every one of its pages.
    let problem = |module: &str| {
        groups
            .iter()
            .flat_map(|g| g.pages.iter())
            .flat_map(|p| p.sections.iter())
            .find_map(|p| p.problem.filter(|_| p.module == module))
    };
    let problems = |sections: &[&Placed<'_>]| {
        let mut said: Vec<String> = Vec::new();
        for placed in sections {
            if let Some(text) = problem(placed.module)
                && !said.iter().any(|s| s == text)
            {
                said.push(text.to_string());
            }
        }
        said
    };
    let title_of = |page: Page| {
        groups
            .iter()
            .flat_map(|g| g.pages.iter())
            .find(|p| p.page == page)
            .map(|p| p.title.clone())
    };
    groups
        .iter()
        .map(|group| {
            let mut entries = Vec::new();
            for page in &group.pages {
                let id = EntryId::page(page.page);
                let back = page.page.parent().and_then(|parent| {
                    title_of(parent).map(|title| Back {
                        to: EntryId::page(parent),
                        title,
                    })
                });
                let listed = page.page.parent().is_none();
                if page.page.tiles() {
                    entries.push(Entry {
                        id,
                        title: page.title.clone(),
                        listed,
                        back,
                        shelves: shelves_of(&page.sections, words),
                        pane: Pane {
                            title: page.title.clone(),
                            about: page.about.clone(),
                            service: None,
                            problems: Vec::new(),
                            sections: Vec::new(),
                        },
                    });
                    for placed in &page.sections {
                        let section = placed.section;
                        let about = section.tile.as_ref().map_or_else(String::new, |tile| {
                            tile.permission
                                .clone()
                                .unwrap_or_else(|| words.no_permission.clone())
                        });
                        let service = section.tile.as_ref().map(|tile| {
                            (
                                tile.icon,
                                tile.status,
                                words.status(tile.status).to_string(),
                            )
                        });
                        entries.push(Entry {
                            id: EntryId {
                                page: page.page,
                                module: Some(placed.module),
                            },
                            title: section.title.clone(),
                            listed: false,
                            back: Some(Back {
                                to: id,
                                title: page.title.clone(),
                            }),
                            shelves: Vec::new(),
                            pane: Pane {
                                title: section.title.clone(),
                                about,
                                service,
                                problems: problems(&[placed]),
                                sections: vec![section_of(placed, false)],
                            },
                        });
                    }
                    continue;
                }
                let all: Vec<&Placed<'_>> = page.sections.iter().collect();
                entries.push(Entry {
                    id,
                    title: page.title.clone(),
                    listed,
                    back,
                    shelves: Vec::new(),
                    pane: Pane {
                        title: page.title.clone(),
                        about: page.about.clone(),
                        service: None,
                        problems: problems(&all),
                        sections: page_sections(&all, &page.title, words),
                    },
                });
            }
            EntryGroup {
                group: group.group,
                label: group.label.clone(),
                entries,
            }
        })
        .collect()
}

/// The tiles of a page's sections, shelf by shelf in page order, each
/// shelf in registry order; an empty shelf is left out.
fn shelves_of(sections: &[Placed<'_>], words: &TileWords) -> Vec<ShelfItems> {
    Shelf::ALL
        .into_iter()
        .filter_map(|shelf| {
            let tiles: Vec<TileItem> = sections
                .iter()
                .filter_map(|placed| {
                    let section = placed.section;
                    let tile = section.tile.as_ref().filter(|t| t.shelf == shelf)?;
                    Some(TileItem {
                        module: placed.module,
                        content: TileContent {
                            icon: tile.icon,
                            title: section.title.clone(),
                            permission: tile
                                .permission
                                .clone()
                                .unwrap_or_else(|| words.no_permission.clone()),
                            status: tile.status,
                            state: words.status(tile.status).to_string(),
                        },
                        turn_on: section
                            .main_switch()
                            .and_then(|(key, on)| (!on).then_some(key)),
                    })
                })
                .collect();
            (!tiles.is_empty()).then(|| ShelfItems {
                shelf,
                title: words.shelf(shelf),
                tiles,
            })
        })
        .collect()
}

/// The sections of a page, as its pane shows them: each section of its
/// own in registry order, its heading over it when the page holds several
/// (not when it says the page's title again); then each band of the page
/// ([`Band`]) on one card under its heading, its sections' rows in
/// registry order, every switch showing.
fn page_sections(all: &[&Placed<'_>], page_title: &str, words: &TileWords) -> Vec<PaneSection> {
    let several = all.len() > 1;
    let mut sections: Vec<PaneSection> = all
        .iter()
        .filter(|placed| placed.section.band.is_none())
        .map(|placed| {
            let headed = several && placed.section.title != page_title;
            section_of(placed, headed)
        })
        .collect();
    for band in Band::ALL {
        let members: Vec<&&Placed<'_>> = all
            .iter()
            .filter(|placed| placed.section.band == Some(band))
            .collect();
        let Some(first) = members.first() else {
            continue;
        };
        let mut options = Vec::new();
        for placed in &members {
            let section = placed.section;
            let mut rows = rows_of(placed.module, section.controls.iter());
            for row in &mut rows {
                if let Body::Switch { key, .. } = row.body {
                    row.bubble = section.bubble(key);
                }
            }
            options.extend(rows);
        }
        sections.push(PaneSection {
            module: first.module,
            heading: words.band(band),
            main: None,
            options,
            core: None,
        });
    }
    sections
}

/// One section of a pane: its heading when `headed`, its main switch, its
/// other controls while that is on.
fn section_of(placed: &Placed<'_>, headed: bool) -> PaneSection {
    let section = placed.section;
    let module = placed.module;
    // The main switch, when `main` names a switch of the section.
    let main = section.main.and_then(|main| {
        section
            .controls
            .iter()
            .position(|control| matches!(control, Control::Switch { key, .. } if *key == main))
    });
    let (main_row, options) = match main {
        Some(at) => {
            let on = matches!(section.controls[at], Control::Switch { on: true, .. });
            let main_row = rows_of(module, std::iter::once(&section.controls[at])).pop();
            let others = section
                .controls
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != at)
                .map(|(_, control)| control);
            // Off, only its links stay: where its card is, its line on
            // another page (adding the card there turns it on).
            let options = if on {
                rows_of(module, others)
            } else {
                rows_of(
                    module,
                    others.filter(|control| matches!(control, Control::Link { .. })),
                )
            };
            (main_row, options)
        }
        None => (None, rows_of(module, section.controls.iter())),
    };
    // Each switch that makes Wibble do something, with its bubble.
    let bubbled = |mut rows: Vec<Row>| {
        for row in &mut rows {
            if let Body::Switch { key, .. } = row.body {
                row.bubble = section.bubble(key);
            }
        }
        rows
    };
    let main_row = main_row.and_then(|row| bubbled(vec![row]).pop());
    let options = bubbled(options);
    PaneSection {
        module,
        heading: headed.then(|| section.title.clone()),
        main: main_row,
        options,
        core: section.controls.iter().find_map(|control| match control {
            Control::Pane(pane) => Some(*pane),
            _ => None,
        }),
    }
}

/// The rows of `controls`, in order.
pub(crate) fn rows_of<'a>(
    module: &'static str,
    controls: impl IntoIterator<Item = &'a Control>,
) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut folds = 0;
    for control in controls {
        add_control(&mut rows, module, control, None, &mut folds);
    }
    rows
}

fn add_control(
    rows: &mut Vec<Row>,
    module: &'static str,
    control: &Control,
    folded: Option<u8>,
    folds: &mut u8,
) {
    let row = |title: &str, about: &Option<String>, body: Body| Row {
        module,
        title: String::from(title),
        about: about.clone().unwrap_or_default(),
        body,
        presses: Vec::new(),
        folded,
        bubble: None,
    };
    match control {
        Control::Switch {
            key,
            title,
            on,
            about,
        } => rows.push(row(title, about, Body::Switch { key: *key, on: *on })),
        Control::Pick {
            key,
            title,
            options,
            chosen,
            about,
            style,
        } => rows.push(row(
            title,
            about,
            match style {
                PickStyle::Swatches => Body::Swatches {
                    key: *key,
                    chosen: *chosen,
                },
                PickStyle::Segments => Body::Segments {
                    key: *key,
                    options: options.clone(),
                    chosen: *chosen,
                },
                PickStyle::Row(drawings) => Body::Choice {
                    key: *key,
                    options: options.clone(),
                    chosen: *chosen,
                    drawings: *drawings,
                },
            },
        )),
        Control::Write {
            key,
            title,
            hint,
            value,
            about,
            lines,
            max,
        } => rows.push(row(
            title,
            about,
            Body::Write {
                key: *key,
                hint: hint.clone(),
                value: value.clone(),
                lines: (*lines).max(1),
                secret: false,
                max: *max,
            },
        )),
        Control::Secret {
            key,
            title,
            hint,
            about,
        } => rows.push(row(
            title,
            about,
            Body::Write {
                key: *key,
                hint: hint.clone(),
                value: String::new(),
                lines: 1,
                secret: true,
                max: 0,
            },
        )),
        Control::Press { key, title } => {
            // Right after a note of the same module: it joins the note.
            // Else under the row before when their keys start alike.
            let joins = rows.last().is_some_and(|last| {
                last.module == module
                    && last.folded == folded
                    && (last.is_bare_note()
                        || last.key_id().is_some_and(|id| key.id.starts_with(id)))
            });
            match rows.last_mut() {
                Some(last) if joins => last.presses.push((*key, title.clone())),
                _ => {
                    let mut lone = Row::note(module, "");
                    lone.folded = folded;
                    lone.presses.push((*key, title.clone()));
                    rows.push(lone);
                }
            }
        }
        Control::Options {
            key,
            title,
            options,
            chosen,
            about,
        } => rows.push(row(
            title,
            about,
            Body::Stated {
                key: *key,
                options: options.clone(),
                chosen: *chosen,
            },
        )),
        Control::Kinds {
            key,
            title,
            options,
            chosen,
        } => rows.push(row(
            title,
            &None,
            Body::Kinds {
                key: *key,
                options: options.clone(),
                chosen: *chosen,
            },
        )),
        Control::Say(text) => {
            let mut note = Row::note(module, text);
            note.folded = folded;
            rows.push(note);
        }
        // A note with a title: its words under it stay quiet, and the
        // `Press` that follow join it as they join a `Say`.
        Control::State { title, about } => {
            rows.push(row(title, &Some(about.clone()), Body::Note));
        }
        Control::Code(text) => {
            let mut code = Row::note(module, text);
            code.body = Body::Code;
            code.folded = folded;
            rows.push(code);
        }
        // Drawn by the core instead of rows.
        Control::Pane(_) => {}
        Control::Scene(scene) => rows.push(row("", &None, Body::Scene(*scene))),
        Control::Link {
            title,
            about,
            to,
            dot,
        } => rows.push(row(title, about, Body::Link { to: *to, dot: *dot })),
        Control::Action {
            key,
            title,
            about,
            button,
        } => rows.push(row(
            title,
            about,
            Body::Action {
                key: *key,
                button: button.clone(),
            },
        )),
        Control::Fold { title, controls } => {
            let index = *folds;
            *folds += 1;
            // A fold in a fold opens with the one it is in.
            let title = title.clone().unwrap_or_default();
            rows.push(row(&title, &None, Body::Fold { index }));
            for inner in controls {
                add_control(rows, module, inner, Some(folded.unwrap_or(index)), folds);
            }
        }
    }
}

/// The id of the kind chosen among `options` (the first when none is).
fn chosen_kind(options: &[KindOption], chosen: Option<usize>) -> &'static str {
    chosen
        .and_then(|at| options.get(at))
        .or(options.first())
        .map_or("jelly", |o| o.kind)
}

/// Options that say where they stand, as stacked options: the name, its
/// line under it, its state at the end.
fn stated_opts(options: &[Choice]) -> Vec<Opt> {
    options
        .iter()
        .map(|o| {
            Opt::new(o.name.clone())
                .note(o.note.clone())
                .state(o.state.clone())
        })
        .collect()
}

/// The kinds of wibble as stacked options: the portrait, the name, the
/// character under it.
fn kind_opts(options: &[KindOption]) -> Vec<Opt> {
    options
        .iter()
        .map(|o| {
            Opt::new(o.name.clone())
                .portrait(o.kind)
                .note(Some(o.character.clone()))
        })
        .collect()
}

/// A choice's options as its sheet stacks them, with their drawings.
pub(crate) fn choice_opts(options: &[String], drawings: Drawings) -> Vec<Opt> {
    let of = options.len().min(usize::from(u8::MAX)) as u8;
    options
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let opt = Opt::new(title.clone());
            match drawings {
                Drawings::None => opt,
                Drawings::Silhouettes => opt.glyph(Glyph::Silhouette {
                    step: i.min(usize::from(u8::MAX)) as u8,
                    of,
                }),
            }
        })
        .collect()
}

/// The entry `wanted` if it is still there, else the page it is reached
/// from (a service's page gone: the Services page), else the first one
/// listed.
pub(crate) fn pick(groups: &[EntryGroup], wanted: Option<EntryId>) -> Option<EntryId> {
    let first = groups
        .iter()
        .flat_map(|g| g.entries.iter())
        .find(|e| e.listed)
        .map(|e| e.id);
    match wanted {
        Some(wanted) if find(groups, wanted).is_some() => Some(wanted),
        Some(wanted) => Some(listed_for(wanted))
            .filter(|up| *up != wanted && find(groups, *up).is_some())
            .or(first),
        None => first,
    }
}

/// The page whose line the nav selects for `id`: its own, the page it is
/// reached from (Memory for the memories, Services for a service's page).
pub(crate) fn listed_for(id: EntryId) -> EntryId {
    if id.module.is_some() {
        return EntryId::page(id.page);
    }
    match id.page.parent() {
        Some(parent) => EntryId::page(parent),
        None => id,
    }
}

/// The first page of `group`, if it has any.
pub(crate) fn first_of(groups: &[EntryGroup], group: Group) -> Option<EntryId> {
    groups
        .iter()
        .find(|g| g.group == group)
        .and_then(|g| g.entries.iter().find(|e| e.listed))
        .map(|e| e.id)
}

/// The first page of `module` in nav order: its own page from its tile,
/// else the first page that holds one of its sections.
pub(crate) fn first_of_module(groups: &[EntryGroup], module: &str) -> Option<EntryId> {
    let entries = || groups.iter().flat_map(|g| g.entries.iter());
    entries()
        .find(|e| e.id.module == Some(module))
        .or_else(|| {
            entries().find(|e| e.listed && e.pane.sections.iter().any(|s| s.module == module))
        })
        .map(|e| e.id)
}

fn find(groups: &[EntryGroup], id: EntryId) -> Option<&Entry> {
    groups
        .iter()
        .flat_map(|g| g.entries.iter())
        .find(|e| e.id == id)
}

/// The groups as the nav lists them: each with its pages listed, in
/// order.
pub(crate) fn nav_of(groups: &[EntryGroup]) -> Vec<NavItem> {
    groups
        .iter()
        .map(|group| NavItem {
            group: group.group,
            title: group.label.clone(),
            pages: group
                .entries
                .iter()
                .filter(|e| e.listed)
                .map(|e| (e.id.page, e.title.clone()))
                .collect(),
        })
        .filter(|item| !item.pages.is_empty())
        .collect()
}

/// The tiles' shape: their shelves and modules, which their views were
/// built for.
fn tiles_shape(shelves: &[ShelfItems]) -> Vec<String> {
    shelves
        .iter()
        .map(|shelf| {
            let modules: Vec<&str> = shelf.tiles.iter().map(|t| t.module).collect();
            format!("{:?} {:?} {modules:?}", shelf.shelf, shelf.title)
        })
        .collect()
}

/// How many tiles go side by side on a page `width` wide: as many as
/// keep each at least [`TILE_MIN`] wide (two on the window's page), three
/// at most, one at least.
pub(crate) fn tile_columns(width: f64) -> usize {
    let fits = ((width + TILE_GAP) / (TILE_MIN + TILE_GAP)).floor() as usize;
    fits.clamp(1, TILE_COLUMNS)
}

/// The live control of a row.
enum Live {
    None,
    Toggle(Retained<Toggle>),
    /// The options, stacked one per line under the row's title.
    Options(RefCell<OptionList>),
    /// The kinds of wibble: the portrait of the one chosen beside them.
    Kinds(KindsView),
    /// The option chosen, at the row's end: pressed, its sheet (what
    /// opens it, kept for the snapshots).
    Choice(Retained<PebbleButton>, RefCell<Rc<dyn Fn()>>),
    /// The chevron of a link at the row's end (its row keeps it), with
    /// its dot of state when it has one; a fold's (pointing right closed,
    /// down open).
    Link(Option<Retained<StateDot>>),
    /// The button of a row of one thing to do: at its end, under its
    /// title on a row too narrow for both.
    Action(Retained<PebbleButton>),
    Fold(Retained<PebbleButton>),
    Swatches(Retained<ThemeSwatches>),
    /// The box at the row's end, and the line under it that says it saved.
    Text(Retained<TextBox>, Retained<Paragraph>),
}

impl Live {
    /// The control that may go under the row's title, and whether it must:
    /// the swatches and the options always (one per line, under what the
    /// row says), a text box when the row is too narrow for it.
    fn under(&self, width: f64) -> Option<(Retained<NSView>, bool)> {
        match self {
            Live::Options(list) => Some((Retained::into_super(list.borrow().view.clone()), true)),
            Live::Kinds(kinds) => Some((Retained::into_super(kinds.view.clone()), true)),
            Live::Swatches(swatches) => Some((Retained::into_super(swatches.clone()), true)),
            Live::Text(text, _) => Some((
                Retained::into_super(text.clone()),
                text_under(text.lines(), width),
            )),
            Live::Action(button) => Some((
                view_of(button),
                button_under(button.frame().size.width, width),
            )),
            _ => None,
        }
    }
}

/// A row's head: a titled settings row, a note, or a scene across it.
enum Head {
    Row(Retained<SettingsRow>),
    Note(Retained<Paragraph>),
    Scene(Retained<SceneView>),
}

struct RowViews {
    title: String,
    head: Head,
    explanation: RefCell<String>,
    live: Live,
    /// The choice or the swatches went under the title.
    under: Cell<bool>,
    buttons: Vec<Retained<PebbleButton>>,
    /// The fold it is under, hidden while that is closed.
    folded: Option<u8>,
    /// The fold it opens, for a fold's line.
    opens: Option<u8>,
    /// The bubble over it, on a row of reactions.
    bubble: Option<Retained<BubbleRow>>,
}

impl RowViews {
    /// A note's buttons, side by side with their gaps; none for a titled
    /// row (its buttons go under it).
    fn note_buttons_width(&self) -> Option<f64> {
        if !matches!(self.head, Head::Note(_)) || self.buttons.is_empty() {
            return None;
        }
        let widths = self.buttons.iter().map(|b| b.frame().size.width);
        Some(widths.sum::<f64>() + BUTTON_GAP * (self.buttons.len() - 1) as f64)
    }

    /// Its views, to hide while its fold is closed.
    fn views(&self) -> Vec<Retained<NSView>> {
        let mut views = vec![match &self.head {
            Head::Row(row) => view_of(row),
            Head::Note(note) => view_of(note),
            Head::Scene(scene) => view_of(scene),
        }];
        if let Some((control, _)) = self.live.under(f64::MAX) {
            views.push(control);
        }
        if let Live::Text(_, tip) = &self.live {
            views.push(view_of(tip));
        }
        views.extend(self.buttons.iter().map(|b| view_of(b)));
        views.extend(self.bubble.iter().map(|b| view_of(b)));
        views
    }
}

/// A card of the pane and its rows, with the shape they were built for:
/// the section it shows (its place in the pane), and its heading over it
/// when it is the first card of a section with one.
struct CardViews {
    card: Card,
    rows: Vec<RowViews>,
    shape: Vec<String>,
    heading: Option<Retained<Paragraph>>,
}

/// One card's worth of a pane, as data: its section's place, its
/// heading, its rows.
struct CardPlan {
    section: usize,
    heading: Option<String>,
    rows: Vec<Row>,
}

/// A shelf of the Services page as drawn: its heading, its tiles.
struct ShelfViews {
    heading: Retained<Paragraph>,
    tiles: Vec<(&'static str, Retained<ServiceTile>)>,
}

/// The texts the page says itself.
struct Words {
    text_keys: String,
    /// The same for a box of several lines: how to add a line too.
    text_lines_keys: String,
    saved: String,
    /// A fold's line when it has no title of its own.
    more: String,
    tiles: TileWords,
    /// What VoiceOver says of a back pebble, `{page}` its page's title.
    back: String,
    /// The shared screen's captions: the user's, the others'.
    scene: (String, String),
}

struct Inner {
    mtm: MainThreadMarker,
    me: Weak<Inner>,
    root: Retained<TopDownView>,
    pane: PageScroll,
    words: RefCell<Words>,
    /// The last render, its closures, and the page selected.
    groups: RefCell<Vec<EntryGroup>>,
    send: RefCell<Option<SendInput>>,
    selected: Cell<Option<EntryId>>,
    /// The pane: the page it shows, its back pebble, its heading, the line
    /// under it and its problems (kept), its tiles and cards (built for
    /// their shape).
    shown: Cell<Option<EntryId>>,
    back: Retained<PebbleButton>,
    /// A service's icon beside its page's title, its state's dot and
    /// words under the line.
    chip: Retained<IconChip>,
    state_dot: Retained<StateDot>,
    state: Retained<Paragraph>,
    heading: Retained<Paragraph>,
    about: Retained<Paragraph>,
    problem: Retained<Paragraph>,
    problem_dot: Retained<NSView>,
    shelves: RefCell<Vec<ShelfViews>>,
    shelves_shape: RefCell<Vec<String>>,
    cards: RefCell<Vec<CardViews>>,
    /// The cards drawn above the pane the core draws, while one shows.
    core_after: Cell<usize>,
    /// The folds opened on the page shown: (card, fold).
    open: RefCell<HashSet<(usize, u8)>>,
    /// The text box that last saved, whose "Saved." a new render keeps.
    saved: Cell<Option<(&'static str, ControlKey)>>,
    /// The pocket's editor, shown in the pane of the section naming it.
    pocket: PocketEditor,
    /// The pane the core draws, while the page shown names one.
    core: Cell<Option<CorePane>>,
    /// The choice's sheet open over the page and what opened it (the
    /// keyboard goes back there), and the last one closed (kept until the
    /// next, as its option may still be handling its click).
    sheet: RefCell<Option<Sheet>>,
    opener: RefCell<Option<Retained<PebbleButton>>>,
    closed_sheet: RefCell<Option<Sheet>>,
    /// Told when the pages or the page shown may have changed: the nav
    /// follows.
    changed: RefCell<Option<Rc<dyn Fn()>>>,
    /// The views taken off by this render, and by the one before (kept
    /// until then: a click may be on its way out of one).
    retiring: RefCell<Vec<Retained<NSView>>>,
    retired: RefCell<Vec<Retained<NSView>>>,
}

/// The page; [`SettingsPage::view`] goes in the detail view.
pub struct SettingsPage(Rc<Inner>);

impl SettingsPage {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Self {
        let inner = Rc::new_cyclic(|me| {
            let root = TopDownView::new(mtm, frame);
            let pane = PageScroll::new(mtm, frame);
            pane.view
                .setAutoresizingMask(NSAutoresizingMaskOptions::empty());
            root.addSubview(&pane.view);
            let back = PebbleButton::small(mtm, "", Some(Icon::Back), "");
            back.setHidden(true);
            let heading = Paragraph::new(
                mtm,
                "",
                Role::Display.style().size(HEADING_SIZE.0, HEADING_SIZE.1),
                Token::Ink,
                false,
            );
            let about = note_label(mtm, "", false);
            let problem = note_label(mtm, "", true);
            let dot = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(DOT, DOT));
            let problem_dot = NSView::initWithFrame(NSView::alloc(mtm), dot);
            problem_dot.setWantsLayer(true);
            if let Some(layer) = problem_dot.layer() {
                layer.setCornerRadius(DOT / 2.0);
            }
            pane.document.addSubview(&back);
            pane.document.addSubview(&heading);
            pane.document.addSubview(&about);
            pane.document.addSubview(&problem_dot);
            pane.document.addSubview(&problem);
            // A service's page: its icon by its title, its state's dot.
            let chip = IconChip::new(mtm, Icon::Chip);
            let state_dot = StateDot::new(mtm);
            let state = note_label(mtm, "", false);
            for view in [view_of(&chip), view_of(&state_dot), view_of(&state)] {
                view.setHidden(true);
                pane.document.addSubview(&view);
            }
            let pocket = PocketEditor::new(mtm);
            pocket.view().setHidden(true);
            pane.document.addSubview(pocket.view());
            Inner {
                mtm,
                me: me.clone(),
                root,
                pane,
                words: RefCell::new(Words {
                    text_keys: "Return or leaving the box saves it.".to_string(),
                    text_lines_keys:
                        "Shift and Return add a line; Return or leaving the box saves it."
                            .to_string(),
                    saved: "Saved.".to_string(),
                    more: "More settings".to_string(),
                    tiles: TileWords {
                        no_permission: "No permission".to_string(),
                        on: "On".to_string(),
                        off: "Off".to_string(),
                        waiting: "Waiting for a permission".to_string(),
                        shelves: Vec::new(),
                        turn_on: "Turn on".to_string(),
                        bands: Vec::new(),
                    },
                    back: "Back to {page}".to_string(),
                    scene: ("Your screen".to_string(), "What others see".to_string()),
                }),
                groups: RefCell::new(Vec::new()),
                send: RefCell::new(None),
                selected: Cell::new(None),
                shown: Cell::new(None),
                back,
                chip,
                state_dot,
                state,
                heading,
                about,
                problem,
                problem_dot,
                shelves: RefCell::new(Vec::new()),
                shelves_shape: RefCell::new(Vec::new()),
                cards: RefCell::new(Vec::new()),
                core_after: Cell::new(0),
                open: RefCell::new(HashSet::new()),
                saved: Cell::new(None),
                pocket,
                core: Cell::new(None),
                sheet: RefCell::new(None),
                opener: RefCell::new(None),
                closed_sheet: RefCell::new(None),
                changed: RefCell::new(None),
                retiring: RefCell::new(Vec::new()),
                retired: RefCell::new(Vec::new()),
            }
        });
        let weak = Rc::downgrade(&inner);
        inner.back.set_action(move || {
            if let Some(inner) = weak.upgrade() {
                inner.go_back();
            }
        });
        let weak = Rc::downgrade(&inner);
        inner.pocket.set_resized(move || {
            if let Some(inner) = weak.upgrade()
                && inner.core.get().is_some()
            {
                inner.layout_pane();
            }
        });
        let choosing = Rc::downgrade(&inner);
        let following = Rc::downgrade(&inner);
        inner.pocket.set_hooks(PageHooks {
            choose: Rc::new(move |choose: Choose| {
                if let Some(inner) = choosing.upgrade() {
                    inner.choose(choose);
                }
            }),
            follow: Rc::new(move |link| {
                if let Some(inner) = following.upgrade() {
                    inner.follow(link);
                }
            }),
        });
        let weak = Rc::downgrade(&inner);
        inner.pane.set_changed(move || {
            if let Some(inner) = weak.upgrade() {
                inner.layout_pane();
            }
        });
        inner.set_frame(frame);
        SettingsPage(inner)
    }

    pub fn view(&self) -> &NSView {
        &self.0.root
    }

    /// Places the page in its parent.
    pub fn set_frame(&self, frame: NSRect) {
        self.0.close_sheet();
        self.0.set_frame(frame);
    }

    /// The page's own texts in the language of `tr` (the text box's keys,
    /// "Saved.", a fold's line, a tile's words, the back pebble's); takes
    /// effect at the next render, which builds the views anew.
    pub fn restring(&self, tr: &Tr) {
        self.0.words.replace(Words {
            text_keys: tr.get("core.settings.text_keys").to_string(),
            text_lines_keys: tr.get("core.settings.text_lines_keys").to_string(),
            saved: tr.get("core.settings.saved").to_string(),
            more: tr.get("core.settings.more").to_string(),
            tiles: TileWords {
                no_permission: tr.get("core.tile.no_permission").to_string(),
                on: tr.get(Status::On.words_key()).to_string(),
                off: tr.get(Status::Off.words_key()).to_string(),
                waiting: tr.get(Status::Waiting.words_key()).to_string(),
                shelves: Shelf::ALL
                    .into_iter()
                    .map(|shelf| (shelf, tr.get(shelf.title_key()).to_string()))
                    .collect(),
                turn_on: tr.get("core.tile.turn_on").to_string(),
                bands: Band::ALL
                    .into_iter()
                    .filter_map(|band| band.title_key().map(|key| (band, tr.get(key).to_string())))
                    .collect(),
            },
            back: tr.get("core.settings.back").to_string(),
            scene: (
                tr.get("core.scene.yours").to_string(),
                tr.get("core.scene.others").to_string(),
            ),
        });
        // The next render builds every view again, with the new words.
        self.0.shown.set(None);
        self.0.shelves_shape.borrow_mut().clear();
    }

    /// Draws the groups; same shapes are updated in place (a switch just
    /// flipped keeps sliding). Controls call `send(module, input)`.
    pub fn render(&self, groups: &[SettingsGroup<'_>], send: Rc<dyn Fn(&'static str, Input)>) {
        let entries = entries_of(groups, &self.0.words.borrow().tiles);
        self.0.groups.replace(entries);
        self.0.send.replace(Some(self.0.sending(send)));
        self.0.refresh();
    }

    /// Runs `changed` whenever the pages or the page shown may have
    /// changed (a render, a link followed, a tile opened): the nav reads
    /// [`SettingsPage::nav`] and [`SettingsPage::page`] again.
    pub fn set_changed(&self, changed: Rc<dyn Fn()>) {
        self.0.changed.replace(Some(changed));
    }

    /// The groups and their pages, as the nav lists them.
    pub fn nav(&self) -> Vec<NavItem> {
        nav_of(&self.0.groups.borrow())
    }

    /// The page shown (a service's page: Services).
    pub fn page(&self) -> Option<Page> {
        self.0.selected.get().map(|id| id.page)
    }

    /// A text box is being edited: the core waits before drawing again.
    pub fn is_editing(&self) -> bool {
        self.0.is_editing()
    }

    /// Esc: closes the choice's sheet when one is open, else goes back
    /// from a page reached in place; whether it did either.
    pub fn escape(&self) -> bool {
        self.0.dismiss_sheet() || self.0.go_back()
    }

    /// Shows the first page of `group`.
    pub fn select_group(&self, group: Group) {
        let first = first_of(&self.0.groups.borrow(), group);
        if let Some(id) = first {
            self.0.select(id);
        }
    }

    /// Shows `page` (the first page when it is not there).
    pub fn select_page(&self, page: Page) {
        self.0.select(EntryId::page(page));
    }

    /// Shows `module`'s own page (its tile's), else the first page that
    /// holds one of its sections (a pocket card's settings); the page
    /// stays as it is when the module has none.
    pub fn select_module(&self, module: &str) {
        let first = first_of_module(&self.0.groups.borrow(), module);
        if let Some(id) = first {
            self.0.select(id);
        }
    }

    /// Follows `link`: its page, when it is there.
    pub fn follow(&self, link: Link) {
        self.0.follow(link);
    }

    /// The pocket's editor, which the core fills (`PocketEditor::render`).
    pub fn pocket_editor(&self) -> &PocketEditor {
        &self.0.pocket
    }

    /// The pane the core draws, while the page shown names one.
    pub fn core_pane(&self) -> Option<CorePane> {
        self.0.core.get()
    }

    /// Shows the first page whose pane is `pane`.
    pub fn select_pane(&self, pane: CorePane) {
        let id = self
            .0
            .groups
            .borrow()
            .iter()
            .flat_map(|g| g.entries.iter())
            .find(|e| e.pane.core() == Some(pane))
            .map(|e| e.id);
        if let Some(id) = id {
            self.0.select(id);
            let CorePane::Pocket(part) = pane;
            self.0.pocket.show_part(part);
        }
    }

    /// The page selected.
    pub fn selected(&self) -> Option<EntryId> {
        self.0.selected.get()
    }

    /// Shows `id` (the page it is reached from, else the first page, when
    /// it is not there).
    pub fn select(&self, id: EntryId) {
        self.0.select(id);
    }

    /// Every page, in nav order, those reached in place too.
    pub fn entries(&self) -> Vec<EntryId> {
        self.0
            .groups
            .borrow()
            .iter()
            .flat_map(|g| g.entries.iter().map(|e| e.id))
            .collect()
    }
}

/// What `examples/window_snapshot.rs` asks of the page.
impl SettingsPage {
    /// Scrolls the pane to `y` from its top.
    pub fn scroll_pane_to(&self, y: f64) {
        self.0.pane.scroll_to(y);
    }

    /// Writes `value` in the pane's first text box and saves it, as typing
    /// it then Return would.
    pub fn write_and_save(&self, value: &str) {
        let text = self.0.cards.borrow().iter().find_map(|card| {
            card.rows.iter().find_map(|row| match &row.live {
                Live::Text(text, _) => Some(text.clone()),
                _ => None,
            })
        });
        if let Some(text) = text {
            text.write_and_save(value);
        }
    }

    /// Types `value` in the pane's first secret box (an API key) without
    /// saving it, and what the box shows of it then: dots.
    pub fn type_secret(&self, value: &str) -> Option<String> {
        let text = self.0.cards.borrow().iter().find_map(|card| {
            card.rows.iter().find_map(|row| match &row.live {
                Live::Text(text, _) if text.is_secret() => Some(text.clone()),
                _ => None,
            })
        })?;
        text.type_text(value);
        Some(text.shown_text())
    }

    /// Gives the keyboard to the pane's first text box, as a click in it
    /// would (the page must be in a window).
    pub fn focus_text(&self) {
        let text = self.0.cards.borrow().iter().find_map(|card| {
            card.rows.iter().find_map(|row| match &row.live {
                Live::Text(text, _) => Some(text.clone()),
                _ => None,
            })
        });
        if let Some(text) = text {
            text.focus();
        }
    }

    /// Chooses the kind `at` in the pane's chooser, as a click on its line
    /// would.
    pub fn pick_kind(&self, at: usize) {
        let row = self.0.cards.borrow().iter().find_map(|card| {
            card.rows.iter().find_map(|row| match &row.live {
                Live::Kinds(kinds) => kinds.list.borrow().rows().get(at).cloned(),
                _ => None,
            })
        });
        if let Some(row) = row {
            row.press();
        }
    }

    /// The pane's chooser of kinds as it is drawn: the kind whose portrait
    /// stands on its stage, and the line selected.
    pub fn kind_shown(&self) -> Option<(&'static str, Option<usize>)> {
        self.0.cards.borrow().iter().find_map(|card| {
            card.rows.iter().find_map(|row| match &row.live {
                Live::Kinds(kinds) => {
                    let list = kinds.list.borrow();
                    let selected = list.rows().iter().position(|row| row.is_selected());
                    Some((kinds.stage.kind(), selected))
                }
                _ => None,
            })
        })
    }

    /// Opens the sheet of the pane's first choice, as a click on its
    /// value would.
    pub fn open_first_choice(&self) {
        self.open_choice(0);
    }

    /// Opens the sheet of the pane's choice `at` (from its top), as a
    /// click on its value would.
    pub fn open_choice(&self, at: usize) {
        let found = self
            .0
            .cards
            .borrow()
            .iter()
            .flat_map(|card| card.rows.iter())
            .filter_map(|row| match &row.live {
                Live::Choice(button, open) => Some((button.clone(), open.borrow().clone())),
                _ => None,
            })
            .nth(at);
        if let Some((button, open)) = found {
            // Its row a little under the page's top, as a click finds it.
            let document: &NSView = &self.0.pane.document;
            let at = button.convertRect_toView(button.bounds(), Some(document));
            self.0.pane.scroll_to((at.origin.y - 160.0).max(0.0));
            open();
        }
    }

    /// Snapshots: the choice's sheet open `t` seconds into growing out
    /// of its row, or open with `None`.
    pub fn pose_sheet(&self, t: Option<f64>) {
        let sheet = self.0.sheet.borrow();
        let opener = self.0.opener.borrow();
        if let (Some(sheet), Some(button)) = (sheet.as_ref(), opener.as_ref()) {
            sheet.pose_grow(self.0.sheet_from(sheet, button), t);
        }
    }

    /// Opens every fold of the pane, as a click on each would.
    pub fn open_folds(&self) {
        let folds: Vec<(usize, u8)> = self
            .0
            .cards
            .borrow()
            .iter()
            .enumerate()
            .flat_map(|(at, card)| {
                card.rows
                    .iter()
                    .filter_map(move |row| row.opens.map(|index| (at, index)))
            })
            .collect();
        self.0.open.borrow_mut().extend(folds);
        self.0.layout_pane();
    }

    /// Shows the tile of `module` in `state` (hovered, focused...).
    pub fn show_tile(&self, module: &str, state: crate::ui::design::views::State) {
        for shelf in self.0.shelves.borrow().iter() {
            for (each, tile) in &shelf.tiles {
                if *each == module {
                    tile.show(state);
                }
            }
        }
    }

    /// Every touch of the page shown as it is `t` seconds in: the
    /// portrait's breath (and a blink, within its length), the shared
    /// screen's wibble going, the reactions' bubbles, the waiting dots'
    /// rings.
    pub fn pose_touches(&self, t: f64) {
        let inner = &self.0;
        for card in inner.cards.borrow().iter() {
            for row in &card.rows {
                if let Live::Kinds(kinds) = &row.live {
                    let blink = (t <= touches::BLINK).then_some(t);
                    kinds.stage.pose(t, blink);
                }
                if let Head::Scene(scene) = &row.head {
                    scene.pose(t);
                }
                if let Some(bubble) = &row.bubble {
                    bubble.pose(t);
                }
                if let Live::Link(Some(dot)) = &row.live {
                    dot.pose_pulse(t);
                }
            }
        }
        for shelf in inner.shelves.borrow().iter() {
            for (_, tile) in &shelf.tiles {
                tile.pose_pulse(t);
            }
        }
        inner.state_dot.pose_pulse(t);
    }

    /// The tile of `module` `t` seconds into turning on from where its
    /// "Turn on" was, or back at rest (`None`).
    pub fn pose_tile_turn(&self, module: &str, t: Option<f64>) {
        for shelf in self.0.shelves.borrow().iter() {
            for (each, tile) in &shelf.tiles {
                if *each == module {
                    let size = tile.bounds().size;
                    // Where its "Turn on" sits: the end of its state's line.
                    let origin =
                        objc2_core_foundation::CGPoint::new(size.width - 40.0, space::M + space::S);
                    tile.pose_turn(t, origin);
                }
            }
        }
    }
}

impl Inner {
    /// Takes `view` off the page, kept alive until the next views are
    /// retired: what was clicked to take it off may still be handling
    /// its click.
    fn retire(&self, view: &NSView) {
        view.removeFromSuperview();
        self.retiring.borrow_mut().push(view.retain());
    }

    /// Lets the views retired before this render go.
    fn let_go(&self) {
        let fresh = self.retiring.take();
        self.retired.replace(fresh);
    }
}

/// Whether sending `value` ends the edit of a text box: every control's
/// does, but a text's own (the box saving as it is left, or on Return).
pub(crate) fn ends_edit(value: &Value) -> bool {
    !matches!(value, Value::Text(_))
}

/// What a control sends, for `module`.
fn sender(send: &SendInput, module: &'static str, key: ControlKey) -> impl Fn(Value) + 'static {
    let send = send.clone();
    move |value| send(module, Input { key, value })
}

/// Tells VoiceOver `notification` about `view`.
fn post(view: &NSView, notification: &NSAccessibilityNotificationName) {
    let element: &AnyObject = view.as_ref();
    // SAFETY: a view is an accessibility element; the notification is
    // one of AppKit's constants.
    unsafe { NSAccessibilityPostNotification(element, notification) };
}

impl Inner {
    fn set_frame(&self, frame: NSRect) {
        self.root.setFrame(frame);
        self.pane.view.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(frame.size.width.max(1.0), frame.size.height),
        ));
    }

    /// A text box of the pane's cards is being edited (or of the pane the
    /// core draws).
    fn is_editing(&self) -> bool {
        let core = self.core.get().is_some() && self.pocket.is_editing();
        core || self.cards.borrow().iter().any(|card| {
            card.rows
                .iter()
                .any(|row| matches!(&row.live, Live::Text(text, _) if text.is_editing()))
        })
    }

    /// The text box being edited lets the keyboard go, which saves it.
    fn end_edit(&self) {
        if self.is_editing()
            && let Some(window) = self.root.window()
        {
            window.makeFirstResponder(None);
        }
    }

    /// `send` as the page's controls call it: a control used while a text
    /// box has the keyboard ends that edit first (the box saves, then the
    /// control's own input goes). A click takes the keyboard from no one
    /// here, and the core holds every render back while a box is edited
    /// (`is_editing`): without this the box kept the keyboard and the page
    /// stayed as it was, the kind chosen still the one before.
    fn sending(&self, send: SendInput) -> SendInput {
        let me = self.me.clone();
        Rc::new(move |module, input| {
            if ends_edit(&input.value)
                && let Some(inner) = me.upgrade()
            {
                inner.end_edit();
            }
            send(module, input);
        })
    }

    /// The page clicked in the nav, chosen by a group, a link or a tile:
    /// it replaces the page shown at once, at its top.
    fn select(&self, id: EntryId) {
        self.close_sheet();
        let before = self.selected.replace(Some(id));
        if before != Some(id) || self.shown.get() != Some(id) {
            // A text box being edited saves before its pane goes.
            self.end_edit();
            if before != Some(id) {
                self.saved.set(None);
            }
            self.refresh();
            self.pane.scroll_to(0.0);
            // SAFETY: AppKit's accessibility notification constants are immutable statics.
            post(&self.pane.view, unsafe {
                NSAccessibilityLayoutChangedNotification
            });
        }
    }

    /// Goes where `link` says, when that page is there; a page reached in
    /// place takes the keyboard on its back pebble when the page had it.
    fn follow(&self, link: Link) {
        let id = EntryId::of_link(link);
        if find(&self.groups.borrow(), id).is_none() {
            return;
        }
        let keyboard = self.has_keyboard();
        self.select(id);
        if keyboard && !self.back.isHidden() {
            self.focus(&self.back);
        }
    }

    /// Back from a page reached in place to the page it came from (the
    /// keyboard on the tile it was opened from); whether there was one.
    fn go_back(&self) -> bool {
        let shown = self.selected.get();
        let back =
            shown.and_then(|id| find(&self.groups.borrow(), id).and_then(|e| e.back.clone()));
        let (Some(shown), Some(back)) = (shown, back) else {
            return false;
        };
        let keyboard = self.has_keyboard();
        self.select(back.to);
        if keyboard && let Some(module) = shown.module {
            let tile = self.shelves.borrow().iter().find_map(|shelf| {
                shelf
                    .tiles
                    .iter()
                    .find(|(each, _)| *each == module)
                    .map(|(_, tile)| tile.clone())
            });
            if let Some(tile) = tile {
                self.focus(&tile);
            }
        }
        true
    }

    /// Whether something on the page has the keyboard.
    fn has_keyboard(&self) -> bool {
        let Some(window) = self.root.window() else {
            return false;
        };
        let Some(first) = window.firstResponder() else {
            return false;
        };
        first
            .downcast::<NSView>()
            .is_ok_and(|view| view.isDescendantOf(&self.root))
    }

    fn focus(&self, view: &NSView) {
        if let Some(window) = self.root.window() {
            window.makeFirstResponder(Some(view));
        }
    }

    /// Draws the page from the last render, then tells the nav.
    fn refresh(&self) {
        let Some(send) = self.send.borrow().clone() else {
            return;
        };
        {
            let groups = self.groups.borrow();
            let selected = pick(&groups, self.selected.get());
            self.selected.set(selected);
            let entry = selected.and_then(|id| find(&groups, id));
            self.show_pane(entry, &send);
        }
        self.let_go();
        self.layout_pane();
        let changed = self.changed.borrow().clone();
        if let Some(changed) = changed {
            changed();
        }
    }

    /// Shows `entry`'s pane: anew for another entry, else each card kept
    /// while its shape holds.
    fn show_pane(&self, entry: Option<&Entry>, send: &SendInput) {
        let id = entry.map(|e| e.id);
        if self.shown.replace(id) != id || id.is_none() {
            for old in self.cards.take() {
                self.retire(&old.card.view);
                if let Some(heading) = old.heading {
                    self.retire(&heading);
                }
            }
            self.open.borrow_mut().clear();
        }
        let core = entry.and_then(|e| e.pane.core());
        self.core.set(core);
        if let Some(CorePane::Pocket(part)) = core {
            self.pocket.show_part(part);
        }
        self.pocket.view().setHidden(core.is_none());
        let back = entry.and_then(|e| e.back.clone());
        self.back.setHidden(back.is_none());
        if let Some(back) = &back {
            let spoken = self.words.borrow().back.replace("{page}", &back.title);
            self.back.set_content(ButtonContent {
                label: back.title.clone(),
                icon: Some(Icon::Back),
                count: None,
            });
            self.back.set_spoken(Some(&spoken));
            size_button(&self.back);
        }
        self.show_tiles(entry.map_or(&[], |e| e.shelves.as_slice()), send);
        let Some(entry) = entry else {
            self.heading.set_text("");
            self.about.set_text("");
            self.problem.set_text("");
            return;
        };
        let pane = &entry.pane;
        self.heading.set_text(&pane.title);
        self.about.set_text(&pane.about);
        let service = pane.service.clone();
        for view in [
            view_of(&self.chip),
            view_of(&self.state_dot),
            view_of(&self.state),
        ] {
            view.setHidden(service.is_none());
        }
        if let Some((icon, status, words)) = service {
            self.chip.set_icon(icon);
            self.state_dot.set_status(status);
            self.state.set_text(&words);
        }
        self.problem.set_text(&pane.problems.join("\n"));
        // Each section's cards in turn: its main switch's, its options';
        // the core's pane after the cards of the sections before it.
        let mut plans = Vec::new();
        let mut core_after = 0;
        for (at, section) in pane.sections.iter().enumerate() {
            if section.core.is_some() {
                core_after = plans.len();
            }
            let mut heading = section.heading.clone();
            for rows in [
                section.main.iter().cloned().collect(),
                section.options.clone(),
            ] {
                let rows: Vec<Row> = rows;
                if rows.is_empty() {
                    continue;
                }
                plans.push(CardPlan {
                    section: at,
                    heading: heading.take(),
                    rows,
                });
            }
        }
        self.core_after.set(core_after);
        self.show_cards(plans, &entry.title, send);
    }

    /// Shows `shelves`' headings and tiles: the views kept for the same
    /// shelves and modules, given their new words and states, else made
    /// anew.
    fn show_tiles(&self, shelves: &[ShelfItems], send: &SendInput) {
        let shape = tiles_shape(shelves);
        if *self.shelves_shape.borrow() != shape {
            for old in self.shelves.take() {
                self.retire(&old.heading);
                for (_, tile) in old.tiles {
                    self.retire(&tile);
                }
            }
            let mut index = 0;
            let made = shelves
                .iter()
                .map(|shelf| {
                    let heading = section_heading(self.mtm, &shelf.title);
                    self.pane.document.addSubview(&heading);
                    let tiles = shelf
                        .tiles
                        .iter()
                        .map(|item| {
                            let tile = ServiceTile::new(self.mtm, item.content.clone(), TILE_MIN);
                            tile.set_index(index);
                            index += 1;
                            self.pane.document.addSubview(&tile);
                            (item.module, tile)
                        })
                        .collect();
                    ShelfViews { heading, tiles }
                })
                .collect();
            self.shelves.replace(made);
            self.shelves_shape.replace(shape);
        }
        let turn_on = self.words.borrow().tiles.turn_on.clone();
        for (views, shelf) in self.shelves.borrow().iter().zip(shelves) {
            for ((module, tile), item) in views.tiles.iter().zip(&shelf.tiles) {
                tile.set_content(item.content.clone());
                let me = self.me.clone();
                let opens = Link::Service(module);
                tile.set_action(move || {
                    if let Some(inner) = me.upgrade() {
                        inner.follow(opens);
                    }
                });
                let run = item.turn_on.map(|key| {
                    let set = sender(send, item.module, key);
                    Rc::new(move || set(Value::Set(true))) as Rc<dyn Fn()>
                });
                tile.set_turn_on(run.map(|run| (turn_on.as_str(), run)));
            }
        }
    }

    /// Fills the cards with `plans`: each card's views kept and updated
    /// when its shape holds, built anew otherwise.
    fn show_cards(&self, plans: Vec<CardPlan>, label: &str, send: &SendInput) {
        let mut cards = self.cards.take();
        let mut kept = Vec::new();
        for (index, plan) in plans.into_iter().enumerate() {
            let mut shape: Vec<String> = plan.rows.iter().map(Row::shape).collect();
            shape.push(format!("section {} {:?}", plan.section, plan.heading));
            let same = cards.first().is_some_and(|card| card.shape == shape);
            if same {
                let card = cards.remove(0);
                for (views, row) in card.rows.iter().zip(plan.rows) {
                    self.update(views, row, send);
                }
                kept.push(card);
                continue;
            }
            if !cards.is_empty() {
                let old = cards.remove(0);
                self.retire(&old.card.view);
                if let Some(heading) = old.heading {
                    self.retire(&heading);
                }
            }
            kept.push(self.build_card(plan, shape, index, label, send));
        }
        for old in cards {
            self.retire(&old.card.view);
            if let Some(heading) = old.heading {
                self.retire(&heading);
            }
        }
        self.cards.replace(kept);
    }

    /// A card of `plan`'s rows, under its heading when it has one.
    fn build_card(
        &self,
        plan: CardPlan,
        shape: Vec<String>,
        index: usize,
        label: &str,
        send: &SendInput,
    ) -> CardViews {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let card = Card::new(self.mtm, frame, index);
        card.set_label(plan.heading.as_deref().unwrap_or(label));
        let heading = plan.heading.as_deref().map(|text| {
            let heading = section_heading(self.mtm, text);
            self.pane.document.addSubview(&heading);
            heading
        });
        self.pane.document.addSubview(&card.view);
        // A note's lone button is filled, unless another note of the card
        // has several: then all of them stay quiet.
        let filled = plan
            .rows
            .iter()
            .all(|row| row.body != Body::Note || row.presses.len() <= 1);
        let rows = plan
            .rows
            .into_iter()
            .map(|row| self.build(row, &card.content, filled, index, send))
            .collect();
        CardViews {
            card,
            rows,
            shape,
            heading,
        }
    }

    /// Draws `row` on a card's `content` (the card's place in the pane is
    /// `card_at`); a note's lone button filled when `filled`.
    fn build(
        &self,
        row: Row,
        content: &CardContent,
        filled: bool,
        card_at: usize,
        send: &SendInput,
    ) -> RowViews {
        let mtm = self.mtm;
        let explanation = row.about.clone();
        // The one thing to do about what the note says.
        let filled = filled && row.lone_button();
        let buttons: Vec<_> = row
            .presses
            .iter()
            .map(|(key, title)| {
                let button = if filled {
                    let content = ButtonContent {
                        label: title.clone(),
                        icon: None,
                        count: None,
                    };
                    PebbleButton::new(mtm, ButtonKind::Primary, content)
                } else {
                    // A small action, as on every page's rows and cards.
                    PebbleButton::small(mtm, title, None, title)
                };
                button.set_surface(Surface::Paper2);
                let press = sender(send, row.module, *key);
                button.set_action(move || press(Value::Press));
                let kind = if filled {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Tab
                };
                let width = button.fitting_width();
                button.setFrameSize(NSSize::new(width, kind.view_height()));
                content.addSubview(&button);
                button
            })
            .collect();
        let mut opens = None;
        let mut title = row.title.clone();
        let (live, control): (Live, Option<Retained<NSView>>) = match &row.body {
            Body::Note | Body::Scene(_) | Body::Code => (Live::None, None),
            Body::Switch { key, on } => {
                let toggle = Toggle::new(mtm, &row.title, *on);
                let set = sender(send, row.module, *key);
                toggle.set_action(move |on| set(Value::Set(on)));
                let view = Retained::into_super(toggle.clone());
                (Live::Toggle(toggle), Some(view))
            }
            Body::Swatches { key, chosen } => {
                let swatches = ThemeSwatches::new(mtm, &row.title, chosen.unwrap_or(0));
                let pick = sender(send, row.module, *key);
                swatches.set_action(move |theme| pick(Value::Pick(theme)));
                let view = Retained::into_super(swatches.clone());
                (Live::Swatches(swatches), Some(view))
            }
            Body::Segments {
                key,
                options,
                chosen,
            } => {
                // One per line, as the pocket's page has them. Sent again
                // on a click on the chosen one too: the value is the new
                // state, never a flip, so a repeat changes nothing.
                let mut list = OptionList::new(mtm, &row.title, Surface::Paper2);
                list.set_options(options.iter().map(Opt::new).collect());
                list.select(Some(chosen.unwrap_or(0)));
                let pick = sender(send, row.module, *key);
                list.set_action(move |at| pick(Value::Pick(at)));
                let view = Retained::into_super(list.view.clone());
                (Live::Options(RefCell::new(list)), Some(view))
            }
            Body::Choice {
                key,
                options,
                chosen,
                drawings,
            } => {
                let value = chosen_text(options, *chosen);
                let button = PebbleButton::small(mtm, &value, None, &row.title);
                // VoiceOver says its title and the value chosen.
                button.set_spoken(Some(&choice_spoken(&row.title, &value)));
                button.set_surface(Surface::Paper2);
                button.set_trailing_icon(Some(Icon::Down));
                let open = self.opener(
                    &row.title, options, *chosen, *drawings, &button, *key, row.module, send,
                );
                let run = open.clone();
                button.set_action(move || run());
                size_button(&button);
                let view = view_of(&button);
                (Live::Choice(button, RefCell::new(open)), Some(view))
            }
            Body::Stated {
                key,
                options,
                chosen,
            } => {
                // None chosen while the choice is not made.
                let mut list = OptionList::new(mtm, &row.title, Surface::Paper2);
                list.set_options(stated_opts(options));
                list.select(*chosen);
                let pick = sender(send, row.module, *key);
                list.set_action(move |at| pick(Value::Pick(at)));
                let view = Retained::into_super(list.view.clone());
                (Live::Options(RefCell::new(list)), Some(view))
            }
            Body::Kinds {
                key,
                options,
                chosen,
            } => {
                // The portraits are drawn the first time the chooser is.
                crate::ui::portraits::request_ids(options.iter().map(|o| o.kind));
                let mut list = OptionList::new(mtm, &row.title, Surface::Paper2);
                list.set_options(kind_opts(options));
                list.select(Some(chosen.unwrap_or(0)));
                let pick = sender(send, row.module, *key);
                list.set_action(move |at| pick(Value::Pick(at)));
                let kinds = KindsView::new(mtm, list, chosen_kind(options, *chosen));
                let view = Retained::into_super(kinds.view.clone());
                (Live::Kinds(kinds), Some(view))
            }
            Body::Write {
                key,
                hint,
                value,
                lines,
                secret,
                max,
            } => {
                // A name, a word: one line, at the row's end; a note: a
                // box that many lines tall under the title.
                let text = if *lines <= 1 {
                    TextBox::one_line(mtm, LINE_BOX, &row.title, hint, value)
                } else {
                    TextBox::tall(mtm, LINE_BOX, &row.title, hint, value, usize::from(*lines))
                };
                if *secret {
                    text.set_secret();
                }
                text.set_max_chars(*max);
                text.set_surface(Surface::Paper2);
                // "Saved." again if it just saved, across a new render.
                let saved = if self.saved.get() == Some((row.module, *key)) {
                    self.words.borrow().saved.clone()
                } else {
                    String::new()
                };
                let tip = note_label(mtm, &saved, false);
                text.set_save(self.saving(row.module, *key, send, &tip));
                content.addSubview(&tip);
                let view = Retained::into_super(text.clone());
                (Live::Text(text, tip), Some(view))
            }
            Body::Link { to, dot } => {
                let button = PebbleButton::icon_only(mtm, Icon::Chevron, &row.title);
                button.set_surface(Surface::Paper2);
                let me = self.me.clone();
                let to = *to;
                button.set_action(move || {
                    if let Some(inner) = me.upgrade() {
                        inner.follow(to);
                    }
                });
                size_button(&button);
                match dot {
                    // The dot before the chevron, on a view of both: the
                    // chevron says the row's words to VoiceOver.
                    Some(status) => {
                        let state = StateDot::new(mtm);
                        state.set_status(*status);
                        let size = button.frame().size;
                        let width = DOT + LINK_DOT_GAP + size.width;
                        let frame =
                            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, size.height));
                        let end = TopDownView::new(mtm, frame);
                        state
                            .setFrameOrigin(NSPoint::new(0.0, ((size.height - DOT) / 2.0).round()));
                        button.setFrameOrigin(NSPoint::new(DOT + LINK_DOT_GAP, 0.0));
                        end.addSubview(&state);
                        end.addSubview(&button);
                        button.setAccessibilityHelp(Some(&NSString::from_str(&explanation)));
                        (Live::Link(Some(state)), Some(Retained::into_super(end)))
                    }
                    None => (Live::Link(None), Some(view_of(&button))),
                }
            }
            Body::Action { key, button: label } => {
                let button = PebbleButton::small(mtm, label, None, label);
                button.set_surface(Surface::Paper2);
                let press = sender(send, row.module, *key);
                button.set_action(move || press(Value::Press));
                size_button(&button);
                let view = view_of(&button);
                (Live::Action(button), Some(view))
            }
            Body::Fold { index } => {
                if title.is_empty() {
                    title = self.words.borrow().more.clone();
                }
                opens = Some(*index);
                let button = PebbleButton::icon_only(mtm, Icon::Chevron, &title);
                button.set_surface(Surface::Paper2);
                let me = self.me.clone();
                let fold = (card_at, *index);
                button.set_action(move || {
                    if let Some(inner) = me.upgrade() {
                        inner.toggle_fold(fold);
                    }
                });
                size_button(&button);
                let view = view_of(&button);
                (Live::Fold(button), Some(view))
            }
        };
        let head = if let Body::Scene(scene) = &row.body {
            let words = self.words.borrow();
            let view = SceneView::new(mtm, *scene, &words.scene.0, &words.scene.1);
            content.addSubview(&view);
            Head::Scene(view)
        } else if row.body == Body::Code {
            // Code in the fixed-width face, a break allowed after each
            // slash so a long path wraps at its folders.
            let text = code_breaks(&explanation);
            let note = Paragraph::new(mtm, &text, Role::Code.style(), Token::Ink2, true);
            content.addSubview(&note);
            Head::Note(note)
        } else if title.is_empty() {
            // A note with buttons states something: in `ink`, a little
            // stronger than an explanation.
            let note = if row.presses.is_empty() {
                note_label(mtm, &explanation, false)
            } else {
                let style = Role::Body.style().weight(500.0);
                Paragraph::new(mtm, &explanation, style, Token::Ink, true)
            };
            content.addSubview(&note);
            Head::Note(note)
        } else {
            let settings_row = SettingsRow::new(mtm, &title, &explanation, control.as_deref());
            content.addSubview(&settings_row);
            Head::Row(settings_row)
        };
        self.text_help(&live, &explanation);
        // Over the row, so the pointer is heard all across it.
        let bubble = row.bubble.map(|bubble| {
            let view = BubbleRow::new(mtm, bubble);
            content.addSubview(&view);
            view
        });
        RowViews {
            title,
            head,
            explanation: RefCell::new(explanation),
            live,
            under: Cell::new(false),
            buttons,
            folded: row.folded,
            opens,
            bubble,
        }
    }

    /// What opens the sheet of a choice titled `title`, its button
    /// `button`: its options stacked one per line, the one chosen tinted;
    /// choosing one sends it and closes the sheet.
    #[allow(clippy::too_many_arguments)]
    fn opener(
        &self,
        title: &str,
        options: &[String],
        chosen: Option<usize>,
        drawings: Drawings,
        button: &Retained<PebbleButton>,
        key: ControlKey,
        module: &'static str,
        send: &SendInput,
    ) -> Rc<dyn Fn()> {
        let me = self.me.clone();
        let title = title.to_string();
        let opts = choice_opts(options, drawings);
        let button = button.clone();
        let pick = Rc::new(sender(send, module, key));
        Rc::new(move || {
            let Some(inner) = me.upgrade() else {
                return;
            };
            let pick = pick.clone();
            let picked = me.clone();
            let closing = me.clone();
            let sheet = Sheet::new(
                inner.mtm,
                &title,
                opts.clone(),
                chosen,
                move |at| {
                    pick(Value::Pick(at));
                    if let Some(inner) = picked.upgrade() {
                        inner.dismiss_sheet();
                    }
                },
                move || {
                    if let Some(inner) = closing.upgrade() {
                        inner.dismiss_sheet();
                    }
                },
            );
            inner.open_sheet(sheet, &button);
        })
    }

    /// The sheet of a choice of the pocket's pages: choosing an option
    /// sends it and closes the sheet.
    fn choose(&self, choose: Choose) {
        let Choose {
            title,
            opts,
            chosen,
            pick,
            button,
        } = choose;
        let picked = self.me.clone();
        let closing = self.me.clone();
        let sheet = Sheet::new(
            self.mtm,
            &title,
            opts,
            chosen,
            move |at| {
                if let Some(inner) = picked.upgrade() {
                    inner.dismiss_sheet();
                }
                pick(at);
            },
            move || {
                if let Some(inner) = closing.upgrade() {
                    inner.dismiss_sheet();
                }
            },
        );
        self.open_sheet(sheet, &button);
    }

    /// Lays `sheet` over the page by `button`'s row, and gives it the
    /// keyboard; closed, the keyboard goes back to `button`.
    fn open_sheet(&self, sheet: Sheet, button: &PebbleButton) {
        self.close_sheet();
        self.root.addSubview(&sheet.backdrop);
        let bounds = self.root.bounds();
        // The row's top and bottom, in the page's coordinates.
        // SAFETY: the button is in the view hierarchy, on the main thread.
        let row = unsafe { button.superview() }.unwrap_or_else(|| view_of(button));
        let frame = row.convertRect_toView(row.bounds(), Some(&self.root));
        let pane = self.pane.view.frame();
        let side = space::PAGE_SIDE;
        let width = (pane.size.width - 2.0 * side).max(1.0);
        let left = pane.origin.x + side + (width - width.min(360.0));
        sheet.place(
            bounds,
            left,
            width.min(360.0),
            frame.origin.y,
            frame.origin.y + frame.size.height,
        );
        sheet.focus();
        sheet.grow(self.sheet_from(&sheet, button));
        self.sheet.replace(Some(sheet));
        self.opener.replace(Some(button.retain()));
    }

    /// Where `sheet` grows from: the middle of `button`, the row's value,
    /// in the sheet's backdrop.
    fn sheet_from(&self, sheet: &Sheet, button: &PebbleButton) -> NSPoint {
        let bounds = button.bounds();
        let middle = NSPoint::new(
            bounds.origin.x + bounds.size.width / 2.0,
            bounds.origin.y + bounds.size.height / 2.0,
        );
        button.convertPoint_toView(middle, Some(&sheet.backdrop))
    }

    /// The sheet put away by the user (an option chosen, a click outside
    /// it, Esc): it fades as it goes, the page under it never moving.
    fn dismiss_sheet(&self) -> bool {
        if self.sheet.borrow().is_some() {
            motion::crossfade(&self.root, SHEET_FADE);
        }
        self.close_sheet()
    }

    /// Closes the sheet open, if any, the keyboard back on what opened
    /// it; whether one was.
    fn close_sheet(&self) -> bool {
        let Some(sheet) = self.sheet.take() else {
            return false;
        };
        sheet.backdrop.removeFromSuperview();
        // Kept a while: its option may still be handling its click.
        self.closed_sheet.replace(Some(sheet));
        if let Some(opener) = self.opener.take()
            && opener.window().is_some()
        {
            self.focus(&opener);
        }
        true
    }

    /// Opens or closes a fold of the pane.
    fn toggle_fold(&self, fold: (usize, u8)) {
        {
            let mut open = self.open.borrow_mut();
            if !open.remove(&fold) {
                open.insert(fold);
            }
        }
        self.layout_pane();
    }

    /// Gives `views` the values and closures of `row`, of the same shape.
    fn update(&self, views: &RowViews, row: Row, send: &SendInput) {
        if let (Head::Scene(view), Body::Scene(scene)) = (&views.head, &row.body) {
            view.set_scene(*scene);
        }
        if *views.explanation.borrow() != row.about {
            match &views.head {
                Head::Row(settings_row) => settings_row.set_explanation(&row.about),
                Head::Note(note) if row.body == Body::Code => {
                    note.set_text(&code_breaks(&row.about))
                }
                Head::Note(note) => note.set_text(&row.about),
                Head::Scene(_) => {}
            }
            views.explanation.replace(row.about.clone());
            self.text_help(&views.live, &row.about);
        }
        for (button, (key, _)) in views.buttons.iter().zip(&row.presses) {
            let press = sender(send, row.module, *key);
            button.set_action(move || press(Value::Press));
        }
        match (&views.live, row.body) {
            (Live::Toggle(toggle), Body::Switch { key, on }) => {
                toggle.set_on(on);
                let set = sender(send, row.module, key);
                toggle.set_action(move |on| set(Value::Set(on)));
            }
            (Live::Options(list), Body::Segments { key, chosen, .. }) => {
                let list = list.borrow();
                if chosen.is_some() {
                    list.select(chosen);
                }
                let pick = sender(send, row.module, key);
                list.set_action(move |at| pick(Value::Pick(at)));
            }
            (
                Live::Choice(button, open),
                Body::Choice {
                    key,
                    options,
                    chosen,
                    drawings,
                },
            ) => {
                let value = chosen_text(&options, chosen);
                button.set_spoken(Some(&choice_spoken(&row.title, &value)));
                button.set_content(ButtonContent {
                    label: value,
                    icon: None,
                    count: None,
                });
                size_button(button);
                let opener = self.opener(
                    &row.title, &options, chosen, drawings, button, key, row.module, send,
                );
                let run = opener.clone();
                button.set_action(move || run());
                open.replace(opener);
            }
            (
                Live::Options(list),
                Body::Stated {
                    key,
                    options,
                    chosen,
                },
            ) => {
                let mut list = list.borrow_mut();
                list.set_options(stated_opts(&options));
                list.select(chosen);
                let pick = sender(send, row.module, key);
                list.set_action(move |at| pick(Value::Pick(at)));
            }
            (
                Live::Kinds(kinds),
                Body::Kinds {
                    key,
                    options,
                    chosen,
                },
            ) => {
                kinds.stage.set_kind(chosen_kind(&options, chosen));
                let mut list = kinds.list.borrow_mut();
                list.set_options(kind_opts(&options));
                if chosen.is_some() {
                    list.select(chosen);
                }
                let pick = sender(send, row.module, key);
                list.set_action(move |at| pick(Value::Pick(at)));
            }
            (Live::Swatches(swatches), Body::Swatches { key, chosen }) => {
                if let Some(theme) = chosen {
                    swatches.select(theme);
                }
                let pick = sender(send, row.module, key);
                swatches.set_action(move |theme| pick(Value::Pick(theme)));
            }
            (Live::Text(text, tip), Body::Write { key, value, .. }) => {
                text.set_value(&value);
                text.set_save(self.saving(row.module, key, send, tip));
            }
            (Live::Action(button), Body::Action { key, .. }) => {
                let press = sender(send, row.module, key);
                button.set_action(move || press(Value::Press));
            }
            (
                Live::Link(Some(dot)),
                Body::Link {
                    dot: Some(status), ..
                },
            ) => {
                dot.set_status(status);
            }
            _ => {}
        }
    }

    /// A text box's help to VoiceOver: what it is for, then how it saves
    /// (and, in a box of several lines, how to add one).
    fn text_help(&self, live: &Live, explanation: &str) {
        if let Live::Text(text, _) = live {
            let words = self.words.borrow();
            let keys = if text.lines() > 1 {
                &words.text_lines_keys
            } else {
                &words.text_keys
            };
            let help = format!("{explanation} {keys}");
            text.setAccessibilityHelp(Some(&NSString::from_str(help.trim())));
        }
    }

    /// Sends what was written, then says under the box that it saved, at
    /// once and across the renders that follow.
    fn saving(
        &self,
        module: &'static str,
        key: ControlKey,
        send: &SendInput,
        tip: &Retained<Paragraph>,
    ) -> impl Fn(String) + 'static {
        let write = sender(send, module, key);
        let tip = tip.clone();
        let saved = self.words.borrow().saved.clone();
        let me = self.me.clone();
        move |text| {
            write(Value::Text(text));
            if let Some(inner) = me.upgrade() {
                inner.saved.set(Some((module, key)));
                tip.set_text(&saved);
                inner.layout_pane();
            }
        }
    }

    /// Stacks the pane: the back pebble, the heading, the line under it,
    /// the problems after their dot, the tiles under their shelves'
    /// headings, then each section's heading and cards, the core's pane in
    /// its section's place.
    fn layout_pane(&self) {
        let palette = palette::for_view(&self.root);
        let side = space::PAGE_SIDE;
        let width = (self.pane.width() - 2.0 * side).max(1.0);
        let inner = (width - 2.0 * space::CARD_PADDING).max(1.0);
        let mut y = PANE_TOP;
        if !self.back.isHidden() {
            self.back.setFrameOrigin(NSPoint::new(side, y));
            y += self.back.frame().size.height + BACK_GAP;
        }
        // A service's chip before its title, the title on its middle.
        let service = !self.chip.isHidden();
        let indent = if service {
            IconChip::SIDE + CHIP_GAP
        } else {
            0.0
        };
        let heading = self.heading.fit((width - indent).max(1.0));
        let chip_y = y + ((heading - IconChip::SIDE) / 2.0).round();
        self.chip.setFrameOrigin(NSPoint::new(side, chip_y));
        self.heading.setFrameOrigin(NSPoint::new(side + indent, y));
        y += heading;
        let about = !self.about.text().is_empty();
        self.about.setHidden(!about);
        if about {
            y += ABOUT_GAP;
            let height = self.about.fit(width);
            self.about.setFrameOrigin(NSPoint::new(side, y));
            y += height;
        }
        if service {
            // Its state as its tile says it: the dot, then the words.
            y += ABOUT_GAP;
            let line = Role::Small.style().line_height;
            let text_x = DOT + DOT_GAP;
            let height = self.state.fit((width - text_x).max(1.0));
            self.state.setFrameOrigin(NSPoint::new(side + text_x, y));
            self.state_dot
                .setFrameOrigin(NSPoint::new(side, y + ((line - DOT) / 2.0).round()));
            y += height;
        }
        y += HEADING_GAP;
        let problem = !self.problem.text().is_empty();
        self.problem.setHidden(!problem);
        self.problem_dot.setHidden(!problem);
        if problem {
            let indent = DOT + DOT_GAP;
            let height = self.problem.fit((width - indent).max(1.0));
            self.problem.setFrameOrigin(NSPoint::new(side + indent, y));
            let line = Role::Small.style().line_height;
            self.problem_dot
                .setFrameOrigin(NSPoint::new(side, y + ((line - DOT) / 2.0).round()));
            if let Some(layer) = self.problem_dot.layer() {
                layer.setBackgroundColor(Some(&palette.cg(Token::Error)));
            }
            y += height + HEADING_GAP;
        }
        y = self.layout_tiles(y, width);
        let core = self.core.get().is_some();
        self.pocket
            .view()
            .setHidden(!core || !self.pocket.has_data());
        let open = self.open.borrow();
        let cards = self.cards.borrow();
        let mut first = true;
        for (at, card) in cards.iter().enumerate() {
            if core && at == self.core_after.get() {
                y = self.layout_core(y, width);
            }
            if let Some(heading) = &card.heading {
                if !first {
                    y += SECTION_GAP - CARD_GAP;
                }
                let height = heading.fit(width);
                heading.setFrameOrigin(NSPoint::new(side, y));
                y += height + SECTION_HEADING_GAP;
            }
            first = false;
            // A fold's rows hide while it is closed; its chevron turns
            // down open.
            for row in &card.rows {
                if let (Live::Fold(button), Some(index)) = (&row.live, row.opens) {
                    let icon = if open.contains(&(at, index)) {
                        Icon::Down
                    } else {
                        Icon::Chevron
                    };
                    button.set_content(ButtonContent {
                        label: String::new(),
                        icon: Some(icon),
                        count: None,
                    });
                }
                let hidden = row.folded.is_some_and(|fold| !open.contains(&(at, fold)));
                for view in row.views() {
                    view.setHidden(hidden);
                }
            }
            // One placement for the notes' buttons on the whole card.
            let widths: Vec<f64> = card
                .rows
                .iter()
                .filter(|row| !is_folded(row, at, &open))
                .filter_map(RowViews::note_buttons_width)
                .collect();
            let at_end = buttons_at_end(&widths, inner);
            let mut top = 0.0;
            // One rhythm down a card: rows 10 apart above and below.
            for row in card.rows.iter().filter(|row| !is_folded(row, at, &open)) {
                top = layout_row(row, &card.card.content, inner, top, at_end);
            }
            let height = Card::height_for(top);
            card.card.view.setFrame(NSRect::new(
                NSPoint::new(side, y),
                NSSize::new(width, height),
            ));
            // Inset by the padding: the card was made before its size was known.
            card.card.content.setFrame(NSRect::new(
                NSPoint::new(space::CARD_PADDING, space::CARD_PADDING),
                NSSize::new(inner, top),
            ));
            y += height + CARD_GAP;
        }
        if core && self.core_after.get() >= cards.len() {
            y = self.layout_core(y, width);
        }
        self.pane.finish(y - CARD_GAP + PANE_BOTTOM);
    }

    /// The shelves' headings and their tiles in rows from `y`, `width`
    /// wide; returns the y under them.
    fn layout_tiles(&self, mut y: f64, width: f64) -> f64 {
        let shelves = self.shelves.borrow();
        if shelves.is_empty() {
            return y;
        }
        let side = space::PAGE_SIDE;
        let columns = tile_columns(width);
        let tile_width = ((width - TILE_GAP * (columns - 1) as f64) / columns as f64).floor();
        for (at, shelf) in shelves.iter().enumerate() {
            if at > 0 {
                y += SECTION_GAP - CARD_GAP;
            }
            let height = shelf.heading.fit(width);
            shelf.heading.setFrameOrigin(NSPoint::new(side, y));
            y += height + SECTION_HEADING_GAP;
            // Row by row, each as tall as its tallest tile.
            for row in shelf.tiles.chunks(columns) {
                let tall = row
                    .iter()
                    .map(|(_, tile)| tile.height_for(tile_width))
                    .fold(ServiceTile::height(), f64::max);
                for (column, (_, tile)) in row.iter().enumerate() {
                    tile.setFrame(NSRect::new(
                        NSPoint::new(side + column as f64 * (tile_width + TILE_GAP), y),
                        NSSize::new(tile_width, tall),
                    ));
                }
                y += tall + TILE_GAP;
            }
            y += CARD_GAP - TILE_GAP;
        }
        y
    }

    /// The core's pane at `y`, `width` wide; returns the y under it.
    fn layout_core(&self, y: f64, width: f64) -> f64 {
        if !self.pocket.has_data() {
            return y;
        }
        let height = self.pocket.fit(width);
        self.pocket
            .view()
            .setFrameOrigin(NSPoint::new(space::PAGE_SIDE, y));
        y + height + CARD_GAP
    }
}

/// Whether `row` of the `at`th card is under a fold closed.
fn is_folded(row: &RowViews, at: usize, open: &HashSet<(usize, u8)>) -> bool {
    row.folded.is_some_and(|fold| !open.contains(&(at, fold)))
}

/// The option `chosen` of `options`, as a choice's row shows it.
fn chosen_text(options: &[String], chosen: Option<usize>) -> String {
    chosen
        .and_then(|at| options.get(at))
        .cloned()
        .unwrap_or_default()
}

/// `code` with a break allowed after each slash (a zero-width space), so
/// a long path wraps at its folders rather than anywhere.
pub(crate) fn code_breaks(code: &str) -> String {
    code.replace('/', "/\u{200B}")
}

/// What VoiceOver says of a choice's value button: its title, then the
/// option chosen ("Size, Standard"), as the pocket's pages say it.
pub(crate) fn choice_spoken(title: &str, value: &str) -> String {
    if value.is_empty() {
        title.to_string()
    } else {
        format!("{title}, {value}")
    }
}

/// `view`, held as a plain view.
fn view_of(view: &NSView) -> Retained<NSView> {
    view.retain()
}

/// A small button as wide as it needs.
fn size_button(button: &PebbleButton) {
    let width = button.fitting_width();
    button.setFrameSize(NSSize::new(width, ButtonKind::Tab.view_height()));
}

/// Lays `row` out on `content` from `top`, `width` wide, a note's buttons
/// at its end when `at_end`; returns the y below it.
fn layout_row(row: &RowViews, content: &CardContent, width: f64, top: f64, at_end: bool) -> f64 {
    // A choice or the swatches go under the title when they must.
    if let (Some((control, under)), Head::Row(settings_row)) = (row.live.under(width), &row.head)
        && row.under.replace(under) != under
    {
        if under {
            settings_row.set_control(None);
            content.addSubview(&control);
            // A text box has its name and its help already.
            if !matches!(row.live, Live::Text(..)) {
                control.setAccessibilityLabel(Some(&NSString::from_str(&row.title)));
                control.setAccessibilityHelp(Some(&NSString::from_str(&row.explanation.borrow())));
            }
        } else {
            settings_row.set_control(Some(&control));
        }
    }
    if let Live::Options(list) = &row.live {
        list.borrow().fit(width);
    }
    if let Live::Kinds(kinds) = &row.live {
        kinds.fit(width);
    }
    if let Live::Choice(button, _) = &row.live {
        // A long value takes no more than its share of the row.
        let most = (END_SHARE * width).max(1.0);
        let size = button.frame().size;
        if size.width > most {
            button.setFrameSize(NSSize::new(most, size.height));
        }
    }
    let at_end = at_end && row.note_buttons_width().is_some();
    if let Live::Text(text, _) = &row.live {
        // As wide as a name needs, at the end or under the title; a box
        // of several lines as wide as the row.
        let box_width = text_width(text.lines(), width);
        text.setFrameSize(NSSize::new(box_width, text.box_height()));
    }
    let mut y = match &row.head {
        Head::Row(settings_row) => {
            settings_row.setFrameOrigin(NSPoint::new(0.0, top));
            top + settings_row.fit(width)
        }
        Head::Scene(scene) => {
            let height = SceneView::height();
            scene.setFrame(NSRect::new(
                NSPoint::new(0.0, top + ROW_PAD),
                NSSize::new(width, height),
            ));
            top + height + 2.0 * ROW_PAD
        }
        Head::Note(note) => {
            let (end_width, end_height) = if at_end {
                let height = row.buttons.iter().map(|b| b.frame().size.height);
                (
                    row.note_buttons_width().unwrap_or(0.0) + ROW_GAP,
                    height.fold(0.0, f64::max),
                )
            } else {
                (0.0, 0.0)
            };
            let text_width = (width - end_width).max(1.0);
            let text_height = note.fit(text_width);
            let height = text_height.max(end_height) + 2.0 * ROW_PAD;
            note.setFrameOrigin(NSPoint::new(
                0.0,
                top + ((height - text_height) / 2.0).round(),
            ));
            if at_end {
                // Side by side, ending at the row's end.
                let mut x = width - (end_width - ROW_GAP);
                for button in &row.buttons {
                    let size = button.frame().size;
                    button.setFrameOrigin(NSPoint::new(
                        x,
                        top + ((height - size.height) / 2.0).round(),
                    ));
                    x += size.width + BUTTON_GAP;
                }
            }
            top + height.ceil()
        }
    };
    match &row.live {
        Live::Text(text, tip) => {
            // The box under the title, or at the row's end (in the row).
            let size = text.frame().size;
            let (x, box_top) = if row.under.get() {
                let box_top = y - ROW_PAD + UNDER_GAP;
                text.setFrameOrigin(NSPoint::new(0.0, box_top));
                (0.0, box_top)
            } else {
                (width - size.width, top + text.frame().origin.y)
            };
            // "Saved." under it once it saved, from where its text starts,
            // in room kept for it all along.
            let tip_top = box_top + size.height + SAVED_GAP;
            let line = Role::Small.style().line_height;
            let saved = !tip.text().is_empty();
            tip.setHidden(!saved);
            let tip_x = x + text_box::TEXT_X - LABEL_INSET;
            let tip_height = if saved { tip.fit(width - tip_x) } else { line };
            tip.setFrameOrigin(NSPoint::new(tip_x, tip_top));
            y = y.max((tip_top + tip_height.max(line) + ROW_PAD).ceil());
        }
        live if row.under.get() => {
            if let Some((control, _)) = live.under(width) {
                y = y - ROW_PAD + UNDER_GAP;
                control.setFrameOrigin(NSPoint::new(0.0, y));
                y += control.frame().size.height + ROW_PAD;
            }
        }
        _ => {}
    }
    if let (Some(bubble), Live::Toggle(toggle)) = (&row.bubble, &row.live) {
        // Over the switch, its tail on it: nothing the row says is under
        // it (y up in the bubble's view).
        let height = y - top;
        let switch = toggle.frame().size;
        let x = width - switch.width / 2.0;
        bubble.place(
            NSRect::new(NSPoint::new(0.0, top), NSSize::new(width, height)),
            objc2_core_foundation::CGPoint::new(
                x.round(),
                (height / 2.0 + switch.height / 2.0 + space::XXS).round(),
            ),
        );
    }
    if !at_end && !row.buttons.is_empty() {
        // Buttons under the row, flowing onto more lines when they must.
        let mut x = 0.0;
        let mut line = 0.0_f64;
        y = y - ROW_PAD + UNDER_GAP;
        for button in &row.buttons {
            let size = button.frame().size;
            if x > 0.0 && x + size.width > width {
                x = 0.0;
                y += line + BUTTON_GAP;
                line = 0.0;
            }
            button.setFrameOrigin(NSPoint::new(x, y));
            x += size.width + BUTTON_GAP;
            line = line.max(size.height);
        }
        y += line + ROW_PAD;
    }
    y
}

/// Whether a button `button` wide goes under its row's title on a row
/// `width` wide: when it takes more than [`END_SHARE`] of it.
pub(crate) fn button_under(button: f64, width: f64) -> bool {
    button > END_SHARE * width
}

/// Whether a text box of `lines` goes under its row's title on a row
/// `width` wide: always for several lines, for one when the row is too
/// narrow to keep it whole at its end.
pub(crate) fn text_under(lines: usize, width: f64) -> bool {
    lines > 1 || LINE_BOX > END_SHARE * width
}

/// The width of a text box of `lines` on a row `width` wide: a name's
/// [`LINE_BOX`] (the row's width if narrower), the row's for several lines.
pub(crate) fn text_width(lines: usize, width: f64) -> f64 {
    if lines > 1 {
        width
    } else {
        LINE_BOX.min(width)
    }
}

/// A section's heading on a page of several: body strong, `ink`,
/// sentence case as written, wrapping.
fn section_heading(mtm: MainThreadMarker, text: &str) -> Retained<Paragraph> {
    Paragraph::new(mtm, text, Role::BodyStrong.style(), Token::Ink, true)
}

/// A note in the small style, wrapping, in `ink2` (`ink` for a problem);
/// it recolors itself.
fn note_label(mtm: MainThreadMarker, text: &str, problem: bool) -> Retained<Paragraph> {
    let ink = if problem { Token::Ink } else { Token::Ink2 };
    Paragraph::new(mtm, text, Role::Small.style(), ink, true)
}

#[cfg(test)]
mod tests;
