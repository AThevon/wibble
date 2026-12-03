//! What a module shows, as data. Explanations belong to their control
//! (`about`), never to the next row.

use super::ControlKey;
use crate::i18n::Tr;
use crate::ui::creature_menu::Glyph;
use crate::ui::design::Icon;

/// What one module shows on a page of the Settings: a few controls under
/// a title. A module may give several, on several pages (`creature` gives
/// one to each page of Wibble's), and a page gathers the sections of every
/// module that lands there, in registry order (Wibble's Reactions page:
/// calls, Focus, the timer, presence...). Each module keeps owning its
/// settings: only where its section is drawn changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// The page it lands on, which names its group ([`Page::group`]).
    pub page: Page,
    pub title: String,
    /// The switch in `controls` that turns the whole section on: drawn
    /// big at the top of its page, and the other controls only show while
    /// it is on.
    pub main: Option<ControlKey>,
    pub controls: Vec<Control>,
    /// Its tile, on a page of tiles ([`Page::tiles`]: Services): what the
    /// tile shows before it is opened.
    pub tile: Option<Tile>,
    /// The bubble over Wibble's head of what a switch of `controls` makes
    /// it do, by its key: on Wibble › Reactions and calm, the row shows it
    /// once as the pointer comes over it.
    pub bubbles: Vec<(ControlKey, Bubble)>,
    /// The band of its page it joins: the sections of one band share one
    /// card under the band's heading, in registry order (Wibble's
    /// reactions: "It keeps quiet", "It reacts"; every permission on one
    /// card). `None`: a card (and a heading) of its own.
    pub band: Option<Band>,
}

impl Section {
    /// A section of `controls` titled `title` on `page`, with no main
    /// switch and no tile.
    pub fn new(page: Page, title: impl Into<String>, controls: Vec<Control>) -> Section {
        Section {
            page,
            title: title.into(),
            main: None,
            controls,
            tile: None,
            bubbles: Vec::new(),
            band: None,
        }
    }

    /// It joins `band` of its page.
    pub fn in_band(self, band: Band) -> Section {
        Section {
            band: Some(band),
            ..self
        }
    }

    /// Its main switch is `key`.
    pub fn with_main(self, key: ControlKey) -> Section {
        Section {
            main: Some(key),
            ..self
        }
    }

    /// Its tile on a page of tiles.
    pub fn with_tile(self, tile: Tile) -> Section {
        Section {
            tile: Some(tile),
            ..self
        }
    }

    /// The switch `key` makes Wibble do what `bubble` shows.
    pub fn with_bubble(mut self, key: ControlKey, bubble: Bubble) -> Section {
        self.bubbles.push((key, bubble));
        self
    }

    /// The bubble of what the switch `key` makes Wibble do, if any.
    pub fn bubble(&self, key: ControlKey) -> Option<Bubble> {
        self.bubbles
            .iter()
            .find_map(|(k, bubble)| (*k == key).then_some(*bubble))
    }

    /// The group of its page.
    pub fn group(&self) -> Group {
        self.page.group()
    }

    /// Its main switch and whether it is on, when it names one.
    pub fn main_switch(&self) -> Option<(ControlKey, bool)> {
        let main = self.main?;
        self.controls.iter().find_map(|control| match control {
            Control::Switch { key, on, .. } if *key == main => Some((main, *on)),
            _ => None,
        })
    }

    /// Every control, those under a fold too, in order.
    pub fn all_controls(&self) -> Vec<&Control> {
        fn walk<'a>(controls: &'a [Control], out: &mut Vec<&'a Control>) {
            for control in controls {
                out.push(control);
                if let Control::Fold { controls, .. } = control {
                    walk(controls, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.controls, &mut out);
        out
    }
}

/// A band of a page: the sections that share one card, under one heading
/// ([`Section::band`]), in this order on their page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Band {
    /// "It keeps quiet": calls, a Focus, a timer.
    Quiet,
    /// "It reacts": away, late, another app, music.
    Reacts,
    /// Every macOS permission, a line each, under the page's own title.
    Permissions,
}

impl Band {
    pub const ALL: [Band; 3] = [Band::Quiet, Band::Reacts, Band::Permissions];

    /// The key of its heading in the core strings; `None` for none.
    pub const fn title_key(self) -> Option<&'static str> {
        match self {
            Band::Quiet => Some("core.band.quiet"),
            Band::Reacts => Some("core.band.reacts"),
            Band::Permissions => None,
        }
    }
}

/// The groups of the detail view's nav, top to bottom: each a question
/// one asks ("what does it look like?", "what does my pocket show?",
/// "what is it plugged into?"...), with its icon and its pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// "Talk": the conversation, a place of its own rather than settings;
    /// in the nav only while a module holds a conversation (the brain on).
    Talk,
    /// "Wibble": what it looks like and how it lives on the desktop.
    Wibble,
    /// "Pocket": what the pocket shows, where and how.
    Pocket,
    /// "Services": what Wibble is plugged into, what it reads and with
    /// which permission; a page of tiles, one per module.
    Services,
    /// "AI": what the brain does, with what, and what it remembers.
    Brain,
    /// "Privacy": what leaves the Mac, what is read, what is seen.
    Privacy,
    /// "General": the language, energy, updates, about.
    General,
}

impl Group {
    /// Every group, in nav order.
    pub const ALL: [Group; 7] = [
        Group::Talk,
        Group::Wibble,
        Group::Pocket,
        Group::Services,
        Group::Brain,
        Group::Privacy,
        Group::General,
    ];

    /// Its id: its strings' keys, the snapshots' names.
    pub const fn id(self) -> &'static str {
        match self {
            Group::Talk => "talk",
            Group::Wibble => "wibble",
            Group::Pocket => "pocket",
            Group::Services => "services",
            Group::Brain => "brain",
            Group::Privacy => "privacy",
            Group::General => "general",
        }
    }

    /// The key of its name in the core strings ("core.group.wibble").
    pub const fn title_key(self) -> &'static str {
        match self {
            Group::Talk => "core.group.talk",
            Group::Wibble => "core.group.wibble",
            Group::Pocket => "core.group.pocket",
            Group::Services => "core.group.services",
            Group::Brain => "core.group.brain",
            Group::Privacy => "core.group.privacy",
            Group::General => "core.group.general",
        }
    }

    /// Its icon in the nav (Wibble's: the jelly's silhouette, which the
    /// nav draws as the kind on the desktop, `Icon::kind`).
    pub const fn icon(self) -> Icon {
        match self {
            Group::Talk => Icon::Chat,
            Group::Wibble => Icon::Wibble,
            Group::Pocket => Icon::Pocket,
            Group::Services => Icon::Plug,
            Group::Brain => Icon::Chip,
            Group::Privacy => Icon::Shield,
            Group::General => Icon::Settings,
        }
    }

    /// Its pages, in nav order, those reached from another page too
    /// ([`Page::parent`]).
    pub const fn pages(self) -> &'static [Page] {
        match self {
            Group::Talk => &[Page::Talk],
            Group::Wibble => &[Page::Looks, Page::Character, Page::Reactions, Page::Hiding],
            Group::Pocket => &[Page::Layout, Page::Pockets, Page::Shortcut],
            Group::Services => &[Page::Services],
            Group::Brain => &[
                Page::Mind,
                Page::Memory,
                Page::Memories,
                Page::Conversations,
            ],
            Group::Privacy => &[Page::Captures, Page::Outgoing, Page::Permissions],
            Group::General => &[
                Page::Language,
                Page::Startup,
                Page::Energy,
                Page::Updates,
                Page::About,
                Page::Licences,
            ],
        }
    }

    /// Only in the nav while a module holds a conversation: Talk. It
    /// goes and comes back without moving the others.
    pub const fn needs_conversation(self) -> bool {
        matches!(self, Group::Talk)
    }
}

/// The pages of the detail view, each in one group ([`Page::group`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Page {
    /// Talk: the conversation and its past ones (no section lands here).
    Talk,
    /// Wibble › Looks: the kind, the name, the theme, the size.
    Looks,
    /// Wibble › Character: liveliness, the pointer, talking, glances, the
    /// brain's own words for remarks.
    Character,
    /// Wibble › Reactions and calm: when it reacts and when it stays
    /// quiet (calls, a Focus, a timer, away, late, apps, music).
    Reactions,
    /// Wibble › Hiding.
    Hiding,
    /// Pocket › Layout: how it opens (density, where it opens, the Ask
    /// field); the pocket itself is edited in place.
    Layout,
    /// Pocket › Pockets: the profiles.
    Pockets,
    /// Pocket › Shortcut: the one shortcut, its keys, what it opens.
    Shortcut,
    /// Services: a page of tiles, one per module, each opening its page.
    Services,
    /// AI › Brain: the brain, who answers, the connection, long answers.
    Mind,
    /// AI › Memory: remembering new things, a link to the memories.
    Memory,
    /// AI › Memory › Its memories: the list, a page of content reached
    /// from Memory.
    Memories,
    /// AI › Conversations: keeping them, a new one, forgetting them all.
    Conversations,
    /// Privacy › Screenshots and screen sharing.
    Captures,
    /// Privacy › What is sent where.
    Outgoing,
    /// Privacy › Permissions: every macOS permission in use, its state
    /// and the service it serves.
    Permissions,
    /// General › Language.
    Language,
    /// General › Startup: opening at login, the menu bar icon.
    Startup,
    /// General › Energy: quality, Low Power Mode.
    Energy,
    /// General › Updates.
    Updates,
    /// General › About: the version, the welcome again.
    About,
    /// General › About › Licences: what Wibble is built with and under
    /// which licence, a page of content reached from About.
    Licences,
}

impl Page {
    /// Every page, group by group in nav order.
    pub const ALL: [Page; 22] = [
        Page::Talk,
        Page::Looks,
        Page::Character,
        Page::Reactions,
        Page::Hiding,
        Page::Layout,
        Page::Pockets,
        Page::Shortcut,
        Page::Services,
        Page::Mind,
        Page::Memory,
        Page::Memories,
        Page::Conversations,
        Page::Captures,
        Page::Outgoing,
        Page::Permissions,
        Page::Language,
        Page::Startup,
        Page::Energy,
        Page::Updates,
        Page::About,
        Page::Licences,
    ];

    /// The group it is in.
    pub const fn group(self) -> Group {
        match self {
            Page::Talk => Group::Talk,
            Page::Looks | Page::Character | Page::Reactions | Page::Hiding => Group::Wibble,
            Page::Layout | Page::Pockets | Page::Shortcut => Group::Pocket,
            Page::Services => Group::Services,
            Page::Mind | Page::Memory | Page::Memories | Page::Conversations => Group::Brain,
            Page::Captures | Page::Outgoing | Page::Permissions => Group::Privacy,
            Page::Language
            | Page::Startup
            | Page::Energy
            | Page::Updates
            | Page::About
            | Page::Licences => Group::General,
        }
    }

    /// Its id: its strings' keys ("core.page.looks"), the snapshots'
    /// names.
    pub const fn id(self) -> &'static str {
        match self {
            Page::Talk => "talk",
            Page::Looks => "looks",
            Page::Character => "character",
            Page::Reactions => "reactions",
            Page::Hiding => "hiding",
            Page::Layout => "layout",
            Page::Pockets => "pockets",
            Page::Shortcut => "shortcut",
            Page::Services => "services",
            Page::Mind => "mind",
            Page::Memory => "memory",
            Page::Memories => "memories",
            Page::Conversations => "conversations",
            Page::Captures => "captures",
            Page::Outgoing => "outgoing",
            Page::Permissions => "permissions",
            Page::Language => "language",
            Page::Startup => "startup",
            Page::Energy => "energy",
            Page::Updates => "updates",
            Page::About => "about",
            Page::Licences => "licences",
        }
    }

    /// The key of its title in the core strings.
    pub const fn title_key(self) -> &'static str {
        match self {
            Page::Talk => "core.page.talk",
            Page::Looks => "core.page.looks",
            Page::Character => "core.page.character",
            Page::Reactions => "core.page.reactions",
            Page::Hiding => "core.page.hiding",
            Page::Layout => "core.page.layout",
            Page::Pockets => "core.page.pockets",
            Page::Shortcut => "core.page.shortcut",
            Page::Services => "core.page.services",
            Page::Mind => "core.page.mind",
            Page::Memory => "core.page.memory",
            Page::Memories => "core.page.memories",
            Page::Conversations => "core.page.conversations",
            Page::Captures => "core.page.captures",
            Page::Outgoing => "core.page.outgoing",
            Page::Permissions => "core.page.permissions",
            Page::Language => "core.page.language",
            Page::Startup => "core.page.startup",
            Page::Energy => "core.page.energy",
            Page::Updates => "core.page.updates",
            Page::About => "core.page.about",
            Page::Licences => "core.page.licences",
        }
    }

    /// The key of the line under its title, only where it says what the
    /// title cannot: most pages have none.
    pub const fn about_key(self) -> Option<&'static str> {
        match self {
            Page::Talk => Some("core.page.talk_about"),
            Page::Pockets => Some("core.page.pockets_about"),
            Page::Outgoing => Some("core.page.outgoing_about"),
            _ => None,
        }
    }

    /// The page it is reached from, by a link, instead of the nav: the
    /// memories from Memory, the licences from About.
    pub const fn parent(self) -> Option<Page> {
        match self {
            Page::Memories => Some(Page::Memory),
            Page::Licences => Some(Page::About),
            _ => None,
        }
    }

    /// A page of tiles: each section is a tile ([`Section::tile`]) that
    /// opens a page of its own, in place, with a way back.
    pub const fn tiles(self) -> bool {
        matches!(self, Page::Services)
    }

    /// The part of the pocket's editor it shows, on the pocket's pages.
    pub const fn pocket(self) -> Option<PocketPage> {
        match self {
            Page::Layout => Some(PocketPage::Layout),
            Page::Pockets => Some(PocketPage::Pockets),
            Page::Shortcut => Some(PocketPage::Shortcut),
            _ => None,
        }
    }
}

/// What a tile of the Services page shows of its module before it is
/// opened: its icon, its name (the section's title), its macOS permission
/// in words and a dot of its state.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub icon: Icon,
    /// The heading it goes under.
    pub shelf: Shelf,
    pub status: Status,
    /// The macOS permission it needs, in a few words ("Your calendar");
    /// `None` for none (the core says so).
    pub permission: Option<String>,
}

/// The headings of the Services page, in page order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Shelf {
    /// "Your apps": the calendar, reminders, music, the coding agents.
    Apps,
    /// "This Mac": the battery, the processor and memory.
    Mac,
    /// "Little tools": the timer, the note, keep awake.
    Tools,
    /// "Advanced", last: what few need at first and is off as it comes
    /// (the clipboard, the network, the disk). Nothing less: the same
    /// tiles, the same pages, the same cards.
    Advanced,
}

impl Shelf {
    pub const ALL: [Shelf; 4] = [Shelf::Apps, Shelf::Mac, Shelf::Tools, Shelf::Advanced];

    /// The key of its heading in the core strings.
    pub const fn title_key(self) -> &'static str {
        match self {
            Shelf::Apps => "core.shelf.apps",
            Shelf::Mac => "core.shelf.mac",
            Shelf::Tools => "core.shelf.tools",
            Shelf::Advanced => "core.shelf.advanced",
        }
    }
}

/// A tile's dot: full on, hollow off, gently pulsing while a permission
/// waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    On,
    Off,
    /// On, but macOS has not let it read what it needs yet (not asked,
    /// or refused).
    Waiting,
}

impl Status {
    /// `on`, and waiting while `granted` is false.
    pub fn of(on: bool, granted: bool) -> Status {
        match (on, granted) {
            (false, _) => Status::Off,
            (true, true) => Status::On,
            (true, false) => Status::Waiting,
        }
    }

    /// The key of its words in the core strings ("On", "Waiting for a
    /// permission").
    pub const fn words_key(self) -> &'static str {
        match self {
            Status::On => "core.status.on",
            Status::Off => "core.status.off",
            Status::Waiting => "core.status.waiting",
        }
    }
}

/// Where a [`Control::Link`] goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Link {
    /// A page (Pocket › Layout, AI › Memory › Its memories).
    Page(Page),
    /// A module's own page, opened from its tile (by its id).
    Service(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    Switch {
        key: ControlKey,
        title: String,
        on: bool,
        about: Option<String>,
    },
    Pick {
        key: ControlKey,
        title: String,
        options: Vec<String>,
        chosen: Option<usize>,
        about: Option<String>,
        style: PickStyle,
    },
    /// A text the user writes. `lines` is 1 for a compact field of one
    /// line at the row's end (a name), more for a box that many lines tall
    /// under the title (a note), where Shift and Return add a line. Return
    /// or leaving the box saves it. It takes at most `max` characters, 0
    /// for no limit (what would pass them is not typed nor pasted).
    Write {
        key: ControlKey,
        title: String,
        hint: String,
        value: String,
        about: Option<String>,
        lines: u8,
        max: usize,
    },
    /// A secret the user pastes (an API key): a field of one line that
    /// never shows what is typed, a dot per character whoever looks at
    /// the screen, and has no way to show it. What was saved is never
    /// shown back: `hint` says whether one is kept. Sends `Value::Text`.
    Secret {
        key: ControlKey,
        title: String,
        hint: String,
        about: Option<String>,
    },
    Press {
        key: ControlKey,
        title: String,
    },
    /// One thing to do as a row: its short title, what it is about (a
    /// state, a consequence) in quiet words under it, its small button at
    /// the end ("Paste from other apps", macOS asks each time, "Open System
    /// Settings"). The button is never filled: a destructive one ("Forget
    /// them all") stays quiet.
    Action {
        key: ControlKey,
        title: String,
        about: Option<String>,
        button: String,
    },
    /// A choice whose options each say what they are and where they
    /// stand: stacked one per line on the page itself, each with a line
    /// under its name and a few words of state at its end ("found on this
    /// Mac"). `chosen: None` shows none chosen: a choice not made yet.
    /// Sends `Value::Pick` with the option's place.
    Options {
        key: ControlKey,
        title: String,
        options: Vec<Choice>,
        chosen: Option<usize>,
        about: Option<String>,
    },
    /// The kind of wibble on the desktop: one option per line, each with
    /// a small still portrait of the kind (the core renders it) and its
    /// character. Sends `Value::Pick` with the option's place.
    Kinds {
        key: ControlKey,
        title: String,
        options: Vec<KindOption>,
        chosen: Option<usize>,
    },
    /// A line of status or explanation of its own.
    Say(String),
    /// Where something stands, in a few words, with what it means and
    /// what to do about it in quiet words under them (a guide's step:
    /// "Ollama is not open", why, what the buttons do). The `Press` that
    /// follow are its buttons, under it. Unlike a `Say` with buttons,
    /// whose whole text is said strongly: for more than a line.
    State {
        title: String,
        about: String,
    },
    /// A line of code or a path, as it is written in a file (a JSON line
    /// of the agents' settings): in the fixed-width face, broken after
    /// its slashes when it must wrap.
    Code(String),
    /// A little scene that shows what a setting does, on a card of its
    /// own (the screen shared, on Privacy › Screenshots).
    Scene(Scene),
    /// A pane the core draws itself in this section's place, from what it
    /// gathers across the modules: alone in its section, which then has no
    /// other row. What the user does there still comes back to the module
    /// as inputs.
    Pane(CorePane),
    /// Rare settings, or what only some want to read, folded under one
    /// line that opens them: `title`, or "More settings" when `None`
    /// ("What Wibble changes", over the agents' paths and JSON).
    Fold {
        title: Option<String>,
        controls: Vec<Control>,
    },
    /// A line that goes to another page where the setting lives (one
    /// setting, one place): "Its card in the pocket", "Its memories (4)".
    /// The core follows it; nothing is sent to the module.
    Link {
        title: String,
        about: Option<String>,
        to: Link,
        /// A dot of state before its chevron, as a tile's (a permission's
        /// line on Privacy › Permissions); its words are in `about`.
        dot: Option<Status>,
    },
}

impl Control {
    /// A service's link to its card in the pocket, on Pocket › Layout,
    /// where the pocket is edited in place (adding its card there turns
    /// the service on).
    pub fn card_link(tr: &Tr) -> Control {
        Control::Link {
            title: tr.get("core.link.card").to_string(),
            about: Some(tr.get("core.link.card_about").to_string()),
            to: Link::Page(Page::Layout),
            dot: None,
        }
    }

    /// A service's link to a line of its own on Wibble › Reactions and
    /// calm, named `title` as the line is.
    pub fn reaction_link(tr: &Tr, title: impl Into<String>) -> Control {
        Control::Link {
            title: title.into(),
            about: Some(tr.with("core.link.reactions_about", &[])),
            to: Link::Page(Page::Reactions),
            dot: None,
        }
    }
}

/// What Wibble does when a reaction plays, as the little bubble over
/// its head shows it (`Section::bubbles`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bubble {
    /// It keeps quiet: "…".
    Hush,
    /// It looks up: "!".
    Look,
    /// It dozes off: "z".
    Doze,
    /// It yawns: "o".
    Yawn,
    /// It dances: a note.
    Dance,
}

/// A little scene the core draws itself (`Control::Scene`) from what the
/// module says, and plays once when that changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// The screen shared: the user's screen and what others see, a window
    /// and the wibble of `kind` on both, gone from the others' while
    /// `hidden`.
    SharedScreen { kind: &'static str, hidden: bool },
}

/// An option of `Control::Options`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    /// What it is, or what it needs, in a line under its name.
    pub note: Option<String>,
    /// Where it stands, in a few words at the line's end.
    pub state: Option<String>,
}

/// A kind of wibble offered by `Control::Kinds`.
#[derive(Clone, Debug, PartialEq)]
pub struct KindOption {
    /// The kind's id (`creature::kind::Kind::id`), for its portrait.
    pub kind: &'static str,
    pub name: String,
    /// Its character, in a line ("Curious and playful").
    pub character: String,
}

/// The panes the core draws itself (`Control::Pane`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CorePane {
    /// A page of the pocket's editor (`ui::pocket_editor`): how it opens,
    /// its profiles, its shortcut; its edits are
    /// `module::pocket::PocketEdit` inputs to the `creature` module.
    Pocket(PocketPage),
}

impl CorePane {
    /// One of the pocket's pages.
    pub fn is_pocket(self) -> bool {
        matches!(self, CorePane::Pocket(_))
    }
}

/// The pocket's editor's pages, one per page of the Pocket group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PocketPage {
    /// How it opens: density, where it opens, the Ask field.
    Layout,
    /// The profiles.
    Pockets,
    /// The shortcut, its keys, the card it opens on.
    Shortcut,
}

/// How a `Control::Pick` shows its options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickStyle {
    /// Its options stacked one per line under its title: for two
    /// options. A choice of more is a [`PickStyle::Row`].
    Segments,
    /// The habitat's theme swatches; `options` are the names of the
    /// creature's colour variants (`creature::kind::Kind::variants`), in
    /// the habitat's theme order.
    Swatches,
    /// One row with its title and the option chosen at its end; pressed,
    /// a sheet over the page stacks its options one per line (with their
    /// drawings), Esc closes it. Every choice of more than two options.
    Row(Drawings),
}

/// The drawings before a [`PickStyle::Row`]'s options in its sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawings {
    /// Words only.
    None,
    /// The creature's silhouette, growing from the first option to the
    /// last (its sizes).
    Silhouettes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub key: ControlKey,
    pub title: String,
    pub glyph: Option<Glyph>,
    pub kind: MenuKind,
    pub place: MenuPlace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuKind {
    /// Sends `Value::Press`.
    Do,
    /// Shows a switch; sends `Value::Set(!on)`.
    Switch(bool),
    /// One of a few choices, `chosen` marked; sends `Value::Pick(pick)`.
    /// The menu stays open.
    Choice { chosen: bool, pick: usize },
    /// The colours of kind `kind`'s themes as swatches, `chosen` ringed;
    /// sends `Value::Pick` with the theme's place. The menu stays open.
    Swatches { kind: &'static str, chosen: usize },
    /// A quiet heading over the rows after it ("Colour").
    Note,
    /// The space before a new heading.
    Gap,
}

/// Where a module's row goes in the creature menu, grouped by what the
/// user wants to do (docs/creature.md, "The menu"): talking to it first,
/// then playing and the tools, then the wibble's own states, then the
/// pocket with Settings, and the rest under "More". Several rows of one
/// module among the tools make a submenu of their own, named after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPlace {
    /// At the top, alone: talking to it.
    Talk,
    /// With Play: what it does for the user (a timer, what it holds,
    /// keeping the Mac awake).
    Tools,
    /// With Hide: how the wibble itself is (staying calm).
    Itself,
    /// With Settings: the pocket.
    Pocket,
    /// Under "More", over Quit: the rest (screenshots, history, updates,
    /// a report).
    More,
    /// The brain's submenu, beside talking to it: which brain answers.
    Mind,
    /// The wibble's submenu, with the pocket: its kind, its colour, its
    /// size.
    Looks,
}

/// One card of the pocket: a module's reading at a glance, drawn by the core.
/// A module may offer several; the pocket places those the user chose and
/// fills its free cells with the others (`module::pocket::solve`).
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// Stable per module ("battery", "cpu"): pinning and VoiceOver.
    pub key: ControlKey,
    pub title: String,
    /// The headline, in words or a short figure: "42 %", "Chrome is busy".
    /// Every text wraps to the card's width, never cut: keep the reading
    /// and the detail within two lines of a column (about 16 and 26
    /// letters a line).
    pub reading: String,
    /// One more line, if it helps: "3 h 10 left".
    pub detail: Option<String>,
    pub tone: Tone,
    /// 0 for an ordinary card; higher wants the pocket's free place now.
    pub urgency: u8,
    /// What the card's buttons do, [`Card::MAX_ACTIONS`] at most, in
    /// order (more are not drawn). A switch is the whole card and its
    /// only action: the others are dropped then.
    pub actions: Vec<CardAction>,
    /// What makes it known at a glance, before a word is read: its own
    /// icon and a small picture of its figure. Nothing by default.
    pub art: Art,
}

impl Card {
    /// The most buttons a card holds.
    pub const MAX_ACTIONS: usize = 3;
}

/// A card's own look, drawn by the core: an icon of its own over its
/// module's (Codex's braces beside Claude Code's prompt, a battery as
/// full as it is) and a gauge of its figure. Shown as the user's slot
/// for the card says (its icon on or off, its colour).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Art {
    /// In place of its module's icon, when the card shows one.
    pub icon: Option<Icon>,
    pub gauge: Option<Gauge>,
}

impl Art {
    /// A gauge, with its module's icon.
    pub fn gauge(gauge: Gauge) -> Art {
        Art {
            icon: None,
            gauge: Some(gauge),
        }
    }

    /// Its own icon too.
    pub fn with_icon(self, icon: Icon) -> Art {
        Art {
            icon: Some(icon),
            ..self
        }
    }
}

/// A small picture of a card's figure, drawn in its corner or under its
/// reading in the card's colour. Every share is 0 to 1 (clamped when
/// drawn).
#[derive(Clone, Debug, PartialEq)]
pub enum Gauge {
    /// A ring filling clockwise from the top (a timer's time gone, a
    /// quota used), with a short word inside it ("5 h", "wk"; may be
    /// empty).
    Ring { fill: f32, label: String },
    /// A battery as full as `level`, a bolt in it while it charges.
    Battery { level: f32, charging: bool },
    /// A bar across the card, `fill` of it full (a disk's room used).
    Bar { fill: f32 },
    /// The last readings, oldest first, as a small area chart (how busy
    /// the processor was these last minutes).
    Spark(Vec<f32>),
    /// The hours ahead as a track, now at its left: `from` to `to` of it
    /// taken (the next meeting); `to` past 1 runs off its end.
    Span { from: f32, to: f32 },
}

impl Gauge {
    /// Drawn beside the card's reading, at its end; else across the
    /// card, under its reading.
    pub fn in_corner(&self) -> bool {
        matches!(self, Gauge::Ring { .. } | Gauge::Battery { .. })
    }
}

/// How a card reads. Nothing sad: a low battery is a `Notice`, not an alarm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Calm,
    Notice,
    /// Something the user turned on is running (keep awake, a timer).
    Active,
}

/// One of a card's actions (or of a panel's): a small button that sends
/// `Value::Press`, or, for a switch, the whole card, which sends
/// `Value::Set(!on)` (the title is then the switch's name in the menu).
/// A button with an icon shows only the icon, and `title` is what
/// VoiceOver and its tooltip say ("Five more minutes").
#[derive(Clone, Debug, PartialEq)]
pub struct CardAction {
    pub key: ControlKey,
    pub title: String,
    pub kind: MenuKind,
    /// Drawn alone in place of the title: `Icon::Minus`, `Icon::Plus`.
    pub icon: Option<Icon>,
    /// A button that cannot be used now (a timer at its shortest) is
    /// drawn dimmed and sends nothing.
    pub enabled: bool,
}

impl CardAction {
    /// A button titled `title`.
    pub fn press(key: ControlKey, title: impl Into<String>) -> CardAction {
        CardAction {
            key,
            title: title.into(),
            kind: MenuKind::Do,
            icon: None,
            enabled: true,
        }
    }

    /// The whole card as a switch, `on` or not, named `title`.
    pub fn switch(key: ControlKey, title: impl Into<String>, on: bool) -> CardAction {
        CardAction {
            kind: MenuKind::Switch(on),
            ..CardAction::press(key, title)
        }
    }

    /// Shows `icon` alone; the title is still what it says.
    pub fn icon(self, icon: Icon) -> CardAction {
        CardAction {
            icon: Some(icon),
            ..self
        }
    }

    /// Usable or not now.
    pub fn enabled(self, enabled: bool) -> CardAction {
        CardAction { enabled, ..self }
    }
}

/// What a module's cards open into, in place inside the pocket
/// (`Module::panel`): a sheet that grows out of the card over the
/// pocket, at its own size ([`SheetSize`]), a header with a way back, the
/// module's name and a link to its settings, then these blocks, top down,
/// scrolling when long. Drawn by the core; what the user does comes back
/// as an `Input`, as from the Settings page.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    /// The header's title: the module's name.
    pub title: String,
    pub blocks: Vec<Block>,
    /// How big its sheet opens; the default fits its blocks.
    pub size: SheetSize,
    /// A sheet of their own for some of its cards (one per account): a
    /// click on such a card opens its own in place of this one.
    pub per_card: Vec<(ControlKey, Panel)>,
}

impl Panel {
    /// What a click on its card `key` opens: the card's own sheet if it
    /// has one, else this one.
    pub fn for_card(&self, key: ControlKey) -> Panel {
        self.per_card
            .iter()
            .find(|(each, _)| *each == key)
            .map_or_else(|| self.clone(), |(_, panel)| panel.clone())
    }
}

/// How big a card's sheet opens, in points: each side `None` for the
/// default (two of the pocket's columns wide; as tall as its blocks need,
/// up to what the screen holds over the pocket). A side bigger than the
/// screen allows is cut to it, the blocks scrolling inside.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SheetSize {
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl SheetSize {
    /// A sheet `width` wide, as tall as its blocks need.
    pub const fn wide(width: f64) -> SheetSize {
        SheetSize {
            width: Some(width),
            height: None,
        }
    }

    /// A sheet of exactly `width` by `height`.
    pub const fn of(width: f64, height: f64) -> SheetSize {
        SheetSize {
            width: Some(width),
            height: Some(height),
        }
    }
}

/// One part of a panel.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A text the user writes, `lines` tall: Return adds a line, leaving
    /// it (Esc, the way back) or Cmd and Return save it (`Value::Text`),
    /// and "Saved" shows under it. It takes the keyboard when the panel
    /// opens. `label` is its name to VoiceOver; it takes `max` characters
    /// at most (0 for no limit), what the module keeps.
    Editor {
        key: ControlKey,
        label: String,
        hint: String,
        value: String,
        lines: u8,
        max: usize,
    },
    /// Rows of a list, each with up to [`Row::MAX_BUTTONS`] small buttons.
    Rows(Vec<Row>),
    /// Readings, one a line, on one quiet pebble: a name and its value
    /// ("Memory", "11 GB of 16 GB"). Nothing to press.
    Facts(Vec<Fact>),
    /// A short heading for the block after it ("Tomorrow", "Codex"):
    /// sentence case, close to what it names.
    Label(String),
    /// A big figure ("25:00") with `less` and `more` on its sides (icon
    /// buttons), a `caption` under it in small quiet text ("Focus time
    /// left", none when empty) and a main button under that. `words` is
    /// what VoiceOver reads for the figure ("24 minutes left").
    Figure {
        figure: String,
        words: String,
        caption: String,
        less: Option<CardAction>,
        more: Option<CardAction>,
        main: Option<CardAction>,
    },
    /// A row of small buttons (a few quick choices).
    Buttons(Vec<CardAction>),
    /// A line of its own.
    Say(String),
    /// What shows while there is nothing yet: one quiet line.
    Empty(String),
    /// A live reading and its last minutes, drawn as a small area chart
    /// that glides along as readings come.
    Graph(Graph),
    /// Readings side by side, each a gauge filled as full as it is
    /// (memory used, the heat, the battery), two to a line.
    Meters(Vec<Meter>),
    /// Who takes what (the busiest apps): a line each, its app's icon,
    /// its name, a bar as long as its share and its figure.
    Shares(Vec<Share>),
    /// Keeping the Mac awake as a cup in a ring ([`Cup`]): the ring
    /// empties over the length chosen, the cup steams while it holds, and
    /// the whole is its switch.
    Cup(Cup),
    /// A choice among a few short options on one line, the chosen one
    /// marked (the lengths of a keep awake): `Value::Pick` on `key`.
    Segments {
        key: ControlKey,
        /// What VoiceOver calls the choice.
        label: String,
        options: Vec<String>,
        chosen: usize,
    },
    /// A line with its switch on a quiet pebble: a title, a small note
    /// under it; a click anywhere on it flips it (`Value::Set` on `key`).
    Switch {
        key: ControlKey,
        title: String,
        note: Option<String>,
        on: bool,
    },
    /// Rules said as sentences, their settings as pills ([`Sentence`]).
    Sentences(Vec<Sentence>),
    /// A sentence to finish: its start, a caret after it, and the ways to
    /// go on, a pill each.
    Prompt {
        lead: String,
        suggestions: Vec<CardAction>,
    },
    /// A reading's pulse ([`Pulse`]), flat on the sheet: its figure big
    /// with its words beside it, a small capitals caption, then its last
    /// minutes as an area chart that glides, a dotted line at half and the
    /// newest reading's dot.
    Pulse(Pulse),
    /// Readings as flat bars, two to a line ([`FlatBar`]): a small
    /// capitals label, the bar, a line under it.
    Bars(Vec<FlatBar>),
    /// Who takes what, flat on the sheet: a name, a bar as long as its
    /// share against the largest, its figure at the end.
    Busiest(Vec<Share>),
    /// A battery drawn as full as it is ([`Charge`]), filling as the
    /// sheet opens, a sheen crossing it now and then; its figure big and
    /// its words beside it, under the drawing.
    Charge(Charge),
    /// Small quiet tiles side by side, each a capitals label over its
    /// value (the battery's capacity and cycles).
    Chips(Vec<Fact>),
    /// What comes down and goes up ([`Flows`]): each rate big with its
    /// arrow, then the last minute as a mirrored chart, down over a line,
    /// up under it, gliding as readings come; a caption at each end.
    Flows(Flows),
    /// How full something is ([`Capacity`]): its words big, a line under
    /// them, a thick bar of what is used with a mark at each line it
    /// crosses, a caption at each end under it.
    Capacity(Capacity),
    /// To-dos, each a line with a round check that fills and ticks when
    /// pressed, before its press is sent (the reminders).
    Checks(Vec<Check>),
    /// A day hour by hour: its events at their times and a line for now
    /// (the agenda).
    Day(Day),
    /// A countdown as a ring that drains, its figure inside, the
    /// steppers and the main button under it (the timer).
    Dial(Dial),
    /// Quota windows against their pace: a bar each with a mark where an
    /// even use would be now (the coding agents).
    Pace(Pace),
    /// The note as a sticky note filling its whole sheet (no header): its
    /// text written large on the habitat's `loop` paper, a ring filling
    /// with the characters used, and a way to empty it.
    Note(StickyNote),
    /// The copies kept: the last one large with its action and when it was
    /// copied, the others a line each that a press copies again, how many
    /// are kept and the way to clear them.
    Clips(Clips),
    /// What the creature holds, as a stall of tiles: each its picture (a
    /// small one of an image, else a drawing of its kind), its name and
    /// where it comes from; a press shows it, the actions under them.
    Stall(Stall),
}

/// The keep awake's cup ([`Block::Cup`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Cup {
    /// It holds the Mac awake: the cup steams.
    pub awake: bool,
    /// How much of the length chosen is left, 0 to 1 (1 with no end).
    pub left: f32,
    /// Over the figure, small ("left"), empty for none.
    pub caption: String,
    /// The time left ("42 min"), or the state in a word.
    pub figure: String,
    /// What VoiceOver reads for it ("Kept awake, 42 minutes left").
    pub spoken: String,
    /// The switch the whole cup is.
    pub toggle: CardAction,
}

/// A rule said as a sentence ([`Block::Sentences`]): words and pills,
/// what it reads now under it, and a small button to take it away.
#[derive(Clone, Debug, PartialEq)]
pub struct Sentence {
    /// Stable per sentence (an item number for repeated ones).
    pub key: ControlKey,
    pub pieces: Vec<Piece>,
    /// Under the sentence, small ("now: 72%").
    pub detail: Option<String>,
    pub remove: Option<CardAction>,
    /// Being made: drawn in a dashed outline, its pills lit.
    pub draft: bool,
    /// The whole sentence, for VoiceOver.
    pub spoken: String,
}

/// A part of a [`Sentence`]. A pill is the larger part, its three
/// actions inline: a sentence holds a handful, built once per redraw.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Piece {
    Words(String),
    /// A setting: its value; a press sends `press` (the next option, or
    /// the sentence opened to change it), and a number has `less` and
    /// `more` beside it.
    Pill {
        text: String,
        press: Option<CardAction>,
        less: Option<CardAction>,
        more: Option<CardAction>,
    },
}

/// A reading over time ([`Block::Graph`]): its name, its words first
/// ("Busy"), then its figure ("62%"); the chart under them.
#[derive(Clone, Debug, PartialEq)]
pub struct Graph {
    pub label: String,
    pub words: String,
    pub figure: String,
    /// What VoiceOver reads for it ("Processor: busy, 62%, calmer than a
    /// minute ago").
    pub spoken: String,
    /// The readings, oldest first, evenly spaced, 0 to 1 of the chart's
    /// height: an area.
    pub values: Vec<f32>,
    /// A second series on the same times, drawn as a line over the area
    /// (what goes up beside what comes down); empty for none.
    pub line: Vec<f32>,
    /// Seconds between two readings: a new one glides in over as long.
    pub every: f32,
    /// Its colour, from the theme's roles.
    pub tint: crate::module::pocket::Tint,
    pub icon: Option<Icon>,
}

/// A reading as a gauge ([`Block::Meters`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Meter {
    pub label: String,
    /// In words first ("Filling up"), then its figure ("11 of 16 GB").
    pub words: String,
    pub figure: String,
    /// How full, 0 to 1.
    pub fill: f32,
    /// 0: a smooth bar; else that many pips, the full ones lit (the heat
    /// in four steps).
    pub steps: u8,
    pub tint: crate::module::pocket::Tint,
    pub icon: Option<Icon>,
}

/// One part of a whole ([`Block::Shares`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Share {
    pub title: String,
    pub figure: String,
    /// Its share, 0 to 1, drawn against the largest of the block.
    pub fill: f32,
    /// The app's bundle on disk, for its icon; `None` (or an icon macOS
    /// cannot give) shows its initial in a pebble.
    pub app: Option<String>,
}

/// A reading's pulse ([`Block::Pulse`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Pulse {
    /// Big: "46 %".
    pub figure: String,
    /// Beside it: "Busy".
    pub words: String,
    /// Under them, in small capitals: "Processor · the last minute".
    pub caption: String,
    /// What VoiceOver reads for it.
    pub spoken: String,
    /// The readings, oldest first, 0 to 1 of the chart's height.
    pub values: Vec<f32>,
    /// Seconds between two readings: a new one glides in over as long.
    pub every: f32,
    pub tint: crate::module::pocket::Tint,
}

/// A reading as a flat bar ([`Block::Bars`]).
#[derive(Clone, Debug, PartialEq)]
pub struct FlatBar {
    /// Over it, in small capitals: "Memory".
    pub label: String,
    /// How full, 0 to 1.
    pub fill: f32,
    /// Under it: "10.3 GB of 16 GB".
    pub caption: String,
    pub tint: crate::module::pocket::Tint,
    /// In place of the bar, the last minute as a small chart (a rate,
    /// which has no full).
    pub trace: Option<Trace>,
}

/// The last minute drawn small in place of a flat bar ([`FlatBar::trace`]):
/// `above` over a line, `below` under it, each 0 to 1 against the same
/// top, oldest first; `below` empty, one area from the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    pub above: Vec<f32>,
    pub below: Vec<f32>,
    /// What VoiceOver says of it, in place of the caption.
    pub spoken: String,
}

/// A battery's charge ([`Block::Charge`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Charge {
    /// How full, 0 to 1.
    pub level: f32,
    pub charging: bool,
    /// Big: "80 %".
    pub figure: String,
    /// Beside it: "On battery, about 3 h left".
    pub words: String,
    pub spoken: String,
    pub tint: crate::module::pocket::Tint,
}

/// One way of a flow ([`Flows`]): its rate, split so the figure can be
/// big and its unit small, and its last readings.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    /// "1.2".
    pub figure: String,
    /// "MB/s".
    pub unit: String,
    /// The readings, oldest first, 0 to 1 of its half of the chart.
    pub values: Vec<f32>,
}

/// What comes down and goes up ([`Block::Flows`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Flows {
    pub down: Flow,
    pub up: Flow,
    /// Under the chart, on its left ("Online") and on its right ("The
    /// last minute"), in small capitals.
    pub caption: String,
    pub span: String,
    pub spoken: String,
    /// Seconds between two readings.
    pub every: f32,
}

impl Flows {
    /// A rate's share of the chart's top (0 to 1) drawn on a log scale, so
    /// a trickle up still shows beside a flood down while the larger stays
    /// the larger: 1% of the top reads as about a fifth of the height.
    /// Pure.
    pub fn soften(share: f64) -> f32 {
        const K: f64 = 300.0;
        let share = if share.is_finite() {
            share.clamp(0.0, 1.0)
        } else {
            0.0
        };
        (((1.0 + share * K).ln() / (1.0 + K).ln()) as f32 * 50.0).round() / 50.0
    }
}

/// How full something is ([`Block::Capacity`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Capacity {
    /// Big: "Plenty of room".
    pub words: String,
    /// Under them: "110 GB free of 494 GB".
    pub detail: String,
    /// What is used, 0 to 1.
    pub fill: f32,
    /// Where it starts filling up and where it is almost full, 0 to 1 of
    /// the bar, in that order.
    pub marks: Vec<f32>,
    /// Under the bar, on its left ("Used 384 GB") and on its right
    /// ("Filling up · almost full"), in small capitals.
    pub used: String,
    pub names: String,
    pub spoken: String,
    pub tint: crate::module::pocket::Tint,
}

/// A row of a panel's list.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Stable per row (an item number for repeated rows).
    pub key: ControlKey,
    pub title: String,
    pub detail: Option<String>,
    /// At its end: "Done", "Copy".
    pub buttons: Vec<CardAction>,
}

impl Row {
    /// The most buttons a row holds.
    pub const MAX_BUTTONS: usize = 2;
}

/// A to-do of a [`Block::Checks`]: its title, a detail ("at 5 pm") and a
/// short tag when it is late, and the press that ticks it off.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub key: ControlKey,
    pub title: String,
    pub detail: Option<String>,
    /// "late": drawn as a small warm tag after the detail.
    pub late: Option<String>,
    /// Sent once the check has filled; `None` for a line nothing ticks.
    pub done: Option<CardAction>,
}

/// A day hour by hour ([`Block::Day`]): its heading, its date at the
/// other end, the hours shown (minutes of the day, from and to, whole
/// hours), each hour's label, its events and now.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub title: String,
    pub date: String,
    pub from: u32,
    pub to: u32,
    /// The label of each hour from `from` to `to` ("14 h", "2 pm").
    pub hours: Vec<String>,
    pub events: Vec<DayEvent>,
    /// The minute of the day now, when it falls in the hours shown.
    pub now: Option<u32>,
}

/// An event of a [`Day`]: minutes of the day it starts and ends, its
/// title, its calendar's name and colour (red, green, blue).
#[derive(Clone, Debug, PartialEq)]
pub struct DayEvent {
    pub title: String,
    pub detail: Option<String>,
    pub start: u32,
    pub end: u32,
    pub color: Option<[u8; 3]>,
    /// What VoiceOver reads for it ("Dentist, 3 pm to 4 pm, Home").
    pub spoken: String,
}

/// A countdown as a ring ([`Block::Dial`]): its figure ("24:59") and what
/// VoiceOver reads for it, a caption inside the ring under the figure,
/// how much of it is left (0 to 1, all of it while it waits), whether it
/// runs (the ring drains on smoothly between two renders, `every` seconds
/// apart), and its buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct Dial {
    pub figure: String,
    pub words: String,
    pub caption: String,
    pub left: f32,
    pub running: bool,
    pub less: Option<CardAction>,
    pub more: Option<CardAction>,
    pub main: Option<CardAction>,
}

/// An account's quota windows against their pace ([`Block::Pace`]): its
/// name, a legend for the pace mark (shown once, on the first account),
/// the windows.
#[derive(Clone, Debug, PartialEq)]
pub struct Pace {
    pub title: String,
    pub legend: Option<String>,
    pub windows: Vec<PaceWindow>,
}

/// A window of a [`Pace`]: its name ("5 hours"), its figure ("7%"), how
/// full (0 to 1), where an even use would be now (0 to 1; `None` when
/// its start is unknown), a line under it ("resets at 2:10 am · well
/// under the pace"), and whether it runs ahead of its pace (drawn warm).
#[derive(Clone, Debug, PartialEq)]
pub struct PaceWindow {
    pub label: String,
    pub figure: String,
    pub fill: f32,
    pub mark: Option<f32>,
    pub note: String,
    pub ahead: bool,
}

/// One reading of a panel's [`Block::Facts`]: its name at the start of
/// the line, its value at the end (under the name when both do not fit).
#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub label: String,
    pub value: String,
}

impl Fact {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Fact {
        Fact {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// What a module noticed, at a glance: an icon and a figure for the small
/// pebble over the creature's head, and the words the creature says of it
/// in its bubble (and VoiceOver reads). The core tells one of all the
/// modules' at a time, once, the way the user chose (`module::Tell`), and
/// again only when it really changes (`app::glance`). Nothing sad, nothing
/// alarming: a low battery is "18%", not a warning.
#[derive(Clone, Debug, PartialEq)]
pub struct Glance {
    /// What it is about ("battery", "next_event"; one item per meeting):
    /// another key is another thing to tell.
    pub key: ControlKey,
    pub icon: Icon,
    /// A short figure, about seven letters at most: "18%", "12 min",
    /// "4:12". May be empty: the icon alone.
    pub figure: String,
    /// The whole of it in a short sentence: "Battery at 18%, about an hour
    /// left".
    pub words: String,
    pub priority: Priority,
    /// Just happened (a timer that rang, a reminder just due): told even
    /// when the same thing was told a moment ago, and before the others of
    /// its priority.
    pub fresh: bool,
    /// How far it went within its priority, 0 at first: a threshold
    /// crossed (a disk under half the room it warns at, a meeting that
    /// starts now) is one more, and is told again. A figure that drifts
    /// (41%, 40%) is not a stage.
    pub stage: u8,
}

/// How much a glance wants to be seen, lowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// Good to know (charging, a timer running, the processor calm): never
    /// told as a pebble; a word of it now and then with `Tell::Bubble`.
    Ambient,
    /// Worth telling once (the Mac busy for a while, a disk almost full).
    Notice,
    /// Cannot wait (a meeting in a few minutes, a battery nearly out):
    /// told at once, whatever `module::Talk` says.
    Soon,
}

/// A short sentence the creature may say in a speech bubble.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remark {
    /// One or two short lines, in a light human tone.
    pub text: String,
    /// The very first launch's hello: allowed on the first day. Honoured
    /// only from the `creature` module.
    pub welcome: bool,
    /// Something the user set up and waits for (a timer's end): said
    /// whatever the time since the last remark, the first day or how
    /// often it speaks (`module::Talk`), through a Focus, and waiting
    /// longer for a call to end or the user to come back. Not said at
    /// all, as any remark, unless the user chose the bubble
    /// (`module::Tell`): its module's glance tells it then.
    pub asked: bool,
}

impl Remark {
    pub fn new(text: String) -> Remark {
        Remark {
            text,
            welcome: false,
            asked: false,
        }
    }

    /// What the user set up and waits for: see [`Remark::asked`].
    pub fn asked(text: String) -> Remark {
        Remark {
            asked: true,
            ..Remark::new(text)
        }
    }
}

/// Something the user asked to be told, that happened: the creature
/// calls for attention and keeps it in the speech bubble until the user
/// saw it (a click on the creature or on the bubble), however it tells
/// the rest (`module::Tell`, `module::Talk`, the first day, a Focus). A
/// module holds one with `Host::alert` until it is seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alert {
    /// Which alert it is: a new number plays the call again.
    pub serial: u32,
    /// What it says, in the creature's voice.
    pub text: String,
    /// How it calls for attention as it shows.
    pub call: Call,
    /// A small sign again now and then while it is not seen.
    pub renudge: bool,
    /// Where "seen" goes back to the module, as `Value::Press`.
    pub seen: ControlKey,
}

/// How the creature calls for attention with an [`Alert`], made of the
/// reactions it has (each kind plays them its own way).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// A start, then a knock on the glass: something to look at now.
    Knock,
    /// The antenna rings like a phone: a time, a meeting.
    Ring,
    /// A proud little cheer: good news.
    Cheer,
}

/// The note as a sticky note ([`Block::Note`]): it saves as
/// [`Block::Editor`] does (`Value::Text` on `key`, Cmd and Return, or
/// leaving it).
#[derive(Clone, Debug, PartialEq)]
pub struct StickyNote {
    pub key: ControlKey,
    /// Its small heading in the top corner ("Note").
    pub label: String,
    /// What it shows while empty.
    pub hint: String,
    pub value: String,
    /// The most characters it takes: the ring is full at it.
    pub max: usize,
    /// The words of the way to empty it ("Clear"): the note saves its
    /// empty text itself.
    pub clear: String,
}

/// The copies kept ([`Block::Clips`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Clips {
    /// Over the last copy ("Last copy").
    pub label: String,
    pub last: Clip,
    /// Its action ("Copy again").
    pub again: CardAction,
    /// When it was copied, in words ("2 min ago"); empty when unknown.
    pub when: String,
    /// The others, newest first.
    pub others: Vec<Clip>,
    /// What shows on a line under the pointer, to copy it ("Copy").
    pub copy: String,
    /// How many are kept, at the bottom ("6 of 20 kept").
    pub kept: String,
    pub clear: CardAction,
    /// A word over them all when they read as dots (a call).
    pub note: Option<String>,
}

/// One copy of [`Clips`]: a press of its line copies it.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub key: ControlKey,
    /// What shows (its first line, or dots).
    pub text: String,
    /// It is a link (an arrow leads its line, else a pilcrow).
    pub link: bool,
    /// What VoiceOver reads for it.
    pub spoken: String,
}

/// What the creature holds ([`Block::Stall`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Stall {
    pub tiles: Vec<StallTile>,
    /// Under the tiles ("Show in the Finder", "Copy the files", ...).
    pub actions: Vec<CardAction>,
}

/// One thing of a [`Stall`].
#[derive(Clone, Debug, PartialEq)]
pub struct StallTile {
    /// A press shows it (in the Finder).
    pub show: CardAction,
    pub name: String,
    /// Where it comes from or what it is ("In Downloads", "A link").
    pub detail: String,
    pub art: TileArt,
    /// Not written yet: a dot leads its detail.
    pub waiting: bool,
    /// Its file is gone: drawn quieter, nothing to show.
    pub lost: bool,
    /// Its small actions, under the pointer ("Copy", "Let go").
    pub actions: Vec<CardAction>,
}

/// What a [`StallTile`] shows of its thing.
#[derive(Clone, Debug, PartialEq)]
pub enum TileArt {
    /// A small picture of it, on disk.
    Picture(std::path::PathBuf),
    /// A document, with its extension ("PDF").
    Document(String),
    Folder,
    Link,
    Text,
}
