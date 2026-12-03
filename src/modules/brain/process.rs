//! A command run for an engine: its input on stdin (never in its
//! arguments, where other processes could read it), its output read line
//! by line as it comes, stopped after a time limit or when its [`Stop`]
//! is pulled (the question it answers dropped, the brain turned off).

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

/// Stops a command from another thread: its whole process group is
/// killed, at once if it runs, before it starts otherwise. Clones share it.
#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<Mutex<Stopping>>);

#[derive(Debug, Default)]
struct Stopping {
    stopped: bool,
    /// The process group of the command running, while it is ours.
    group: Option<libc::pid_t>,
}

impl Stop {
    fn state(&self) -> std::sync::MutexGuard<'_, Stopping> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Kills what runs, and anything started after.
    pub fn stop(&self) {
        let mut state = self.state();
        state.stopped = true;
        if let Some(group) = state.group.take() {
            kill_group(group);
        }
    }

    pub fn is_stopped(&self) -> bool {
        self.state().stopped
    }

    /// `group` started: false when it was stopped before, and is killed.
    fn started(&self, group: libc::pid_t) -> bool {
        let mut state = self.state();
        if state.stopped {
            kill_group(group);
            return false;
        }
        state.group = Some(group);
        true
    }

    /// The command was reaped: its group is no longer ours to kill.
    fn ended(&self) {
        self.state().group = None;
    }
}

fn kill_group(group: libc::pid_t) {
    // SAFETY: a plain signal to the process group of a child we started
    // and have not reaped yet (`Stop::ended` comes right after `wait`).
    unsafe { libc::kill(-group, libc::SIGKILL) };
}

/// How a command ended.
#[derive(Debug, PartialEq, Eq)]
pub struct Ended {
    /// It exited with 0.
    pub ok: bool,
    /// Its last words on stderr, trimmed.
    pub stderr: String,
    /// It ran out of time and was stopped.
    pub timed_out: bool,
    /// Its `Stop` was pulled before it ended.
    pub stopped: bool,
    /// It printed more than [`MAX_OUTPUT`] and was stopped there.
    pub cut: bool,
}

/// The most a command may print on stdout, in bytes.
pub const MAX_OUTPUT: usize = 1 << 20;
/// What is kept of its stderr, in bytes: its end.
const STDERR_KEPT: usize = 8 * 1024;

/// Runs `program` with `args` in `dir` (with `env` over the app's own
/// environment: a name with a value is set, one with `None` is taken out,
/// whatever the app was started with), writes `input` to its stdin, hands
/// each line it prints to `line`, and stops it after `limit` or when
/// `stop` is pulled.
#[allow(clippy::too_many_arguments)]
pub fn run(
    program: &Path,
    args: &[String],
    input: &str,
    dir: Option<&Path>,
    env: &[(&str, Option<&str>)],
    limit: Duration,
    stop: &Stop,
    line: &mut dyn FnMut(&str),
) -> Result<Ended, String> {
    run_within(
        program,
        args,
        input,
        dir,
        env,
        limit,
        MAX_OUTPUT,
        stop,
        false,
        &mut |text| {
            line(text);
            false
        },
    )
}

/// [`run`] for a command that answers what it reads: its input stays open
/// until `line` says the answer came (or it ends), so it does not leave
/// before answering.
#[allow(clippy::too_many_arguments)]
pub fn converse(
    program: &Path,
    args: &[String],
    input: &str,
    dir: Option<&Path>,
    env: &[(&str, Option<&str>)],
    limit: Duration,
    stop: &Stop,
    line: &mut dyn FnMut(&str) -> bool,
) -> Result<Ended, String> {
    run_within(
        program, args, input, dir, env, limit, MAX_OUTPUT, stop, true, line,
    )
}

/// [`run`] for a command that reports as it goes for a long while (a
/// model being downloaded, a line per step): it may print any amount,
/// each line handed over and let go.
pub fn run_long(
    program: &Path,
    args: &[String],
    input: &str,
    limit: Duration,
    stop: &Stop,
    line: &mut dyn FnMut(&str),
) -> Result<Ended, String> {
    run_within(
        program,
        args,
        input,
        None,
        &[],
        limit,
        usize::MAX,
        stop,
        false,
        &mut |text| {
            line(text);
            false
        },
    )
}

/// [`run`], stopped once it printed more than `most` bytes; with `hold`,
/// its input is closed only once `line` gives `true`.
#[allow(clippy::too_many_arguments)]
fn run_within(
    program: &Path,
    args: &[String],
    input: &str,
    dir: Option<&Path>,
    env: &[(&str, Option<&str>)],
    limit: Duration,
    most: usize,
    stop: &Stop,
    hold: bool,
    line: &mut dyn FnMut(&str) -> bool,
) -> Result<Ended, String> {
    if stop.is_stopped() {
        return Err("stopped".to_string());
    }
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Its own process group, so a stop reaches what it started too.
        .process_group(0);
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    for (name, value) in env {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("{}: {e}", program.display()))?;
    let pid = child.id() as libc::pid_t;
    stop.started(pid);
    let (done, finished) = mpsc::channel::<()>();
    let watchdog = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            if finished.recv_timeout(limit) == Err(mpsc::RecvTimeoutError::Timeout) {
                stop.stop();
                return true;
            }
            false
        })
    };
    let (release, released) = mpsc::channel::<()>();
    let mut release = hold.then_some(release);
    if let Some(mut stdin) = child.stdin.take() {
        let input = input.to_string();
        std::thread::spawn(move || {
            let _ = stdin.write_all(input.as_bytes());
            let _ = stdin.flush();
            // Held open until the sender goes (at once without `hold`).
            let _ = released.recv();
        });
    }
    let stderr_reader = child.stderr.take().map(|stderr| {
        std::thread::spawn(move || {
            // All of it is read (a full pipe would block the command), only
            // its end kept.
            let mut kept: Vec<u8> = Vec::new();
            let mut chunk = [0u8; 4096];
            let mut stderr = stderr;
            loop {
                match stderr.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        kept.extend_from_slice(&chunk[..n]);
                        let extra = kept.len().saturating_sub(STDERR_KEPT);
                        kept.drain(..extra);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => break,
                }
            }
            String::from_utf8_lossy(&kept).into_owned()
        })
    });
    let mut cut = false;
    if let Some(stdout) = child.stdout.take() {
        let mut reader = BufReader::new(stdout);
        let mut total = 0usize;
        let mut bytes: Vec<u8> = Vec::new();
        loop {
            bytes.clear();
            // A line never grows past what is left of the output allowed.
            let room = (most.saturating_sub(total) as u64).saturating_add(1);
            match (&mut reader).take(room).read_until(b'\n', &mut bytes) {
                Ok(0) => break,
                Ok(n) => {
                    total = total.saturating_add(n);
                    if total > most {
                        // Far more than an answer: stopped, and said so.
                        kill_group(pid);
                        cut = true;
                        break;
                    }
                    let text = String::from_utf8_lossy(&bytes);
                    let text = text.strip_suffix('\n').unwrap_or(&text);
                    if line(text.strip_suffix('\r').unwrap_or(text)) {
                        release = None;
                    }
                    // Stopped (by the user, the time limit or the line
                    // itself): its group is killed, nothing more is read.
                    // Waiting for the end of its output could last as long
                    // as any other process holding the pipe, one spawned
                    // elsewhere at that very moment among them (macOS
                    // makes a pipe, then marks it close-on-exec).
                    if stop.is_stopped() {
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    }
    drop(release);
    let status = child.wait();
    stop.ended();
    let _ = done.send(());
    let status = status.map_err(|e| e.to_string())?;
    let timed_out = watchdog.join().unwrap_or(false);
    // Stopped, its errors are not wanted: never waited for either.
    let stderr = stderr_reader
        .filter(|_| !stop.is_stopped())
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default();
    let stderr: String = stderr
        .trim()
        .chars()
        .rev()
        .take(400)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let stopped = !timed_out && stop.is_stopped();
    Ok(Ended {
        ok: status.success() && !timed_out && !stopped && !cut,
        stderr,
        timed_out,
        stopped,
        cut,
    })
}
