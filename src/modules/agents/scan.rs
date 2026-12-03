//! Where the coding agents keep their files on this Mac, and the reading
//! of them, on the watcher's thread: Claude Code's transcripts (usage
//! today and in the current 5-hour window, a request refused for a quota),
//! the quotas Wibble's status line tap wrote down, Codex's rollouts
//! (its quotas and today's tokens) and where the status line install
//! stands.
//!
//! Cheap by design: only the files touched since this morning (or the
//! last ten hours) are opened, each read from where the last look stopped,
//! at most the last few megabytes of it; a Codex rollout is only read from
//! its end. Nothing is ever written here.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::ask::{self, Asking};
use super::lines::{self, ClaudeLine, Span, Tail, Window};
use super::quotas::{self, Floor, Tapped};
use super::statusline::{self, Hook};
use crate::modules::claude_accounts;

/// At most this much of a transcript is read the first time.
const FIRST_READ: u64 = 8 << 20;
/// At most this much of a rollout's end is searched for its last count.
const ROLLOUT_TAIL: [u64; 3] = [256 << 10, 2 << 20, 8 << 20];
/// How far back replies are kept: the 5-hour window can start up to five
/// hours ago, and today since midnight.
const LOOK_BACK: u64 = 10 * 3600;

/// The folders to read, named once: the home folder (overridden in tests)
/// and Wibble's own folder.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Roots {
    pub(crate) home: PathBuf,
    /// Wibble's support folder; the quotas go in its `agents` folder.
    pub(crate) support: PathBuf,
    /// `WIBBLE_SUPPORT_DIR` moved it: a run of its own, which does not
    /// install the status line (another run would see a line pointing to a
    /// folder that may go).
    pub(crate) moved: bool,
    /// `CLAUDE_CONFIG_DIR`, when Wibble was started with it.
    pub(crate) claude_env: Option<PathBuf>,
    /// `CODEX_HOME`, likewise.
    pub(crate) codex_env: Option<PathBuf>,
    /// Configuration folders the user added by hand, found nowhere else.
    pub(crate) extra: Vec<PathBuf>,
}

impl Roots {
    /// This Mac's, outside a safe boot (which touches nothing outside
    /// Wibble's folder) and never in unit tests.
    pub(crate) fn of_this_mac() -> Option<Roots> {
        if cfg!(test) || !crate::modules::sensing::may_watch() {
            return None;
        }
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        let support = crate::paths::support_dir()?;
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        Some(Roots {
            home,
            support,
            moved: crate::paths::support_moved(),
            claude_env: var("CLAUDE_CONFIG_DIR"),
            codex_env: var("CODEX_HOME"),
            extra: Vec::new(),
        })
    }

    /// Wibble's folder for this module.
    pub(crate) fn folder(&self) -> PathBuf {
        self.support.join("agents")
    }

    /// Claude Code's configuration folders ([`claude_accounts::dirs`]).
    pub(crate) fn claude_dirs(&self) -> Vec<PathBuf> {
        claude_accounts::dirs(&self.home, self.claude_env.as_deref(), &self.extra)
    }

    /// The settings file the status line goes in: the first folder's.
    pub(crate) fn settings_file(&self) -> Option<PathBuf> {
        self.claude_dirs().first().map(|d| d.join("settings.json"))
    }

    /// Where this copy keeps its files: its folder, the tap under the home
    /// folder, and the other accounts' settings files (the first
    /// account's place).
    pub(crate) fn place(&self) -> statusline::Place {
        match self.settings_file() {
            Some(settings) => self.place_for(&settings),
            None => statusline::Place {
                folder: self.folder(),
                tap: self.home.join(statusline::TAP),
                others: Vec::new(),
            },
        }
    }

    /// The place for the account whose settings file is `settings`: every
    /// other account's settings file among `others`.
    pub(crate) fn place_for(&self, settings: &Path) -> statusline::Place {
        let others = self
            .claude_dirs()
            .iter()
            .map(|d| d.join("settings.json"))
            .filter(|other| other != settings)
            .collect();
        statusline::Place {
            folder: self.folder(),
            tap: self.home.join(statusline::TAP),
            others,
        }
    }

    /// An account's id ([`claude_accounts::id_of`]).
    pub(crate) fn account_id(&self, dir: &Path) -> u32 {
        claude_accounts::id_of(&self.home, dir)
    }

    pub(crate) fn codex_dir(&self) -> PathBuf {
        self.codex_env
            .clone()
            .unwrap_or_else(|| self.home.join(".codex"))
    }
}

/// A folder's account name: "perso" for `~/.claude-perso`, none for `~/.claude`.
pub(crate) fn label_of(dir: &Path) -> Option<String> {
    claude_accounts::folder_label(dir)
}

/// What was used, over a stretch of time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Usage {
    pub(crate) tokens: u64,
    /// Replies (Claude Code) or sessions (Codex).
    pub(crate) count: u32,
}

/// One account of one tool, as last read.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Account {
    /// Stable per configuration folder ([`Roots::account_id`]); 0 for
    /// Codex.
    pub(crate) id: u32,
    /// The same, never 0 for want of a main account: the name of what is
    /// kept about it.
    pub(crate) key: u32,
    /// Its configuration folder (Claude Code's).
    pub(crate) dir: Option<PathBuf>,
    /// Where its status line stands (Claude Code's).
    pub(crate) hook: Option<Hook>,
    pub(crate) label: Option<String>,
    /// Its quotas, fullest first per span, as last reported (a window
    /// past its reset is still listed: the module reads it as fresh).
    pub(crate) windows: Vec<Window>,
    /// When the quotas were reported.
    pub(crate) limits_at: Option<u64>,
    pub(crate) today: Usage,
    /// The current 5-hour stretch of work, from the replies: since when, and its use.
    pub(crate) stretch: Option<(u64, Usage)>,
    /// The last reply.
    pub(crate) last_at: Option<u64>,
    /// The last reply of its transcripts, counted under another account
    /// when both share them.
    pub(crate) active_at: Option<u64>,
    /// Where asking Claude Code its quotas stands.
    pub(crate) asking: Asking,
}

/// Everything read in one look.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Snapshot {
    /// Claude Code's accounts; empty when it is not on this Mac.
    pub(crate) claude: Vec<Account>,
    /// Codex, when it is on this Mac.
    pub(crate) codex: Option<Account>,
}

/// A reply kept for today's and the window's sums.
#[derive(Clone, Copy, Debug)]
struct Reply {
    at: u64,
    tokens: u64,
    account: usize,
}

/// The reading's memory between looks: how far each file was read, the
/// replies of the last hours, and the files' sizes to see what changed.
pub(crate) struct Scanner {
    roots: Roots,
    tails: HashMap<PathBuf, Tail>,
    replies: HashMap<String, Reply>,
    /// The last refusal for a quota, per account.
    limited: HashMap<usize, (Span, u64, u64)>,
    /// What each account's tap wrote, the sessions apart.
    tapped: HashMap<u32, Tapped>,
    /// What the tap said when each account last answered.
    floors: HashMap<u32, Floor>,
    /// Codex rollouts of today: their size and their last total.
    rollouts: HashMap<PathBuf, (u64, Option<u64>)>,
    /// The size and time of the files that say something changed.
    stamps: Vec<(PathBuf, Option<(u64, SystemTime)>)>,
}

fn stamp(path: &Path) -> Option<(u64, SystemTime)> {
    let meta = fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()?))
}

fn modified_secs(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

impl Scanner {
    pub(crate) fn new(roots: Roots) -> Scanner {
        Scanner {
            roots,
            tails: HashMap::new(),
            replies: HashMap::new(),
            limited: HashMap::new(),
            tapped: HashMap::new(),
            floors: HashMap::new(),
            rollouts: HashMap::new(),
            stamps: Vec::new(),
        }
    }

    /// Whether a file worth a new look changed since the last one: the
    /// quotas written down, the settings file, the newest rollout. A few
    /// `stat` calls.
    pub(crate) fn changed(&self) -> bool {
        self.stamps.iter().any(|(path, was)| stamp(path) != *was)
    }

    /// One look at everything, `now` in seconds since the epoch, `today`
    /// the local midnight that began today.
    pub(crate) fn look(&mut self, now: u64, today: u64) -> Snapshot {
        let since = today.min(now.saturating_sub(LOOK_BACK));
        let mut stamps = Vec::new();
        let folder = self.roots.folder();
        let dirs = self.roots.claude_dirs();
        let mut claude = Vec::new();
        let mut read_projects: HashMap<PathBuf, usize> = HashMap::new();
        let mut counted_under = Vec::new();
        for (index, dir) in dirs.iter().enumerate() {
            let projects = dir.join("projects");
            let mut under = index;
            if let Ok(real) = fs::canonicalize(&projects) {
                match read_projects.get(&real) {
                    Some(&first) => under = first,
                    None => {
                        read_projects.insert(real, index);
                        self.read_transcripts(&projects, index, since);
                    }
                }
            }
            counted_under.push(under);
            let settings = dir.join("settings.json");
            let place = self.roots.place_for(&settings);
            stamps.push((settings.clone(), stamp(&settings)));
            let mut account = Account {
                id: self.roots.account_id(dir),
                key: self.roots.account_id(dir),
                dir: Some(dir.clone()),
                hook: Some(statusline::hook(&settings, &place)),
                label: label_of(dir),
                ..Account::default()
            };
            let name = dir.file_name().map(|n| n.to_string_lossy().to_string());
            let mut tap = None;
            if let Some(name) = name {
                let record = folder.join(format!("claude-{name}.json"));
                stamps.push((record.clone(), stamp(&record)));
                tap = fs::read_to_string(&record)
                    .ok()
                    .and_then(|text| lines::claude_limits(&text));
            }
            let answer = ask::file(&folder, account.key);
            stamps.push((answer.clone(), stamp(&answer)));
            let asked = fs::read_to_string(&answer)
                .ok()
                .and_then(|text| lines::claude_limits(&text))
                .and_then(|(windows, at)| Some((windows, at?)));
            let tapped = self.tapped.entry(account.key).or_default();
            match tap {
                Some((windows, at)) => tapped.take(&windows, at.unwrap_or(now), now),
                None => *tapped = Tapped::default(),
            }
            let floor = self.floors.entry(account.key).or_default();
            (account.windows, account.limits_at) = quotas::settle(tapped, asked, floor);
            claude.push(account);
        }
        self.replies.retain(|_, r| r.at >= since);
        self.sum(&mut claude, now, today);
        for (index, under) in counted_under.into_iter().enumerate() {
            claude[index].active_at = claude[under].last_at;
        }
        for (index, account) in claude.iter_mut().enumerate() {
            let Some(&(span, resets_at, at)) = self.limited.get(&index) else {
                continue;
            };
            if resets_at <= now || account.limits_at.is_some_and(|l| l > at) {
                continue;
            }
            match account.windows.iter_mut().find(|w| w.span == span) {
                Some(window) => {
                    window.used = 100.0;
                    window.resets_at = Some(resets_at);
                }
                None => account.windows.push(Window {
                    span,
                    used: 100.0,
                    resets_at: Some(resets_at),
                }),
            }
            account.windows.sort_by_key(|w| w.span);
            account.limits_at = Some(at);
        }
        // Without `~/.claude`, the first account takes its id: a card
        // placed for the one account an earlier Wibble knew keeps it.
        if !claude.iter().any(|a| a.id == 0)
            && let Some(first) = claude.first_mut()
        {
            first.id = 0;
        }
        if !claude.is_empty() {
            let tap = self.roots.home.join(statusline::TAP);
            stamps.push((tap.clone(), stamp(&tap)));
        }
        let codex = self.read_codex(today, &mut stamps);
        self.stamps = stamps;
        Snapshot { claude, codex }
    }

    /// Reads what the transcripts under `projects` added: the sessions
    /// touched since `since`, and the agents those sessions started.
    fn read_transcripts(&mut self, projects: &Path, account: usize, since: u64) {
        let mut files = Vec::new();
        let Ok(entries) = fs::read_dir(projects) else {
            return;
        };
        for project in entries.flatten() {
            let Ok(sessions) = fs::read_dir(project.path()) else {
                continue;
            };
            for entry in sessions.flatten() {
                let path = entry.path();
                if path.extension().is_none_or(|e| e != "jsonl") {
                    continue;
                }
                let Ok(meta) = entry.metadata() else { continue };
                if !meta.is_file() || modified_secs(&meta) < since {
                    continue;
                }
                // A session busy lately: its agents' transcripts too.
                let agents = path.with_extension("").join("subagents");
                if let Ok(agents) = fs::read_dir(agents) {
                    for agent in agents.flatten() {
                        let agent_path = agent.path();
                        let fresh = agent
                            .metadata()
                            .is_ok_and(|m| m.is_file() && modified_secs(&m) >= since);
                        if fresh && agent_path.extension().is_some_and(|e| e == "jsonl") {
                            files.push(agent_path);
                        }
                    }
                }
                files.push(path);
            }
        }
        let kept: HashSet<&PathBuf> = files.iter().collect();
        self.tails.retain(|path, _| kept.contains(path));
        for path in &files {
            let tail = self.tails.entry(path.clone()).or_default();
            for line in tail.read_new(path, FIRST_READ) {
                match lines::claude_line(&line) {
                    Some(ClaudeLine::Reply { id, at, tokens }) if at >= since => {
                        self.replies.insert(
                            id,
                            Reply {
                                at,
                                tokens,
                                account,
                            },
                        );
                    }
                    Some(ClaudeLine::Limited {
                        span,
                        resets_at,
                        at,
                    }) => {
                        let newer = self
                            .limited
                            .get(&account)
                            .is_none_or(|&(_, _, known)| at >= known);
                        if newer {
                            self.limited.insert(account, (span, resets_at, at));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Today's use, the current 5-hour stretch and the last reply, per account.
    fn sum(&self, accounts: &mut [Account], now: u64, today: u64) {
        for (index, account) in accounts.iter_mut().enumerate() {
            let mut replies: Vec<&Reply> = self
                .replies
                .values()
                .filter(|r| r.account == index)
                .collect();
            replies.sort_by_key(|r| r.at);
            for reply in &replies {
                if reply.at >= today {
                    account.today.tokens += reply.tokens;
                    account.today.count += 1;
                }
            }
            account.last_at = replies.last().map(|r| r.at);
            let quota_start = account
                .windows
                .iter()
                .find(|w| w.span == Span::FiveHours)
                .and_then(|w| w.resets_at)
                .filter(|&at| at > now)
                .map(|at| at - Span::FiveHours.seconds());
            let start = quota_start.or_else(|| stretch_start(&replies, now));
            if let Some(start) = start {
                let mut used = Usage::default();
                for reply in replies.iter().filter(|r| r.at >= start) {
                    used.tokens += reply.tokens;
                    used.count += 1;
                }
                account.stretch = Some((start, used));
            }
        }
    }

    /// Codex: the last quotas its newest rollouts logged, and today's
    /// sessions' tokens. `None` when Codex never ran here.
    fn read_codex(
        &mut self,
        today: u64,
        stamps: &mut Vec<(PathBuf, Option<(u64, SystemTime)>)>,
    ) -> Option<Account> {
        let dir = self.roots.codex_dir();
        let sessions = dir.join("sessions");
        let archived = dir.join("archived_sessions");
        if !sessions.is_dir() && !archived.is_dir() {
            return None;
        }
        let mut candidates = newest_days(&sessions, 2);
        candidates.extend(jsonl_in(&archived));
        let mut dated: Vec<(u64, PathBuf)> = candidates
            .into_iter()
            .filter_map(|p| Some((modified_secs(&fs::metadata(&p).ok()?), p)))
            .collect();
        dated.sort_by_key(|a| std::cmp::Reverse(a.0));
        let mut account = Account::default();
        if let Some((_, newest)) = dated.first() {
            stamps.push((newest.clone(), stamp(newest)));
        }
        'files: for (_, path) in dated.iter().take(3) {
            for cap in ROLLOUT_TAIL {
                let found = lines::last_lines(path, cap)
                    .iter()
                    .rev()
                    .filter_map(|line| lines::codex_line(line))
                    .find(|count| !count.windows.is_empty());
                if let Some(count) = found {
                    account.windows = count.windows;
                    account.windows.sort_by_key(|w| w.span);
                    account.limits_at = count.at;
                    break 'files;
                }
                if fs::metadata(path).is_ok_and(|m| m.len() <= cap) {
                    break;
                }
            }
        }
        // Today's sessions: the last total each logged.
        let mut kept = HashSet::new();
        for (modified, path) in &dated {
            if *modified < today {
                continue;
            }
            kept.insert(path.clone());
            let len = fs::metadata(path).map_or(0, |m| m.len());
            let known = self.rollouts.get(path).copied();
            let total = match known {
                Some((size, total)) if size == len => total,
                _ => lines::last_lines(path, ROLLOUT_TAIL[0])
                    .iter()
                    .rev()
                    .filter_map(|line| lines::codex_line(line))
                    .find_map(|count| count.total_tokens)
                    .or(known.and_then(|(_, total)| total)),
            };
            self.rollouts.insert(path.clone(), (len, total));
            if let Some(total) = total {
                account.today.tokens += total;
                account.today.count += 1;
            }
            account.last_at = account.last_at.max(Some(*modified));
        }
        self.rollouts.retain(|path, _| kept.contains(path));
        Some(account)
    }
}

/// The start of the current 5-hour stretch of work: it opens on the hour
/// of a reply that comes after the last stretch ended, and lasts five
/// hours. `None` when no stretch is open at `now`.
fn stretch_start(replies: &[&Reply], now: u64) -> Option<u64> {
    let mut start: Option<u64> = None;
    for reply in replies {
        match start {
            Some(s) if reply.at < s + Span::FiveHours.seconds() => {}
            _ => start = Some(reply.at - reply.at % 3600),
        }
    }
    start.filter(|s| now < s + Span::FiveHours.seconds())
}

/// The `.jsonl` files right in `dir`.
fn jsonl_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl") && p.is_file())
        .collect()
}

/// The rollouts of the `days` newest day folders of `sessions/YYYY/MM/DD`.
fn newest_days(sessions: &Path, days: usize) -> Vec<PathBuf> {
    let sorted_dirs = |dir: &Path| -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut dirs: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        dirs.reverse();
        dirs
    };
    let mut found = Vec::new();
    let mut left = days;
    'years: for year in sorted_dirs(sessions) {
        for month in sorted_dirs(&year) {
            for day in sorted_dirs(&month) {
                found.extend(jsonl_in(&day));
                left -= 1;
                if left == 0 {
                    break 'years;
                }
            }
        }
    }
    found
}
