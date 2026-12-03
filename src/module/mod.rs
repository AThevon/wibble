//! What a module is to Wibble: something with an id that reads its own
//! settings, takes readings on each tick, expresses itself through the
//! creature (gestures and stances), and describes its settings and menu
//! items as plain data. The core draws that data and routes what the user
//! did back as an `Input`. Nothing here touches AppKit.

pub mod carry;
pub mod pocket;
pub mod talk;
pub mod ui;
pub mod watch;

use std::time::Instant;

use crate::behavior::{Liveliness, PointerPlay};
use crate::creature::Reaction;
use crate::i18n::{Address, Lang, Strings, Tr};
use crate::prefs::ModulePrefs;
use crate::render::Quality;

pub use crate::ui::design::Icon;
pub use carry::{Carry, Catcher, Dropped, Given};
pub use pocket::{CardInfo, Pocket};
pub use talk::{
    Confirm, Conversation, History, Long, Offer, Past, Source, Speaker, Survey, Surveyed, Turn,
};
pub use ui::{
    Alert, Art, Band, Block, Bubble, Call, Card, CardAction, Choice, Control, CorePane, Drawings,
    Fact, Gauge, Glance, Graph, Group, KindOption, Link, MenuItem, MenuKind, MenuPlace, Meter,
    Page, Panel, PickStyle, PocketPage, Priority, Remark, Row, Scene, Section, Share, SheetSize,
    Shelf, Status, Tile, Tone,
};
pub use ui::{Capacity, Charge, FlatBar, Flow, Flows, Pulse, Trace};
pub use ui::{Clip, Clips, Stall, StallTile, StickyNote, TileArt};
pub use ui::{Cup, Piece, Sentence};

/// A module-local name for a control or menu item: "on", "ignore", "focus_now".
pub type ControlId = &'static str;

/// Which control: its id, and which one of a repeated control (the third
/// "Ignore" button is item 2). Item 0 for single controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ControlKey {
    pub id: ControlId,
    pub item: u32,
}

impl ControlKey {
    pub const fn new(id: ControlId) -> Self {
        Self { id, item: 0 }
    }

    pub const fn item(self, item: u32) -> Self {
        Self { id: self.id, item }
    }
}

/// What the user did to one of a module's controls.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub key: ControlKey,
    pub value: Value,
}

/// The new state, never "flip": a repeated delivery changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Press,
    Set(bool),
    Pick(usize),
    Text(String),
}

pub trait Module {
    /// Stable id: its settings key, its strings prefix. Lowercase ASCII.
    fn id(&self) -> &'static str;
    /// Its EN and FR tables (keys `"<id>.<key>"`).
    fn strings(&self) -> &'static Strings;
    /// Its name, for the Settings page and VoiceOver.
    fn name(&self, tr: &Tr) -> String;
    /// Once, after every module exists: read its settings (report a
    /// problem if they could not be read), start what it watches.
    fn start(&mut self, host: &mut dyn Host);
    /// Every tick (4 Hz asleep, 30 Hz awake, 2 Hz when hidden). Cheap: drain readings,
    /// express, mark what changed.
    fn poll(&mut self, host: &mut dyn Host, now: Instant);
    /// The user used one of its controls (Settings page or creature menu).
    fn input(&mut self, input: Input, host: &mut dyn Host);
    /// Its sections of the Settings page, asked again after `changed(Part::Settings)`.
    fn settings(&self, _tr: &Tr) -> Vec<Section> {
        Vec::new()
    }
    /// Its items in the creature's menu, asked again after `changed(Part::Menu)`.
    fn menu(&self, _tr: &Tr) -> Vec<MenuItem> {
        Vec::new()
    }
    /// Its cards for the pocket, asked again after `changed(Part::Cards)`.
    fn cards(&self, _tr: &Tr) -> Vec<Card> {
        Vec::new()
    }
    /// What its card `key` shows besides its reading while the pocket
    /// places it big (two cells by two and more) or across the grid: a
    /// few read-only blocks (facts, gauges, a chart, shares, rows of a
    /// list without their buttons, some lines of text) from what it reads
    /// already, never a new watcher or a question to macOS. Asked with
    /// the cards, for such a card only; the card shows what fits whole.
    /// Nothing by default.
    fn card_more(&self, _key: ControlKey, _tr: &Tr) -> Vec<Block> {
        Vec::new()
    }
    /// Every card it can offer, even while it is off, for the list a page
    /// shows to add one to the pocket: cheap, from its strings alone.
    fn catalogue(&self, _tr: &Tr) -> Vec<CardInfo> {
        Vec::new()
    }
    /// What a click on one of its cards opens in place, in the pocket,
    /// asked again with the cards (after `changed(Part::Cards)`). `None`:
    /// its cards only do what their buttons say.
    fn panel(&self, _tr: &Tr) -> Option<Panel> {
        None
    }
    /// What it notices now, for the creature to tell over its head (one
    /// glance of all the modules' at a time, once, picked by the core),
    /// asked again after `changed(Part::Glance)`.
    fn glance(&self, _tr: &Tr) -> Option<Glance> {
        None
    }
    /// The conversation it holds with the user, if it is the one the
    /// user talks to (the brain, while it is on), asked again after
    /// `changed(Part::Conversation)`. The core heeds the first module
    /// that has one.
    fn conversation(&self, _tr: &Tr) -> Option<Conversation> {
        None
    }
    /// What it reads now, as values, for another module to check a
    /// condition on (`Surveyed::readings`): from what it reads already,
    /// never a new watcher or a question to macOS. Nothing while it is
    /// off or has not read yet; nothing by default.
    fn readings(&self) -> Vec<watch::Reading> {
        Vec::new()
    }
    /// What it takes of what is dropped on the creature, if it is the one
    /// that takes the drops (one module at most: the core heeds the first
    /// that says so). Asked every tick: cheap.
    fn catcher(&self) -> Option<Catcher> {
        None
    }
    /// Something was dropped on the creature, for the module that takes
    /// the drops.
    fn caught(&mut self, _dropped: Dropped, _host: &mut dyn Host) {}
    /// A drag out of what the creature holds for it ([`Host::carry`])
    /// ended.
    fn gave(&mut self, _given: Given, _host: &mut dyn Host) {}
    /// The user clicked what the creature holds for it; the pocket opens
    /// on its card.
    fn carry_tapped(&mut self, _host: &mut dyn Host) {}
    /// Wibble quits: save what must not be lost.
    fn quit(&mut self, _host: &mut dyn Host) {}
}

/// What a card placed big shows from its module's `panel`
/// ([`Module::card_more`]): its blocks, without the rows a card of
/// `cards` already reads (the first reminder, the next event, the last
/// copy), and without a list left empty by it.
pub fn more_from_panel(panel: Option<Panel>, cards: &[Card]) -> Vec<Block> {
    let read =
        |title: &str| !title.is_empty() && cards.iter().any(|card| card.reading.starts_with(title));
    panel
        .map(|panel| panel.blocks)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|block| match block {
            Block::Rows(rows) => {
                let rows: Vec<Row> = rows.into_iter().filter(|row| !read(&row.title)).collect();
                (!rows.is_empty()).then_some(Block::Rows(rows))
            }
            other => Some(other),
        })
        .collect()
}

/// What the core offers a module, bound to that module's id.
pub trait Host {
    /// This module's settings in settings.json.
    fn prefs(&mut self) -> ModulePrefs<'_>;
    fn tr(&self) -> &Tr;
    /// A one-shot expression; the creature's queue decides if and when.
    fn gesture(&mut self, gesture: Gesture);
    /// This module's lasting state, until it sets `None`.
    fn stance(&mut self, stance: Option<Stance>);
    /// Something it describes changed: the core asks for it again.
    fn changed(&mut self, part: Part);
    /// What is wrong (unreadable settings, a permission refused), shown at
    /// the top of its settings; `None` clears it.
    fn problem(&mut self, text: Option<String>);
    /// The creature's setup. Honoured only from the `creature` module.
    fn setup(&mut self, setup: &Setup);
    /// Something the creature might say out loud, in a speech bubble. The
    /// core decides if it is said at all: only with `Tell::Bubble`, at
    /// most one an hour by default, none on the first day, never during a
    /// call or a Focus.
    fn remark(&mut self, remark: Remark);
    /// What the user asked this module to tell them, that happened: held
    /// until it sets `None`, as a stance is. The creature calls for
    /// attention and keeps it in the speech bubble until the user saw it,
    /// whatever `module::Tell` says; their click comes back as a press on
    /// `Alert::seen`. Only for what the user asked for explicitly.
    fn alert(&mut self, _alert: Option<Alert>) {}
    /// What every module showed when the core last gathered it (their
    /// cards, glances and menu items, in the user's language), or `None`
    /// before the first [`Host::want_survey`]. Read-only.
    fn survey(&self) -> Option<&Survey> {
        None
    }
    /// Asks the core to gather a new survey, ready on the next tick.
    fn want_survey(&mut self) {}
    /// Uses another module's control as the user would have (a card's
    /// action, a menu item), after the next poll. Only for what the user
    /// confirmed.
    fn act(&mut self, _module: &'static str, _input: Input) {}
    /// An answer to what the user asked, said at once: in the speech
    /// bubble when short, in the Talk place of the detail view when long
    /// or while the detail view is open.
    fn answer(&mut self, _text: &str) {}
    /// Opens the detail view on the Talk place.
    fn open_talk(&mut self) {}
    /// Asks the core for a window only it can make, after this round:
    /// see [`Sheet`].
    fn show(&mut self, _sheet: Sheet) {}
    /// Whether this module's panel is open in the pocket now: a module
    /// may read more often while it shows (a live chart), and go back to
    /// its usual pace once it is closed.
    fn panel_open(&self) -> bool {
        false
    }
    /// The page of Settings on view now, `None` while the detail view is
    /// closed or shows Talk or the welcome: a module may look something
    /// up again when its page opens, never a reason to poll while it
    /// shows.
    fn page_shown(&self) -> Option<Page> {
        None
    }
    /// What the creature holds for this module, drawn on it and dragged
    /// out of it as files; `None` when it holds nothing. Honoured only
    /// from the module that takes the drops ([`Module::catcher`]).
    fn carry(&mut self, _carry: Option<Carry>) {}
    /// Whether a call or a screen share is under way (a module holds
    /// [`Stance::Quiet`], [`Stance::Out`] or [`Stance::Gone`], as of the
    /// last tick): others
    /// may be looking at the screen, so a module shows nothing private
    /// in clear meanwhile.
    fn in_call(&self) -> bool {
        false
    }
}

/// A window of the core's that a module's control opens
/// ([`Host::show`]): the module says which, the core makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    /// "Report a problem": the report, which names every module that is
    /// on.
    Report,
    /// The offer to move the app to Applications, asked again.
    Move,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Settings,
    Menu,
    /// What `Module::cards` and `Module::panel` say.
    Cards,
    /// What `Module::glance` says.
    Glance,
    /// What `Module::conversation` says.
    Conversation,
}

/// How the creature tells the user what the modules notice: one thing
/// over its head at a time, a bubble or a pebble, never both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tell {
    /// Nothing over its head: the pocket keeps everything.
    Never,
    /// The glance's pebble alone (an icon and a figure), a few seconds,
    /// once; it says nothing of its own.
    Pill,
    /// A speech bubble alone, in its own words, now and then ([`Talk`]).
    #[default]
    Bubble,
}

/// How often the creature speaks on its own, with [`Tell::Bubble`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Talk {
    /// Only what cannot wait (`Priority::Soon`, `Remark::asked`).
    UrgentOnly,
    /// One bubble an hour at most, and what cannot wait.
    #[default]
    Rarely,
    /// One every quarter of an hour at most, and what cannot wait.
    Often,
}

/// How long the creature hides when asked to, from the menu, the pocket or
/// a drop at a screen edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HideFor {
    /// A quarter of an hour.
    #[default]
    Quarter,
    Hour,
    /// Until it is called back (a click, the shortcut).
    UntilCalled,
}

impl HideFor {
    /// Seconds before it comes back on its own; `None` never.
    pub fn seconds(self) -> Option<f64> {
        match self {
            HideFor::Quarter => Some(15.0 * 60.0),
            HideFor::Hour => Some(60.0 * 60.0),
            HideFor::UntilCalled => None,
        }
    }
}

/// One-shot expressions offered to modules (nothing sad among them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Curious,
    Surprised,
    Delighted,
    Sleepy,
    Wake,
    Nudge,
    Done,
}

impl Gesture {
    /// The contract's reaction for it.
    pub fn reaction(self) -> Reaction {
        match self {
            Gesture::Curious => Reaction::Curious,
            Gesture::Surprised => Reaction::Surprised,
            Gesture::Delighted => Reaction::Delighted,
            Gesture::Sleepy => Reaction::Sleepy,
            Gesture::Wake => Reaction::Wake,
            Gesture::Nudge => Reaction::Nudge,
            Gesture::Done => Reaction::Done,
        }
    }
}

/// Lasting states. The core shows the union of what every module holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    /// The user is away: it dozes off, and wakes when the last module lets go.
    Away,
    /// In a call: still, silent, no particles.
    Quiet,
    /// In a call or a screen share, and out of sight: quiet as with
    /// [`Stance::Quiet`], and it leaves at the nearest edge until the
    /// last module holding it lets go (unless the user calls it back).
    Out,
    /// As [`Stance::Out`], and once out of sight nothing of it shows: no
    /// peek at the edge, nothing to click, nothing drawn, until the last
    /// module holding it lets go (a game in front: nothing over it). It
    /// comes back in sight as from [`Stance::Out`].
    Gone,
    /// A Focus is on: calm, damped, few reactions.
    Calm,
    /// Music plays at this tempo.
    Dance { bpm: u16 },
}

/// How the creature looks and plays, set by the `creature` module.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    /// The creature's name, for every `{name}`: trimmed, at most
    /// [`Setup::NAME_MAX`] characters, never empty (the core says "Wibble"
    /// for an empty one).
    pub name: String,
    /// The kind of wibble on the desktop (`creature::kind::Kind::id`): one
    /// whose asset is there, the jelly when the one saved is missing.
    pub kind: &'static str,
    /// Index into that kind's colour variants (`Kind::variants`).
    pub theme: usize,
    /// Size factor, 1 = 150 points to the meter; the core clamps to 0.5..=3.
    pub size: f64,
    pub quality: Quality,
    pub battery_on_low_power: bool,
    pub pointer_play: PointerPlay,
    /// Every Wibble window hidden from screen sharing and screenshots; off
    /// by default, Wibble showing in them as any window.
    pub shielded: bool,
    /// `None`: the system language.
    pub lang: Option<Lang>,
    /// In French, "tu" (the default) or "vous" to the user.
    pub address: Address,
    /// The pocket's profiles, the one in use and its shortcut
    /// (`module::pocket`).
    pub pocket: Pocket,
    /// How it tells what the modules notice: a bubble, a pebble, nothing.
    pub tell: Tell,
    /// How often it speaks on its own, in a bubble.
    pub talk: Talk,
    /// When Wibble first ran, seconds since 1970 (0: not known): it says
    /// nothing of its own the first day but its welcome.
    pub met_at: u64,
    /// How lively it is on its own (its antics).
    pub lively: Liveliness,
    /// How long it hides when asked to.
    pub hide_for: HideFor,
    /// Asked to hide (the menu, the pocket, the menu bar), nothing of it
    /// stays on screen; else a little of it peeks at its edge. Dropped at
    /// an edge it always peeks.
    pub hide_whole: bool,
    /// It hides at a closed screen edge it is dropped at.
    pub edge_hiding: bool,
    /// Its icon in the menu bar: where to find it again.
    pub menu_bar: bool,
}

impl Setup {
    /// The longest name, in characters.
    pub const NAME_MAX: usize = 24;

    /// `text` as a name is kept: on one line, its spaces trimmed and
    /// single, at most [`Setup::NAME_MAX`] characters. May be empty.
    pub fn tidy_name(text: &str) -> String {
        let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let kept: String = one_line.chars().take(Self::NAME_MAX).collect();
        kept.trim_end().to_string()
    }

    /// The name `text` gives: tidied, "Wibble" when nothing is left.
    pub fn name_of(text: &str) -> String {
        let name = Self::tidy_name(text);
        if name.is_empty() {
            crate::i18n::DEFAULT_NAME.to_string()
        } else {
            name
        }
    }
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            name: crate::i18n::DEFAULT_NAME.to_string(),
            kind: "jelly",
            theme: 0,
            size: 1.0,
            quality: Quality::Balanced,
            battery_on_low_power: true,
            pointer_play: PointerPlay::Chase,
            shielded: false,
            lang: None,
            address: Address::Tu,
            pocket: Pocket::default(),
            tell: Tell::default(),
            talk: Talk::default(),
            met_at: 0,
            lively: Liveliness::default(),
            hide_for: HideFor::default(),
            hide_whole: true,
            edge_hiding: true,
            menu_bar: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_names_one_of_a_repeated_control() {
        const IGNORE: ControlKey = ControlKey::new("ignore");
        assert_eq!(IGNORE.item, 0);
        assert_eq!(
            IGNORE.item(2),
            ControlKey {
                id: "ignore",
                item: 2
            }
        );
        assert_ne!(IGNORE.item(2), IGNORE.item(1));
    }

    #[test]
    fn every_gesture_plays_the_reaction_of_its_name() {
        let all = [
            (Gesture::Curious, Reaction::Curious),
            (Gesture::Surprised, Reaction::Surprised),
            (Gesture::Delighted, Reaction::Delighted),
            (Gesture::Sleepy, Reaction::Sleepy),
            (Gesture::Wake, Reaction::Wake),
            (Gesture::Nudge, Reaction::Nudge),
            (Gesture::Done, Reaction::Done),
        ];
        for (gesture, reaction) in all {
            assert_eq!(gesture.reaction(), reaction);
        }
    }

    #[test]
    fn a_name_is_trimmed_kept_short_and_never_empty() {
        assert_eq!(Setup::name_of("  Plume \n"), "Plume");
        assert_eq!(Setup::name_of("Mr \t  Jelly"), "Mr Jelly");
        assert_eq!(Setup::name_of("   "), "Wibble");
        assert_eq!(Setup::tidy_name("   "), "");
        let long = "Bartholomew the Wobbly Third";
        assert_eq!(Setup::name_of(long), "Bartholomew the Wobbly T");
        assert_eq!(Setup::name_of(long).chars().count(), Setup::NAME_MAX);
        // Cut at a space, the space goes too.
        assert_eq!(
            Setup::tidy_name("Abcdefghijklmnopqrstuvw xyz"),
            "Abcdefghijklmnopqrstuvw"
        );
        // Characters, not bytes.
        let accents = "é".repeat(30);
        assert_eq!(Setup::name_of(&accents).chars().count(), Setup::NAME_MAX);
    }

    #[test]
    fn the_default_setup_shows_in_screenshots_and_chases() {
        let setup = Setup::default();
        assert_eq!(setup.name, "Wibble");
        assert_eq!(setup.size, 1.0);
        assert!(!setup.shielded && setup.battery_on_low_power);
        assert_eq!(setup.pointer_play, PointerPlay::Chase);
        assert_eq!(setup.lang, None);
        assert_eq!(setup.pocket, Pocket::default());
    }
}
