//! How the creature looks and plays, from the Settings page: the kind of
//! wibble on the desktop (offered only when two or more have their asset),
//! its name, its theme (the kind's colour variants), how big it is on screen, how much the Mac may spend drawing it (Battery,
//! Balanced, Effects; Battery on its own in Low Power Mode), whether it plays
//! with the pointer, the language Wibble speaks, its pocket (the profiles,
//! their layout and cards, the shortcut: `module::pocket`), what it shows
//! over its head of what the modules notice, how often it speaks on its
//! own, and whether its windows hide from screen sharing. It hands all of
//! it to the core as one `Setup`, at start and after every change. It keeps
//! the day Wibble first ran, and says hello that very first time. `WIBBLE_SIZE`, `WIBBLE_QUALITY` and
//! `WIBBLE_LANG` win over what is saved, to try one without saving it.

pub(crate) mod strings;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::behavior::{Liveliness, PointerPlay};
use crate::creature::kind::{self, Kind};
use crate::i18n::{self, Address, Lang, Strings, Tr};
use crate::module::pocket::{Pocket, PocketEdit};
use crate::module::{
    Control, ControlKey, CorePane, Drawings, HideFor, Host, Input, KindOption, MenuItem, MenuKind,
    MenuPlace, Module, Page, Part, PickStyle, Remark, Scene, Section, Setup, Talk, Tell, Value,
};
use crate::render::Quality;
use crate::ui::creature_menu::Glyph;
use crate::ui::design::icons::Icon;

/// The sizes offered, with their names: 1 is 150 points to the meter (a
/// window of 180 x 225 points).
pub(crate) const SIZES: [(&str, f64); 5] = [
    ("creature.size.tiny", 0.6),
    ("creature.size.small", 0.8),
    ("creature.size.standard", 1.0),
    ("creature.size.large", 1.3),
    ("creature.size.huge", 1.7),
];
/// What the size may be, whatever the settings file or the environment say.
const SIZE_RANGE: (f64, f64) = (0.5, 3.0);

/// The qualities offered: each one's saved name, its name and its explanation.
const QUALITIES: [(Quality, &str, &str, &str); 3] = [
    (
        Quality::Battery,
        "battery",
        "creature.quality.battery",
        "creature.quality_about.battery",
    ),
    (
        Quality::Balanced,
        "balanced",
        "creature.quality.balanced",
        "creature.quality_about.balanced",
    ),
    (
        Quality::Effects,
        "effects",
        "creature.quality.effects",
        "creature.quality_about.effects",
    ),
];

/// The ways to play with the pointer, as `QUALITIES`.
const PLAYS: [(PointerPlay, &str, &str, &str); 3] = [
    (
        PointerPlay::Off,
        "off",
        "creature.pointer.off",
        "creature.pointer_about.off",
    ),
    (
        PointerPlay::Chase,
        "chase",
        "creature.pointer.chase",
        "creature.pointer_about.chase",
    ),
    (
        PointerPlay::Catch,
        "catch",
        "creature.pointer.catch",
        "creature.pointer_about.catch",
    ),
];

/// How it tells what the modules notice, as `QUALITIES`.
const TELLS: [(Tell, &str, &str, &str); 3] = [
    (
        Tell::Bubble,
        "bubble",
        "creature.tell.bubble",
        "creature.tell_about.bubble",
    ),
    (
        Tell::Pill,
        "pill",
        "creature.tell.pill",
        "creature.tell_about.pill",
    ),
    (
        Tell::Never,
        "never",
        "creature.tell.never",
        "creature.tell_about.never",
    ),
];

/// How often it speaks on its own, in a bubble, as `QUALITIES`. The codes
/// are those saved since "Talks on its own": `never` is now only what
/// cannot wait.
const TALKS: [(Talk, &str, &str, &str); 3] = [
    (
        Talk::UrgentOnly,
        "never",
        "creature.talk.never",
        "creature.talk_about.never",
    ),
    (
        Talk::Rarely,
        "rarely",
        "creature.talk.rarely",
        "creature.talk_about.rarely",
    ),
    (
        Talk::Often,
        "often",
        "creature.talk.often",
        "creature.talk_about.often",
    ),
];

/// How lively it is on its own, as `QUALITIES`.
const LIVELY: [(Liveliness, &str, &str, &str); 3] = [
    (
        Liveliness::Calm,
        "calm",
        "creature.lively.calm",
        "creature.lively_about.calm",
    ),
    (
        Liveliness::Lively,
        "lively",
        "creature.lively.lively",
        "creature.lively_about.lively",
    ),
    (
        Liveliness::VeryLively,
        "very_lively",
        "creature.lively.very",
        "creature.lively_about.very",
    ),
];

/// How long it hides, as `QUALITIES`.
const HIDES: [(HideFor, &str, &str, &str); 3] = [
    (
        HideFor::Quarter,
        "quarter",
        "creature.hide_for.quarter",
        "creature.hide_for_about.quarter",
    ),
    (
        HideFor::Hour,
        "hour",
        "creature.hide_for.hour",
        "creature.hide_for_about.hour",
    ),
    (
        HideFor::UntilCalled,
        "until_called",
        "creature.hide_for.until_called",
        "creature.hide_for_about.until_called",
    ),
];

/// How it hides from the menu, the pocket or the menu bar: a little,
/// peeking at its edge, or completely (the default). Dropped at an edge
/// it always peeks.
const HOWS: [(bool, &str, &str); 2] = [
    (false, "peek", "creature.hide_how.peek"),
    (true, "whole", "creature.hide_how.whole"),
];

/// The languages offered: the system's, then each one by its own name.
const LANGS: [(Option<Lang>, &str); 3] = [
    (None, "creature.lang.system"),
    (Some(Lang::En), "creature.lang.en"),
    (Some(Lang::Fr), "creature.lang.fr"),
];
/// How "the system's language" is saved.
const SYSTEM_LANG: &str = "system";

/// How it speaks to the user in French, as offered.
const ADDRESSES: [(Address, &str); 2] = [
    (Address::Tu, "creature.address_tu"),
    (Address::Vous, "creature.address_vous"),
];

const KIND: ControlKey = ControlKey::new("kind");
const NAME: ControlKey = ControlKey::new("name");
const THEME: ControlKey = ControlKey::new("theme");
const SIZE: ControlKey = ControlKey::new("size");
const QUALITY: ControlKey = ControlKey::new("quality");
const LOW_POWER: ControlKey = ControlKey::new("low_power");
const POINTER: ControlKey = ControlKey::new("pointer_play");
const LANG: ControlKey = ControlKey::new("lang");
const ADDRESS: ControlKey = ControlKey::new("address");
const SHIELDED: ControlKey = ControlKey::new("shielded");
/// The menu's "Visible in screenshots": the same choice as [`SHIELDED`],
/// the other way round (checked while Wibble shows in them).
const IN_SCREENSHOTS: ControlKey = ControlKey::new("in_screenshots");
/// The menu's "Edit the pocket": the pocket's edit mode, which the core
/// opens (`module::pocket::edit::key::EDIT_MODE`).
pub const EDIT_POCKET: ControlKey = ControlKey::new(crate::module::pocket::edit::key::EDIT_MODE);
const TELL: ControlKey = ControlKey::new("tell");
const TALK: ControlKey = ControlKey::new("talk");
/// "Run the welcome again": the core runs it (`app::welcome`).
const WELCOME_AGAIN: ControlKey = ControlKey::new("welcome_again");
const LIVELINESS: ControlKey = ControlKey::new("lively");
const HIDE_FOR: ControlKey = ControlKey::new("hide_for");
/// How it hides: a little (peeking at its edge) or completely; the Hide
/// submenu of the creature menu sends it too.
pub(crate) const HIDE_HOW: ControlKey = ControlKey::new("hide_how");
const EDGE_HIDING: ControlKey = ControlKey::new("edge_hiding");
const MENU_BAR: ControlKey = ControlKey::new("menu_bar");

/// The creature module's settings, saved by name so a reordered list keeps
/// what the user chose.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct LookPrefs {
    /// The kind of wibble chosen (`creature::kind::Kind::id`), kept as it
    /// was saved while its asset is missing (the jelly shows meanwhile).
    pub(crate) kind: String,
    /// The creature's name as written, tidied (`Setup::tidy_name`); empty
    /// is "Wibble".
    pub(crate) name: String,
    /// The jelly's theme: the id of one of its variants (a theme's name),
    /// any case.
    pub(crate) theme: String,
    /// The colour variant of every other kind chosen so far, by kind id.
    pub(crate) variants: BTreeMap<String, String>,
    /// The size factor (1: docs/creature.md's).
    pub(crate) size: f64,
    /// `battery`, `balanced` or `effects`.
    pub(crate) quality: String,
    /// Battery while macOS is in Low Power Mode, whatever was chosen.
    pub(crate) battery_on_low_power: bool,
    /// `off`, `chase` or `catch`.
    pub(crate) pointer_play: String,
    /// Every Wibble window hidden from screen sharing and screenshots (off
    /// for a new install: Wibble shows in them as any window; a choice
    /// saved stays as it was saved).
    pub(crate) shielded: bool,
    /// `system`, `en` or `fr`.
    pub(crate) lang: String,
    /// `tu` or `vous`, in French; `tu` for an install from before it
    /// was offered too.
    pub(crate) address: String,
    /// How many cards the pocket showed (2 to 6) before its profiles:
    /// read to make the first one when `pocket` is not saved yet, left as
    /// it was for an older Wibble sharing the folder. Saved as `nest_cards`
    /// before the pocket had its name.
    #[serde(alias = "nest_cards")]
    pub(crate) pocket_cards: usize,
    /// Its last place went to the card that matters now (as `pocket_cards`).
    #[serde(alias = "nest_suggest")]
    pub(crate) pocket_suggest: bool,
    /// The pocket: its profiles, the one in use, its shortcut. `None`
    /// until it is first changed: made from `pocket_cards` and
    /// `pocket_suggest` then (`Pocket::migrated`).
    pub(crate) pocket: Option<Pocket>,
    /// What it showed over its head before `tell` (`off`, `quiet` or
    /// `all`): read while `tell` is not saved yet, left as it was for an
    /// older Wibble sharing the folder.
    pub(crate) glances: String,
    /// How it tells what the modules notice: `bubble`, `pill` or `never`.
    /// `None` until it is first chosen: made from `glances` and `talk`
    /// then ([`told_before`]).
    pub(crate) tell: Option<String>,
    /// How often it speaks in a bubble: `never` (only what cannot wait),
    /// `rarely` or `often`.
    pub(crate) talk: String,
    /// When Wibble first ran, seconds since 1970; set on the first start.
    pub(crate) met_at: Option<u64>,
    /// `calm`, `lively` or `very_lively`.
    pub(crate) lively: String,
    /// `quarter`, `hour` or `until_called`.
    pub(crate) hide_for: String,
    /// `peek` (a little of it at its edge) or `whole` (nothing on screen).
    pub(crate) hide_how: String,
    /// It hides at a closed screen edge it is dropped at.
    pub(crate) edge_hiding: bool,
    /// Its icon in the menu bar.
    pub(crate) menu_bar: bool,
}

impl Default for LookPrefs {
    fn default() -> Self {
        Self {
            kind: kind::JELLY.id.to_string(),
            name: String::new(),
            theme: kind::JELLY.variants[0].id.to_string(),
            variants: BTreeMap::new(),
            size: 1.0,
            quality: "balanced".to_string(),
            battery_on_low_power: true,
            pointer_play: "chase".to_string(),
            shielded: false,
            lang: SYSTEM_LANG.to_string(),
            address: Address::Tu.code().to_string(),
            pocket_cards: 4,
            pocket_suggest: true,
            pocket: None,
            glances: "quiet".to_string(),
            tell: None,
            talk: "rarely".to_string(),
            met_at: None,
            lively: "lively".to_string(),
            hide_for: "quarter".to_string(),
            hide_how: HOWS[1].1.to_string(),
            edge_hiding: true,
            menu_bar: true,
        }
    }
}

/// What the environment decides over the saved settings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Overrides {
    /// `WIBBLE_SIZE`.
    size: Option<f64>,
    /// `WIBBLE_QUALITY`.
    quality: Option<Quality>,
    /// `WIBBLE_LANG`.
    lang: Option<Lang>,
}

impl Overrides {
    fn from_env() -> Self {
        Self {
            size: crate::env::var("SIZE").and_then(|text| text.trim().parse::<f64>().ok()),
            quality: crate::env::var("QUALITY").and_then(|name| Quality::from_name(&name)),
            lang: crate::env::var(i18n::LANG_VAR).and_then(|code| Lang::from_code(&code)),
        }
    }
}

pub struct Look {
    prefs: LookPrefs,
    overrides: Overrides,
    /// Whether a kind's asset is there (`Kind::available`; made up in tests).
    available: fn(&Kind) -> bool,
    /// Seconds since 1970 now (the wall clock; a fixed one in tests).
    clock: fn() -> u64,
    /// Whether this Mac has a battery, asked on a first launch for its
    /// first pocket (made up in tests).
    battery: fn() -> bool,
}

/// Whether this Mac has a battery; taken as there when nothing of the
/// Mac may be read (a safe boot, a test).
pub(crate) fn has_battery() -> bool {
    cfg!(test) || !super::sensing::may_watch() || super::battery::probe::present()
}

/// How far back the first day goes for an install from before it was kept
/// (seconds): more than the first day's quiet.
const MET_BEFORE: u64 = 2 * 24 * 3600;

/// Seconds since 1970, by the wall clock.
fn wall_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

impl Look {
    /// The module, with the environment's overrides read once.
    pub fn new() -> Self {
        Self::with(Overrides::from_env())
    }

    fn with(overrides: Overrides) -> Self {
        Self {
            prefs: LookPrefs::default(),
            overrides,
            available: Kind::available,
            clock: wall_clock,
            battery: has_battery,
        }
    }

    /// The kinds whose asset is there, in `KINDS` order: the ones offered.
    fn offered(&self) -> Vec<&'static Kind> {
        kind::KINDS
            .iter()
            .copied()
            .filter(|kind| (self.available)(kind))
            .collect()
    }

    /// The kind shown: the one saved while its asset is there, else the jelly.
    fn kind(&self) -> &'static Kind {
        kind::chosen(&self.prefs.kind, self.available)
    }

    /// The variant the kind shown wears, as a place in its variants.
    fn theme(&self) -> usize {
        let kind = self.kind();
        let saved = if kind == &kind::JELLY {
            Some(self.prefs.theme.as_str())
        } else {
            self.prefs.variants.get(kind.id).map(String::as_str)
        };
        kind.variant_index(saved.unwrap_or_default())
    }

    /// The size to use: the environment's, else the saved one, kept in range.
    fn size(&self) -> f64 {
        let wanted = self.overrides.size.unwrap_or(self.prefs.size);
        if !wanted.is_finite() {
            return 1.0;
        }
        wanted.clamp(SIZE_RANGE.0, SIZE_RANGE.1)
    }

    /// The quality chosen, an unknown name being the default one.
    fn chosen_quality(&self) -> Quality {
        Quality::from_name(&self.prefs.quality).unwrap_or_default()
    }

    fn pointer_play(&self) -> PointerPlay {
        let saved = self.prefs.pointer_play.trim();
        PLAYS
            .iter()
            .find(|(_, code, _, _)| code.eq_ignore_ascii_case(saved))
            .map_or(PointerPlay::default(), |(play, ..)| *play)
    }

    fn tell(&self) -> Tell {
        let Some(saved) = self.prefs.tell.as_deref() else {
            return told_before(&self.prefs.glances, &self.prefs.talk);
        };
        TELLS
            .iter()
            .find(|(_, code, _, _)| code.eq_ignore_ascii_case(saved.trim()))
            .map_or(Tell::default(), |(tell, ..)| *tell)
    }

    fn talk(&self) -> Talk {
        let saved = self.prefs.talk.trim();
        TALKS
            .iter()
            .find(|(_, code, _, _)| code.eq_ignore_ascii_case(saved))
            .map_or(Talk::default(), |(talk, ..)| *talk)
    }

    fn lively(&self) -> Liveliness {
        let saved = self.prefs.lively.trim();
        LIVELY
            .iter()
            .find(|(_, code, _, _)| code.eq_ignore_ascii_case(saved))
            .map_or(Liveliness::default(), |(lively, ..)| *lively)
    }

    fn hide_for(&self) -> HideFor {
        let saved = self.prefs.hide_for.trim();
        HIDES
            .iter()
            .find(|(_, code, _, _)| code.eq_ignore_ascii_case(saved))
            .map_or(HideFor::default(), |(hide, ..)| *hide)
    }

    /// Whether it hides completely: an unknown value, as a new one, does.
    fn hide_whole(&self) -> bool {
        let saved = self.prefs.hide_how.trim();
        HOWS.iter()
            .find(|(_, code, _)| code.eq_ignore_ascii_case(saved))
            .is_none_or(|(whole, ..)| *whole)
    }

    fn chosen_lang(&self) -> Option<Lang> {
        Lang::from_code(&self.prefs.lang)
    }

    /// "tu" or "vous", an unknown one being "tu".
    fn address(&self) -> Address {
        Address::from_code(&self.prefs.address).unwrap_or_default()
    }

    /// What the core applies.
    fn setup(&self) -> Setup {
        Setup {
            name: Setup::name_of(&self.prefs.name),
            kind: self.kind().id,
            theme: self.theme(),
            size: self.size(),
            quality: self.overrides.quality.unwrap_or(self.chosen_quality()),
            battery_on_low_power: self.prefs.battery_on_low_power,
            pointer_play: self.pointer_play(),
            shielded: self.prefs.shielded,
            lang: self.overrides.lang.or(self.chosen_lang()),
            address: self.address(),
            pocket: self.pocket(),
            tell: self.tell(),
            talk: self.talk(),
            met_at: self.prefs.met_at.unwrap_or(0),
            lively: self.lively(),
            hide_for: self.hide_for(),
            hide_whole: self.hide_whole(),
            edge_hiding: self.prefs.edge_hiding,
            menu_bar: self.prefs.menu_bar,
        }
    }

    /// The pocket saved, else the one made from the settings before it.
    fn pocket(&self) -> Pocket {
        self.prefs
            .pocket
            .clone()
            .unwrap_or_else(|| Pocket::migrated(self.prefs.pocket_cards, self.prefs.pocket_suggest))
    }

    /// Applies a change to the pocket; `false` when it changed nothing.
    fn edit_pocket(&mut self, edit: &PocketEdit) -> bool {
        let mut pocket = self.pocket();
        if !edit.apply(&mut pocket) {
            return false;
        }
        self.prefs.pocket = Some(pocket);
        true
    }

    /// Applies what the user picked; `false` when it was not one of ours.
    fn apply(&mut self, input: Input) -> bool {
        if let Some(edit) = PocketEdit::from_input(&input) {
            return self.edit_pocket(&edit);
        }
        match (input.key, &input.value) {
            (KIND, Value::Pick(i)) => {
                let Some(kind) = self.offered().get(*i).copied() else {
                    return false;
                };
                if self.prefs.kind == kind.id {
                    return false;
                }
                self.prefs.kind = kind.id.to_string();
                return true;
            }
            (THEME, Value::Pick(i)) => {
                let kind = self.kind();
                let Some(variant) = kind.variants.get(*i) else {
                    return false;
                };
                if kind == &kind::JELLY {
                    self.prefs.theme = variant.id.to_string();
                } else {
                    self.prefs
                        .variants
                        .insert(kind.id.to_string(), variant.id.to_string());
                }
                return true;
            }
            _ => {}
        }
        let prefs = &mut self.prefs;
        match (input.key, input.value) {
            (NAME, Value::Text(text)) => {
                let name = Setup::tidy_name(&text);
                if name == prefs.name {
                    return false;
                }
                prefs.name = name;
            }
            (SIZE, Value::Pick(i)) if i < SIZES.len() => prefs.size = SIZES[i].1,
            (QUALITY, Value::Pick(i)) if i < QUALITIES.len() => {
                prefs.quality = QUALITIES[i].1.to_string();
            }
            (LOW_POWER, Value::Set(on)) => prefs.battery_on_low_power = on,
            (POINTER, Value::Pick(i)) if i < PLAYS.len() => {
                prefs.pointer_play = PLAYS[i].1.to_string();
            }
            (LANG, Value::Pick(i)) if i < LANGS.len() => {
                prefs.lang = LANGS[i].0.map_or(SYSTEM_LANG, Lang::code).to_string();
            }
            (ADDRESS, Value::Pick(i)) if i < ADDRESSES.len() => {
                prefs.address = ADDRESSES[i].0.code().to_string();
            }
            (SHIELDED, Value::Set(on)) => prefs.shielded = on,
            (IN_SCREENSHOTS, Value::Set(shown)) => prefs.shielded = !shown,
            (TELL, Value::Pick(i)) if i < TELLS.len() => {
                // Pebbles kept from one that never spoke: "never" was not
                // chosen as a pace for its bubbles, they get the quiet one.
                if prefs.tell.is_none() && told_before(&prefs.glances, &prefs.talk) == Tell::Pill {
                    prefs.talk = LookPrefs::default().talk;
                }
                prefs.tell = Some(TELLS[i].1.to_string());
            }
            (TALK, Value::Pick(i)) if i < TALKS.len() => {
                // How it tells stays what it is now: it is no longer made
                // from the pace, which changes here.
                if prefs.tell.is_none() {
                    let tell = told_before(&prefs.glances, &prefs.talk);
                    let code = TELLS.iter().find(|(t, ..)| *t == tell).map(|t| t.1);
                    prefs.tell = code.map(str::to_string);
                }
                prefs.talk = TALKS[i].1.to_string();
            }
            (LIVELINESS, Value::Pick(i)) if i < LIVELY.len() => {
                prefs.lively = LIVELY[i].1.to_string();
            }
            (HIDE_FOR, Value::Pick(i)) if i < HIDES.len() => {
                prefs.hide_for = HIDES[i].1.to_string();
            }
            (HIDE_HOW, Value::Pick(i)) if i < HOWS.len() => {
                prefs.hide_how = HOWS[i].1.to_string();
            }
            (EDGE_HIDING, Value::Set(on)) => prefs.edge_hiding = on,
            (MENU_BAR, Value::Set(on)) => prefs.menu_bar = on,
            _ => return false,
        }
        true
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        let problem = saved.err().map(|why| {
            crate::log::warning!("the creature settings were not saved: {why}");
            host.tr().with("creature.unsaved", &[("why", &why)])
        });
        host.problem(problem);
        host.changed(Part::Settings);
    }

    /// The menu's Wibble submenu, as Looks has it: the kinds (when there is
    /// a choice), its colours on one row, its sizes. Each row applies at
    /// once and the menu stays open.
    fn looks_menu(&self, tr: &Tr) -> Vec<MenuItem> {
        let row = |key, title: String, glyph, kind| MenuItem {
            key,
            title,
            glyph,
            kind,
            place: MenuPlace::Looks,
        };
        let kind = self.kind();
        let offered = self.offered();
        let mut items = Vec::new();
        if offered.len() >= 2 {
            for (pick, each) in offered.iter().enumerate() {
                items.push(row(
                    KIND,
                    tr.get(each.name).to_string(),
                    Some(Glyph::Icon(Icon::kind(each.id))),
                    MenuKind::Choice {
                        chosen: *each == kind,
                        pick,
                    },
                ));
            }
            items.push(row(KIND, String::new(), None, MenuKind::Gap));
        }
        if kind.variants.len() >= 2 {
            let colour = tr.get("creature.menu_colour").to_string();
            items.push(row(THEME, colour.clone(), None, MenuKind::Note));
            let chosen = self.theme();
            items.push(row(
                THEME,
                colour,
                None,
                MenuKind::Swatches {
                    kind: kind.id,
                    chosen,
                },
            ));
            items.push(row(THEME, String::new(), None, MenuKind::Gap));
        }
        let size = self.size();
        items.push(row(
            SIZE,
            tr.get("creature.size").to_string(),
            None,
            MenuKind::Note,
        ));
        for (pick, (name, s)) in SIZES.iter().enumerate() {
            items.push(row(
                SIZE,
                tr.get(name).to_string(),
                None,
                MenuKind::Choice {
                    chosen: (s - size).abs() < 0.01,
                    pick,
                },
            ));
        }
        items
    }

    /// Wibble › Looks: the kind of wibble (when there is a choice), the
    /// name, the theme, the size.
    fn looks(&self, tr: &Tr) -> Section {
        let kind = self.kind();
        let offered = self.offered();
        let size = self.size();
        // Only when a variable holds the size: the choice itself says the rest.
        let size_about = self
            .overrides
            .size
            .is_some()
            .then(|| tr.get("creature.size_env").to_string());
        let mut controls = Vec::new();
        if offered.len() >= 2 {
            controls.push(Control::Kinds {
                key: KIND,
                title: tr.get("creature.kind").to_string(),
                chosen: offered.iter().position(|k| *k == kind),
                options: offered
                    .iter()
                    .map(|k| KindOption {
                        kind: k.id,
                        name: tr.get(k.name).to_string(),
                        character: tr.with(k.character, &[]),
                    })
                    .collect(),
            });
        }
        controls.extend([
            Control::Write {
                key: NAME,
                title: tr.get("creature.name").to_string(),
                hint: i18n::DEFAULT_NAME.to_string(),
                value: self.prefs.name.clone(),
                about: Some(tr.get("creature.name_about").to_string()),
                lines: 1,
                max: 0,
            },
            Control::Pick {
                key: THEME,
                title: tr.get("creature.theme").to_string(),
                options: kind
                    .variants
                    .iter()
                    .map(|v| tr.get(v.name).to_string())
                    .collect(),
                chosen: Some(self.theme()),
                about: None,
                style: PickStyle::Swatches,
            },
            Control::Pick {
                key: SIZE,
                title: tr.get("creature.size").to_string(),
                options: texts(tr, SIZES.map(|(name, _)| name)),
                chosen: SIZES.iter().position(|(_, s)| (s - size).abs() < 0.01),
                about: size_about,
                style: PickStyle::Row(Drawings::Silhouettes),
            },
        ]);
        Section::new(Page::Looks, tr.get("creature.looks"), controls)
    }

    /// Wibble › Character: its liveliness, its play with the pointer, how
    /// it tells what it notices and, in a bubble, how often it speaks.
    fn character(&self, tr: &Tr) -> Section {
        let play = self.pointer_play();
        let play_at = PLAYS.iter().position(|(p, ..)| *p == play);
        let play_about = tr.with(play_at.map_or(PLAYS[1].3, |i| PLAYS[i].3), &[]);
        let tell = self.tell();
        let tell_at = TELLS.iter().position(|(t, ..)| *t == tell);
        let talk = self.talk();
        let talk_at = TALKS.iter().position(|(t, ..)| *t == talk);
        let lively = self.lively();
        let lively_at = LIVELY.iter().position(|(l, ..)| *l == lively);
        let row = PickStyle::Row(Drawings::None);
        let mut controls = vec![
            Control::Pick {
                key: LIVELINESS,
                title: tr.get("creature.lively").to_string(),
                options: texts(tr, LIVELY.map(|l| l.2)),
                chosen: lively_at,
                about: Some(tr.with(lively_at.map_or(LIVELY[1].3, |i| LIVELY[i].3), &[])),
                style: row,
            },
            Control::Pick {
                key: POINTER,
                title: tr.get("creature.pointer").to_string(),
                options: texts(tr, PLAYS.map(|p| p.2)),
                chosen: play_at,
                about: Some(play_about),
                style: row,
            },
            Control::Pick {
                key: TELL,
                title: tr.get("creature.tell").to_string(),
                options: texts(tr, TELLS.map(|t| t.2)),
                chosen: tell_at,
                about: Some(tr.with(tell_at.map_or(TELLS[0].3, |i| TELLS[i].3), &[])),
                style: row,
            },
        ];
        // How often only matters to a bubble.
        if tell == Tell::Bubble {
            controls.push(Control::Pick {
                key: TALK,
                title: tr.get("creature.talk").to_string(),
                options: texts(tr, TALKS.map(|t| t.2)),
                chosen: talk_at,
                about: Some(tr.with(talk_at.map_or(TALKS[1].3, |i| TALKS[i].3), &[])),
                style: row,
            });
        }
        Section::new(Page::Character, tr.get("creature.character"), controls)
    }

    /// General › Energy: the quality, and Low Power Mode.
    fn energy(&self, tr: &Tr) -> Section {
        let quality = self.chosen_quality();
        let quality_at = QUALITIES.iter().position(|(q, ..)| *q == quality);
        let quality_about = match self.overrides.quality {
            Some(_) => tr.get("creature.quality_env").to_string(),
            None => tr.with(quality_at.map_or(QUALITIES[1].3, |i| QUALITIES[i].3), &[]),
        };
        let controls = vec![
            Control::Pick {
                key: QUALITY,
                title: tr.get("creature.quality").to_string(),
                options: texts(tr, QUALITIES.map(|q| q.2)),
                chosen: quality_at,
                about: Some(quality_about),
                style: PickStyle::Row(Drawings::None),
            },
            Control::Switch {
                key: LOW_POWER,
                title: tr.get("creature.low_power").to_string(),
                on: self.prefs.battery_on_low_power,
                about: Some(tr.get("creature.low_power_about").to_string()),
            },
        ];
        Section::new(Page::Energy, tr.get("creature.energy"), controls)
    }

    /// Wibble › Hiding: how, for how long, and at the edges it is
    /// dropped at.
    fn hiding(&self, tr: &Tr) -> Section {
        let hide_for = self.hide_for();
        let hide_at = HIDES.iter().position(|(h, ..)| *h == hide_for);
        let whole = self.hide_whole();
        let controls = vec![
            Control::Pick {
                key: HIDE_HOW,
                title: tr.get("creature.hide_how").to_string(),
                options: texts(tr, HOWS.map(|h| h.2)),
                chosen: HOWS.iter().position(|(w, ..)| *w == whole),
                about: whole.then(|| tr.with("creature.hide_how_about", &[])),
                style: PickStyle::Row(Drawings::None),
            },
            Control::Pick {
                key: HIDE_FOR,
                title: tr.get("creature.hide_for").to_string(),
                options: texts(tr, HIDES.map(|h| h.2)),
                chosen: hide_at,
                // Hidden completely there is nothing to click: the line
                // above says how it comes back.
                about: (!whole).then(|| tr.with(hide_at.map_or(HIDES[0].3, |i| HIDES[i].3), &[])),
                style: PickStyle::Row(Drawings::None),
            },
            Control::Switch {
                key: EDGE_HIDING,
                title: tr.get("creature.edge_hiding").to_string(),
                on: self.prefs.edge_hiding,
                about: Some(tr.with("creature.edge_hiding_about", &[])),
            },
        ];
        Section::new(Page::Hiding, tr.get("creature.hiding"), controls)
    }

    /// General › Language: the language Wibble speaks and, in French,
    /// whether it says "tu" or "vous" (the page itself always says
    /// "vous": it is the app speaking, not the wibble).
    fn language(&self, tr: &Tr) -> Section {
        let lang = self.chosen_lang();
        let lang_about = match self.overrides.lang {
            Some(_) => tr.get("creature.lang_env").to_string(),
            None => tr.get("creature.lang_about").to_string(),
        };
        let mut controls = vec![Control::Pick {
            key: LANG,
            title: tr.with("creature.lang", &[]),
            options: texts(tr, LANGS.map(|(_, name)| name)),
            chosen: LANGS.iter().position(|(l, _)| *l == lang),
            about: Some(lang_about),
            style: PickStyle::Row(Drawings::None),
        }];
        if tr.lang() == Lang::Fr {
            let address = self.address();
            controls.push(Control::Pick {
                key: ADDRESS,
                title: tr.get("creature.address").to_string(),
                options: ADDRESSES
                    .iter()
                    .map(|(_, name)| tr.with(name, &[]))
                    .collect(),
                chosen: ADDRESSES.iter().position(|(a, _)| *a == address),
                about: None,
                style: PickStyle::Segments,
            });
        }
        Section::new(Page::Language, tr.get("creature.language"), controls)
    }

    /// General › Startup: its icon in the menu bar (opening at login is
    /// the `login` module's, on the same page).
    fn menu_bar(&self, tr: &Tr) -> Section {
        let controls = vec![Control::Switch {
            key: MENU_BAR,
            title: tr.get("creature.menu_bar").to_string(),
            on: self.prefs.menu_bar,
            about: Some(tr.with("creature.menu_bar_about", &[])),
        }];
        Section::new(Page::Startup, tr.get("creature.menu_bar_title"), controls)
    }

    /// General › About: the version, and the welcome again.
    fn about(&self, tr: &Tr) -> Section {
        let version = env!("CARGO_PKG_VERSION");
        let controls = vec![
            Control::Say(tr.with("creature.version", &[("version", version)])),
            Control::Action {
                key: WELCOME_AGAIN,
                title: tr.get("creature.welcome_again_title").to_string(),
                about: Some(tr.with("creature.welcome_again_about", &[])),
                button: tr.get("creature.welcome_again").to_string(),
            },
        ];
        Section::new(Page::About, tr.get("creature.about"), controls)
    }

    /// The pocket's pages, each a part of a pane the core draws itself
    /// (`ui::pocket_editor`), whose edits come back here as `PocketEdit`
    /// inputs.
    fn pocket_sections(&self, tr: &Tr) -> Vec<Section> {
        Page::ALL
            .into_iter()
            .filter_map(|page| {
                let part = page.pocket()?;
                let title = tr.get(page.title_key()).to_string();
                Some(Section::new(
                    page,
                    title,
                    vec![Control::Pane(CorePane::Pocket(part))],
                ))
            })
            .collect()
    }

    /// Privacy › Screenshots and screen sharing: the shared screen as
    /// others see it, and the shield (a plain row: the scene shows either
    /// way).
    fn privacy(&self, tr: &Tr) -> Section {
        let controls = vec![
            Control::Scene(Scene::SharedScreen {
                kind: self.kind().id,
                hidden: self.prefs.shielded,
            }),
            Control::Switch {
                key: SHIELDED,
                title: tr.get("creature.shielded").to_string(),
                on: self.prefs.shielded,
                about: Some(tr.get("creature.shielded_about").to_string()),
            },
        ];
        Section::new(Page::Captures, tr.get("creature.sharing"), controls)
    }
}

/// The texts of `keys`, in order.
/// How a Wibble from before "How it tells you" told, from what it saved
/// as "Shows what it notices" (`glances`) and "Talks on its own" (`talk`):
/// nothing over its head stays nothing; pebbles from one that never spoke
/// stay pebbles; any other gets the bubble, at the pace it spoke at. Read
/// only until `tell` is saved, which the first change of either setting
/// does: a pace chosen later never changes how it tells.
fn told_before(glances: &str, talk: &str) -> Tell {
    if glances.trim().eq_ignore_ascii_case("off") {
        Tell::Never
    } else if talk.trim().eq_ignore_ascii_case("never") {
        Tell::Pill
    } else {
        Tell::Bubble
    }
}

fn texts<const N: usize>(tr: &Tr, keys: [&'static str; N]) -> Vec<String> {
    keys.iter().map(|key| tr.get(key).to_string()).collect()
}

impl Default for Look {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Look {
    fn id(&self) -> &'static str {
        "creature"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.with("creature.title", &[])
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<LookPrefs>();
        self.prefs = prefs;
        let unreadable = why.is_some();
        if let Some(why) = why {
            let text = host.tr().with("creature.unreadable", &[("why", &why)]);
            host.problem(Some(text));
            // Over settings it could not read, it stays out of screenshots
            // and screen sharing (the safe side) until the user says
            // otherwise; the file is left as it is.
            self.prefs.shielded = true;
        }
        // The very first start: the day is kept, and it says hello. Not
        // over settings it could not read: they are left as they are. An
        // install from before the day was kept (settings saved, but no
        // day) is not a first launch: its day is put more than a day
        // back, so an update brings no hello and no day of silence.
        if self.prefs.met_at.is_none() && !unreadable {
            let met_before = host.prefs().any_saved();
            let now = (self.clock)();
            self.prefs.met_at = Some(if met_before {
                now.saturating_sub(MET_BEFORE)
            } else {
                now
            });
            // A first launch starts with a pocket of four cards that need
            // no permission; an install that ran before keeps its own,
            // saved or not.
            if !met_before && self.prefs.pocket.is_none() {
                let off = crate::modules::OFF_BY_DEFAULT;
                self.prefs.pocket = Some(Pocket::fresh((self.battery)(), off));
            }
            if let Err(why) = host.prefs().write(&self.prefs) {
                crate::log::warning!("the first day was not saved: {why}");
            }
            if !met_before {
                let text = host.tr().with("creature.welcome", &[]);
                host.remark(Remark {
                    text,
                    welcome: true,
                    asked: false,
                });
            }
        }
        host.setup(&self.setup());
    }

    fn poll(&mut self, _host: &mut dyn Host, _now: Instant) {}

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        let naming = input.key == NAME;
        // The menu's check follows the switch, and the switch the menu; the
        // Hide submenu marks how it hides, the Wibble one its looks.
        let shield = [SHIELDED, IN_SCREENSHOTS, HIDE_HOW, KIND, THEME, SIZE].contains(&input.key);
        if self.apply(input) {
            self.save(host);
            if shield {
                host.changed(Part::Menu);
            }
            host.setup(&self.setup());
        } else if naming {
            // A name tidied to the one in use: the page shows it tidied
            // again, not as it was typed.
            host.changed(Part::Settings);
        }
    }

    /// "Visible in screenshots", checked while Wibble shows in them: the
    /// privacy switch's choice, the other way round, one click away.
    /// "Edit the pocket" (the core's edit mode, on its own key: the core
    /// takes it before the module sees it), the Wibble submenu (its looks),
    /// then the screenshots' switch.
    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        let mut items = vec![MenuItem {
            key: EDIT_POCKET,
            title: tr.get("creature.menu_edit_pocket").to_string(),
            glyph: Some(Glyph::Icon(Icon::Pocket)),
            kind: MenuKind::Do,
            place: MenuPlace::Pocket,
        }];
        items.extend(self.looks_menu(tr));
        items.push(MenuItem {
            key: IN_SCREENSHOTS,
            title: tr.get("creature.menu_screenshots").to_string(),
            glyph: Some(Glyph::Eye),
            kind: MenuKind::Switch(!self.prefs.shielded),
            place: MenuPlace::More,
        });
        items
    }

    /// One section on each page of Wibble's, the pocket's five, the
    /// screenshots' page and four of General's.
    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut sections = vec![self.looks(tr), self.character(tr), self.hiding(tr)];
        sections.extend(self.pocket_sections(tr));
        sections.extend([
            self.privacy(tr),
            self.language(tr),
            self.menu_bar(tr),
            self.energy(tr),
            self.about(tr),
        ]);
        sections
    }
}
