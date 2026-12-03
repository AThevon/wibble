//! Wibble's own log, on this Mac only: `~/Library/Logs/Wibble/wibble.log`
//! (the support folder's `Logs` when `WIBBLE_SUPPORT_DIR` moved it). It
//! holds a line per launch (version, macOS, Mac model), the warnings the
//! app prints on stderr ([`warning!`]), and what a crash left: a panic's
//! message, where it happened and its backtrace, or the signal the
//! process stopped on. The last crash is kept beside it (`last-crash`),
//! whole, until another one replaces it. Nothing reads it but "Report a problem"
//! (`crate::report`), and nothing ever sends it.
//!
//! It stays small: past [`MAX_BYTES`] the file becomes `wibble.1.log`
//! (the one before it goes) and a new one starts; a line said again and
//! again is written once with its count; a launch writes at most
//! [`SESSION_LINES`] warnings. Every line is scrubbed as it is written
//! ([`scrub`]): the home folder, the account's name, an e-mail address
//! and a volume's name never reach the file.
//!
//! Only the app starts it ([`start`], from `app::run`): a test or an
//! example prints its warnings and writes no file.

use std::ffi::CString;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// The log, and the one before it.
pub const FILE: &str = "wibble.log";
pub const OLD: &str = "wibble.1.log";
/// Left by a crash, taken by the next launch.
pub const CRASH: &str = "crashed";
/// What the last crash left, kept from launch to launch until another
/// crash replaces it: a report written days later still carries it.
pub const KEPT: &str = "last-crash";
/// The size past which the log starts anew: two files of it at most.
pub const MAX_BYTES: u64 = 256 * 1024;
/// The warnings one launch may write.
pub const SESSION_LINES: usize = 500;
/// The backtrace lines a crash keeps.
const TRACE_LINES: usize = 60;
/// The letters of a panic's message a crash keeps.
const MESSAGE_MOST: usize = 200;

/// Wibble's version, as `Cargo.toml` and the bundle give it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Whose Mac it is, for [`scrub`]: what must never be written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Who {
    /// The home folder (`/Users/ada`).
    pub home: String,
    /// The account's short name (`ada`).
    pub user: String,
}

impl Who {
    /// This Mac's, from `HOME` and `USER`.
    pub fn here() -> Who {
        let var = |name: &str| std::env::var(name).unwrap_or_default();
        Who {
            home: var("HOME"),
            user: var("USER"),
        }
    }
}

/// `text` without what names the user: the home folder as `~`, any other
/// `/Users/<name>` too, a volume's name as `…`, an e-mail address as
/// `<email>`, the account's name alone as `<user>`.
pub fn scrub(text: &str, who: &Who) -> String {
    let mut out = text.to_string();
    if who.home.len() > 1 {
        out = out.replace(&who.home, "~");
    }
    out = folder_after(&out, "/Users/", "~", true);
    out = folder_after(&out, "/Volumes/", "/Volumes/…", false);
    out = emails(&out);
    if who.user.chars().count() >= 3 {
        out = word(&out, &who.user, "<user>");
    }
    out
}

/// Every `<lead><name>` of `text` as `with`. A short name (`short`: an
/// account's, without spaces) ends at the next slash, quote, colon,
/// bracket, comma or space; another (a volume's, which may hold spaces
/// and an apostrophe) only at the next slash, double quote or end of
/// line, so that it goes whole even when more goes with it.
fn folder_after(text: &str, lead: &str, with: &str, short: bool) -> String {
    let ends = |c: char| {
        if short {
            c.is_whitespace() || matches!(c, '/' | '"' | '\'' | '`' | ':' | ')' | ',')
        } else {
            matches!(c, '/' | '"' | '`' | '\n')
        }
    };
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(lead) {
        out.push_str(&rest[..at]);
        out.push_str(with);
        let after = &rest[at + lead.len()..];
        let end = after.find(ends).unwrap_or(after.len());
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// Whether `c` may be part of an e-mail address.
fn in_address(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | '+' | '%')
}

/// Every e-mail address of `text` as `<email>`.
fn emails(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (at, c) in chars.iter().enumerate() {
        if *c != '@' || at < copied {
            continue;
        }
        let mut from = at;
        while from > copied && in_address(chars[from - 1]) {
            from -= 1;
        }
        let mut to = at + 1;
        while to < chars.len() && in_address(chars[to]) {
            to += 1;
        }
        let domain: String = chars[at + 1..to].iter().collect();
        if from == at || !domain.trim_end_matches('.').contains('.') {
            continue;
        }
        out.extend(&chars[copied..from]);
        out.push_str("<email>");
        copied = to;
    }
    out.extend(&chars[copied..]);
    out
}

/// Every `name` of `text` that stands alone (no letter or digit beside
/// it) as `with`.
fn word(text: &str, name: &str, with: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut before: Option<char> = None;
    while let Some(at) = rest.find(name) {
        let head = &rest[..at];
        let prior = head.chars().next_back().or(before);
        let after = rest[at + name.len()..].chars().next();
        let alone =
            !prior.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric);
        out.push_str(head);
        out.push_str(if alone { with } else { name });
        before = name.chars().next_back();
        rest = &rest[at + name.len()..];
    }
    out.push_str(rest);
    out
}

/// A panic's message as the log keeps it: on one line, without the text
/// the standard library quotes when a slice of it fails (that text is the
/// user's), what it quotes cut out ([`unquote`]), [`MESSAGE_MOST`]
/// letters at most.
pub fn hush(message: &str) -> String {
    let mut line = message.split_whitespace().collect::<Vec<_>>().join(" ");
    for lead in [" of `", " slicing `"] {
        if let Some(at) = line.find(lead) {
            line.truncate(at);
            line.push_str(" (text left out)");
        }
    }
    let mut out = unquote(&line);
    if out.chars().count() > MESSAGE_MOST {
        out = out.chars().take(MESSAGE_MOST).collect();
        out.push('…');
    }
    out
}

/// `line` without what it quotes, which may be the user's (an error that
/// cites the value it could not read: a bit of a note, of a
/// conversation). Between double quotes only a path stays (it starts
/// with `/` or `~`, and [`scrub`] sees to it); between backticks, a
/// short run (code: a type, a field's name). The rest reads `…`, and so
/// does all that follows a quote never closed. A warning goes through it
/// too, before it reaches the file.
pub fn unquote(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut open: Option<(char, String)> = None;
    for c in line.chars() {
        match &mut open {
            Some((quote, held)) if c == *quote => {
                let kept = if *quote == '"' {
                    held.starts_with('/') || held.starts_with('~')
                } else {
                    held.chars().count() <= 24
                };
                if kept {
                    out.push_str(held);
                } else if !held.is_empty() {
                    out.push('…');
                }
                out.push(c);
                open = None;
            }
            Some((_, held)) => held.push(c),
            None => {
                out.push(c);
                if c == '"' || c == '`' {
                    open = Some((c, String::new()));
                }
            }
        }
    }
    // A quote never closed: what follows it may be anything.
    if open.is_some() {
        out.push('…');
    }
    out
}

/// Where the log lives: the support folder's `Logs` for a run with its
/// own folder, else `~/Library/Logs/Wibble`.
pub fn dir() -> Option<PathBuf> {
    if crate::paths::support_moved() {
        return crate::paths::support_dir().map(|dir| dir.join("Logs"));
    }
    std::env::var_os("HOME").map(|home| dir_in(Path::new(&home)))
}

fn dir_in(home: &Path) -> PathBuf {
    home.join("Library/Logs").join(crate::paths::NAME)
}

/// `secs` since 1970 as `2026-11-14 10:22:03Z`.
pub fn stamp(secs: u64) -> String {
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

fn now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    stamp(secs)
}

/// Adds `text` to the log of `dir`, the file starting anew first when it
/// would pass `max` bytes: the full one becomes [`OLD`], replacing it.
pub fn append(dir: &Path, text: &str, max: u64) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = dir.join(FILE);
    let size = fs::metadata(&path).map_or(0, |meta| meta.len());
    if size > 0 && size + text.len() as u64 > max {
        fs::rename(&path, dir.join(OLD))?;
    }
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(&path)?;
    file.write_all(text.as_bytes())
}

/// The last `most` lines of the log of `dir`, oldest first, the file
/// before it read too when this one is shorter. Empty without a log.
pub fn tail(dir: &Path, most: usize) -> Vec<String> {
    let read = |name: &str| fs::read(dir.join(name)).unwrap_or_default();
    let mut text = String::from_utf8_lossy(&read(FILE)).into_owned();
    if text.lines().count() < most {
        let old = read(OLD);
        text = format!("{}{text}", String::from_utf8_lossy(&old));
    }
    let lines: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
    let from = lines.len().saturating_sub(most);
    lines[from..].iter().map(|line| line.to_string()).collect()
}

/// This Mac, in what a report needs and no more.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mac {
    /// macOS's version (`15.1`).
    pub os: String,
    /// Its build (`24B83`).
    pub build: String,
    /// The model (`Mac14,2`).
    pub model: String,
    /// The processor's family (`aarch64`).
    pub arch: String,
}

impl Mac {
    /// Read from the kernel (`sysctl`): nothing that names the Mac or
    /// its owner.
    pub fn here() -> Mac {
        Mac {
            os: sysctl("kern.osproductversion"),
            build: sysctl("kern.osversion"),
            model: sysctl("hw.model"),
            arch: std::env::consts::ARCH.to_string(),
        }
    }

    /// `macOS 15.1 (24B83), Mac14,2, aarch64`, a `?` for what is not known.
    pub fn line(&self) -> String {
        let known = |text: &str| {
            if text.is_empty() {
                "?".to_string()
            } else {
                text.to_string()
            }
        };
        format!(
            "macOS {} ({}), {}, {}",
            known(&self.os),
            known(&self.build),
            known(&self.model),
            known(&self.arch)
        )
    }
}

/// A text value of the kernel's, empty when it has none.
fn sysctl(name: &str) -> String {
    let Ok(name) = CString::new(name) else {
        return String::new();
    };
    let mut buffer = [0u8; 128];
    let mut len = buffer.len();
    // SAFETY: `name` is a C string, `buffer` is `len` bytes long, and the
    // kernel writes at most `len` bytes and says how many in `len`.
    let done = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if done != 0 {
        return String::new();
    }
    let text = &buffer[..len.min(buffer.len())];
    let end = text.iter().position(|b| *b == 0).unwrap_or(text.len());
    String::from_utf8_lossy(&text[..end]).trim().to_string()
}

/// What a crash leaves in the log and in [`CRASH`]: when, the version,
/// the Mac, the thread, where, the message ([`hush`]ed) and the first
/// [`TRACE_LINES`] lines of the backtrace, all [`scrub`]bed.
pub fn crash_text(
    when: &str,
    mac: &Mac,
    thread: &str,
    place: &str,
    message: &str,
    trace: &str,
    who: &Who,
) -> String {
    let mut text = format!(
        "{when} crash  Wibble {VERSION}, {}\n  thread: {thread}\n  at: {place}\n  message: {}\n",
        mac.line(),
        hush(message)
    );
    let lines: Vec<&str> = trace.lines().collect();
    for line in lines.iter().take(TRACE_LINES) {
        text.push_str("  ");
        text.push_str(line.trim_end());
        text.push('\n');
    }
    if lines.len() > TRACE_LINES {
        text.push_str(&format!("  ({} more lines)\n", lines.len() - TRACE_LINES));
    }
    scrub(&text, who)
}

/// Writes a crash's text to the log of `dir` and leaves it in [`CRASH`]
/// for the next launch: there even when the log itself cannot be written.
pub fn record_crash(dir: &Path, text: &str) -> io::Result<()> {
    let logged = append(dir, text, MAX_BYTES);
    fs::write(dir.join(CRASH), text)?;
    logged
}

/// What the last crash left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crash {
    /// Its trace, as [`crash_text`] wrote it (or the signal alone, under
    /// a line that says when).
    pub text: String,
    /// The run before this one is the one that crashed: said once.
    pub fresh: bool,
}

/// The last crash known in `dir`. What the run before left ([`CRASH`])
/// is taken once: it becomes [`KEPT`], replacing the one before, and
/// reads as fresh. Without one, the crash kept from an earlier launch,
/// if any: it stays there for a report written later.
pub fn take_crash(dir: &Path) -> Option<Crash> {
    let read = |name: &str| {
        let text = fs::read(dir.join(name)).ok()?;
        let text = String::from_utf8_lossy(&text).trim().to_string();
        (!text.is_empty()).then_some(text)
    };
    let left = dir.join(CRASH);
    if let Some(mut text) = read(CRASH) {
        // A signal alone says no time: the file's own.
        if text.starts_with("--") {
            let when = fs::metadata(&left)
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |since| since.as_secs());
            text = format!("{} crash  no panic, the signal alone\n{text}", stamp(when));
        }
        if fs::write(dir.join(KEPT), format!("{text}\n")).is_ok() {
            let _ = fs::remove_file(&left);
        }
        return Some(Crash { text, fresh: true });
    }
    // An empty file is nothing to keep.
    let _ = fs::remove_file(&left);
    read(KEPT).map(|text| Crash { text, fresh: false })
}

/// The warnings of this launch, as they go to the file.
struct Sink {
    dir: PathBuf,
    who: Who,
    /// The last line written, and how many times it came again since.
    last: String,
    again: u32,
    /// Lines written this launch.
    written: usize,
}

impl Sink {
    /// The text to add for `line`, if any: nothing for the line just
    /// written (counted), nothing past [`SESSION_LINES`] but one line
    /// that says so.
    fn take(&mut self, line: &str, when: &str) -> Option<String> {
        let line = scrub(&unquote(line), &self.who);
        if line == self.last {
            self.again += 1;
            return None;
        }
        if self.written > SESSION_LINES {
            return None;
        }
        let mut text = String::new();
        if self.again > 0 {
            text.push_str(&format!("{when} warn   (said {} more times)\n", self.again));
            self.again = 0;
        }
        self.written += 1;
        if self.written > SESSION_LINES {
            text.push_str(&format!(
                "{when} warn   (no more warnings are kept for this launch)\n"
            ));
        } else {
            text.push_str(&format!("{when} warn   {line}\n"));
        }
        self.last = line;
        Some(text)
    }
}

static SINK: Mutex<Option<Sink>> = Mutex::new(None);
/// The last crash known, taken at [`start`].
static LAST_CRASH: OnceLock<Option<Crash>> = OnceLock::new();
/// The folder in use, once started.
static DIR: OnceLock<PathBuf> = OnceLock::new();

/// The folder the log is written in, once [`start`]ed.
pub fn started_in() -> Option<&'static Path> {
    DIR.get().map(PathBuf::as_path)
}

/// What the last crash left, whichever run it was (the log is on).
pub fn last_crash() -> Option<&'static str> {
    LAST_CRASH
        .get()
        .and_then(|crash| crash.as_ref())
        .map(|crash| crash.text.as_str())
}

/// Whether the run before this one crashed.
pub fn crashed_last_run() -> bool {
    LAST_CRASH
        .get()
        .and_then(|crash| crash.as_ref())
        .is_some_and(|crash| crash.fresh)
}

/// Starts the log for the app: the folder made, the last run's crash
/// taken, a line for this launch, the panic hook and the signal handlers
/// in place. Without a home folder, or when the folder cannot be made,
/// nothing is kept and the app runs as before.
pub fn start() {
    let Some(dir) = dir() else {
        return;
    };
    if let Err(why) = start_in(&dir) {
        eprintln!("wibble: no log is kept: {why}");
    }
}

/// [`start`] in `dir` (a test's own folder). Once per process. A log
/// file that cannot be written (the folder can) is an error said once,
/// and the rest still stands: the last crash is known, a panic and a
/// signal still leave theirs for the next launch.
pub fn start_in(dir: &Path) -> io::Result<()> {
    if DIR.get().is_some() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let who = Who::here();
    let mac = Mac::here();
    let line = format!("== {} Wibble {VERSION}, {} ==\n", now(), mac.line());
    let _ = LAST_CRASH.set(take_crash(dir));
    let launched = append(dir, &line, MAX_BYTES);
    let _ = DIR.set(dir.to_path_buf());
    if let Ok(mut sink) = SINK.lock() {
        *sink = Some(Sink {
            dir: dir.to_path_buf(),
            who: who.clone(),
            last: String::new(),
            again: 0,
            written: 0,
        });
    }
    hook(dir.to_path_buf(), mac, who);
    signals::watch(dir, &signals::FATAL);
    launched
}

/// A panic writes itself to the log before the hook already there runs.
fn hook(dir: PathBuf, mac: Mac, who: Who) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|text| text.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "a panic without words".to_string());
        let place = info.location().map_or_else(
            || "?".to_string(),
            |at| format!("{}:{}", at.file(), at.line()),
        );
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let trace = std::backtrace::Backtrace::force_capture().to_string();
        let text = crash_text(&now(), &mac, &thread, &place, &message, &trace, &who);
        let _ = record_crash(&dir, &text);
        before(info);
    }));
}

/// A warning: on stderr as `wibble: …`, and in the log once [`start`]ed.
pub fn warned(args: fmt::Arguments<'_>) {
    let line = args.to_string();
    eprintln!("wibble: {line}");
    keep(&line);
}

/// A line for the log alone (the app quitting).
pub fn note(line: &str) {
    let Some(dir) = started_in() else {
        return;
    };
    let _ = append(dir, &format!("{} note   {line}\n", now()), MAX_BYTES);
}

fn keep(line: &str) {
    // The panic hook never takes this lock, so waiting for it is safe; a
    // lock a panic poisoned is taken all the same.
    let mut sink = SINK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(sink) = sink.as_mut() else {
        return;
    };
    if let Some(text) = sink.take(line, &now()) {
        let _ = append(&sink.dir, &text, MAX_BYTES);
    }
}

/// Prints a warning as `eprintln!("wibble: …")` did, and keeps it in the
/// log: `log::warning!("the note was not saved: {why}")`.
macro_rules! warning {
    ($($arg:tt)*) => {
        $crate::log::warned(format_args!($($arg)*))
    };
}
pub(crate) use warning;

/// The signals a process dies on, noted before it does: a crash that is
/// not a panic (a fault in a system library, an Objective-C exception)
/// still leaves its trace.
pub mod signals {
    use super::{CRASH, CString, FILE, OnceLock, OsStrExt, Path};

    /// Illegal instruction, trap, abort, arithmetic, bus error, bad access.
    pub const FATAL: [libc::c_int; 6] = [
        libc::SIGILL,
        libc::SIGTRAP,
        libc::SIGABRT,
        libc::SIGFPE,
        libc::SIGBUS,
        libc::SIGSEGV,
    ];

    /// The two files a signal is noted in, as C paths made beforehand: a
    /// handler may not allocate.
    static PATHS: OnceLock<[CString; 2]> = OnceLock::new();

    /// Notes each of `signals` in the log and the crash file of `dir`
    /// when it comes, then lets it do what it does.
    pub fn watch(dir: &Path, signals: &[libc::c_int]) {
        let path = |name: &str| CString::new(dir.join(name).as_os_str().as_bytes());
        let (Ok(log), Ok(crash)) = (path(FILE), path(CRASH)) else {
            return;
        };
        // The first folder stays: one log per process.
        let _ = PATHS.set([log, crash]);
        for signal in signals {
            // SAFETY: `caught` only calls what a signal handler may (open,
            // write, close, signal, raise), and the action is zeroed
            // before its fields are set.
            unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                action.sa_sigaction = caught as *const () as usize;
                action.sa_flags = libc::SA_ONSTACK;
                libc::sigemptyset(&mut action.sa_mask);
                libc::sigaction(*signal, &action, std::ptr::null_mut());
            }
        }
    }

    /// The handler: the note, then the signal's own effect again (the
    /// default one: macOS still writes its crash report). It is raised
    /// again whatever it is: a fault would come again by itself as its
    /// instruction runs again, but a signal sent from outside (`kill
    /// -SEGV`) or an abort would not, and the app would go on with a
    /// crash noted that never ended it.
    extern "C" fn caught(signal: libc::c_int) {
        note(signal);
        // SAFETY: both are allowed in a handler. The signal is held
        // while its handler runs, and comes with its default action as
        // the handler returns.
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
    }

    /// `stopped on signal <n>` added to both files, with nothing a
    /// handler may not do: no allocation, no lock.
    pub fn note(signal: libc::c_int) {
        let Some(paths) = PATHS.get() else {
            return;
        };
        const LEAD: &[u8] = b"-- stopped on signal ";
        let mut line = [0u8; 40];
        let mut len = LEAD.len();
        line[..len].copy_from_slice(LEAD);
        let number = signal.clamp(0, 999) as u32;
        let digits = [number / 100, number / 10 % 10, number % 10];
        let mut started = false;
        for (at, digit) in digits.iter().enumerate() {
            if *digit != 0 || started || at == 2 {
                started = true;
                line[len] = b'0' + *digit as u8;
                len += 1;
            }
        }
        line[len] = b'\n';
        len += 1;
        for path in paths {
            // SAFETY: `path` is a C string that lives as long as the
            // process, `line` holds `len` bytes; open, write and close
            // may be called from a handler.
            unsafe {
                let file = libc::open(
                    path.as_ptr(),
                    libc::O_WRONLY | libc::O_CREAT | libc::O_APPEND,
                    0o600 as libc::c_uint,
                );
                if file >= 0 {
                    libc::write(file, line.as_ptr().cast(), len);
                    libc::close(file);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
