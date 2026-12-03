//! How much room is left on the startup disk, in words ("Plenty of room",
//! "Getting full", "Almost full") with the figures under them. Every few
//! minutes, on its own thread, it asks Foundation what the Finder calls
//! available. Nothing needs a permission and nothing is sent anywhere.
//!
//! One card for the pocket ("disk"), which asks for the free place while
//! the disk is almost full, and one little nudge from the creature when
//! the free space drops under the line the user chose (not again until
//! there is a little more room). Over the creature's head, a glance at the
//! free space: worth a look while the disk is almost full, ambient else.

mod probe;
pub(crate) mod read;
mod strings;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::sensing::{self, Sampler, Watcher};
use crate::i18n::{Lang, Strings, Tr};
use crate::module::pocket::Tint;
use crate::module::watch::Reading;
use crate::module::{
    Art, Block, Card, Control, ControlKey, Drawings, Fact, Gauge, Gesture, Glance, Host, Icon,
    Input, Module, Page, Part, PickStyle, Priority, Section, Shelf, Status, Tile, Tone, Value,
};
use crate::module::{Capacity, Panel, SheetSize};
use read::{Room, Space, Unit};

/// The first reading comes this long after the switch is on...
/// The sheet's width, in points.
const SHEET_WIDTH: f64 = 402.0;
const FIRST: Duration = Duration::from_secs(2);
/// ...then one this often: the room on a disk changes slowly.
const EVERY: Duration = Duration::from_secs(3 * 60);
/// How much an almost full disk wants the pocket's free place.
const FULL_URGENCY: u8 = 1;

/// The switch.
const ON: ControlKey = ControlKey::new("on");
/// "Warn me below".
const WARN: ControlKey = ControlKey::new("warn");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("disk");

/// The lines offered, in percent free, in pick order.
const WARNS: [u32; 3] = [5, 10, 20];
/// The line when none (or an unknown one) is saved.
const DEFAULT_WARN: u32 = 10;

/// The disk module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DiskPrefs {
    pub(crate) on: bool,
    /// Percent free under which the disk is almost full: one of `WARNS`.
    pub(crate) warn: u32,
}

impl Default for DiskPrefs {
    fn default() -> Self {
        Self {
            on: false,
            warn: DEFAULT_WARN,
        }
    }
}

impl DiskPrefs {
    fn warn(&self) -> u32 {
        if WARNS.contains(&self.warn) {
            self.warn
        } else {
            DEFAULT_WARN
        }
    }

    fn chosen(&self) -> usize {
        WARNS.iter().position(|&w| w == self.warn()).unwrap_or(1)
    }
}

pub struct Disk {
    prefs: DiskPrefs,
    watcher: Watcher<Space>,
    /// The last reading.
    space: Option<Space>,
    /// Whether the nudge may play when the disk is almost full.
    armed: bool,
    /// What the core was last told, to say only what changed.
    shown_cards: Vec<Card>,
    shown_settings: Vec<Section>,
    shown_glance: Option<Glance>,
}

impl Disk {
    /// The module; nothing is read before `poll` finds its switch on.
    pub fn new() -> Self {
        let watcher = Watcher::new(|| {
            sensing::may_watch().then(|| Sampler::every("disk", FIRST, EVERY, probe::read))
        });
        Self::with_watcher(watcher)
    }

    fn with_watcher(watcher: Watcher<Space>) -> Self {
        Self {
            prefs: DiskPrefs::default(),
            watcher,
            space: None,
            armed: true,
            shown_cards: Vec::new(),
            shown_settings: Vec::new(),
            shown_glance: None,
        }
    }

    fn read(&mut self, space: Space, host: &mut dyn Host) {
        let warn = self.prefs.warn();
        if read::room(space, warn) == Room::AlmostFull {
            if self.armed {
                self.armed = false;
                host.gesture(Gesture::Nudge);
            }
        } else if read::rearms(space, warn) {
            self.armed = true;
        }
        self.space = Some(space);
    }

    /// Tells the core what changed since it last asked.
    fn refresh(&mut self, host: &mut dyn Host) {
        let cards = self.cards(host.tr());
        if cards != self.shown_cards {
            self.shown_cards = cards;
            host.changed(Part::Cards);
        }
        let settings = self.settings(host.tr());
        if settings != self.shown_settings {
            self.shown_settings = settings;
            host.changed(Part::Settings);
        }
        let glance = self.glance(host.tr());
        if glance != self.shown_glance {
            self.shown_glance = glance;
            host.changed(Part::Glance);
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the disk space settings were not saved: {why}");
                let text = host.tr().with("disk.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    fn room(&self) -> Option<(Space, Room)> {
        let space = self.space?;
        Some((space, read::room(space, self.prefs.warn())))
    }
}

impl Disk {
    /// A module showing a made-up disk (212 GB free of 494 GB), for the
    /// snapshots: it reads nothing of this Mac.
    #[doc(hidden)]
    pub fn sample() -> Self {
        let mut module = Self::with_watcher(Watcher::new(|| None));
        module.prefs.on = true;
        module.space = Some(Space {
            free: 212_000_000_000,
            total: 494_000_000_000,
        });
        module
    }
}

impl Default for Disk {
    fn default() -> Self {
        Self::new()
    }
}

/// "212 GB", "1,8 To".
fn size(bytes: u64, tr: &Tr) -> String {
    let (n, unit) = read::size(bytes, tr.lang() == Lang::Fr);
    let key = match unit {
        Unit::Mb => "disk.mb",
        Unit::Gb => "disk.gb",
        Unit::Tb => "disk.tb",
    };
    tr.with(key, &[("n", &n)])
}

/// "10%", "10 %".
fn percent(n: u32, tr: &Tr) -> String {
    tr.with("disk.percent", &[("n", &n.to_string())])
}

fn room_word(room: Room, tr: &Tr) -> &'static str {
    tr.get(match room {
        Room::Plenty => "disk.plenty",
        Room::Filling => "disk.filling",
        Room::AlmostFull => "disk.almost_full",
    })
}

impl Module for Disk {
    fn id(&self) -> &'static str {
        "disk"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("disk.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<DiskPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("disk.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.shown_cards = self.cards(host.tr());
        self.shown_settings = self.settings(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        let readings = self.watcher.readings(self.prefs.on);
        if readings.is_empty() {
            return;
        }
        for reading in readings {
            self.read(reading.value, host);
        }
        self.refresh(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                if on == self.prefs.on {
                    return;
                }
                self.prefs.on = on;
                if !on {
                    self.space = None;
                    self.armed = true;
                }
            }
            (WARN, Value::Pick(i)) => {
                let Some(&warn) = WARNS.get(i) else {
                    return;
                };
                self.prefs.warn = warn;
                // A new line is no news: the card says it, without a nudge.
                if let Some((_, room)) = self.room() {
                    self.armed = room != Room::AlmostFull;
                }
            }
            _ => return,
        }
        self.save(host);
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("disk.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.get("disk.on_about").to_string()),
        }];
        if self.prefs.on {
            controls.push(Control::Pick {
                key: WARN,
                title: tr.get("disk.warn").to_string(),
                options: WARNS.iter().map(|&w| percent(w, tr)).collect(),
                chosen: Some(self.prefs.chosen()),
                about: Some(tr.with("disk.warn_about", &[])),
                style: PickStyle::Row(Drawings::None),
            });
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Disk,
            shelf: Shelf::Advanced,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("disk.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ]
    }

    fn readings(&self) -> Vec<Reading> {
        match self.space {
            Some(space) if self.prefs.on => vec![Reading::Disk {
                free: space.free,
                total: space.total,
            }],
            _ => Vec::new(),
        }
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        if !self.prefs.on {
            return None;
        }
        let (space, room) = self.room()?;
        let free = size(space.free, tr);
        let full = room == Room::AlmostFull;
        let words = if full {
            tr.with("disk.glance_full", &[("free", &free)])
        } else {
            tr.with(
                "disk.free",
                &[("free", &free), ("total", &size(space.total, tr))],
            )
        };
        Some(Glance {
            key: CARD,
            icon: Icon::Disk,
            figure: free,
            words,
            priority: if full {
                Priority::Notice
            } else {
                Priority::Ambient
            },
            fresh: false,
            // Under half the room it warns at (5% for 10%): told again.
            stage: u8::from(full && space.percent_free() < f64::from(self.prefs.warn()) / 2.0),
        })
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("disk.title").to_string(),
            about: tr.get("disk.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    /// The sheet: how much room there is in words, the figures, then a
    /// thick bar of what is used with a mark at each line: where it starts
    /// filling up and where it is almost full.
    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on {
            return None;
        }
        let (space, room) = self.room()?;
        let total = space.total;
        let used = total.saturating_sub(space.free.min(total));
        let fill = if total == 0 {
            0.0
        } else {
            used as f32 / total as f32
        };
        let warn = f64::from(self.prefs.warn());
        let marks = [warn + warn.min(10.0), warn]
            .iter()
            .map(|free| (1.0 - free / 100.0) as f32)
            .collect();
        let words = room_word(room, tr).to_string();
        let detail = tr.with(
            "disk.free",
            &[("free", &size(space.free, tr)), ("total", &size(total, tr))],
        );
        Some(Panel {
            size: SheetSize::wide(SHEET_WIDTH),
            title: tr.get("disk.title").to_string(),
            blocks: vec![Block::Capacity(Capacity {
                spoken: format!("{words}. {detail}"),
                words,
                detail,
                fill,
                marks,
                used: tr.with("disk.sheet_used", &[("used", &size(used, tr))]),
                names: tr.with(
                    "disk.sheet_marks",
                    &[
                        ("filling", room_word(Room::Filling, tr)),
                        ("full", room_word(Room::AlmostFull, tr)),
                    ],
                ),
                tint: if room == Room::AlmostFull {
                    Tint::Loop
                } else {
                    Tint::Accent
                },
            })],
            per_card: Vec::new(),
        })
    }

    /// A card placed big: how the space is shared, in figures (the card
    /// already draws the gauge), and the line it warns under. Where the
    /// space goes (photos, apps) would take a walk through the disk, which
    /// this helper never does.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        if !self.prefs.on {
            return Vec::new();
        }
        let Some((space, _)) = self.room() else {
            return Vec::new();
        };
        let used = space.total.saturating_sub(space.free.min(space.total));
        vec![Block::Facts(vec![
            Fact::new(tr.get("disk.more_used"), size(used, tr)),
            Fact::new(tr.get("disk.more_free"), size(space.free, tr)),
            Fact::new(tr.get("disk.more_size"), size(space.total, tr)),
            Fact::new(tr.get("disk.warn"), percent(self.prefs.warn(), tr)),
        ])]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        let Some((space, room)) = self.room() else {
            return Vec::new();
        };
        let full = room == Room::AlmostFull;
        // A bar as full as the disk.
        let used = if space.total == 0 {
            0.0
        } else {
            1.0 - space.free.min(space.total) as f32 / space.total as f32
        };
        vec![Card {
            art: Art::gauge(Gauge::Bar { fill: used }),
            key: CARD,
            title: tr.get("disk.title").to_string(),
            reading: room_word(room, tr).to_string(),
            detail: Some(tr.with(
                "disk.free",
                &[
                    ("free", &size(space.free, tr)),
                    ("total", &size(space.total, tr)),
                ],
            )),
            tone: if full { Tone::Notice } else { Tone::Calm },
            urgency: if full { FULL_URGENCY } else { 0 },
            actions: Vec::new(),
        }]
    }
}
