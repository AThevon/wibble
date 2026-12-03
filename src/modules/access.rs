//! What macOS lets Wibble use, for the modules that need its permission
//! (the agenda, the reminders, the clipboard...) and for the welcome:
//! each [`Permission`], the System Settings page that grants it, what
//! macOS says of it now ([`Access`]), and the lines a module's settings
//! show about it ([`controls`]): its state in plain words and a button
//! that opens that very page.
//!
//! The welcome reads and asks through a [`Gate`]: the real one
//! ([`System`]) in the app, a fake in the tests and snapshots, so they
//! never ask this Mac anything. Nothing here asks while Wibble runs as a
//! safe boot.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::i18n::Tr;
use crate::module::{Band, Control, ControlKey, Link, Page, Section, Status};

/// The key of the button that opens System Settings, the same in every
/// module that shows one.
pub const OPEN: ControlKey = ControlKey::new("open_privacy");

/// The key of the button that asks macOS again, while it has not answered
/// (the calendar, the reminders).
pub const ALLOW: ControlKey = ControlKey::new("allow_access");

/// What a module may need macOS to let it use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Permission {
    /// Full access to the calendar's events.
    Calendars,
    /// Full access to the reminders.
    Reminders,
    /// Reading what another app copied ("Paste from Other Apps").
    Pasteboard,
    /// Full Disk Access (the Focus database).
    FullDisk,
    /// Automation: asking another app (Music) something.
    Automation,
}

impl Permission {
    pub const ALL: [Permission; 5] = [
        Permission::Calendars,
        Permission::Reminders,
        Permission::Pasteboard,
        Permission::FullDisk,
        Permission::Automation,
    ];

    /// Its anchor on System Settings' Privacy & Security page, as the
    /// page's extension names it (`SecurityPrivacyExtension.appex`'s
    /// `revealElementKeyName`, checked on macOS 27).
    pub const fn anchor(self) -> &'static str {
        match self {
            Permission::Calendars => "Privacy_Calendars",
            Permission::Reminders => "Privacy_Reminders",
            Permission::Pasteboard => "Privacy_Pasteboard",
            Permission::FullDisk => "Privacy_AllFiles",
            Permission::Automation => "Privacy_Automation",
        }
    }

    /// The address that opens System Settings on its page.
    pub fn url(self) -> String {
        format!(
            "x-apple.systempreferences:com.apple.preference.security?{}",
            self.anchor()
        )
    }

    /// Its name as System Settings lists it: "Calendars".
    pub fn name(self, tr: &Tr) -> String {
        tr.with(
            match self {
                Permission::Calendars => "core.access.calendars.name",
                Permission::Reminders => "core.access.reminders.name",
                Permission::Pasteboard => "core.access.pasteboard.name",
                Permission::FullDisk => "core.access.full_disk.name",
                Permission::Automation => "core.access.automation.name",
            },
            &[],
        )
    }

    /// Whether Wibble can ask macOS for it from a button (the others are
    /// granted in System Settings only).
    pub const fn askable(self) -> bool {
        matches!(self, Permission::Calendars | Permission::Reminders)
    }

    /// Its keys in the core strings: what it lets Wibble use, where it
    /// is granted.
    fn keys(self) -> (&'static str, &'static str) {
        match self {
            Permission::Calendars => ("core.access.calendars.what", "core.access.calendars.place"),
            Permission::Reminders => ("core.access.reminders.what", "core.access.reminders.place"),
            Permission::Pasteboard => (
                "core.access.pasteboard.what",
                "core.access.pasteboard.place",
            ),
            Permission::FullDisk => ("core.access.full_disk.what", "core.access.full_disk.place"),
            Permission::Automation => (
                "core.access.automation.what",
                "core.access.automation.place",
            ),
        }
    }

    /// What it lets Wibble use, in a few words: "your calendar".
    pub fn what(self, tr: &Tr) -> String {
        tr.with(self.keys().0, &[])
    }

    /// Where it is granted: "Privacy & Security › Calendars".
    pub fn place(self, tr: &Tr) -> String {
        tr.with(self.keys().1, &[])
    }
}

/// What macOS says of a permission now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Access {
    /// Never asked yet, or macOS asks each time (the clipboard).
    NotYet,
    Granted,
    /// Refused, or restricted by the Mac's owner: only System Settings
    /// can change it now.
    Denied,
    /// Not something this copy of Wibble can ask (a build run from its
    /// source has no Info.plist to explain the question), or not known.
    Unavailable,
}

/// The state of `permission` in plain words: allowed, not yet, refused
/// (with where to allow it), or not for this copy.
pub fn state_line(tr: &Tr, permission: Permission, access: Access) -> String {
    let what = permission.what(tr);
    let place = permission.place(tr);
    let key = match (permission, access) {
        (_, Access::Granted) => "core.access.granted",
        (Permission::Pasteboard, Access::NotYet) => "core.access.asks_each_time",
        (_, Access::NotYet) => "core.access.not_yet",
        (_, Access::Denied) => "core.access.denied",
        (_, Access::Unavailable) => "core.access.unavailable",
    };
    capitalized(&tr.with(key, &[("what", &what), ("place", &place)]))
}

/// The state of `permission` in plain words, under its name: allowed, not
/// yet, refused (with where to allow it), or not for this copy.
pub fn state_about(tr: &Tr, permission: Permission, access: Access) -> String {
    let place = permission.place(tr);
    let key = match (permission, access) {
        (_, Access::Granted) => "core.access.about.granted",
        (Permission::Pasteboard, Access::NotYet) => "core.access.about.asks_each_time",
        (_, Access::NotYet) => "core.access.about.not_yet",
        (_, Access::Denied) => "core.access.about.denied",
        (_, Access::Unavailable) => "core.access.about.unavailable",
    };
    tr.with(key, &[("place", &place)])
}

/// The row a module's page shows about `permission`: its name, its state
/// under it, and the one thing to do at its end: "Allow" while macOS has
/// not answered a question Wibble can ask again ([`ALLOW`]), else "Open
/// System Settings" on its page ([`OPEN`]), which the module opens with
/// [`open`]: allowed too, to change it there.
pub fn controls(tr: &Tr, permission: Permission, access: Access) -> Vec<Control> {
    let (key, button) = if access == Access::NotYet && permission.askable() {
        (ALLOW, tr.get("core.access.allow"))
    } else {
        (OPEN, tr.get("core.access.open"))
    };
    vec![Control::Action {
        key,
        title: permission.name(tr),
        about: Some(state_about(tr, permission, access)),
        button: button.to_string(),
    }]
}

/// What `permission` lets Wibble use, as a tile says it: "Your calendar".
pub fn words(tr: &Tr, permission: Permission) -> String {
    capitalized(&permission.what(tr))
}

/// The dot and the words of `permission` on Privacy › Permissions, as its
/// service's tile says it: allowed, asked each time, waiting for a
/// permission (not answered, refused, not for this copy), or not asked
/// (`None`: its service does not need it now).
pub fn line_state(tr: &Tr, permission: Permission, access: Option<Access>) -> (Status, String) {
    let (status, key) = match (permission, access) {
        (_, None) => (Status::Off, "core.access.line.unused"),
        (_, Some(Access::Granted)) => (Status::On, "core.access.line.granted"),
        (Permission::Pasteboard, Some(Access::NotYet)) => {
            (Status::On, "core.access.line.each_time")
        }
        (_, Some(_)) => (Status::Waiting, "core.access.line.waiting"),
    };
    (status, tr.with(key, &[]))
}

/// A module's line on Privacy › Permissions, one card for them all: the
/// name of `permission` as System Settings lists it, the service
/// `service` it is for and its state in words, its dot, and a link `to`
/// the page that uses it (its tile's), where its button is.
pub fn section(
    tr: &Tr,
    permission: Permission,
    access: Option<Access>,
    service: &str,
    to: Link,
) -> Section {
    let (status, state) = line_state(tr, permission, access);
    let controls = vec![Control::Link {
        title: permission.name(tr),
        about: Some(tr.with(
            "core.access.line",
            &[("service", service), ("state", &state)],
        )),
        to,
        dot: Some(status),
    }];
    Section::new(Page::Permissions, permission.name(tr), controls).in_band(Band::Permissions)
}

/// `text` with its first letter upper case.
fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Opens System Settings on the page of `permission`; nothing in a safe
/// boot.
pub fn open(permission: Permission) {
    if super::sensing::may_watch() {
        super::agenda::kit::open_url(&permission.url());
    }
}

/// What the welcome reads and asks of macOS.
pub trait Gate {
    /// What macOS says of `permission` now (cheap: read once a second).
    fn access(&self, permission: Permission) -> Access;
    /// Asks macOS for `permission`, if it can be asked: its question
    /// shows now; the answer is read again with [`Gate::access`].
    fn ask(&self, permission: Permission);
    /// Opens System Settings on its page.
    fn open(&self, permission: Permission);
}

/// macOS itself.
#[derive(Default)]
pub struct System {
    /// The stores that asked, kept until macOS answers.
    stores: RefCell<Vec<objc2::rc::Retained<objc2_event_kit::EKEventStore>>>,
}

impl Gate for System {
    fn access(&self, permission: Permission) -> Access {
        use super::agenda::kit::{self, Entity};
        if !super::sensing::may_watch() {
            return Access::Unavailable;
        }
        let entity = match permission {
            Permission::Calendars => Entity::Events,
            Permission::Reminders => Entity::Reminders,
            Permission::Pasteboard => return pasteboard(),
            Permission::FullDisk | Permission::Automation => return Access::Unavailable,
        };
        if !kit::has_usage(entity) {
            return Access::Unavailable;
        }
        of_kit(kit::access_now(entity))
    }

    fn ask(&self, permission: Permission) {
        use super::agenda::kit::{self, Entity};
        let entity = match permission {
            Permission::Calendars => Entity::Events,
            Permission::Reminders => Entity::Reminders,
            _ => return,
        };
        if self.access(permission) != Access::NotYet {
            return;
        }
        let mut stores = self.stores.borrow_mut();
        // One question at a time is enough: the first is still waiting.
        if stores.len() > 4 {
            return;
        }
        stores.push(kit::ask_once(entity));
    }

    fn open(&self, permission: Permission) {
        open(permission);
    }
}

/// What a module's own reading of EventKit says, in these words.
pub(crate) fn of_kit(access: super::agenda::kit::Access) -> Access {
    use super::agenda::kit::Access as Kit;
    match access {
        Kit::Granted => Access::Granted,
        Kit::Asking => Access::NotYet,
        Kit::Refused => Access::Denied,
        Kit::NoApp => Access::Unavailable,
    }
}

/// "Paste from Other Apps": allowed, denied, or asked each time (also
/// before macOS 15.4, where nothing is asked: allowed then). Asked each
/// time, macOS's default, in a safe boot: this Mac is not read.
pub fn pasteboard() -> Access {
    if cfg!(test) || !super::sensing::may_watch() {
        return Access::NotYet;
    }
    use objc2::{msg_send, sel};
    use objc2_app_kit::{NSPasteboard, NSPasteboardAccessBehavior};
    objc2::rc::autoreleasepool(|_| {
        let board = NSPasteboard::generalPasteboard();
        // SAFETY: asks whether the method exists before calling it.
        let known: bool = unsafe { msg_send![&*board, respondsToSelector: sel!(accessBehavior)] };
        if !known {
            return Access::Granted;
        }
        let behaviour = board.accessBehavior();
        if behaviour == NSPasteboardAccessBehavior::AlwaysAllow {
            Access::Granted
        } else if behaviour == NSPasteboardAccessBehavior::AlwaysDeny {
            Access::Denied
        } else {
            Access::NotYet
        }
    })
}

/// A gate set by hand, for the tests and the snapshots: it records what
/// was asked and opened, and answers what it was told.
#[derive(Clone, Default)]
pub struct Fake {
    pub state: Rc<FakeState>,
}

#[derive(Default)]
pub struct FakeState {
    answers: RefCell<Vec<(Permission, Access)>>,
    pub asked: RefCell<Vec<Permission>>,
    pub opened: RefCell<Vec<Permission>>,
    /// What an ask turns a permission into (`None`: it stays as it is).
    pub grants: Cell<Option<Access>>,
}

impl Fake {
    /// `permission` reads as `access` from now on.
    pub fn set(&self, permission: Permission, access: Access) {
        let mut answers = self.state.answers.borrow_mut();
        answers.retain(|(p, _)| *p != permission);
        answers.push((permission, access));
    }
}

impl Gate for Fake {
    fn access(&self, permission: Permission) -> Access {
        self.state
            .answers
            .borrow()
            .iter()
            .find(|(p, _)| *p == permission)
            .map_or(Access::NotYet, |(_, access)| *access)
    }

    fn ask(&self, permission: Permission) {
        self.state.asked.borrow_mut().push(permission);
        if let Some(answer) = self.state.grants.get() {
            self.set(permission, answer);
        }
    }

    fn open(&self, permission: Permission) {
        self.state.opened.borrow_mut().push(permission);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, core};

    #[test]
    fn every_permission_opens_its_own_page_of_privacy_and_security() {
        let mut anchors: Vec<&str> = Permission::ALL.iter().map(|p| p.anchor()).collect();
        anchors.sort_unstable();
        anchors.dedup();
        assert_eq!(anchors.len(), Permission::ALL.len());
        assert_eq!(
            Permission::Calendars.url(),
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Calendars"
        );
        assert!(
            Permission::Pasteboard
                .url()
                .ends_with("?Privacy_Pasteboard")
        );
        assert!(Permission::FullDisk.url().ends_with("?Privacy_AllFiles"));
    }

    #[test]
    fn every_state_reads_as_a_sentence_in_both_languages() {
        for lang in [Lang::En, Lang::Fr] {
            let tr = Tr::new(lang, &[&core::STRINGS]);
            for permission in Permission::ALL {
                assert!(!permission.what(&tr).starts_with("core."), "{permission:?}");
                assert!(!permission.name(&tr).starts_with("core."), "{permission:?}");
                assert!(
                    !permission.place(&tr).starts_with("core."),
                    "{permission:?}"
                );
                for access in [
                    Access::NotYet,
                    Access::Granted,
                    Access::Denied,
                    Access::Unavailable,
                ] {
                    let line = state_line(&tr, permission, access);
                    assert!(!line.contains("core.") && !line.contains('{'), "{line}");
                    let about = state_about(&tr, permission, access);
                    assert!(!about.contains("core.") && !about.contains('{'), "{about}");
                    assert!(
                        line.chars().next().is_some_and(char::is_uppercase),
                        "{line}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_refusal_says_where_to_allow_it_and_its_row_opens_system_settings() {
        let tr = Tr::new(Lang::En, &[&core::STRINGS]);
        let lines = controls(&tr, Permission::Calendars, Access::Denied);
        let Control::Action {
            key, title, about, ..
        } = &lines[0]
        else {
            panic!("one row");
        };
        assert_eq!(*key, OPEN);
        assert_eq!(title, "Calendars");
        let about = about.as_deref().unwrap_or_default();
        assert!(about.contains("Privacy & Security › Calendars"), "{about}");
        // Not answered yet: it asks again, where it can.
        let asking = controls(&tr, Permission::Reminders, Access::NotYet);
        assert!(matches!(&asking[0], Control::Action { key, .. } if *key == ALLOW));
        let clipboard = controls(&tr, Permission::Pasteboard, Access::NotYet);
        assert!(matches!(&clipboard[0], Control::Action { key, .. } if *key == OPEN));
    }

    #[test]
    fn a_permissions_line_names_its_state_and_links_its_service() {
        for lang in [Lang::En, Lang::Fr] {
            let tr = Tr::new(lang, &[&core::STRINGS]);
            let section = section(
                &tr,
                Permission::Reminders,
                None,
                "Rappels",
                Link::Service("reminders"),
            );
            assert_eq!(section.page, Page::Permissions);
            assert_eq!(section.band, Some(Band::Permissions));
            let [
                Control::Link {
                    title,
                    about: Some(about),
                    to: Link::Service("reminders"),
                    dot: Some(Status::Off),
                },
            ] = section.controls.as_slice()
            else {
                panic!("one line, its link: {:?}", section.controls);
            };
            assert!(!title.starts_with("core."), "{title}");
            assert!(about.contains("Rappels") && !about.contains('{'), "{about}");
            // Refused, its line waits, as its tile does.
            let denied = super::section(
                &tr,
                Permission::Reminders,
                Some(Access::Denied),
                "Rappels",
                Link::Service("reminders"),
            );
            assert!(matches!(
                denied.controls.as_slice(),
                [Control::Link {
                    dot: Some(Status::Waiting),
                    ..
                }]
            ));
        }
    }

    #[test]
    fn the_fake_answers_what_it_is_told_and_keeps_what_was_asked() {
        let gate = Fake::default();
        assert_eq!(gate.access(Permission::Reminders), Access::NotYet);
        gate.state.grants.set(Some(Access::Granted));
        gate.ask(Permission::Reminders);
        gate.open(Permission::Calendars);
        assert_eq!(gate.access(Permission::Reminders), Access::Granted);
        assert_eq!(*gate.state.asked.borrow(), vec![Permission::Reminders]);
        assert_eq!(*gate.state.opened.borrow(), vec![Permission::Calendars]);
    }
}
