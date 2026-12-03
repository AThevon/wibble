//! What the welcome page shows, as data the core gives it, and what the
//! user did there, as data it sends back. Pure.

use crate::ui::design::Icon;

/// What the user did on the welcome page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// The main button: on to the next step (the name typed goes with it
    /// on the name's step).
    Next,
    Back,
    /// This step left as it is.
    Skip,
    /// The whole welcome left, everything as it is.
    SkipAll,
    /// The name written, sent before `Next`.
    Name(String),
    /// A key typed in the name's box (the wibble does not peek then).
    Typing,
    /// A kind of wibble chosen, by its place among the kinds shown.
    Kind(usize),
    /// A colour chosen, by its place among the themes.
    Theme(usize),
    /// A quick way to fill the pocket chosen, by its place among the
    /// chips shown.
    Chip(usize),
    /// A card of the pocket's step turned on or off, by its place among
    /// the rows shown (the last: the tile for what matters now).
    Card(usize),
    /// "Tu" or "vous" chosen, by its place among the options shown.
    Address(usize),
    /// Opening at login chosen or not, by its place among the options
    /// shown (the first: yes).
    Login(usize),
    /// Who answers chosen, by its place among the options shown (the
    /// first: no brain now, or the brain as it is).
    Brain(usize),
    /// The permission's button: macOS asks, or the helper turns on.
    Allow,
    /// Opens System Settings on the permission's page.
    Open,
}

/// The page, whole: the step and the words around it.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    /// A stable id for the step (it slides in when it changes).
    pub id: &'static str,
    pub page: Page,
    /// Its place among the steps, from 0, and how many there are.
    pub at: usize,
    pub of: usize,
    /// The creature's theme (index in `creature::palette::THEMES`) and
    /// name, for its drawing.
    pub theme: usize,
    pub name: String,
    /// The kind of wibble on screen (`creature::kind::Kind::id`): another
    /// one drawn hatches again on the kind's step.
    pub kind: &'static str,
    pub words: Words,
}

/// The words every step shares.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub back: String,
    pub skip: String,
    /// The main button: "Continue", "Let's go"...
    pub next: String,
    /// "Step 2 of 7", for VoiceOver.
    pub progress: String,
    /// The keys' overlay: its title, and each key with what it does.
    pub keys_title: String,
    pub keys: Vec<(String, String)>,
    /// The hint that `?` shows them.
    pub keys_hint: String,
    /// The round button that says, and goes to, what is below.
    pub more: String,
}

/// One step's content.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    /// The egg hatches.
    Hello {
        title: String,
        body: String,
        /// "Skip the welcome", a quiet link.
        skip_all: String,
    },
    /// Which wibble: each kind with its character under it; the egg
    /// hatches again for the one chosen.
    Kind {
        title: String,
        body: String,
        options: Vec<Choice>,
        chosen: usize,
    },
    Name {
        title: String,
        body: String,
        /// The name now (empty: the default one).
        value: String,
        /// The placeholder: the default name.
        hint: String,
        /// A few names to pick in one click.
        ideas: Vec<String>,
        /// VoiceOver's name for the field.
        label: String,
    },
    /// Whether the wibble says "tu" or "vous" (French only): each option
    /// with a line of the wibble's in that register under it.
    Address {
        title: String,
        body: String,
        options: Vec<Choice>,
        chosen: usize,
    },
    Colour {
        title: String,
        body: String,
        /// The themes' names, in `THEMES` order.
        themes: Vec<String>,
        chosen: usize,
    },
    /// The pocket: quick ways to fill it, its cards each with a switch
    /// (and what it will ask), and the pocket as it will show above the
    /// wibble, in the drawing.
    Pocket {
        title: String,
        body: String,
        /// "Start from", and the chips' names, the one the pocket is (none:
        /// cards chosen by hand).
        chips_label: String,
        chips: Vec<String>,
        chip: Option<usize>,
        /// "Cards in the pocket", and each card offered, the tile for what
        /// matters now last.
        rows_label: String,
        rows: Vec<CardRow>,
        /// What the pocket chosen says: full, or empty.
        detail: String,
        /// The pocket as it will show, row by row, in so many columns.
        preview: Vec<Sample>,
        columns: usize,
    },
    /// Whether it gets a brain: no brain now (or as it is), or who
    /// answers, each with what this Mac has of it; a line that says what
    /// the one chosen gives and what is left to do.
    Brain {
        title: String,
        body: String,
        options: Vec<Choice>,
        chosen: usize,
        detail: String,
    },
    Allow {
        icon: Icon,
        title: String,
        why: String,
        /// Where it stands now.
        state: Standing,
        /// That state in words.
        state_line: String,
        /// The permission's button; `None` once nothing is left to ask.
        allow: Option<String>,
        /// macOS is asking now: the button waits, the dot breathes.
        asking: bool,
        /// The link to System Settings, where it helps (`None`: allowed,
        /// or nothing there to change).
        open: Option<String>,
    },
    /// Whether Wibble opens at login: two options, and a line that says
    /// what going on does with the one chosen.
    Login {
        title: String,
        body: String,
        options: Vec<Choice>,
        chosen: usize,
        detail: String,
    },
    Tips {
        title: String,
        body: String,
        rows: Vec<Tip>,
    },
}

/// A card the pocket's step offers, with its switch.
#[derive(Clone, Debug, PartialEq)]
pub struct CardRow {
    pub icon: Icon,
    pub title: String,
    /// What it will ask, or what it is (the tile for what matters now).
    pub note: Option<String>,
    pub on: bool,
    /// Its switch can be turned on (the pocket full: only those on).
    pub enabled: bool,
}

/// A card of the pocket as the drawing shows it, with a made-up reading.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub icon: Icon,
    pub title: String,
    pub reading: String,
    /// The tile for what matters now: marked as one that changes.
    pub urgent: bool,
}

/// An option of a choice, stacked one per line.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub title: String,
    pub note: Option<String>,
    pub state: Option<String>,
}

/// A permission's state, as the page colours it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Not asked yet: a quiet dot.
    Waiting,
    /// Allowed: the accent, with a check.
    Granted,
    /// Refused or out of reach: how to fix it follows.
    Refused,
}

/// One way to use the creature.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub icon: Icon,
    /// What to do: "Click me", "⌃⌥Space".
    pub gesture: String,
    /// What it does.
    pub does: String,
}
