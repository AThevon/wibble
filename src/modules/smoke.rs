//! One reading of each source that macOS gives without asking the user
//! anything, as text, through the same code the modules run: for
//! `examples/jelly_sources.rs`, a smoke check on a real Mac. Nothing here
//! asks for a permission: no AppleScript, no calendar or contacts, no
//! keychain, no browser data. The Focus database is only tried as the module
//! tries it (refused without Full Disk Access, which macOS never asks for).

use std::io::ErrorKind;
use std::path::PathBuf;

use super::calls::devices;
use super::focus::{ASSERTIONS, SIGNAL_FILE, state};
use super::music::notices::Listener;
use super::music::players::Player;
use super::sensing;

/// Seconds since the last input (presence).
pub fn idle() -> String {
    match super::presence::idle_seconds() {
        Some(seconds) => format!("{seconds:.1} s since the last input"),
        None => "no answer".into(),
    }
}

/// The microphone and the camera, and who holds them (calls).
pub fn devices() -> String {
    let microphone = match devices::microphone() {
        None => "no answer".to_string(),
        Some(mic) => {
            let users: Vec<String> = mic
                .users
                .iter()
                .map(|user| {
                    if user.name.is_empty() {
                        user.id.clone()
                    } else {
                        format!("{} ({})", user.name, user.id)
                    }
                })
                .collect();
            let state = if mic.in_use { "in use" } else { "free" };
            if users.is_empty() {
                state.to_string()
            } else {
                format!("{state}, held by {}", users.join(", "))
            }
        }
    };
    let camera = match devices::camera_in_use() {
        None => "no answer",
        Some(true) => "in use",
        Some(false) => "free",
    };
    format!("microphone {microphone}; camera {camera}")
}

/// The Focus, from the Shortcuts file and the Focus database (focus).
pub fn focus() -> String {
    let signal_path = sensing::support_dir().map(|dir| dir.join(SIGNAL_FILE));
    let signal = signal_path
        .as_ref()
        .and_then(|path| std::fs::read_to_string(path).ok());
    let database_path = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(ASSERTIONS));
    let (database, told) = match database_path.as_ref().map(std::fs::read_to_string) {
        None => (None, "no home folder".to_string()),
        Some(Ok(text)) => {
            let told = match state::parse_assertions(&text) {
                Some(on) => format!("read, Focus {}", on_off(on)),
                None => "read, but not understood".into(),
            };
            (Some(text), told)
        }
        Some(Err(error)) if error.kind() == ErrorKind::PermissionDenied => {
            (None, "refused (no Full Disk Access)".into())
        }
        Some(Err(error)) if error.kind() == ErrorKind::NotFound => (None, "missing".into()),
        Some(Err(error)) => (None, format!("unreadable: {error}")),
    };
    let file = match (&signal, &signal_path) {
        (Some(text), _) => format!("says {:?}", text.trim()),
        (None, Some(_)) => "absent".into(),
        (None, None) => "no support folder".into(),
    };
    let reading = state::reading(signal.as_deref(), database.as_deref());
    let verdict = match reading.on {
        Some(on) => format!("Focus {} ({:?})", on_off(on), reading.seen),
        None => "nothing tells".into(),
    };
    format!("{verdict}; file {file}; database {told}")
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// The app in front (apps).
pub fn frontmost() -> String {
    super::apps::frontmost().unwrap_or_else(|| "none with a bundle id".into())
}

/// Which players run (music).
pub fn players() -> String {
    Player::ALL
        .iter()
        .map(|player| {
            let running = if sensing::app_running(player.bundle_id()) {
                "running"
            } else {
                "not running"
            };
            format!("{player:?} {running}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Starts hearing the players' notices, as the music module does. Call it
/// on the main thread, then run its run loop.
pub fn listen() -> Listener {
    Listener::start()
}

/// What `listener` heard (music).
pub fn heard(listener: &Listener) -> String {
    let notices = listener.drain();
    if notices.is_empty() {
        return "no notice (nothing started, paused or changed track)".into();
    }
    notices
        .iter()
        .map(|notice| {
            format!(
                "{:?} {} {}",
                notice.player,
                if notice.playing { "plays" } else { "stops" },
                notice.track.as_deref().unwrap_or("(no track id)")
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}
