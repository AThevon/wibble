//! What the modules that watch the Mac share (presence, calls, music…): a
//! reading taken on a background thread now and then, commands run with a
//! time limit, and the on/off switch each shows on the Settings page. Not a
//! module itself: it is never polled.
//!
//! Every watcher follows the same rules: nothing slow on the main thread, a
//! thread that sleeps between readings (no busy loop), nothing said when a
//! permission is missing, and nothing started in a safe boot or in tests.

#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(test)]
use std::sync::mpsc::Sender;
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, Thread};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use objc2::rc::autoreleasepool;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;

use crate::module::{Control, ControlKey, Page, Section};

/// A reading, with when it was taken (seconds since the epoch).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stamped<T> {
    pub(crate) at: u64,
    pub(crate) value: T,
}

impl<T> Stamped<T> {
    pub(crate) fn new(at: u64, value: T) -> Self {
        Self { at, value }
    }
}

/// Readings taken on a thread of their own. Dropping it stops the thread at
/// once, even in the middle of its wait.
pub(crate) struct Sampler<T> {
    readings: Receiver<Stamped<T>>,
    worker: Option<Thread>,
    stop: Arc<AtomicBool>,
    /// Ends the current wait early, once.
    woken: Arc<AtomicBool>,
}

impl<T: Send + 'static> Sampler<T> {
    /// Calls `read` on its own thread `first` from now, then again after the
    /// wait each call returns. A call returning `None` sends nothing. When
    /// the thread cannot start, the sampler never reads.
    pub(crate) fn spawn(
        name: &str,
        first: Duration,
        mut read: impl FnMut() -> (Option<T>, Duration) + Send + 'static,
    ) -> Self {
        let (tx, readings) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let woken = Arc::new(AtomicBool::new(false));
        let early = Arc::clone(&woken);
        let spawned = thread::Builder::new()
            .name(format!("wibble-{name}"))
            .spawn(move || {
                let mut wait = first;
                loop {
                    if !sleep_unless_stopped(wait, &stopped, &early) {
                        return;
                    }
                    let (value, next) = read();
                    if let Some(value) = value
                        && tx.send(Stamped::new(now_secs(), value)).is_err()
                    {
                        return;
                    }
                    wait = next;
                }
            });
        let worker = match spawned {
            Ok(handle) => Some(handle.thread().clone()),
            Err(error) => {
                crate::log::warning!("could not start the {name} watcher: {error}");
                None
            }
        };
        Self {
            readings,
            worker,
            stop,
            woken,
        }
    }

    /// Calls `read` every `every`, the first time after `first`.
    pub(crate) fn every(
        name: &str,
        first: Duration,
        every: Duration,
        mut read: impl FnMut() -> Option<T> + Send + 'static,
    ) -> Self {
        Self::spawn(name, first, move || (read(), every))
    }
}

impl<T> Sampler<T> {
    /// A sampler with no thread, fed by hand: for tests.
    #[cfg(test)]
    pub(crate) fn manual() -> (Self, Sender<Stamped<T>>) {
        let (tx, readings) = mpsc::channel();
        let sampler = Self {
            readings,
            worker: None,
            stop: Arc::new(AtomicBool::new(false)),
            woken: Arc::new(AtomicBool::new(false)),
        };
        (sampler, tx)
    }

    /// The readings taken since the last call, oldest first.
    pub(crate) fn drain(&self) -> Vec<Stamped<T>> {
        self.readings.try_iter().collect()
    }
}

impl<T> Sampler<T> {
    /// Ends its wait now: the next reading comes at once (its pace just
    /// changed).
    pub(crate) fn wake(&self) {
        self.woken.store(true, Ordering::SeqCst);
        if let Some(worker) = &self.worker {
            worker.unpark();
        }
    }
}

impl<T> Drop for Sampler<T> {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(worker) = &self.worker {
            worker.unpark();
        }
    }
}

/// A module's readings, on while its switch is on: the sampler starts when
/// it is switched on and stops when it is switched off. In tests, readings
/// are fed by hand instead.
pub(crate) enum Watcher<T> {
    Threaded {
        start: Box<dyn Fn() -> Option<Sampler<T>>>,
        sampler: Option<Sampler<T>>,
    },
    #[cfg(test)]
    Fed(Receiver<Stamped<T>>),
}

impl<T> Watcher<T> {
    /// Starts readings with `start` while on; `start` gives `None` when the
    /// Mac cannot be watched (snapshots).
    pub(crate) fn new(start: impl Fn() -> Option<Sampler<T>> + 'static) -> Self {
        Self::Threaded {
            start: Box::new(start),
            sampler: None,
        }
    }

    /// Readings sent by the test.
    #[cfg(test)]
    pub(crate) fn fed() -> (Self, Sender<Stamped<T>>) {
        let (tx, rx) = mpsc::channel();
        (Self::Fed(rx), tx)
    }

    /// Ends the running sampler's wait, if any: its next reading comes now.
    pub(crate) fn wake(&self) {
        if let Self::Threaded {
            sampler: Some(sampler),
            ..
        } = self
        {
            sampler.wake();
        }
    }

    /// The readings taken since the last call while `on`; switching off stops
    /// the thread, switching on starts it again.
    pub(crate) fn readings(&mut self, on: bool) -> Vec<Stamped<T>> {
        match self {
            Self::Threaded { start, sampler } => {
                if !on {
                    *sampler = None;
                    return Vec::new();
                }
                if sampler.is_none() {
                    *sampler = start();
                }
                sampler.as_ref().map(Sampler::drain).unwrap_or_default()
            }
            #[cfg(test)]
            Self::Fed(rx) => {
                let readings: Vec<_> = rx.try_iter().collect();
                if on { readings } else { Vec::new() }
            }
        }
    }
}

/// The longest single wait: the wall clock is looked at this often, so a
/// Mac that slept reads again soon after its wake.
const WAIT_STEP: Duration = Duration::from_secs(15);

/// Sleeps `wait` unless told to stop (or woken early): whether to carry on.
/// The wait ends on the wall clock too: an `Instant` stops while the Mac
/// sleeps, so after a night asleep the readings (the agenda, the
/// reminders, the disk) come again within [`WAIT_STEP`] of the wake, not
/// a whole pace later.
fn sleep_unless_stopped(wait: Duration, stop: &AtomicBool, woken: &AtomicBool) -> bool {
    let until = Instant::now() + wait;
    let wall_until = std::time::SystemTime::now() + wait;
    loop {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        if woken.swap(false, Ordering::SeqCst) {
            return true;
        }
        let now = Instant::now();
        if now >= until || std::time::SystemTime::now() >= wall_until {
            return true;
        }
        thread::park_timeout((until - now).min(WAIT_STEP));
    }
}

/// Seconds since the epoch.
pub(crate) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Whether watchers may start: not in a safe boot (`WIBBLE_SAFE_BOOT`, or
/// [`crate::safe_boot::force`] in headless tests and snapshots), which reads
/// nothing of the Mac's.
pub(crate) fn may_watch() -> bool {
    !crate::safe_boot::enabled()
}

/// `~/Library/Application Support/Wibble`, where Wibble keeps its files.
pub(crate) fn support_dir() -> Option<PathBuf> {
    crate::paths::support_dir()
}

/// Longest a `minutes_from_env` value may be: a day.
pub(crate) const MAX_ENV_MINUTES: u64 = 24 * 60;

/// A whole number of minutes from `WIBBLE_<var>`: its value, or `default` when unset
/// or unreadable, at most `MAX_ENV_MINUTES` (a huge value must not overflow
/// a timer). 0 is kept: it usually turns the thing off.
pub(crate) fn minutes_from_env(var: &str, default: u64) -> u64 {
    parse_minutes(crate::env::var(var).as_deref(), default)
}

/// `minutes_from_env` without the environment, for tests.
pub(crate) fn parse_minutes(value: Option<&str>, default: u64) -> u64 {
    value
        .and_then(|m| m.trim().parse::<u64>().ok())
        .unwrap_or(default)
        .min(MAX_ENV_MINUTES)
}

/// How long `run` waits for a command's output once it has exited: a
/// grandchild holding a pipe open is not waited for longer.
const PIPES_GRACE: Duration = Duration::from_secs(2);

/// Runs `program` with `args` and returns what it printed, or why it failed:
/// not found, a non-zero exit (with its error output), or still running after
/// `timeout`, in which case it is killed with everything it started. `path`
/// replaces `PATH` when given. Blocks: call it from a watcher's thread, never
/// from `poll`.
pub(crate) fn run(
    program: impl AsRef<OsStr>,
    args: &[&str],
    path: Option<&str>,
    timeout: Duration,
) -> Result<String, String> {
    let program = program.as_ref();
    let name = program.to_string_lossy().to_string();
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Its own process group, so a timeout kills what it started too.
        .process_group(0);
    if let Some(path) = path {
        command.env("PATH", path);
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("could not run {name}: {e}"))?;
    // Both pipes are read on threads of their own, so a chatty program never
    // fills one and hangs.
    let (tx, pipes) = mpsc::channel();
    let readers = [
        child
            .stdout
            .take()
            .map(|out| (false, Box::new(out) as Box<dyn Read + Send>)),
        child
            .stderr
            .take()
            .map(|err| (true, Box::new(err) as Box<dyn Read + Send>)),
    ];
    let mut expected = 0;
    for (is_err, mut pipe) in readers.into_iter().flatten() {
        let tx = tx.clone();
        expected += 1;
        thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            let _ = tx.send((is_err, bytes));
        });
    }
    drop(tx);
    let deadline = Instant::now() + timeout;
    let mut nap = Duration::from_millis(2);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => {
                // The child is not reaped yet (only `try_wait` and `wait`
                // reap it), so its id still names it and its group.
                let group = child.id() as libc::pid_t;
                // SAFETY: a plain signal to the group this function made.
                unsafe {
                    libc::killpg(group, libc::SIGKILL);
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{name} took more than {}s", timeout.as_secs()));
            }
            Ok(None) => {
                thread::sleep(nap.min(deadline.saturating_duration_since(Instant::now())));
                nap = (nap * 2).min(Duration::from_millis(50));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{name} failed: {error}"));
            }
        }
    };
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let grace = Instant::now() + PIPES_GRACE;
    for _ in 0..expected {
        match pipes.recv_timeout(grace.saturating_duration_since(Instant::now())) {
            Ok((false, bytes)) => stdout = bytes,
            Ok((true, bytes)) => stderr = bytes,
            Err(_) => break,
        }
    }
    let stdout = String::from_utf8_lossy(&stdout).to_string();
    if status.success() {
        Ok(stdout)
    } else {
        let stderr = String::from_utf8_lossy(&stderr);
        Err(format!("{name} failed: {}", stderr.trim()))
    }
}

/// Runs an AppleScript with `osascript`, at most `timeout`; never on a
/// quiet Mac ([`crate::safe_boot::quiet`]), where macOS would ask whether
/// Wibble may control the app.
pub(crate) fn osascript(script: &str, timeout: Duration) -> Result<String, String> {
    if crate::safe_boot::quiet() {
        return Err("osascript kept out on this Mac (quiet)".to_string());
    }
    run("/usr/bin/osascript", &["-e", script], None, timeout).map(|out| out.trim().to_string())
}

/// Whether an app with this bundle identifier is running. Safe on any
/// thread: its own autorelease pool keeps a watcher's thread, which has none
/// and never ends, from piling up the objects AppKit hands back.
pub(crate) fn app_running(bundle_id: &str) -> bool {
    autoreleasepool(|_| {
        let id = NSString::from_str(bundle_id);
        !NSRunningApplication::runningApplicationsWithBundleIdentifier(&id).is_empty()
    })
}

/// A module's on/off switch on Wibble › Reactions and calm:
/// `title` over one switch named `label` (explained by `about`), the
/// section's main switch, then a line for each of `notes` (what it watches,
/// a missing permission…).
pub(crate) fn switch_section(
    title: String,
    key: ControlKey,
    label: String,
    on: bool,
    about: Option<String>,
    notes: Vec<String>,
) -> Section {
    let switch = Control::Switch {
        key,
        title: label,
        on,
        about,
    };
    let controls = std::iter::once(switch)
        .chain(notes.into_iter().map(Control::Say))
        .collect();
    Section::new(Page::Reactions, title, controls).with_main(key)
}

/// Keeps a value only while it holds still: `settle` returns the new value
/// once `value` has been read the same for `hold` seconds, `None` otherwise.
/// For readings that flicker (a microphone opened for a second).
#[derive(Clone, Debug)]
pub(crate) struct Debounce<T> {
    shown: T,
    candidate: Option<(T, u64)>,
}

impl<T: Clone + PartialEq> Debounce<T> {
    pub(crate) fn new(initial: T) -> Self {
        Self {
            shown: initial,
            candidate: None,
        }
    }

    pub(crate) fn shown(&self) -> &T {
        &self.shown
    }

    /// `value` read at `at`; `hold` is how long it must last to count.
    pub(crate) fn settle(&mut self, value: T, at: u64, hold: u64) -> Option<T> {
        if value == self.shown {
            self.candidate = None;
            return None;
        }
        let since = match &self.candidate {
            Some((candidate, since)) if *candidate == value => *since,
            _ => {
                self.candidate = Some((value.clone(), at));
                at
            }
        };
        if at.saturating_sub(since) >= hold {
            self.shown = value.clone();
            self.candidate = None;
            return Some(value);
        }
        None
    }

    /// Shows `value` at once, forgetting any candidate.
    pub(crate) fn reset(&mut self, value: T) {
        self.shown = value;
        self.candidate = None;
    }
}
