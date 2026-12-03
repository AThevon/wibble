//! "Move to Applications": opened straight from its disk image, or run
//! by macOS from a temporary copy (App Translocation), Wibble offers once
//! to copy itself to the Applications folder and open again from there.
//! From where it is it cannot update itself (Sparkle needs the app in a
//! place it can replace it) nor open at login, and the alert says so.
//!
//! The question comes at launch, before the core exists and before
//! anything is saved, as a plain macOS alert (`ui::alert`). "Not now" is
//! remembered under `install` in `settings.json`: it is not asked again,
//! and Settings › General › Updates keeps a line about it with a button
//! that asks again. Whether to ask is pure ([`offers`]); the move itself
//! is `crate::install`'s. Before it, the other copies of Wibble still
//! running (an older one already in Applications) are asked to quit
//! ([`quit_others`]): one left running would go on from the bundle the
//! move replaces, and the new copy's launch would only bring it forward.

use std::path::PathBuf;

use objc2::MainThreadMarker;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSBundle;
use serde::{Deserialize, Serialize};

use crate::i18n::{self, Lang, Tr};
use crate::install::{self, Running, Seat};
use crate::prefs::Prefs;
use crate::ui::alert;

use super::core::Core;

/// Where it is kept in `settings.json`.
const KEY: &str = "install";

/// What is remembered of the offer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Saved {
    /// The move was offered and put off: never asked again at launch.
    pub asked: bool,
}

/// Whether a launch from `seat` offers the move: only from a disk image
/// or a temporary copy, once, and never on a launch that keeps to itself
/// (`quiet`: a safe boot, a run with its own support folder).
pub(crate) fn offers(seat: Seat, asked: bool, quiet: bool) -> bool {
    seat.is_temporary() && !asked && !quiet
}

/// Whether an answer is remembered as "Not now": only the user's own. A
/// move that failed (a full disk, a folder that cannot be written) is
/// offered again at the next launch.
fn put_off(outcome: &Outcome) -> bool {
    *outcome == Outcome::PutOff
}

/// A launch that keeps to itself.
fn quiet() -> bool {
    crate::safe_boot::enabled() || crate::paths::support_moved()
}

/// What the user answered, and what came of it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Nothing was asked.
    NotAsked,
    /// "Not now".
    PutOff,
    /// The copy is in place and opens once this app has quit.
    Relaunching,
    /// The move failed; the user was told.
    Failed,
}

/// The alert's words for an app that is `seat`, moving to `folder`.
struct Words {
    title: String,
    body: String,
    yes: String,
    no: String,
}

/// `image`: the app came on a disk image (run from it, or from the copy
/// macOS made of it there).
fn words(tr: &Tr, image: bool, folder: &std::path::Path) -> Words {
    let why = if image {
        "core.move.why_image"
    } else {
        "core.move.why_translocated"
    };
    let own = folder != std::path::Path::new(install::APPLICATIONS);
    let to = if own {
        "core.move.to_own"
    } else {
        "core.move.to_all"
    };
    Words {
        title: tr.get("core.move.title").to_string(),
        body: format!(
            "{} {} {}",
            tr.get(why),
            tr.get("core.move.cannot"),
            tr.get(to)
        ),
        yes: tr.get("core.move.yes").to_string(),
        no: tr.get("core.move.no").to_string(),
    }
}

/// The folder this user's copy goes to.
fn folder() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    install::destination(
        install::writable(std::path::Path::new(install::APPLICATIONS)),
        home.as_deref(),
    )
}

/// Asks, and moves on a yes. Main thread; it waits for the answer.
fn ask(mtm: MainThreadMarker, tr: &Tr, running: &Running) -> Outcome {
    let (Some(bundle), Some(folder)) = (running.bundle.as_deref(), folder()) else {
        return Outcome::NotAsked;
    };
    let image = running.seat == Seat::DiskImage || running.volume.is_some();
    let words = words(tr, image, &folder);
    if alert::ask(mtm, &words.title, &words.body, &[&words.yes, &words.no]) != 0 {
        return Outcome::PutOff;
    }
    quit_others();
    let moved = install::move_to(bundle, &folder, &install::ditto)
        .map_err(|why| why.to_string())
        .and_then(|app| {
            install::relaunch(&app, running.volume.as_deref()).map_err(|why| why.to_string())
        });
    match moved {
        Ok(()) => Outcome::Relaunching,
        Err(why) => {
            crate::log::warning!("the move to Applications failed: {why}");
            alert::ask(
                mtm,
                tr.get("core.move.failed"),
                &tr.with("core.move.failed_body", &[("why", &why)]),
                &[tr.get("core.move.ok")],
            );
            Outcome::Failed
        }
    }
}

/// Asks every other running copy of Wibble (the same bundle identifier,
/// another process) to quit, and waits a moment for them to end
/// ([`install::OTHERS_QUIT_WAIT`]). A copy still running after that is
/// left alone and the move goes on.
fn quit_others() {
    let Some(id) = NSBundle::mainBundle().bundleIdentifier() else {
        return;
    };
    let me = std::process::id() as libc::pid_t;
    let mut asked = Vec::new();
    for app in NSRunningApplication::runningApplicationsWithBundleIdentifier(&id).iter() {
        let pid = app.processIdentifier();
        if pid != me {
            app.terminate();
            asked.push(pid);
        }
    }
    if asked.is_empty() {
        return;
    }
    if !install::wait_for_end(&asked, install::OTHERS_QUIT_WAIT, &install::alive) {
        crate::log::warning!("another Wibble did not quit before the move");
    }
}

/// At launch, before the core: the offer, when this launch makes it. On
/// a yes that worked the process ends here (nothing was started, nothing
/// saved) and the copy opens. True when the user put it off: to be
/// remembered once the modules have started ([`Core::remember_put_off`]),
/// so that a first launch still reads as one. A move that failed is not
/// a "Not now": the next launch asks again.
pub(crate) fn at_launch(mtm: MainThreadMarker) -> bool {
    let running = install::running();
    if !running.seat.is_temporary() || quiet() {
        return false;
    }
    let prefs = Prefs::default_path().map_or_else(Prefs::in_memory, Prefs::open);
    let (saved, _) = prefs.read::<Saved>(KEY);
    if !offers(running.seat, saved.asked, quiet()) {
        return false;
    }
    let lang = crate::env::var(i18n::LANG_VAR)
        .as_deref()
        .and_then(Lang::from_code)
        .unwrap_or_else(Lang::system);
    let tr = Tr::new(lang, &[&i18n::core::STRINGS]);
    match ask(mtm, &tr, running) {
        Outcome::Relaunching => std::process::exit(0),
        outcome => put_off(&outcome),
    }
}

impl Core {
    /// The offer was put off at launch: not asked again.
    pub(crate) fn remember_put_off(&mut self) {
        if let Err(why) = self.prefs.write(KEY, &Saved { asked: true }) {
            crate::log::warning!("the answer about Applications was not saved: {why}");
        }
    }

    /// Settings' "Move to Applications…" (the `updates` module's button,
    /// shown only from a disk image or a temporary copy): the question
    /// again, now. On a yes that worked, Wibble quits and the copy opens.
    pub(crate) fn offer_move(&mut self) {
        let running = install::running();
        if !running.seat.is_temporary() || quiet() {
            return;
        }
        self.pocket.hide();
        self.detail.hide();
        if ask(self.main_thread, &self.tr, running) == Outcome::Relaunching {
            self.quit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_offered_once_from_a_disk_image_or_a_temporary_copy_only() {
        for seat in [Seat::DiskImage, Seat::Translocated] {
            assert!(offers(seat, false, false), "{seat:?}");
            assert!(!offers(seat, true, false), "{seat:?}: put off once");
            assert!(!offers(seat, false, true), "{seat:?}: a safe boot");
        }
        for seat in [Seat::Loose, Seat::Installed, Seat::Elsewhere] {
            assert!(!offers(seat, false, false), "{seat:?}");
        }
    }

    #[test]
    fn a_test_run_never_asks() {
        // No bundle around a test: nothing to move, nobody asked.
        assert_eq!(install::seat(), Seat::Loose);
        assert!(!offers(install::seat(), false, false));
    }

    #[test]
    fn the_alert_says_why_what_is_lost_and_where_it_goes() {
        for lang in [Lang::En, Lang::Fr] {
            let tr = Tr::new(lang, &[&i18n::core::STRINGS]);
            for image in [true, false] {
                for folder in ["/Applications", "/Users/me/Applications"] {
                    let words = words(&tr, image, std::path::Path::new(folder));
                    let all = format!("{} {} {} {}", words.title, words.body, words.yes, words.no);
                    assert!(!all.contains("core."), "{all}");
                    assert!(!all.contains('\u{2014}'), "{all}");
                }
            }
        }
        let tr = Tr::new(Lang::En, &[&i18n::core::STRINGS]);
        let image = words(&tr, true, std::path::Path::new("/Applications"));
        assert!(image.body.contains("disk image"), "{}", image.body);
        assert!(
            image.body.contains("cannot update itself"),
            "{}",
            image.body
        );
        assert!(image.body.contains("open at login"), "{}", image.body);
        assert_eq!(image.yes, "Move to Applications");
        assert_eq!(image.no, "Not now");
        let copy = words(&tr, false, std::path::Path::new("/Users/me/Applications"));
        assert!(
            copy.body.contains("opened before being moved"),
            "{}",
            copy.body
        );
        assert!(
            copy.body.contains("your Applications folder"),
            "{}",
            copy.body
        );
    }

    #[test]
    fn only_a_not_now_is_remembered_never_a_move_that_failed() {
        assert!(put_off(&Outcome::PutOff));
        for outcome in [Outcome::Failed, Outcome::NotAsked, Outcome::Relaunching] {
            assert!(!put_off(&outcome), "{outcome:?}");
        }
    }

    #[test]
    fn what_is_saved_reads_back_and_starts_unasked() {
        let mut prefs = Prefs::in_memory();
        let (saved, _) = prefs.read::<Saved>(KEY);
        assert!(!saved.asked);
        prefs.write(KEY, &Saved { asked: true }).unwrap();
        let (saved, _) = prefs.read::<Saved>(KEY);
        assert!(saved.asked);
    }
}
