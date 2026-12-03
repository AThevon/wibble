use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use super::service::{Service, Status, allowed};
use super::{ITEMS, Login, OPEN};
use crate::install::Seat;
use crate::module::{Control, Module, Page, Part, Value};
use crate::modules::testing::{TestHost, find, outline, press};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Call {
    Register,
    Unregister,
    OpenSettings,
}

/// A login item that is never macOS's: it records what was asked and
/// answers as it is told to.
#[derive(Clone)]
struct Fake {
    status: Rc<RefCell<Status>>,
    calls: Rc<RefCell<Vec<Call>>>,
    /// What a registration leaves it in (`Err`: macOS refuses).
    registers_to: Rc<RefCell<Result<Status, String>>>,
}

impl Fake {
    fn new(status: Status) -> Fake {
        Fake {
            status: Rc::new(RefCell::new(status)),
            calls: Rc::default(),
            registers_to: Rc::new(RefCell::new(Ok(Status::On))),
        }
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.borrow().clone()
    }
}

impl Service for Fake {
    fn status(&self) -> Status {
        *self.status.borrow()
    }

    fn register(&mut self) -> Result<(), String> {
        self.calls.borrow_mut().push(Call::Register);
        let to = self.registers_to.borrow().clone()?;
        *self.status.borrow_mut() = to;
        Ok(())
    }

    fn unregister(&mut self) -> Result<(), String> {
        self.calls.borrow_mut().push(Call::Unregister);
        *self.status.borrow_mut() = Status::Off;
        Ok(())
    }

    fn open_settings(&self) {
        self.calls.borrow_mut().push(Call::OpenSettings);
    }
}

fn started(fake: &Fake, seat: Seat) -> (Login, TestHost) {
    let mut host = TestHost::new("login");
    let mut login = Login::with(Box::new(fake.clone()), seat);
    login.start(&mut host);
    (login, host)
}

fn switch(login: &Login, host: &TestHost) -> Option<bool> {
    match find(&login.settings(&host.tr), OPEN) {
        Some(Control::Switch { on, .. }) => Some(*on),
        _ => None,
    }
}

#[test]
fn it_is_off_until_asked_and_nothing_is_registered_before() {
    let fake = Fake::new(Status::Off);
    let (mut login, mut host) = started(&fake, Seat::Installed);
    assert_eq!(switch(&login, &host), Some(false));
    assert!(fake.calls().is_empty(), "starting registers nothing");
    assert_eq!(
        outline(&login.settings(&host.tr)),
        "== Startup: Open at login\n\
         Switch on=false open: Open Wibble at login\n"
    );
    press(&mut login, &mut host, OPEN, Value::Set(true));
    assert_eq!(fake.calls(), [Call::Register]);
    assert_eq!(switch(&login, &host), Some(true));
    assert!(host.changed.contains(&Part::Settings));
    // Said again, nothing more is asked of macOS.
    press(&mut login, &mut host, OPEN, Value::Set(true));
    assert_eq!(fake.calls(), [Call::Register]);
    press(&mut login, &mut host, OPEN, Value::Set(false));
    assert_eq!(fake.calls(), [Call::Register, Call::Unregister]);
    assert_eq!(switch(&login, &host), Some(false));
}

#[test]
fn held_for_approval_it_says_where_to_allow_it() {
    let fake = Fake::new(Status::Off);
    *fake.registers_to.borrow_mut() = Ok(Status::NeedsApproval);
    let (mut login, mut host) = started(&fake, Seat::Installed);
    press(&mut login, &mut host, OPEN, Value::Set(true));
    // The switch stays as asked; a row says what macOS waits for.
    assert_eq!(switch(&login, &host), Some(true));
    let text = outline(&login.settings(&host.tr));
    assert!(text.contains("macOS is waiting for you"), "{text}");
    assert!(text.contains("Login Items, turn Wibble on"), "{text}");
    press(&mut login, &mut host, ITEMS, Value::Press);
    assert_eq!(fake.calls(), [Call::Register, Call::OpenSettings]);
    // Allowed in System Settings: seen as the page opens again.
    *fake.status.borrow_mut() = Status::On;
    host.changed.clear();
    host.page_shown = Some(Page::Startup);
    login.poll(&mut host, Instant::now());
    assert_eq!(host.changed, [Part::Settings]);
    assert!(find(&login.settings(&host.tr), ITEMS).is_none());
    // While the page stays on view, macOS is not asked again.
    *fake.status.borrow_mut() = Status::Off;
    host.changed.clear();
    login.poll(&mut host, Instant::now());
    assert!(host.changed.is_empty());
    assert_eq!(switch(&login, &host), Some(true));
    // Closed and opened: read again.
    host.page_shown = None;
    login.poll(&mut host, Instant::now());
    host.page_shown = Some(Page::Startup);
    login.poll(&mut host, Instant::now());
    assert_eq!(switch(&login, &host), Some(false));
}

#[test]
fn a_change_made_in_system_settings_shows_before_the_next_one() {
    // Turned on here, then removed in System Settings: turning it on again
    // registers again rather than believing the old answer.
    let fake = Fake::new(Status::On);
    let (mut login, mut host) = started(&fake, Seat::Installed);
    *fake.status.borrow_mut() = Status::Off;
    press(&mut login, &mut host, OPEN, Value::Set(true));
    assert_eq!(fake.calls(), [Call::Register]);
}

#[test]
fn a_refusal_is_said_and_the_switch_stays_off() {
    let fake = Fake::new(Status::Off);
    *fake.registers_to.borrow_mut() = Err("Operation not permitted".to_string());
    let (mut login, mut host) = started(&fake, Seat::Installed);
    press(&mut login, &mut host, OPEN, Value::Set(true));
    assert_eq!(switch(&login, &host), Some(false));
    let text = outline(&login.settings(&host.tr));
    assert!(
        text.contains("macOS refused the change (Operation not permitted)."),
        "{text}"
    );
    // The next change that goes through clears it.
    *fake.registers_to.borrow_mut() = Ok(Status::On);
    press(&mut login, &mut host, OPEN, Value::Set(true));
    assert!(!outline(&login.settings(&host.tr)).contains("refused"));
}

#[test]
fn outside_applications_there_is_no_switch_and_macos_is_never_asked() {
    for (seat, says) in [
        (Seat::Loose, "runs from the checkout"),
        (Seat::DiskImage, "runs from its disk image"),
        (Seat::Translocated, "a temporary copy macOS made"),
        (Seat::Elsewhere, "once it is in your Applications folder"),
    ] {
        // Even a login item macOS would call enabled.
        let fake = Fake::new(Status::On);
        let (mut login, mut host) = started(&fake, seat);
        assert_eq!(switch(&login, &host), None, "{seat:?}");
        let text = outline(&login.settings(&host.tr));
        assert!(text.contains(says), "{seat:?}: {text}");
        press(&mut login, &mut host, OPEN, Value::Set(true));
        press(&mut login, &mut host, OPEN, Value::Set(false));
        assert!(fake.calls().is_empty(), "{seat:?}");
    }
}

#[test]
fn an_app_macos_does_not_find_still_gets_its_switch_and_asking_tells() {
    // What macOS also answers for an app it was never asked about: the
    // switch is there, off, with not a word against the app.
    let fake = Fake::new(Status::NotFound);
    let (mut login, mut host) = started(&fake, Seat::Installed);
    assert_eq!(switch(&login, &host), Some(false));
    assert!(!outline(&login.settings(&host.tr)).contains("does not see Wibble"));
    press(&mut login, &mut host, OPEN, Value::Set(true));
    assert_eq!(fake.calls(), [Call::Register]);
    assert_eq!(switch(&login, &host), Some(true));
    assert!(!outline(&login.settings(&host.tr)).contains("does not see Wibble"));
}

#[test]
fn refused_and_still_not_found_it_says_what_to_check() {
    let fake = Fake::new(Status::NotFound);
    *fake.registers_to.borrow_mut() = Err("Operation not permitted".to_string());
    let (mut login, mut host) = started(&fake, Seat::Installed);
    press(&mut login, &mut host, OPEN, Value::Set(true));
    assert_eq!(switch(&login, &host), Some(false));
    let text = outline(&login.settings(&host.tr));
    assert!(text.contains("macOS refused the change"), "{text}");
    assert!(text.contains("does not see Wibble"), "{text}");
}

#[test]
fn only_the_installed_app_on_a_plain_launch_reaches_macos() {
    assert!(allowed(Seat::Installed, false, false));
    assert!(!allowed(Seat::Installed, true, false), "a safe boot");
    assert!(!allowed(Seat::Installed, false, true), "its own folder");
    for seat in [
        Seat::Loose,
        Seat::DiskImage,
        Seat::Translocated,
        Seat::Elsewhere,
    ] {
        assert!(!allowed(seat, false, false), "{seat:?}");
    }
}

#[test]
fn the_real_service_does_nothing_from_a_test() {
    // A test is no bundle: the real one answers without asking macOS.
    let mut system = super::service::System;
    assert_eq!(system.status(), Status::NotFound);
    assert!(system.register().is_err());
    assert!(system.unregister().is_err());
    system.open_settings();
}

#[test]
fn every_raw_status_reads() {
    assert_eq!(Status::from_raw(0), Status::Off);
    assert_eq!(Status::from_raw(1), Status::On);
    assert_eq!(Status::from_raw(2), Status::NeedsApproval);
    assert_eq!(Status::from_raw(3), Status::NotFound);
    assert_eq!(Status::from_raw(9), Status::NotFound);
    assert!(Status::On.asked() && Status::NeedsApproval.asked());
    assert!(!Status::Off.asked() && !Status::NotFound.asked());
}

#[test]
fn a_launch_that_keeps_to_itself_leaves_the_login_item_alone_and_says_so() {
    let fake = Fake::new(Status::On);
    let mut host = TestHost::new("login");
    let mut login = Login::with(Box::new(fake.clone()), Seat::Installed);
    login.quiet = true;
    login.start(&mut host);
    assert_eq!(switch(&login, &host), None);
    assert!(outline(&login.settings(&host.tr)).contains("A safe boot"));
    press(&mut login, &mut host, OPEN, Value::Set(false));
    assert!(fake.calls().is_empty());
}
