use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use super::sparkle::{Found, Updater};
use super::{AUTOMATIC, CHECK, MOVE, Updates, UpdatesPrefs, VERSION};
use crate::install::Seat;
use crate::module::{Gesture, MenuItem, MenuKind, MenuPlace, Module, Part, Value};
use crate::modules::testing::{TestHost, outline, press};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Call {
    Automatic(bool),
    Check,
}

/// An updater that is never real: it records what was asked.
#[derive(Clone, Default)]
struct Fake {
    calls: Rc<RefCell<Vec<Call>>>,
    shown: Rc<RefCell<bool>>,
}

impl Updater for Fake {
    fn set_automatic(&mut self, on: bool) {
        self.calls.borrow_mut().push(Call::Automatic(on));
    }

    fn check(&mut self) {
        self.calls.borrow_mut().push(Call::Check);
    }

    fn shown(&mut self) -> bool {
        std::mem::take(&mut *self.shown.borrow_mut())
    }
}

/// What the finder was asked: `(automatic, safe)`.
type Asked = Rc<RefCell<Vec<(bool, bool)>>>;

/// A module whose finder answers `found` (a running fake when `None`).
fn started(found: Option<fn() -> Found>, fake: &Fake, host: &mut TestHost) -> (Updates, Asked) {
    started_from(Seat::Installed, found, fake, host)
}

/// The same, for an app that runs from `seat`.
fn started_from(
    seat: Seat,
    found: Option<fn() -> Found>,
    fake: &Fake,
    host: &mut TestHost,
) -> (Updates, Asked) {
    let asked: Asked = Rc::default();
    let record = Rc::clone(&asked);
    let fake = fake.clone();
    let mut updates = Updates::with_finder(
        Box::new(move |automatic, safe| {
            record.borrow_mut().push((automatic, safe));
            match found {
                Some(found) => found(),
                None => Found::Running {
                    version: "2.10.1".to_string(),
                    updater: Box::new(fake.clone()),
                },
            }
        }),
        seat,
    );
    updates.start(host);
    (updates, asked)
}

#[test]
fn from_a_disk_image_or_a_temporary_copy_it_says_no_update_can_install() {
    for seat in [Seat::DiskImage, Seat::Translocated] {
        let fake = Fake::default();
        let mut host = TestHost::new("updates");
        let (mut updates, _) = started_from(seat, None, &fake, &mut host);
        let text = outline(&updates.settings(&host.tr));
        assert!(
            text.contains(
                "Action move: Not in Applications yet | An update can’t install from here: move Wibble to Applications first. [Move to Applications…]"
            ),
            "{seat:?}: {text}"
        );
        // The button asks the core for the offer, and nothing else.
        press(&mut updates, &mut host, MOVE, Value::Press);
        assert_eq!(host.sheets, [crate::module::Sheet::Move], "{seat:?}");
        assert!(fake.calls.borrow().iter().all(|call| *call != Call::Check));
    }
    // Anywhere else, not a word of it.
    for seat in [Seat::Installed, Seat::Elsewhere, Seat::Loose] {
        let fake = Fake::default();
        let mut host = TestHost::new("updates");
        let (updates, _) = started_from(seat, None, &fake, &mut host);
        assert!(
            !outline(&updates.settings(&host.tr)).contains("move"),
            "{seat:?}"
        );
    }
}

#[test]
fn a_running_updater_offers_a_check_in_the_menu_and_on_the_page() {
    let fake = Fake::default();
    let mut host = TestHost::new("updates");
    let (updates, asked) = started(None, &fake, &mut host);
    assert!(asked.borrow()[0].0, "automatic by default");
    assert_eq!(
        updates.menu(&host.tr),
        [MenuItem {
            key: CHECK,
            title: "Check for updates…".to_string(),
            glyph: Some(crate::ui::creature_menu::Glyph::Icon(
                crate::module::Icon::Globe
            )),
            kind: MenuKind::Do,
            place: MenuPlace::More,
        }]
    );
    assert_eq!(
        outline(&updates.settings(&host.tr)),
        format!(
            "== Updates: Updates\n\
             Switch on=true automatic: Check for updates automatically | Once a day, Wibble asks wibble.pet whether a new version is out. Nothing about you goes with it.\n\
             Say: This is Wibble {VERSION}.\n\
             Press check: Check now\n"
        )
    );
    assert!(host.problems.iter().all(Option::is_none));
}

#[test]
fn the_switch_is_saved_and_told_to_sparkle_once() {
    let fake = Fake::default();
    let mut host = TestHost::new("updates");
    let (mut updates, _) = started(None, &fake, &mut host);
    press(&mut updates, &mut host, AUTOMATIC, Value::Set(false));
    press(&mut updates, &mut host, AUTOMATIC, Value::Set(false));
    assert_eq!(*fake.calls.borrow(), [Call::Automatic(false)]);
    let (saved, _) = host.prefs.read::<UpdatesPrefs>("updates");
    assert_eq!(saved, UpdatesPrefs { automatic: false });
    assert_eq!(host.changed, [Part::Settings]);
    // Saved off, it starts off.
    let mut again = TestHost::new("updates");
    again.prefs = host.prefs;
    let (updates, asked) = started(None, &fake, &mut again);
    assert_eq!(*asked.borrow(), [(false, false)]);
    assert!(outline(&updates.settings(&again.tr)).contains("Switch on=false automatic"));
}

#[test]
fn checking_asks_sparkle_and_a_shown_update_makes_it_curious() {
    let fake = Fake::default();
    let mut host = TestHost::new("updates");
    let (mut updates, _) = started(None, &fake, &mut host);
    press(&mut updates, &mut host, CHECK, Value::Press);
    assert_eq!(*fake.calls.borrow(), [Call::Check]);
    updates.poll(&mut host, Instant::now());
    assert!(host.gestures.is_empty());
    *fake.shown.borrow_mut() = true;
    updates.poll(&mut host, Instant::now());
    updates.poll(&mut host, Instant::now());
    assert_eq!(host.gestures, [Gesture::Curious]);
}

#[test]
fn without_sparkle_it_does_nothing_and_says_so() {
    let fake = Fake::default();
    let mut host = TestHost::new("updates");
    let (mut updates, _) = started(Some(|| Found::Missing), &fake, &mut host);
    assert!(updates.menu(&host.tr).is_empty());
    let page = outline(&updates.settings(&host.tr));
    assert!(
        page.ends_with(
            "Say: This build cannot update itself: it was made without the updater. The app \
             from Wibble's releases can.\n"
        ),
        "{page}"
    );
    press(&mut updates, &mut host, CHECK, Value::Press);
    press(&mut updates, &mut host, AUTOMATIC, Value::Set(false));
    assert!(fake.calls.borrow().is_empty());
    let (saved, _) = host.prefs.read::<UpdatesPrefs>("updates");
    assert!(!saved.automatic, "the choice is kept for a later build");
    assert!(host.problems.iter().all(Option::is_none));
}

#[test]
fn a_safe_boot_and_a_build_without_key_stay_idle() {
    let fake = Fake::default();
    for (found, said) in [
        (
            (|| Found::Idle {
                version: "2.10.1".to_string(),
            }) as fn() -> Found,
            "A safe boot: no update check until Wibble starts again.",
        ),
        (
            || Found::NoKey {
                version: "2.10.1".to_string(),
            },
            "This build cannot update itself: it carries no update key.",
        ),
    ] {
        let mut host = TestHost::new("updates");
        let (updates, _) = started(Some(found), &fake, &mut host);
        assert!(updates.menu(&host.tr).is_empty());
        assert!(outline(&updates.settings(&host.tr)).ends_with(&format!("Say: {said}\n")));
        assert!(host.problems.iter().all(Option::is_none));
    }
}

#[test]
fn a_broken_updater_is_a_problem() {
    let fake = Fake::default();
    let mut host = TestHost::new("updates");
    let (updates, _) = started(
        Some(|| Found::Broken("The provided EdDSA key could not be decoded.".to_string())),
        &fake,
        &mut host,
    );
    assert_eq!(
        host.problems,
        [Some(
            "The updater could not start (The provided EdDSA key could not be decoded.)."
                .to_string()
        )]
    );
    assert!(updates.menu(&host.tr).is_empty());
}

#[test]
fn the_real_finder_finds_nothing_from_the_checkout() {
    // The test binary has no Frameworks folder beside it.
    let mut host = TestHost::new("updates");
    let mut updates = Updates::new();
    updates.start(&mut host);
    assert!(matches!(updates.found, Found::Missing));
}

#[test]
fn french_checks_in_french() {
    let fake = Fake::default();
    let mut host = TestHost::new("updates").french();
    let (updates, _) = started(None, &fake, &mut host);
    assert_eq!(
        updates.menu(&host.tr)[0].title,
        "Rechercher les mises à jour…"
    );
    let page = outline(&updates.settings(&host.tr));
    assert!(
        page.contains("Switch on=true automatic: Rechercher les mises à jour automatiquement"),
        "{page}"
    );
    assert!(page.contains("== Updates: Mises à jour"), "{page}");
    assert!(!page.contains("updates."), "a key without its text: {page}");
}
