//! Coding agents: how much of Claude Code's and Codex's quotas the user
//! has used, from their own files on this Mac. Off by default; while it is
//! off nothing is read.
//!
//! A thread looks at their files every minute, or sooner when the quotas
//! written down or the settings file change (a few `stat` calls every five
//! seconds): Claude Code's transcripts for today's use, Codex's rollouts for
//! its quotas. Claude Code's own are asked of it now and then (`ask`: the
//! Claude Code of this Mac says them, no token used, its sign-in never
//! seen), and read as it goes from its status line when one portable line
//! is there (`statusline`): the Settings page shows it; "Install" puts it
//! in a plain local `~/.claude/settings.json`, "Remove" puts the command
//! back. A file shared with other machines (a link, a git work tree) is
//! left to the user: the page shows the line to paste, with a button to
//! copy it. `quotas` makes one reading of the two.
//!
//! One card per tool with something to say, words first ("Getting close"),
//! a `Notice` from 80 %, asking for the pocket's free place from the
//! critical share (90 % unless set to 80 %). A card opens into every
//! tool's windows, with how much is used and when each starts afresh, and
//! today's tokens. The creature nudges once when a
//! quota passes the critical share, and cheers when a quota that was
//! getting full is fresh again.

mod ask;
mod lines;
mod quotas;
mod scan;
mod statusline;
mod strings;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::agenda::kit::{ClockKeys, clock, day_start};
use super::sensing::{Sampler, Watcher};
use crate::i18n::{Lang, Strings, Tr};
use crate::module::pocket::Tint;
use crate::module::ui::{Pace, PaceWindow};
use crate::module::watch::{self, Reading};
use crate::module::{
    Art, Block, Card, Control, ControlKey, Fact, Gauge, Gesture, Glance, Host, Icon, Input, Meter,
    Module, Page, Panel, Part, PickStyle, Priority, Section, Shelf, Status, Tile, Tone, Value,
};
use ask::{Asker, Asking};
use lines::{Span, Window};
use scan::{Account, Roots, Scanner, Snapshot};
use statusline::{Back, Hook, Shared, Tap, Target};

use super::claude_accounts::{self, Names};

/// The first look, this long after the switch is on.
const FIRST: Duration = Duration::from_secs(1);
/// A few `stat` calls this often...
const CHECK: Duration = Duration::from_secs(5);
/// ...and a whole look at least this often.
const EVERY: Duration = Duration::from_secs(60);
/// From this share the card reads as a `Notice`.
const NOTICE: f32 = 80.0;
/// The critical shares offered, in pick order.
const CRITICAL: [u8; 2] = [80, 90];
/// A reset known this close to the last one is the same window (Codex's
/// times move by a few seconds between counts).
const SAME_WINDOW: u64 = 10 * 60;
/// The texts that tell the time are redone this often.
const RETELL: u64 = 30;

/// "Watch my coding agents".
const ON: ControlKey = ControlKey::new("on");
/// Claude Code asked its quotas.
const ASK: ControlKey = ControlKey::new("ask");
/// "Step in at critical moments".
const STEP_IN: ControlKey = ControlKey::new("step_in");
/// The critical share.
const CRITICAL_AT: ControlKey = ControlKey::new("critical");
const INSTALL: ControlKey = ControlKey::new("install");
const REMOVE: ControlKey = ControlKey::new("remove");
/// Puts back the command an earlier Wibble's line replaced.
const ORIGINAL: ControlKey = ControlKey::new("original");
/// Turns an earlier Wibble's line into the portable one.
const PORTABLE: ControlKey = ControlKey::new("portable");
/// Puts the tap on this Mac, for a line already in place.
const START: ControlKey = ControlKey::new("start");
/// Copies the portable line (and puts the tap on this Mac).
const COPY_LINE: ControlKey = ControlKey::new("copy_line");
/// Copies the user's own command, to put back by hand.
const COPY_BACK: ControlKey = ControlKey::new("copy_back");
/// An account's own name (item = its id).
const LABEL: ControlKey = ControlKey::new("label");
/// Adds a configuration folder found nowhere else.
const ADD_FOLDER: ControlKey = ControlKey::new("add_folder");
/// Forgets a folder added by hand (item = its account's id).
const DROP_FOLDER: ControlKey = ControlKey::new("drop_folder");
/// The longest name of an account.
const LABEL_MOST: usize = 24;
/// A reading of the quotas this old says how old it is.
const AGED: u64 = 5 * 60;
/// The cards: one per Claude Code account (item = its place), and Codex's.
const CLAUDE_CARD: ControlKey = ControlKey::new("claude");
const CODEX_CARD: ControlKey = ControlKey::new("codex");

const CLOCK: ClockKeys = ClockKeys {
    am: "agents.am",
    am_minutes: "agents.am_minutes",
    pm: "agents.pm",
    pm_minutes: "agents.pm_minutes",
};

/// The agents module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AgentsPrefs {
    pub(crate) on: bool,
    /// Claude Code is asked its quotas.
    pub(crate) ask: bool,
    /// Nudges and cheers.
    pub(crate) step_in: bool,
    /// The critical share, one of `CRITICAL`.
    pub(crate) critical: u8,
    /// The accounts of the last look, for the cards offered while the
    /// module is off (it reads nothing then).
    pub(crate) known: Vec<Known>,
}

/// An account as last seen, for the list of cards to add.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Known {
    pub(crate) id: u32,
    /// The name from its folder ("perso"), when it has one.
    pub(crate) label: Option<String>,
}

impl Default for AgentsPrefs {
    fn default() -> Self {
        Self {
            on: false,
            ask: true,
            step_in: true,
            critical: 90,
            known: Vec::new(),
        }
    }
}

impl AgentsPrefs {
    fn critical(&self) -> f32 {
        if CRITICAL.contains(&self.critical) {
            f32::from(self.critical)
        } else {
            90.0
        }
    }
}

/// What a press on the status line block does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Install,
    Remove,
    Migrate(Target),
    Start,
}

/// Which tool an account is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Tool {
    Claude,
    Codex,
}

/// What the creature last made of one quota window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    resets_at: Option<u64>,
    used: f32,
    nudged: bool,
}

pub struct Agents {
    prefs: AgentsPrefs,
    roots: Option<Roots>,
    watcher: Watcher<Snapshot>,
    /// The last look.
    snapshot: Option<Snapshot>,
    /// Per quota window (tool, account id, span): what was last seen of it.
    marks: HashMap<(Tool, u32, Span), Mark>,
    /// The clock (seconds since the epoch) of the last poll, for the texts.
    now: u64,
    /// When the texts were last redone for the time alone.
    told_at: u64,
    /// A look given by hand (the snapshots), applied at start.
    fixture: Option<Snapshot>,
    /// Whether the tap was checked against this version's.
    renewed: bool,
    /// Whether what taps cut short left was swept.
    swept: bool,
    /// The names given to Claude Code's accounts and the folders added,
    /// shared with the brain (`claude_accounts`).
    names: Names,
    /// The watcher follows this Mac's files (not a test's feed): it is
    /// made again when a folder is added.
    live: bool,
    /// `prefs.ask`, as the watcher's thread reads it.
    asking: Arc<AtomicBool>,
    /// The line last copied, to say so under its button.
    copied: Option<ControlKey>,
    /// What the core was last told, to say only what changed.
    /// The cards and the panel they open, as the core last asked.
    shown_cards: (Vec<Card>, Option<Panel>),
    shown_settings: Vec<Section>,
}

impl Agents {
    /// The module; nothing is read before its switch is on.
    pub fn new() -> Self {
        Self::with_watcher(Watcher::new(|| None), None)
    }

    fn with_watcher(watcher: Watcher<Snapshot>, roots: Option<Roots>) -> Self {
        Self {
            prefs: AgentsPrefs::default(),
            roots,
            watcher,
            snapshot: None,
            marks: HashMap::new(),
            now: crate::daytime::now_secs(),
            told_at: 0,
            fixture: None,
            renewed: false,
            swept: false,
            names: Names::default(),
            live: false,
            asking: Arc::default(),
            copied: None,
            shown_cards: (Vec::new(), None),
            shown_settings: Vec::new(),
        }
    }

    /// A module showing a made-up look (two Claude Code windows, Codex's
    /// week, the status line installed), for the window snapshots: it reads
    /// nothing of this Mac and touches no file.
    /// Without `installed`, Claude Code's quotas are not known yet and the
    /// page shows the change the install would make.
    #[doc(hidden)]
    pub fn sample(installed: bool) -> Self {
        Self::sample_at(if installed { "connected" } else { "ready" })
    }

    /// The made-up look of [`Agents::sample`] with its status line `at`:
    /// "ready" (the change the install would make), "connected", "shared"
    /// (a settings file linked to a dotfiles folder: the line to paste),
    /// "shared-connected", "old" (the line an earlier Wibble wrote) or
    /// "old-shared"; for the window snapshots of its page.
    #[doc(hidden)]
    pub fn sample_at(at: &str) -> Self {
        let now = crate::daytime::now_secs();
        let mut agents = Self::new();
        let mut claude = Account {
            id: 0,
            dir: Some(std::path::PathBuf::from("~/.claude")),
            hook: None,
            label: None,
            windows: vec![
                Window {
                    span: Span::FiveHours,
                    used: 84.0,
                    resets_at: Some(now + 100 * 60),
                },
                Window {
                    span: Span::Week,
                    used: 41.0,
                    resets_at: Some(now + 3 * 86_400),
                },
            ],
            limits_at: Some(now - 120),
            today: scan::Usage {
                tokens: 4_120_000,
                count: 312,
            },
            stretch: Some((
                now - 3 * 3600,
                scan::Usage {
                    tokens: 1_480_000,
                    count: 96,
                },
            )),
            last_at: Some(now - 120),
            ..Account::default()
        };
        let codex = Account {
            id: 0,
            dir: None,
            hook: None,
            label: None,
            windows: vec![
                Window {
                    span: Span::FiveHours,
                    used: 6.0,
                    resets_at: Some(now + 4 * 3600),
                },
                Window {
                    span: Span::Week,
                    used: 15.0,
                    resets_at: Some(now + 5 * 86_400),
                },
            ],
            limits_at: Some(now - 40 * 60),
            today: scan::Usage {
                tokens: 230_000,
                count: 2,
            },
            stretch: None,
            last_at: Some(now - 40 * 60),
            ..Account::default()
        };
        let file = std::path::PathBuf::from("~/.claude/settings.json");
        let shared = at
            .contains("shared")
            .then(|| Shared::Link("~/dotfiles/claude/settings.json".into()));
        let back = Back::Command("\"~/.claude/statusline.sh\"".to_string());
        let after = format!(
            "\"command\": {}",
            serde_json::to_string(&statusline::guard("~/.claude/statusline.sh"))
                .unwrap_or_default()
        );
        let hook = match at {
            "connected" | "shared-connected" => Hook::Connected {
                file,
                tap: Tap::Ready,
                back,
                shared,
                ours: true,
            },
            "old" | "old-shared" => Hook::Old {
                file,
                script: "~/Library/Application Support/Wibble/agents/statusline.sh".into(),
                back,
                portable: Some(after),
                shared,
                ours: true,
            },
            _ => {
                claude.windows.clear();
                claude.limits_at = None;
                Hook::Ready {
                    file,
                    before: Some("\"command\": \"~/.claude/statusline.sh\"".to_string()),
                    after,
                    shared,
                }
            }
        };
        claude.hook = Some(hook);
        agents.fixture = Some(Snapshot {
            claude: vec![claude],
            codex: Some(codex),
        });
        agents
    }

    /// The watcher of this Mac's files, for `roots`.
    fn watching(roots: Option<Roots>, asking: Arc<AtomicBool>) -> Watcher<Snapshot> {
        Watcher::new(move || {
            let roots = roots.clone()?;
            let mut scanner = Scanner::new(roots.clone());
            let mut asker = Asker::new(roots, Arc::clone(&asking));
            let mut last: Option<Instant> = None;
            Some(Sampler::spawn("agents", FIRST, move || {
                let now = crate::daytime::now_secs();
                let heard = asker.heard(now);
                let due = last.is_none_or(|at| at.elapsed() >= EVERY) || scanner.changed();
                if !due && !heard {
                    return (None, CHECK);
                }
                last = Some(Instant::now());
                let today = day_start(now, 0).unwrap_or(now - now % 86_400);
                let mut snapshot = scanner.look(now, today);
                asker.tick(&mut snapshot, now);
                (Some(snapshot), CHECK)
            }))
        })
    }

    /// Every account with its tool and its place, Claude Code's first.
    fn accounts(&self) -> Vec<(Tool, usize, &Account)> {
        let Some(snapshot) = &self.snapshot else {
            return Vec::new();
        };
        let claude = snapshot
            .claude
            .iter()
            .enumerate()
            .map(|(i, a)| (Tool::Claude, i, a));
        let codex = snapshot.codex.iter().map(|a| (Tool::Codex, 0, a));
        claude.chain(codex).collect()
    }

    /// The fullest window of an account at `now`, the 5-hour one on a tie.
    fn fullest(account: &Account, now: u64) -> Option<Window> {
        let mut best: Option<Window> = None;
        for window in &account.windows {
            let better = best.is_none_or(|b| window.used_at(now) > b.used_at(now));
            if better {
                best = Some(*window);
            }
        }
        best
    }

    /// The fullest quota of all, in percent, when one is known.
    fn fullest_used(&self) -> Option<f32> {
        if !self.prefs.on {
            return None;
        }
        let now = self.now;
        self.accounts()
            .iter()
            .filter_map(|(_, _, a)| Self::fullest(a, now))
            .map(|w| w.used_at(now))
            .fold(None, |best: Option<f32>, u| {
                Some(best.map_or(u, |b| b.max(u)))
            })
    }

    /// The gestures a new look or the time calls for: a nudge when a quota
    /// passes the critical share (once per window), a cheer when a quota
    /// that was getting full starts afresh. At most one of each.
    fn express(&mut self, host: &mut dyn Host) {
        let now = self.now;
        let critical = self.prefs.critical();
        let mut nudge = false;
        let mut cheer = false;
        let mut seen = Vec::new();
        for (tool, _, account) in self.accounts() {
            for window in &account.windows {
                seen.push(((tool, account.id, window.span), *window));
            }
        }
        for (key, window) in seen {
            let used = window.used_at(now);
            let ahead = window.resets_at.filter(|&at| at > now);
            let mark = self.marks.entry(key).or_insert(Mark {
                resets_at: ahead,
                used,
                nudged: false,
            });
            let moved = match (mark.resets_at, ahead) {
                (Some(was), Some(is)) => is > was + SAME_WINDOW,
                _ => false,
            };
            let passed = mark.resets_at.is_some_and(|at| at <= now)
                || (window.reset_by(now) && mark.used > 0.0);
            if moved || passed {
                // A fresh window: cheer if the last one was getting full.
                cheer |= mark.used >= NOTICE;
                *mark = Mark {
                    resets_at: None,
                    used: 0.0,
                    nudged: false,
                };
            }
            if mark.resets_at.is_none() {
                mark.resets_at = ahead;
            }
            mark.used = used;
            if used >= critical && !mark.nudged {
                mark.nudged = true;
                nudge = true;
            }
        }
        if self.prefs.step_in {
            if nudge {
                host.gesture(Gesture::Nudge);
            } else if cheer {
                host.gesture(Gesture::Delighted);
            }
        }
    }

    /// Tells the core what changed since it last asked.
    fn refresh(&mut self, host: &mut dyn Host) {
        let cards = (self.cards(host.tr()), self.panel(host.tr()));
        if cards != self.shown_cards {
            self.shown_cards = cards;
            host.changed(Part::Cards);
            // The glance reads the same quotas as the cards.
            host.changed(Part::Glance);
        }
        let settings = self.settings(host.tr());
        if settings != self.shown_settings {
            self.shown_settings = settings;
            host.changed(Part::Settings);
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the agents settings were not saved: {why}");
                let text = host.tr().with("agents.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    /// Claude Code's account `id`, as last read.
    fn claude_account(&self, id: u32) -> Option<&Account> {
        self.snapshot.as_ref()?.claude.iter().find(|a| a.id == id)
    }

    /// Whether this Mac notes the quotas of `account`: the portable line in
    /// place in its settings file and the tap there.
    fn recording(account: &Account) -> bool {
        matches!(
            account.hook,
            Some(Hook::Connected {
                tap: Tap::Ready | Tap::Stale,
                ..
            })
        )
    }

    /// Once a run: what taps cut short left is swept, and the tap, a line
    /// in place, written again if an older Wibble wrote it.
    fn renew(&mut self) {
        if !self.swept {
            self.swept = true;
            if let Some(roots) = &self.roots {
                statusline::sweep(&roots.folder());
            }
        }
        let connected = self.snapshot.as_ref().is_some_and(|s| {
            s.claude
                .iter()
                .any(|a| matches!(a.hook, Some(Hook::Connected { .. })))
        });
        if self.renewed || !connected {
            return;
        }
        self.renewed = true;
        if let Some(roots) = &self.roots
            && !roots.moved
            && let Err(why) = statusline::upkeep(&roots.place())
        {
            crate::log::warning!("the status line tap was not renewed: {why}");
        }
    }

    /// Puts a line of the status line block of account `key.item` on the
    /// pasteboard: the portable line (and the tap on this Mac, so it notes
    /// the quotas once the line is in), or the user's own command.
    fn copy(&mut self, key: ControlKey, host: &mut dyn Host) {
        let hook = self.claude_account(key.item).and_then(|a| a.hook.clone());
        let line = key.id == COPY_LINE.id;
        let text = match &hook {
            Some(Hook::Ready { after, .. }) if line => Some(after.clone()),
            Some(Hook::Old { portable, .. }) if line => portable.clone(),
            Some(Hook::Old { back, .. } | Hook::Connected { back, .. }) if !line => back.shown(),
            _ => None,
        };
        let Some(text) = text else {
            return;
        };
        if line
            && let Some(roots) = &self.roots
            && !roots.moved
            && let Err(why) = statusline::write_tap(&roots.place())
        {
            crate::log::warning!("the status line tap was not written: {why}");
            let text = host.tr().with("agents.install_failed", &[("why", &why)]);
            host.problem(Some(text));
        }
        put_on_pasteboard(&text);
        self.copied = Some(key);
        self.look_again(key.item);
    }

    /// The settings file of account `id`.
    fn settings_of(&self, id: u32) -> Option<std::path::PathBuf> {
        let dir = self.claude_account(id)?.dir.clone()?;
        Some(dir.join("settings.json"))
    }

    /// Account `id`'s status line read again at once, after a change.
    fn look_again(&mut self, id: u32) {
        let Some(roots) = &self.roots else {
            return;
        };
        let Some(settings) = self.settings_of(id) else {
            return;
        };
        let hook = statusline::hook(&settings, &roots.place_for(&settings));
        if let Some(snapshot) = &mut self.snapshot
            && let Some(account) = snapshot.claude.iter_mut().find(|a| a.id == id)
        {
            account.hook = Some(hook);
        }
    }

    /// Install, remove, migrate or start the status line of account `id`,
    /// then look at once. Only that account's settings file is touched.
    fn hook(&mut self, change: Change, id: u32, host: &mut dyn Host) {
        let Some(roots) = &self.roots else {
            let text = host.tr().get("agents.no_files").to_string();
            host.problem(Some(text));
            return;
        };
        let Some(settings) = self.settings_of(id) else {
            return;
        };
        let taps = matches!(
            change,
            Change::Install | Change::Start | Change::Migrate(Target::Portable)
        );
        if taps && roots.moved {
            let text = host.tr().get("agents.moved_install").to_string();
            host.problem(Some(text));
            return;
        }
        let place = roots.place_for(&settings);
        let done = match change {
            Change::Install => statusline::connect(&settings, &place),
            Change::Remove => statusline::disconnect(&settings, &place),
            Change::Migrate(target) => statusline::migrate(&settings, &place, target),
            Change::Start => statusline::write_tap(&place),
        };
        match done {
            Ok(()) => {
                host.problem(None);
                self.copied = None;
                self.look_again(id);
                let gone = matches!(change, Change::Remove | Change::Migrate(Target::Original));
                if gone && let Some(snapshot) = &mut self.snapshot {
                    for account in snapshot.claude.iter_mut().filter(|a| a.id == id) {
                        account.windows.clear();
                        account.limits_at = None;
                    }
                    self.marks
                        .retain(|(tool, each, _), _| *tool != Tool::Claude || *each != id);
                }
            }
            Err(why) => {
                crate::log::warning!("the status line was not changed: {why}");
                let key = match change {
                    Change::Install | Change::Start | Change::Migrate(Target::Portable) => {
                        "agents.install_failed"
                    }
                    Change::Remove => "agents.remove_failed",
                    Change::Migrate(Target::Original) => "agents.restore_failed",
                };
                let text = host.tr().with(key, &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    /// The name of Claude Code's account `id` as the user knows it: theirs
    /// when they gave one, else its folder's ("Perso"); `None` for the
    /// main one without a name.
    fn label_of(&self, id: u32, auto: Option<&str>) -> Option<String> {
        if let Some(own) = self.names.labels.get(&id).filter(|l| !l.trim().is_empty()) {
            return Some(own.trim().to_string());
        }
        auto.map(claude_accounts::capitalized)
    }

    /// How many Claude Code accounts there are: the last look's, else the
    /// last ones known.
    fn claude_count(&self) -> usize {
        match &self.snapshot {
            Some(snapshot) => snapshot.claude.len(),
            None => self.prefs.known.len(),
        }
    }

    /// "Claude Code", or "Claude Code · Perso" among several accounts (or
    /// with a name of the user's), and "Claude Code · Default" for the main
    /// one among several, so no card's quotas pass for another's.
    fn claude_title(&self, id: u32, auto: Option<&str>, tr: &Tr) -> String {
        let label = self.label_of(id, auto);
        let named = self.names.labels.contains_key(&id);
        let several = self.claude_count() > 1;
        match label {
            Some(label) if named || several => tr.with("agents.claude_of", &[("label", &label)]),
            None if several => tr.with(
                "agents.claude_of",
                &[("label", tr.get("agents.claude_default"))],
            ),
            _ => tr.get("agents.claude").to_string(),
        }
    }

    /// Writes down the accounts of a new look, for the cards offered while
    /// the module is off; saved only when they changed.
    fn remember_accounts(&mut self, host: &mut dyn Host) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        let known: Vec<Known> = snapshot
            .claude
            .iter()
            .map(|a| Known {
                id: a.id,
                label: a.label.clone(),
            })
            .collect();
        if known != self.prefs.known {
            self.prefs.known = known;
            self.save(host);
        }
    }

    /// Keeps the names and folders where the brain reads them too.
    fn save_names(&self, host: &mut dyn Host) {
        let Some(roots) = &self.roots else {
            return;
        };
        if let Err(why) = claude_accounts::save(&roots.support, &self.names) {
            crate::log::warning!("the accounts' names were not saved: {why}");
            let text = host.tr().with("agents.unsaved", &[("why", &why)]);
            host.problem(Some(text));
        }
    }

    /// The folder the user picks, added to the accounts when Claude Code's
    /// files are there.
    fn add_folder(&mut self, host: &mut dyn Host) {
        let start = self.roots.as_ref().map(|r| r.home.clone());
        let Some(folder) = choose_folder(start.as_deref()) else {
            return;
        };
        let claude = folder.join("projects").is_dir() || folder.join("settings.json").exists();
        if !claude {
            let text = host.tr().with(
                "agents.folder_not_claude",
                &[("folder", &self.shown(&folder))],
            );
            host.problem(Some(text));
            return;
        }
        let known = self
            .roots
            .as_ref()
            .is_some_and(|r| r.claude_dirs().iter().any(|d| same_folder(d, &folder)));
        if known || self.names.folders.iter().any(|d| same_folder(d, &folder)) {
            host.problem(None);
            return;
        }
        self.names.folders.push(folder);
        self.save_names(host);
        self.folders_changed();
    }

    /// Forgets the folder added by hand of account `id`.
    fn drop_folder(&mut self, id: u32, host: &mut dyn Host) {
        let Some(roots) = &self.roots else {
            return;
        };
        let before = self.names.folders.len();
        self.names
            .folders
            .retain(|folder| roots.account_id(folder) != id);
        if self.names.folders.len() == before {
            return;
        }
        self.names.labels.remove(&id);
        self.save_names(host);
        if let Some(snapshot) = &mut self.snapshot {
            snapshot.claude.retain(|a| a.id != id);
        }
        self.folders_changed();
    }

    /// The folders added by hand go to the roots; this Mac's watcher is
    /// made again to read them.
    fn folders_changed(&mut self) {
        let Some(roots) = &mut self.roots else {
            return;
        };
        roots.extra = self.names.folders.clone();
        if self.live {
            self.watcher = Self::watching(Some(roots.clone()), Arc::clone(&self.asking));
        }
    }

    fn tool_name(&self, tool: Tool, account: &Account, tr: &Tr) -> String {
        match tool {
            Tool::Claude => self.claude_title(account.id, account.label.as_deref(), tr),
            Tool::Codex => tr.get("agents.codex").to_string(),
        }
    }

    /// "at 6:40 pm", "tomorrow at 9 am", "in 3 days".
    fn when(&self, at: u64, tr: &Tr) -> String {
        let now = self.now;
        let days = match (day_start(now, 0), day_start(at, 0)) {
            (Some(today), Some(that)) if that >= today => (that - today + 43_200) / 86_400,
            _ => 0,
        };
        let time = clock(at, tr, &CLOCK);
        match days {
            0 => tr.with("agents.at", &[("time", &time)]),
            1 => tr.with("agents.tomorrow_at", &[("time", &time)]),
            n => tr.with("agents.in_days", &[("n", &n.to_string())]),
        }
    }

    /// "this 5-hour window", "the week", in a sentence.
    fn span_of(span: Span, tr: &Tr) -> String {
        match span {
            Span::FiveHours => tr.get("agents.of_five_hours").to_string(),
            Span::Week => tr.get("agents.of_week").to_string(),
            Span::Minutes(m) => window_length(m, "agents.of_hours", "agents.of_days", tr),
        }
    }

    /// "5-hour window", "Week", at the head of a line.
    fn span_name(span: Span, tr: &Tr) -> String {
        match span {
            Span::FiveHours => tr.get("agents.five_hours").to_string(),
            Span::Week => tr.get("agents.week").to_string(),
            Span::Minutes(m) => window_length(m, "agents.hours_window", "agents.days_window", tr),
        }
    }

    /// "5 hours", "Week", as a line's name in the panel.
    fn span_label(span: Span, tr: &Tr) -> String {
        match span {
            Span::FiveHours => tr.get("agents.span_five_hours").to_string(),
            span => Self::span_name(span, tr),
        }
    }

    /// The word inside a card's ring: "5 h", "wk".
    fn span_ring(span: Span, tr: &Tr) -> String {
        match span {
            Span::FiveHours => tr.get("agents.ring_five_hours").to_string(),
            Span::Week => tr.get("agents.ring_week").to_string(),
            Span::Minutes(m) => window_length(m, "agents.ring_hours", "agents.ring_days", tr),
        }
    }

    /// The icon of a tool's cards: a terminal's prompt for Claude Code,
    /// braces for Codex, so the two never look alike.
    fn glyph(tool: Tool) -> Icon {
        match tool {
            Tool::Claude => Icon::Prompt,
            Tool::Codex => Icon::Braces,
        }
    }

    /// The reading's words for a share used.
    fn words(&self, used: f32, tr: &Tr) -> &'static str {
        tr.get(if used >= 100.0 {
            "agents.word_out"
        } else if used >= 90.0f32.max(self.prefs.critical()) {
            "agents.word_almost"
        } else if used >= NOTICE {
            "agents.word_close"
        } else {
            "agents.word_plenty"
        })
    }

    /// The key of an account's card: Claude Code's by its account's id.
    fn card_key(tool: Tool, account: &Account) -> ControlKey {
        match tool {
            Tool::Claude => CLAUDE_CARD.item(account.id),
            Tool::Codex => CODEX_CARD,
        }
    }

    /// One account's card, when it has something to say.
    fn card(&self, tool: Tool, account: &Account, tr: &Tr) -> Option<Card> {
        let now = self.now;
        let key = Self::card_key(tool, account);
        let title = self.tool_name(tool, account, tr);
        if let Some(window) = Self::fullest(account, now) {
            let used = window.used_at(now);
            let detail = match window.resets_at {
                _ if window.reset_by(now) => tr.with(
                    "agents.card_fresh",
                    &[("span", &Self::span_of(window.span, tr))],
                ),
                Some(at) => tr.with(
                    "agents.card_window",
                    &[
                        ("pct", &percent(used, tr)),
                        ("span", &Self::span_of(window.span, tr)),
                        ("when", &self.when(at, tr)),
                    ],
                ),
                None => tr.with(
                    "agents.card_window_plain",
                    &[
                        ("pct", &percent(used, tr)),
                        ("span", &Self::span_of(window.span, tr)),
                    ],
                ),
            };
            // An old reading says so.
            let detail = match account.limits_at {
                Some(at) if now >= at + AGED => tr.with(
                    "agents.card_aged",
                    &[("detail", &detail), ("age", &age(now - at, tr))],
                ),
                _ => detail,
            };
            let urgency = if used >= 100.0 {
                3
            } else if used >= self.prefs.critical() {
                2
            } else {
                0
            };
            // A ring as full as the window, named by its length.
            let art = Art::gauge(Gauge::Ring {
                fill: used / 100.0,
                label: Self::span_ring(window.span, tr),
            })
            .with_icon(Self::glyph(tool));
            return Some(Card {
                art,
                key,
                title,
                reading: self.words(used, tr).to_string(),
                detail: Some(detail),
                tone: if used >= NOTICE {
                    Tone::Notice
                } else {
                    Tone::Calm
                },
                urgency,
                actions: Vec::new(),
            });
        }
        if account.today.count == 0 {
            return None;
        }
        let detail = match tool {
            Tool::Claude => {
                let key = if account.asking == Asking::Soon {
                    "agents.card_asking"
                } else if Self::recording(account) {
                    "agents.card_quotas_soon"
                } else {
                    "agents.card_install"
                };
                tr.get(key).to_string()
            }
            Tool::Codex => count_of(
                account.today.count,
                "agents.sessions",
                "agents.one_session",
                tr,
            ),
        };
        Some(Card {
            art: Art {
                icon: Some(Self::glyph(tool)),
                gauge: None,
            },
            key,
            title,
            reading: tr.with(
                "agents.card_tokens",
                &[("tokens", &tokens(account.today.tokens, tr))],
            ),
            detail: Some(detail),
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        })
    }

    /// Today's use of an account: its tokens and its replies (sessions).
    fn today_fact(tool: Tool, account: &Account, tr: &Tr) -> Fact {
        let today = if account.today.count > 0 {
            let (many, one) = match tool {
                Tool::Claude => ("agents.replies", "agents.one_reply"),
                Tool::Codex => ("agents.sessions", "agents.one_session"),
            };
            tr.with(
                "agents.today_value",
                &[
                    ("tokens", &tokens(account.today.tokens, tr)),
                    ("count", &count_of(account.today.count, many, one, tr)),
                ],
            )
        } else {
            tr.get("agents.today_none").to_string()
        };
        Fact::new(tr.get("agents.today"), today)
    }

    /// An account's windows against their pace, then its use today; the
    /// pace mark's legend on the `first` account only.
    fn pace_blocks(&self, tool: Tool, account: &Account, first: bool, tr: &Tr) -> Vec<Block> {
        let now = self.now;
        let windows: Vec<PaceWindow> = account
            .windows
            .iter()
            .map(|window| {
                let used = window.used_at(now) / 100.0;
                let length = match window.span {
                    Span::FiveHours => 5 * 3600,
                    Span::Week => 7 * 24 * 3600,
                    Span::Minutes(m) => u64::from(m) * 60,
                };
                let mark = window.resets_at.and_then(|at| pace_mark(length, at, now));
                let ahead = mark.is_some_and(|mark| rhythm(used, mark) == Rhythm::Ahead);
                let resets = match window.resets_at {
                    _ if window.reset_by(now) => tr.get("agents.window_fresh").to_string(),
                    Some(at) => tr.with("agents.pace_resets", &[("when", &self.when(at, tr))]),
                    None => String::new(),
                };
                let note = match mark {
                    Some(mark) => {
                        let pace = match rhythm(used, mark) {
                            Rhythm::WellUnder => "agents.pace_well_under",
                            Rhythm::Under => "agents.pace_under",
                            Rhythm::On => "agents.pace_on",
                            Rhythm::Ahead => "agents.pace_ahead",
                        };
                        tr.with(
                            "agents.pace_note",
                            &[("resets", &resets), ("pace", tr.get(pace))],
                        )
                    }
                    None => resets,
                };
                PaceWindow {
                    label: Self::span_label(window.span, tr),
                    figure: percent(used * 100.0, tr),
                    fill: used.clamp(0.0, 1.0),
                    mark,
                    note,
                    ahead,
                }
            })
            .collect();
        let today = Self::today_fact(tool, account, tr);
        let mut blocks = vec![Block::Pace(Pace {
            title: self.tool_name(tool, account, tr),
            legend: (first && windows.iter().any(|w| w.mark.is_some()))
                .then(|| tr.get("agents.pace_legend").to_string()),
            windows,
        })];
        if account.windows.is_empty() {
            let key = match tool {
                Tool::Codex => "agents.say_codex_quotas",
                Tool::Claude if account.asking == Asking::Soon => "agents.card_asking",
                Tool::Claude if Self::recording(account) => "agents.card_quotas_soon",
                Tool::Claude => "agents.panel_install",
            };
            blocks.push(Block::Empty(tr.get(key).to_string()));
        }
        blocks.push(Block::Say(
            tr.with("agents.pace_today", &[("value", &today.value)]),
        ));
        // An old reading says so.
        if let Some(at) = account.limits_at
            && !account.windows.is_empty()
            && now >= at + AGED
        {
            blocks.push(Block::Empty(
                tr.with("agents.pace_aged", &[("age", &age(now - at, tr))]),
            ));
        }
        blocks
    }

    /// A path as shown, under `~` for the home folder.
    fn shown(&self, file: &std::path::Path) -> String {
        let text = file.to_string_lossy().to_string();
        let Some(home) = self.roots.as_ref().map(|r| r.home.clone()) else {
            return text;
        };
        // A link's target comes as the real path, the home's real one too.
        let real = std::fs::canonicalize(&home).unwrap_or_else(|_| home.clone());
        for home in [home, real] {
            let home = home.to_string_lossy();
            if !home.is_empty()
                && let Some(rest) = text.strip_prefix(home.as_ref())
                && (rest.is_empty() || rest.starts_with('/'))
            {
                return format!("~{rest}");
            }
        }
        text
    }

    /// Why a shared file is left to the user.
    fn why_shared(&self, file: &std::path::Path, shared: &Shared, tr: &Tr) -> String {
        let file = self.shown(file);
        match shared {
            Shared::Link(target) => tr.with(
                "agents.shared_link",
                &[("file", &file), ("target", &self.shown(target))],
            ),
            Shared::Git(repo) => tr.with(
                "agents.shared_git",
                &[("file", &file), ("repo", &self.shown(repo))],
            ),
        }
    }

    /// A row of one thing to do: its title, the sentences of `about` under
    /// it, its button.
    fn action(key: ControlKey, title: &str, about: &[String], button: &str) -> Control {
        Control::Action {
            key,
            title: title.to_string(),
            about: (!about.is_empty()).then(|| about.join(" ")),
            button: button.to_string(),
        }
    }

    /// A row whose button copies a line, and "Copied" once it did.
    fn copy_row(
        &self,
        key: ControlKey,
        title: &str,
        about: &[String],
        button: &'static str,
        tr: &Tr,
        controls: &mut Vec<Control>,
    ) {
        controls.push(Self::action(key, title, about, tr.get(button)));
        if self.copied == Some(key) {
            controls.push(Control::Say(tr.get("agents.copied").to_string()));
        }
    }

    /// A row whose button writes, or its words and why this run does not.
    fn write_row(
        &self,
        key: ControlKey,
        title: &str,
        about: Vec<String>,
        button: &'static str,
        tr: &Tr,
        controls: &mut Vec<Control>,
    ) {
        if self.roots.as_ref().is_some_and(|r| r.moved) {
            controls.extend(about.into_iter().map(Control::Say));
            controls.push(Control::Say(tr.get("agents.hook_moved").to_string()));
        } else {
            controls.push(Self::action(key, title, &about, tr.get(button)));
        }
    }

    /// The paths and the JSON, folded: few want to read them. "What
    /// Wibble changes" in a file it writes, "The line to change by hand"
    /// in a shared one.
    fn lines_fold(by_hand: bool, controls: Vec<Control>, tr: &Tr) -> Control {
        Control::Fold {
            title: Some(if by_hand {
                tr.get("agents.by_hand").to_string()
            } else {
                tr.with("agents.changes", &[])
            }),
            controls,
        }
    }

    /// The head of one account among several: its name, to change, with
    /// its folder and whether its quotas come; "Remove this folder" for
    /// one added by hand.
    fn account_controls(&self, account: &Account, tr: &Tr) -> Vec<Control> {
        let folder = account
            .dir
            .as_deref()
            .map(|d| self.shown(d))
            .unwrap_or_default();
        let quotas = match account.limits_at {
            Some(at) => tr.with(
                "agents.account_quotas",
                &[("age", &age(self.now.saturating_sub(at), tr))],
            ),
            None if account.asking == Asking::Soon => tr.get("agents.account_asking").to_string(),
            None => tr.get("agents.account_no_quotas").to_string(),
        };
        let mut controls = vec![Control::Write {
            key: LABEL.item(account.id),
            title: self.claude_title(account.id, account.label.as_deref(), tr),
            hint: account.label.as_deref().map_or_else(
                || tr.get("agents.label_hint").to_string(),
                claude_accounts::capitalized,
            ),
            value: self
                .names
                .labels
                .get(&account.id)
                .cloned()
                .unwrap_or_default(),
            about: Some(tr.with(
                "agents.account_about",
                &[("folder", &folder), ("quotas", &quotas)],
            )),
            lines: 1,
            max: 0,
        }];
        let added = self.roots.as_ref().is_some_and(|roots| {
            self.names
                .folders
                .iter()
                .any(|f| roots.account_id(f) == account.id)
        });
        if added {
            controls.push(Self::action(
                DROP_FOLDER.item(account.id),
                tr.get("agents.drop_folder_title"),
                &[],
                tr.get("agents.drop_folder"),
            ));
        }
        controls
    }

    /// Why Claude Code, asked, gave no quotas; nothing to say otherwise.
    fn not_answered(asking: Asking) -> Option<&'static str> {
        match asking {
            Asking::Off | Asking::Soon | Asking::Answered => None,
            Asking::NoPlan => Some("agents.ask_no_plan"),
            Asking::Older => Some("agents.ask_older"),
            Asking::Missing => Some("agents.ask_missing"),
            Asking::Silent => Some("agents.ask_silent"),
        }
    }

    /// The rows of Claude Code's status line: its state and what to do,
    /// one row each ("Claude Code's quotas" first), then the lines that
    /// change, folded; for a shared file, the line to put there and a
    /// button to copy it. `explain`: the first row says why the quotas
    /// need it; `asked`: Claude Code says its quotas without it.
    fn hook_controls(
        &self,
        hook: &Hook,
        id: u32,
        tr: &Tr,
        explain: bool,
        asked: bool,
    ) -> Vec<Control> {
        let (install, remove_key, original, portable_key, start, copy_line, copy_back) = (
            INSTALL.item(id),
            REMOVE.item(id),
            ORIGINAL.item(id),
            PORTABLE.item(id),
            START.item(id),
            COPY_LINE.item(id),
            COPY_BACK.item(id),
        );
        let quotas = tr.get("agents.quotas_title");
        let without = tr.get("agents.without_title");
        let mut about: Vec<String> = explain
            .then(|| tr.get("agents.say_claude_quotas").to_string())
            .into_iter()
            .collect();
        let mut controls = Vec::new();
        match hook {
            Hook::Ready {
                file,
                before,
                after,
                shared,
            } => {
                let path = self.shown(file);
                let mut lines = Vec::new();
                match shared {
                    None => {
                        self.write_row(install, quotas, about, "agents.install", tr, &mut controls);
                        lines.push(Control::Say(match before {
                            Some(_) => tr.with("agents.hook_change", &[("file", &path)]),
                            None => tr.with("agents.hook_add", &[("file", &path)]),
                        }));
                    }
                    Some(shared) => {
                        about.push(self.why_shared(file, shared, tr));
                        self.copy_row(
                            copy_line,
                            quotas,
                            &about,
                            "agents.copy_line",
                            tr,
                            &mut controls,
                        );
                        let key = if before.is_some() {
                            "agents.paste_change"
                        } else {
                            "agents.paste_add"
                        };
                        lines.push(Control::Say(tr.get(key).to_string()));
                    }
                }
                lines.push(Control::Code(after.clone()));
                if let Some(before) = before {
                    lines.push(Control::Say(tr.get("agents.hook_was").to_string()));
                    lines.push(Control::Code(before.clone()));
                }
                lines.push(Control::Say(if shared.is_some() {
                    tr.get("agents.paste_how").to_string()
                } else {
                    let backup = format!("{path}{}", statusline::BACKUP_SUFFIX);
                    let how = if before.is_some() {
                        "agents.hook_how"
                    } else {
                        "agents.hook_how_empty"
                    };
                    tr.with(how, &[("backup", &backup)])
                }));
                controls.push(Self::lines_fold(shared.is_some(), lines, tr));
            }
            Hook::Connected {
                file,
                tap,
                back,
                shared,
                ..
            } => {
                let path = self.shown(file);
                let state = match tap {
                    Tap::Ready | Tap::Stale => tr.with("agents.hook_on", &[("file", &path)]),
                    Tap::Missing => tr.with("agents.hook_on_elsewhere", &[("file", &path)]),
                    Tap::Foreign => tr.with("agents.tap_foreign", &[("file", &path)]),
                };
                let mut fold = None;
                match shared {
                    None => {
                        let remove_how = tr.get("agents.remove_how").to_string();
                        let remove = tr.get("agents.remove");
                        if *tap == Tap::Missing {
                            self.write_row(
                                start,
                                quotas,
                                vec![state],
                                "agents.start",
                                tr,
                                &mut controls,
                            );
                            controls.push(Self::action(remove_key, without, &[remove_how], remove));
                        } else {
                            controls.push(Self::action(
                                remove_key,
                                quotas,
                                &[state, remove_how],
                                remove,
                            ));
                        }
                    }
                    Some(shared) => {
                        match tap {
                            Tap::Ready | Tap::Stale => controls.push(Self::action(
                                remove_key,
                                quotas,
                                &[state, tr.get("agents.stop_how").to_string()],
                                tr.get("agents.stop"),
                            )),
                            Tap::Missing => self.write_row(
                                start,
                                quotas,
                                vec![state],
                                "agents.start",
                                tr,
                                &mut controls,
                            ),
                            Tap::Foreign => controls.push(Control::Say(state)),
                        }
                        let why = self.why_shared(file, shared, tr);
                        match back.shown() {
                            Some(line) => {
                                self.copy_row(
                                    copy_back,
                                    without,
                                    &[why],
                                    "agents.copy_back",
                                    tr,
                                    &mut controls,
                                );
                                fold = Some(Self::lines_fold(
                                    true,
                                    vec![
                                        Control::Say(tr.get("agents.shared_remove").to_string()),
                                        Control::Code(line),
                                    ],
                                    tr,
                                ));
                            }
                            None => {
                                controls.push(Control::Say(why));
                                controls.push(Control::Say(
                                    tr.get("agents.shared_remove_none").to_string(),
                                ));
                            }
                        }
                    }
                }
                let honest = if asked {
                    "agents.honest_asked"
                } else {
                    "agents.honest"
                };
                controls.push(Control::Say(tr.get(honest).to_string()));
                controls.extend(fold);
            }
            Hook::Old {
                file,
                script,
                back,
                portable,
                shared,
                ..
            } => {
                let path = self.shown(file);
                about.push(tr.with(
                    "agents.old",
                    &[("file", &path), ("script", &self.shown(script))],
                ));
                if let Some(shared) = shared {
                    about.push(self.why_shared(file, shared, tr));
                }
                let Some(portable) = portable else {
                    controls.extend(about.into_iter().map(Control::Say));
                    controls.push(Control::Say(
                        tr.with("agents.old_unknown", &[("file", &path)]),
                    ));
                    return controls;
                };
                match shared {
                    None => self.write_row(
                        portable_key,
                        quotas,
                        about,
                        "agents.portable",
                        tr,
                        &mut controls,
                    ),
                    Some(_) => self.copy_row(
                        copy_line,
                        quotas,
                        &about,
                        "agents.copy_line",
                        tr,
                        &mut controls,
                    ),
                }
                match (shared, back) {
                    (None, _) => controls.push(Self::action(
                        original,
                        without,
                        &[],
                        tr.get("agents.original"),
                    )),
                    (Some(_), Back::Command(_)) => self.copy_row(
                        copy_back,
                        without,
                        &[],
                        "agents.copy_back",
                        tr,
                        &mut controls,
                    ),
                    (Some(_), _) => {}
                }
                let mut lines = vec![
                    Control::Say(tr.get("agents.old_portable").to_string()),
                    Control::Code(portable.clone()),
                ];
                match back.shown() {
                    Some(line) => {
                        lines.push(Control::Say(tr.get("agents.old_back").to_string()));
                        lines.push(Control::Code(line));
                    }
                    None => lines.push(Control::Say(tr.get("agents.old_back_none").to_string())),
                }
                controls.push(Self::lines_fold(shared.is_some(), lines, tr));
            }
            Hook::Blocked { file, why } => {
                controls.extend(about.into_iter().map(Control::Say));
                controls.push(Control::Say(tr.with(
                    "agents.hook_blocked",
                    &[("file", &self.shown(file)), ("why", why)],
                )));
            }
        }
        controls
    }
}

/// Puts `text` on the general pasteboard; in tests, in a list of their own.
fn put_on_pasteboard(text: &str) {
    #[cfg(test)]
    COPIED.with(|copied| copied.borrow_mut().push(text.to_string()));
    #[cfg(not(test))]
    objc2::rc::autoreleasepool(|_| {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        use objc2_foundation::NSString;
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        // SAFETY: a constant AppKit defines for the whole process.
        let kind = unsafe { NSPasteboardTypeString };
        board.setString_forType(&NSString::from_str(text), kind);
    });
}

#[cfg(test)]
thread_local! {
    /// What the tests copied.
    static COPIED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The last line a test copied.
#[cfg(test)]
fn last_copied() -> Option<String> {
    COPIED.with(|copied| copied.borrow().last().cloned())
}

/// "just now", "40 min ago", "3 h ago", "2 days ago".
fn age(seconds: u64, tr: &Tr) -> String {
    let minutes = seconds / 60;
    if minutes < 2 {
        tr.get("agents.age_now").to_string()
    } else if minutes < 60 {
        tr.with("agents.age_minutes", &[("n", &minutes.to_string())])
    } else if minutes < 48 * 60 {
        tr.with("agents.age_hours", &[("n", &(minutes / 60).to_string())])
    } else {
        tr.with("agents.age_days", &[("n", &(minutes / 1440).to_string())])
    }
}

impl Default for Agents {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether two paths name the same folder (a link, a trailing slash).
fn same_folder(a: &std::path::Path, b: &std::path::Path) -> bool {
    let real = |p: &std::path::Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    real(a) == real(b)
}

/// A folder the user picks in macOS's panel, starting at `start`, hidden
/// folders shown (Claude Code's begin with a dot); in tests, the one a
/// test gave.
fn choose_folder(start: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    #[cfg(test)]
    {
        let _ = start;
        CHOSEN.with(|chosen| chosen.borrow_mut().take())
    }
    #[cfg(not(test))]
    {
        use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};
        use objc2_foundation::{NSString, NSURL};
        let mtm = objc2::MainThreadMarker::new()?;
        let panel = NSOpenPanel::openPanel(mtm);
        panel.setCanChooseDirectories(true);
        panel.setCanChooseFiles(false);
        panel.setAllowsMultipleSelection(false);
        panel.setShowsHiddenFiles(true);
        if let Some(start) = start {
            let url = NSURL::fileURLWithPath(&NSString::from_str(&start.to_string_lossy()));
            panel.setDirectoryURL(Some(&url));
        }
        if panel.runModal() != NSModalResponseOK {
            return None;
        }
        let url = panel.URLs().firstObject()?;
        Some(std::path::PathBuf::from(url.path()?.to_string()))
    }
}

#[cfg(test)]
thread_local! {
    /// The folder the next panel answers with, in tests.
    pub(super) static CHOSEN: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// "62%", "62 %".
fn percent(used: f32, tr: &Tr) -> String {
    let n = used.clamp(0.0, 999.0).round() as u32;
    tr.with("agents.percent", &[("n", &n.to_string())])
}

/// "980", "340k", "4.1M" ("340 k", "4,1 M" in French).
fn tokens(n: u64, tr: &Tr) -> String {
    let comma = tr.lang() == Lang::Fr;
    let short = |value: f64| {
        let text = if value >= 100.0 {
            format!("{value:.0}")
        } else {
            format!("{value:.1}")
        };
        let text = text.strip_suffix(".0").unwrap_or(&text).to_string();
        if comma { text.replace('.', ",") } else { text }
    };
    if n < 1_000 {
        n.to_string()
    } else if n < 1_000_000 {
        tr.with("agents.thousands", &[("n", &short(n as f64 / 1e3))])
    } else if n < 1_000_000_000 {
        tr.with("agents.millions", &[("n", &short(n as f64 / 1e6))])
    } else {
        tr.with("agents.billions", &[("n", &short(n as f64 / 1e9))])
    }
}

/// "312 replies", "one reply".
fn count_of(n: u32, many: &'static str, one: &'static str, tr: &Tr) -> String {
    if n == 1 {
        tr.get(one).to_string()
    } else {
        tr.with(many, &[("n", &n.to_string())])
    }
}

/// A window of another length, in hours or days.
fn window_length(minutes: u32, hours: &'static str, days: &'static str, tr: &Tr) -> String {
    if minutes >= 2 * 24 * 60 && minutes.is_multiple_of(24 * 60) {
        tr.with(days, &[("n", &(minutes / (24 * 60)).to_string())])
    } else {
        let h = (minutes as f32 / 60.0).round().max(1.0) as u32;
        tr.with(hours, &[("n", &h.to_string())])
    }
}

/// Where an even use of a window `length` seconds long, resetting at
/// `resets_at`, would be at `now`: how much of it went by, 0 to 1;
/// `None` once it reset or before it started. Pure.
pub(crate) fn pace_mark(length: u64, resets_at: u64, now: u64) -> Option<f32> {
    if length == 0 || resets_at <= now {
        return None;
    }
    let left = resets_at - now;
    if left > length {
        return None;
    }
    Some(((length - left) as f64 / length as f64) as f32)
}

/// How a window's use stands to its pace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rhythm {
    WellUnder,
    Under,
    On,
    Ahead,
}

/// How `used` (0 to 1) stands to `mark`, where an even use would be.
/// Pure.
pub(crate) fn rhythm(used: f32, mark: f32) -> Rhythm {
    let gap = used - mark;
    if gap > 0.03 {
        Rhythm::Ahead
    } else if gap >= -0.03 {
        Rhythm::On
    } else if gap >= -0.25 {
        Rhythm::Under
    } else {
        Rhythm::WellUnder
    }
}

/// The width its opened card opens at: a bar per window, its pace mark.
const PANEL_WIDTH: f64 = 380.0;

impl Module for Agents {
    fn id(&self) -> &'static str {
        "agents"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("agents.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<AgentsPrefs>();
        self.prefs = prefs;
        self.asking.store(self.prefs.ask, Ordering::SeqCst);
        if let Some(why) = why {
            let text = host.tr().with("agents.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        if self.roots.is_none() {
            self.roots = Roots::of_this_mac();
            if let Some(roots) = &mut self.roots {
                self.names = claude_accounts::load(&roots.support);
                roots.extra = self.names.folders.clone();
            }
            if self.roots.is_some() {
                self.watcher = Self::watching(self.roots.clone(), Arc::clone(&self.asking));
                self.live = true;
            }
        } else if let Some(roots) = &mut self.roots {
            self.names = claude_accounts::load(&roots.support);
            roots.extra = self.names.folders.clone();
        }
        if let Some(fixture) = self.fixture.take() {
            self.snapshot = Some(fixture);
        }
        self.now = crate::daytime::now_secs();
        self.shown_cards = (self.cards(host.tr()), self.panel(host.tr()));
        self.shown_settings = self.settings(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        let readings = self.watcher.readings(self.prefs.on);
        if !self.prefs.on {
            return;
        }
        self.now = crate::daytime::now_secs();
        let fresh = !readings.is_empty();
        if let Some(reading) = readings.into_iter().last() {
            self.snapshot = Some(reading.value);
            self.renew();
            self.remember_accounts(host);
        }
        // A reset passing needs no new look; the texts follow the clock.
        let now = self.now;
        let passed = self
            .marks
            .values()
            .any(|m| m.resets_at.is_some_and(|at| at <= now));
        let retell = self.now >= self.told_at + RETELL;
        if !(fresh || passed || retell) {
            return;
        }
        self.told_at = self.now;
        self.express(host);
        self.refresh(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                self.prefs.on = on;
                if !on {
                    self.snapshot = None;
                    self.marks.clear();
                }
                self.save(host);
            }
            (ASK, Value::Set(on)) => {
                self.prefs.ask = on;
                self.asking.store(on, Ordering::SeqCst);
                if let Some(snapshot) = &mut self.snapshot {
                    for account in &mut snapshot.claude {
                        account.asking = if on { Asking::Soon } else { Asking::Off };
                    }
                }
                self.save(host);
            }
            (STEP_IN, Value::Set(on)) => {
                self.prefs.step_in = on;
                self.save(host);
            }
            (CRITICAL_AT, Value::Pick(i)) => {
                let Some(&share) = CRITICAL.get(i) else {
                    return;
                };
                self.prefs.critical = share;
                self.save(host);
            }
            (key, Value::Press) if self.prefs.on && key.id == INSTALL.id => {
                self.hook(Change::Install, key.item, host)
            }
            (key, Value::Press) if self.prefs.on && key.id == REMOVE.id => {
                self.hook(Change::Remove, key.item, host)
            }
            (key, Value::Press) if self.prefs.on && key.id == ORIGINAL.id => {
                self.hook(Change::Migrate(Target::Original), key.item, host)
            }
            (key, Value::Press) if self.prefs.on && key.id == PORTABLE.id => {
                self.hook(Change::Migrate(Target::Portable), key.item, host)
            }
            (key, Value::Press) if self.prefs.on && key.id == START.id => {
                self.hook(Change::Start, key.item, host)
            }
            (key, Value::Press)
                if self.prefs.on && (key.id == COPY_LINE.id || key.id == COPY_BACK.id) =>
            {
                self.copy(key, host)
            }
            (key, Value::Text(text)) if key.id == LABEL.id => {
                let text: String = text.trim().chars().take(LABEL_MOST).collect();
                if text.is_empty() {
                    self.names.labels.remove(&key.item);
                } else {
                    self.names.labels.insert(key.item, text);
                }
                self.save_names(host);
            }
            (ADD_FOLDER, Value::Press) if self.prefs.on => self.add_folder(host),
            (key, Value::Press) if self.prefs.on && key.id == DROP_FOLDER.id => {
                self.drop_folder(key.item, host)
            }
            _ => return,
        }
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("agents.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.get("agents.on_about").to_string()),
        }];
        if self.prefs.on {
            match &self.snapshot {
                None => controls.push(Control::Say(tr.get("agents.looking").to_string())),
                Some(snapshot) => {
                    if snapshot.claude.is_empty() {
                        controls.push(Control::Say(
                            tr.with("agents.not_here", &[("tool", tr.get("agents.claude"))]),
                        ));
                    }
                    if !snapshot.claude.is_empty() {
                        controls.push(Control::Switch {
                            key: ASK,
                            title: tr.get("agents.ask").to_string(),
                            on: self.prefs.ask,
                            about: Some(tr.with("agents.ask_about", &[])),
                        });
                    }
                    let quotas_known = snapshot.claude.iter().any(|a| !a.windows.is_empty());
                    let several = snapshot.claude.len() > 1;
                    let mut explained = false;
                    for account in &snapshot.claude {
                        if several {
                            controls.extend(self.account_controls(account, tr));
                        }
                        if let Some(key) = Self::not_answered(account.asking) {
                            controls.push(Control::Say(tr.with(key, &[])));
                        }
                        // Claude Code says its quotas: no line is needed.
                        let hook = account.hook.as_ref().filter(|hook| {
                            !(matches!(account.asking, Asking::Soon | Asking::Answered)
                                && matches!(hook, Hook::Ready { .. } | Hook::Blocked { .. }))
                        });
                        if let Some(hook) = hook {
                            let explain = !explained
                                && !quotas_known
                                && !matches!(hook, Hook::Connected { .. });
                            explained |= explain;
                            let asked = account.asking == Asking::Answered;
                            controls
                                .extend(self.hook_controls(hook, account.id, tr, explain, asked));
                        }
                    }
                    if !snapshot.claude.is_empty() {
                        controls.push(Self::action(
                            ADD_FOLDER,
                            tr.get("agents.add_folder_title"),
                            &[tr.get("agents.add_folder_about").to_string()],
                            tr.get("agents.add_folder"),
                        ));
                    }
                    if snapshot.codex.is_none() {
                        controls.push(Control::Say(
                            tr.with("agents.not_here", &[("tool", tr.get("agents.codex"))]),
                        ));
                    }
                }
            }
            controls.push(Control::Switch {
                key: STEP_IN,
                title: tr.get("agents.step_in").to_string(),
                on: self.prefs.step_in,
                about: Some(tr.with("agents.step_in_about", &[])),
            });
            controls.push(Control::Pick {
                key: CRITICAL_AT,
                title: tr.get("agents.critical").to_string(),
                options: CRITICAL
                    .iter()
                    .map(|&share| percent(f32::from(share), tr))
                    .collect(),
                chosen: CRITICAL.iter().position(|&s| s == self.prefs.critical),
                about: Some(tr.with("agents.critical_about", &[])),
                style: PickStyle::Segments,
            });
        }
        // The page names Claude Code and Codex: it says whose they are not.
        controls.push(Control::Say(tr.get("agents.not_affiliated").to_string()));
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Prompt,
            shelf: Shelf::Apps,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        let mut sections = vec![
            Section::new(Page::Services, tr.get("agents.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ];
        if self.prefs.on && self.prefs.ask {
            sections.push(Section::new(
                Page::Outgoing,
                tr.get("agents.title"),
                vec![Control::Say(tr.with("agents.sent", &[]))],
            ));
        }
        sections
    }

    /// Each account's 5-hour and weekly windows as they stand now, and
    /// when it last replied.
    fn readings(&self) -> Vec<Reading> {
        if !self.prefs.on {
            return Vec::new();
        }
        let now = self.now;
        let mut readings = Vec::new();
        for (tool, index, account) in self.accounts() {
            let tool = match tool {
                Tool::Claude => watch::Tool::Claude,
                Tool::Codex => watch::Tool::Codex,
            };
            let place = u8::try_from(index).unwrap_or(u8::MAX);
            for window in &account.windows {
                let span = match window.span {
                    Span::FiveHours => watch::Span::FiveHours,
                    Span::Week => watch::Span::Week,
                    Span::Minutes(_) => continue,
                };
                readings.push(Reading::Quota {
                    tool,
                    account: place,
                    span,
                    used: window.used_at(now),
                    resets_at: window.resets_at,
                });
            }
            readings.push(Reading::Agent {
                tool,
                account: place,
                last_at: account.last_at,
            });
        }
        readings
    }

    /// The fullest quota over the creature's head: worth a look from 80%,
    /// soon once it passes the critical share.
    fn glance(&self, tr: &Tr) -> Option<Glance> {
        let used = self.fullest_used()?;
        let priority = if used >= self.prefs.critical() {
            Priority::Soon
        } else if used >= 80.0 {
            Priority::Notice
        } else {
            Priority::Ambient
        };
        let figure = percent(used, tr);
        // Among several accounts, the words name the one that fills up.
        let now = self.now;
        let accounts = self.accounts();
        let fullest = accounts
            .iter()
            .filter(|(_, _, a)| Self::fullest(a, now).is_some_and(|w| w.used_at(now) >= used))
            .map(|(tool, _, account)| self.tool_name(*tool, account, tr))
            .next();
        let words = match fullest {
            Some(name) if accounts.len() > 1 => {
                tr.with("agents.glance_of", &[("tool", &name), ("pct", &figure)])
            }
            _ => tr.with("agents.glance", &[("pct", &figure)]),
        };
        Some(Glance {
            key: ControlKey::new("quota"),
            icon: Icon::Ci,
            words,
            figure,
            priority,
            fresh: false,
            stage: 0,
        })
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on {
            return None;
        }
        let blocks: Vec<Block> = self
            .accounts()
            .into_iter()
            .enumerate()
            .flat_map(|(i, (tool, _, account))| self.pace_blocks(tool, account, i == 0, tr))
            .collect();
        // Each account's card opens on that account alone, named in the
        // header: its gauges say nothing more of whose they are.
        let per_card = self
            .accounts()
            .into_iter()
            .map(|(tool, _, account)| {
                let mut blocks = self.pace_blocks(tool, account, true, tr);
                if let Some(Block::Pace(pace)) = blocks.first_mut() {
                    pace.title.clear();
                }
                let panel = Panel {
                    size: crate::module::SheetSize::wide(PANEL_WIDTH),
                    title: self.tool_name(tool, account, tr),
                    blocks,
                    per_card: Vec::new(),
                };
                (Self::card_key(tool, account), panel)
            })
            .collect();
        (!blocks.is_empty()).then(|| Panel {
            size: crate::module::SheetSize::wide(PANEL_WIDTH),
            title: tr.get("agents.title").to_string(),
            blocks,
            per_card,
        })
    }

    /// One card per Claude Code account last known (from its last look,
    /// or the accounts written down while it is off: nothing is read for
    /// this), the one card of an earlier Wibble when none is, and Codex's.
    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        let known: Vec<Known> = match &self.snapshot {
            Some(snapshot) => snapshot
                .claude
                .iter()
                .map(|a| Known {
                    id: a.id,
                    label: a.label.clone(),
                })
                .collect(),
            None => self.prefs.known.clone(),
        };
        let claude: Vec<Known> = if known.is_empty() {
            vec![Known { id: 0, label: None }]
        } else {
            known
        };
        let mut cards: Vec<crate::module::CardInfo> = claude
            .iter()
            .map(|account| crate::module::CardInfo {
                key: CLAUDE_CARD.item(account.id),
                title: self.claude_title(account.id, account.label.as_deref(), tr),
                about: tr.get("agents.card_about.claude").to_string(),
                size: crate::module::pocket::Size::ONE,
            })
            .collect();
        cards.push(crate::module::CardInfo {
            key: CODEX_CARD,
            title: tr.get("agents.codex").to_string(),
            about: tr.get("agents.card_about.codex").to_string(),
            size: crate::module::pocket::Size::ONE,
        });
        cards
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        self.accounts()
            .into_iter()
            .filter_map(|(tool, _, account)| self.card(tool, account, tr))
            .collect()
    }

    /// A card placed big: a gauge for each of the account's windows (5
    /// hours, the week, the week of the biggest model when Claude Code
    /// says it), how full and when it starts afresh, then today's use.
    fn card_more(&self, key: ControlKey, tr: &Tr) -> Vec<Block> {
        if !self.prefs.on {
            return Vec::new();
        }
        let now = self.now;
        let Some((tool, account)) = self
            .accounts()
            .into_iter()
            .find(|(tool, _, account)| key == Self::card_key(*tool, account))
            .map(|(tool, _, account)| (tool, account))
        else {
            return Vec::new();
        };
        let meters: Vec<Meter> = account
            .windows
            .iter()
            .map(|window| {
                let used = window.used_at(now);
                let figure = match window.resets_at {
                    _ if window.reset_by(now) => tr.get("agents.window_fresh").to_string(),
                    Some(at) => tr.with("agents.more_resets", &[("when", &self.when(at, tr))]),
                    None => String::new(),
                };
                Meter {
                    label: Self::span_label(window.span, tr),
                    words: percent(used, tr),
                    figure,
                    fill: (used / 100.0).clamp(0.0, 1.0),
                    steps: 0,
                    tint: if used >= 80.0 {
                        Tint::Loop
                    } else {
                        Tint::Plain
                    },
                    icon: None,
                }
            })
            .collect();
        let mut blocks = Vec::new();
        if !meters.is_empty() {
            blocks.push(Block::Meters(meters));
        }
        blocks.push(Block::Facts(vec![Self::today_fact(tool, account, tr)]));
        blocks
    }
}
