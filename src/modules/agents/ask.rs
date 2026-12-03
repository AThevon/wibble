//! Claude Code's quotas, asked of Claude Code itself: the one installed on
//! this Mac is started apart from the user's own settings, asked over its
//! control channel (`get_usage`, what the Agent SDK calls `usage`) and
//! left. No question reaches a model, so no token is used; Wibble never
//! sees the sign-in: Claude Code signs in as it always does, and asks
//! Anthropic what its own `/usage` shows.
//!
//! The answer is written down next to the tap's, in the same shape
//! (`agents/asked-<account>.json`), and read by the next look. The request
//! is marked experimental by Claude Code: anything unexpected means no
//! quotas this time, asked again later and less often, never a wrong one.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Map, Value as Json, json};

use super::lines;
use super::scan::{Roots, Snapshot};
use crate::modules::brain::cli::{self, Found, Isolation};
use crate::modules::brain::process;

/// How long one asking may take, Claude Code's start included.
const LIMIT: Duration = Duration::from_secs(30);
/// A reply this recent: the account is in use...
const BUSY: u64 = 15 * 60;
/// ...and asked this often; else this often, or this often when nothing
/// was seen of it lately.
const WHILE_BUSY: u64 = 5 * 60;
const WHILE_QUIET: u64 = 30 * 60;
const WHILE_UNUSED: u64 = 60 * 60;
/// After a failure: twice as long each time, up to the second.
const AFTER_FAILURE: u64 = 5 * 60;
const AFTER_FAILURES: u64 = 60 * 60;
/// An account without plan quotas, or a Claude Code too old to say them:
/// asked again this much later (sooner when it is in use: it may have
/// signed in or been updated).
const AFTER_NO: u64 = 6 * 60 * 60;
const AFTER_NO_BUSY: u64 = 60 * 60;
/// A window that starts afresh: asked this long after.
const AFTER_RESET: u64 = 30;
/// The id of the request, found again in its answer.
const REQUEST: &str = "wibble-usage";
/// The windows kept: the 5-hour one (none with Ultra) and the week's, all
/// models.
const KEPT: [&str; 2] = ["five_hour", "seven_day"];

/// Where asking an account stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Asking {
    /// Not asked: turned off, or not this Mac.
    #[default]
    Off,
    /// Not answered yet.
    Soon,
    /// It said its quotas.
    Answered,
    /// Signed out, or an account without plan quotas (an API key).
    NoPlan,
    /// A Claude Code that does not know the question, or cannot be kept
    /// apart from the user's own settings.
    Older,
    /// No Claude Code found.
    Missing,
    /// It gave no quotas this time.
    Silent,
}

/// What one line of the answer says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Said {
    /// The windows, as the tap writes them.
    Quotas(Json),
    NoPlan,
    Unknown,
    Nothing,
}

/// Claude Code's arguments to be asked: print mode over streamed JSON both
/// ways, apart from the user's own settings, hooks, plugins and servers,
/// no tool, nothing kept on disk. `None` when it cannot be kept apart.
pub(crate) fn args(isolation: Isolation) -> Option<Vec<String>> {
    let apart = cli::apart(isolation)?;
    let rest = [
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--tools",
        "",
        "--strict-mcp-config",
        "--permission-mode",
        "dontAsk",
        "--disable-slash-commands",
        "--no-session-persistence",
    ];
    Some(
        ["-p"]
            .iter()
            .chain(apart)
            .chain(rest.iter())
            .map(|s| s.to_string())
            .collect(),
    )
}

/// What is written on its input: the control channel opened, as the SDK
/// does, then the question. No message of a user: no model is asked.
pub(crate) fn input() -> String {
    let opened = json!({
        "type": "control_request",
        "request_id": "wibble-open",
        "request": {"subtype": "initialize"},
    });
    // `skip_behaviors`: only the plan's quotas, its scan of a week of
    // transcripts left out.
    let asked = json!({
        "type": "control_request",
        "request_id": REQUEST,
        "request": {"subtype": "get_usage", "skip_behaviors": true},
    });
    format!("{opened}\n{asked}\n")
}

/// What `line` says, when it is the answer. Only the quotas are read.
pub(crate) fn said(line: &str) -> Option<Said> {
    let line = line.trim();
    if !line.contains(REQUEST) {
        return None;
    }
    let event: Json = serde_json::from_str(line).ok()?;
    let response = &event["response"];
    if event["type"] != "control_response" || response["request_id"] != REQUEST {
        return None;
    }
    if response["subtype"] != "success" {
        return Some(Said::Unknown);
    }
    let usage = &response["response"];
    if usage["rate_limits_available"] == false {
        return Some(Said::NoPlan);
    }
    let mut kept = Map::new();
    for name in KEPT {
        let window = &usage["rate_limits"][name];
        let Some(used) = window["utilization"].as_f64() else {
            continue;
        };
        if !(0.0..=1000.0).contains(&used) {
            continue;
        }
        let mut record = json!({"used_percentage": used.min(100.0)});
        if let Some(at) = window["resets_at"].as_str().and_then(lines::epoch) {
            record["resets_at"] = json!(at);
        }
        kept.insert(name.to_string(), record);
    }
    Some(if kept.is_empty() {
        Said::Nothing
    } else {
        Said::Quotas(Json::Object(kept))
    })
}

/// The file an account's answer is written in, in the module's folder.
pub(crate) fn file(folder: &Path, id: u32) -> PathBuf {
    folder.join(format!("asked-{id}.json"))
}

/// Writes an answer down, through a temporary file.
fn write_down(path: &Path, at: u64, windows: &Json) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("json.part");
    fs::write(
        &part,
        format!("{}\n", json!({"at": at, "rate_limits": windows})),
    )?;
    fs::rename(&part, path)
}

/// Every answer written down, taken away (asking was turned off).
fn forget(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("asked-") {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// How one account was last asked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Turn {
    pub(crate) asked: u64,
    pub(crate) state: Asking,
    pub(crate) failures: u32,
}

impl Turn {
    /// Whether it is time to ask again, an account last in use at
    /// `active`, its earliest window starting afresh at `resets`.
    pub(crate) fn due(&self, now: u64, active: Option<u64>, resets: Option<u64>) -> bool {
        if matches!(self.state, Asking::Off | Asking::Soon) || now < self.asked {
            return true;
        }
        let busy = active.is_some_and(|at| at + BUSY >= now);
        let wait = match self.state {
            Asking::Off | Asking::Soon => 0,
            Asking::Answered if busy => WHILE_BUSY,
            Asking::Answered if active.is_some() => WHILE_QUIET,
            Asking::Answered => WHILE_UNUSED,
            Asking::NoPlan | Asking::Older | Asking::Missing if busy => AFTER_NO_BUSY,
            Asking::NoPlan | Asking::Older | Asking::Missing => AFTER_NO,
            Asking::Silent => {
                let doublings = self.failures.saturating_sub(1).min(8);
                (AFTER_FAILURE << doublings).min(AFTER_FAILURES)
            }
        };
        let fresh = self.state == Asking::Answered
            && resets.is_some_and(|at| self.asked < at && now >= at + AFTER_RESET);
        fresh || now - self.asked >= wait
    }

    /// The turn after an answer at `now`.
    pub(crate) fn after(self, state: Asking, now: u64) -> Turn {
        Turn {
            asked: now,
            state,
            failures: if state == Asking::Silent {
                self.failures + 1
            } else {
                0
            },
        }
    }
}

/// Asks the accounts in turn, one at a time, each on a thread of its own
/// while the look goes on. Dropping it stops the one running.
pub(crate) struct Asker {
    roots: Roots,
    /// The switch of the page.
    on: Arc<AtomicBool>,
    turns: HashMap<u32, Turn>,
    running: Option<Running>,
    /// Claude Code once found, kept between askings.
    found: Arc<Mutex<Option<Found>>>,
    was_on: bool,
}

struct Running {
    id: u32,
    said: Receiver<Asking>,
    stop: process::Stop,
}

impl Asker {
    pub(crate) fn new(roots: Roots, on: Arc<AtomicBool>) -> Asker {
        Asker {
            roots,
            on,
            turns: HashMap::new(),
            running: None,
            found: Arc::default(),
            // So that a switch found off takes away what an earlier run left.
            was_on: true,
        }
    }

    /// Takes the answer that came, if any: whether one did.
    pub(crate) fn heard(&mut self, now: u64) -> bool {
        let Some(running) = &self.running else {
            return false;
        };
        let state = match running.said.try_recv() {
            Ok(state) => state,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Asking::Silent,
        };
        let id = running.id;
        self.running = None;
        let turn = self.turns.entry(id).or_default();
        *turn = turn.after(state, now);
        true
    }

    /// Starts the next asking due, and says where each account stands in
    /// `snapshot`.
    pub(crate) fn tick(&mut self, snapshot: &mut Snapshot, now: u64) {
        let on = self.on.load(Ordering::SeqCst);
        if !on {
            if self.was_on {
                self.was_on = false;
                self.stop();
                self.turns.clear();
                forget(&self.roots.folder());
            }
            return;
        }
        self.was_on = true;
        if self.running.is_none() {
            let due = snapshot.claude.iter().find(|account| {
                let resets = account.windows.iter().filter_map(|w| w.resets_at).min();
                let turn = self.turns.get(&account.key).copied().unwrap_or_default();
                turn.due(now, account.active_at, resets)
            });
            if let Some(account) = due
                && let Some(dir) = account.dir.clone()
            {
                self.start(account.key, dir);
            }
        }
        for account in &mut snapshot.claude {
            account.asking = match self.turns.get(&account.key).map(|turn| turn.state) {
                None | Some(Asking::Off) => Asking::Soon,
                Some(state) => state,
            };
        }
    }

    fn start(&mut self, id: u32, dir: PathBuf) {
        let (tx, said) = mpsc::channel();
        let stop = process::Stop::default();
        let roots = self.roots.clone();
        let found = Arc::clone(&self.found);
        let pulled = stop.clone();
        let on = Arc::clone(&self.on);
        let spawned = std::thread::Builder::new()
            .name("wibble-agents-ask".to_string())
            .spawn(move || {
                let state = ask(&roots, id, &dir, &found, &pulled, &on);
                let _ = tx.send(state);
            });
        if let Err(why) = spawned {
            crate::log::warning!("could not ask Claude Code its quotas: {why}");
        }
        self.running = Some(Running { id, said, stop });
    }

    fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            running.stop.stop();
        }
    }
}

impl Drop for Asker {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Finds Claude Code, asks it and writes its answer down. Blocking.
fn ask(
    roots: &Roots,
    id: u32,
    dir: &Path,
    found: &Mutex<Option<Found>>,
    stop: &process::Stop,
    on: &AtomicBool,
) -> Asking {
    let known = found.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // An update moves nothing of its path; a file gone is looked for again.
    let tool = match known.filter(|f| f.path.is_file()) {
        Some(tool) => Some(tool),
        None => cli::find(cli::Tool::Claude, true),
    };
    let Some(tool) = tool else {
        return Asking::Missing;
    };
    *found.lock().unwrap_or_else(|e| e.into_inner()) = Some(tool.clone());
    // The default account runs without `CLAUDE_CONFIG_DIR`.
    let config = (dir != roots.home.join(".claude")).then_some(dir);
    let (state, windows) = ask_tool(&tool, config, &roots.support.join("brain"), stop);
    if matches!(state, Asking::Older | Asking::Silent) {
        // Asked again what it can do, next time: it may have been updated.
        *found.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    if let Some(windows) = windows
        && on.load(Ordering::SeqCst)
        && !stop.is_stopped()
    {
        let path = file(&roots.folder(), id);
        if let Err(why) = write_down(&path, crate::daytime::now_secs(), &windows) {
            crate::log::warning!("Claude Code's quotas were not written down: {why}");
            return Asking::Silent;
        }
    }
    state
}

/// Asks one Claude Code, for the account `config`, in the folder `work`.
pub(crate) fn ask_tool(
    tool: &Found,
    config: Option<&Path>,
    work: &Path,
    stop: &process::Stop,
) -> (Asking, Option<Json>) {
    let Some(args) = args(tool.isolation) else {
        return (Asking::Older, None);
    };
    let _ = fs::create_dir_all(work);
    let env = cli::claude_env(&tool.path, config);
    let env = cli::borrowed(&env);
    let mut answer = None;
    let ended = process::converse(
        &tool.path,
        &args,
        &input(),
        Some(work),
        &env,
        LIMIT,
        stop,
        &mut |line| {
            if answer.is_none() {
                answer = said(line);
            }
            // Answered: its input is closed and it ends by itself.
            answer.is_some()
        },
    );
    match answer {
        Some(Said::Quotas(windows)) => (Asking::Answered, Some(windows)),
        Some(Said::NoPlan) => (Asking::NoPlan, None),
        Some(Said::Unknown) => (Asking::Older, None),
        Some(Said::Nothing) => (Asking::Silent, None),
        None => {
            // What it printed is never logged: how it ended, only.
            let how = match ended {
                Ok(ended) if ended.timed_out => "no answer in time",
                Ok(ended) if ended.stopped => "stopped",
                Ok(ended) if ended.ok => "it ended without an answer",
                Ok(_) => "it ended on an error",
                Err(_) => "it did not start",
            };
            crate::log::warning!("Claude Code did not say its quotas: {how}");
            (Asking::Silent, None)
        }
    }
}
