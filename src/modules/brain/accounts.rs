//! The Claude Code accounts of this Mac: the default one (`~/.claude`,
//! run without `CLAUDE_CONFIG_DIR`) and every other config folder found
//! by its name (`~/.claude-<name>`, the folder the app was started with,
//! the one saved in the settings). The folders are only named and checked
//! to be folders: nothing inside them is ever listed, opened or read.
//! What each account is (signed in or not, its plan) is asked to Claude
//! Code itself, `claude auth status --json`, one run per account.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use super::model::Status;
use super::process::Stop;

/// An account: its config folder, `None` for the default one.
pub type Account = Option<PathBuf>;

/// The most accounts listed (and so the most runs of one look).
pub const MOST: usize = 8;

/// What begins the name of another account's folder, in the home folder.
const PREFIX: &str = ".claude-";

/// Asks Claude Code about one account (blocking, on a thread): the
/// program found, the account's config folder (`None`: the default one),
/// the neutral folder it runs in and what stops the run. `None`: it did
/// not answer.
pub type ReadStatus =
    Arc<dyn Fn(&Path, Option<&Path>, &Path, &Stop) -> Option<Status> + Send + Sync>;

/// Stops a look from another thread (the brain turned off, another
/// engine chosen): every run of it under way is killed, none starts
/// after. Clones share it.
#[derive(Clone, Debug, Default)]
pub struct Halt(Arc<Mutex<Halting>>);

#[derive(Debug, Default)]
struct Halting {
    halted: bool,
    runs: Vec<Stop>,
}

impl Halt {
    fn state(&self) -> std::sync::MutexGuard<'_, Halting> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Kills the runs under way, and any started after.
    pub fn halt(&self) {
        let mut state = self.state();
        state.halted = true;
        for run in state.runs.drain(..) {
            run.stop();
        }
    }

    /// What stops one run of the look: pulled already when it was halted.
    fn run(&self) -> Stop {
        let stop = Stop::default();
        let mut state = self.state();
        if state.halted {
            stop.stop();
        } else {
            state.runs.push(stop.clone());
        }
        stop
    }
}

/// The default account's folder under `home`.
pub fn default_dir(home: &Path) -> PathBuf {
    home.join(".claude")
}

/// The folder a setting names, `~` opened on `home`; `None` for the
/// default account: nothing written, or `~/.claude` itself (named in
/// `CLAUDE_CONFIG_DIR`, it would not be the default account's sign-in).
pub fn folder_of(text: &str, home: Option<&Path>) -> Account {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let dir = match (text.strip_prefix('~'), home) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with('/') => {
            home.join(rest.trim_start_matches('/'))
        }
        _ => PathBuf::from(text),
    };
    if home.is_some_and(|home| dir == default_dir(home)) {
        return None;
    }
    Some(dir)
}

/// What is saved for an account: nothing for the default one, its folder
/// with the home folder as `~` otherwise.
pub fn saved_as(account: &Account, home: Option<&Path>) -> String {
    account
        .as_ref()
        .map_or_else(String::new, |dir| tilde(dir, home))
}

/// `path` with `home` as `~`.
pub fn tilde(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// The name after `.claude-` of a folder right in `home` (`~/.claude-perso`
/// is "perso"); `None` for a folder elsewhere or named otherwise.
pub fn short_name(dir: &Path, home: &Path) -> Option<String> {
    if dir.parent() != Some(home) {
        return None;
    }
    let name = dir.file_name()?.to_str()?.strip_prefix(PREFIX)?;
    (!name.is_empty()).then(|| name.to_string())
}

/// The accounts to ask about: the default one first, the `.claude-<name>`
/// folders of `home` by name, then the folder the app was started with
/// (`inherited`) and the one saved, when they are folders somewhere else.
/// Names only, and whether each is a folder: nothing in them is read. At
/// most [`MOST`], the one saved always among them.
#[cfg(test)]
pub fn candidates(home: &Path, inherited: Option<&Path>, saved: Option<&Path>) -> Vec<Account> {
    candidates_with(home, inherited, saved, &[])
}

/// [`candidates`] with the folders added by hand (`extra`), listed after
/// the home folder's.
pub fn candidates_with(
    home: &Path,
    inherited: Option<&Path>,
    saved: Option<&Path>,
    extra: &[PathBuf],
) -> Vec<Account> {
    let mut named: Vec<PathBuf> = std::fs::read_dir(home)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| short_name(path, home).is_some() && path.is_dir())
        .collect();
    named.sort();
    let mut list: Vec<Account> = vec![None];
    let usual = default_dir(home);
    let others = [saved, inherited]
        .into_iter()
        .flatten()
        .chain(extra.iter().map(PathBuf::as_path))
        .filter(|dir| dir.is_absolute() && dir.is_dir())
        .map(Path::to_path_buf);
    // The one saved before the rest, so the limit never leaves it out; put
    // back in its place after.
    for dir in others.chain(named) {
        if dir != usual && !list.contains(&Some(dir.clone())) && list.len() < MOST {
            list.push(Some(dir));
        }
    }
    list[1..].sort_by_key(|account| {
        let dir = account.as_deref().unwrap_or(Path::new(""));
        (short_name(dir, home).is_none(), dir.to_path_buf())
    });
    list
}

/// What a look sends back, in turn: the accounts found, then what Claude
/// Code said of each (`None`: it did not answer).
#[derive(Debug, PartialEq, Eq)]
pub enum Seen {
    List(Vec<Account>),
    Said(Account, Option<Status>),
}

/// What a look needs.
pub struct Look {
    pub home: PathBuf,
    /// Folders added by hand on the coding agents' page.
    pub extra: Vec<PathBuf>,
    /// The `CLAUDE_CONFIG_DIR` the app was started with.
    pub inherited: Option<PathBuf>,
    /// The folder saved in the settings.
    pub saved: Option<PathBuf>,
    /// Claude Code, when it can be asked (found, kept apart, with `auth`):
    /// without it the accounts are listed and nothing is run.
    pub program: Option<PathBuf>,
    /// The neutral folder it runs in.
    pub dir: PathBuf,
    pub read: ReadStatus,
    /// Pulled when nobody waits for the look any more.
    pub halt: Halt,
}

/// Lists the accounts, then asks Claude Code about each, all at once
/// (each run has its own time limit), until its [`Halt`] is pulled.
/// Blocking: on a thread.
pub fn look(look: Look, sender: Sender<Seen>) {
    let list = candidates_with(
        &look.home,
        look.inherited.as_deref(),
        look.saved.as_deref(),
        &look.extra,
    );
    if sender.send(Seen::List(list.clone())).is_err() {
        return;
    }
    let Some(program) = &look.program else {
        return;
    };
    std::thread::scope(|scope| {
        for account in list {
            let sender = sender.clone();
            let (read, dir) = (&look.read, &look.dir);
            let stop = look.halt.run();
            scope.spawn(move || {
                if stop.is_stopped() {
                    return;
                }
                let said = read(program, account.as_deref(), dir, &stop);
                let _ = sender.send(Seen::Said(account, said));
            });
        }
    });
}
