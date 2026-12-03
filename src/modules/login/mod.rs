//! Opens Wibble at login: one switch on General › Startup, which is
//! macOS's own login item for the app (`SMAppService.mainApp`). The
//! switch shows what macOS says, never a setting of Wibble's own, so it
//! follows a change made in System Settings › General › Login Items.
//! Nothing is registered before the user turns it on (here, or with a yes
//! at the end of the welcome).
//!
//! Only the app in an Applications folder can: from its disk image, from
//! a temporary copy or from the checkout, the page says what to do first
//! and offers no switch. When macOS holds the item until the user allows
//! it, the page says where, with a button that opens Login Items.
//!
//! In Applications the switch is always there, off too when macOS says
//! it does not find the app: that is also what it answers for an app it
//! was never asked about, so only a refusal of the change itself is said.

mod service;
mod strings;

#[cfg(test)]
mod tests;

use std::time::Instant;

use crate::i18n::{Strings, Tr};
use crate::install::Seat;
use crate::module::{Control, ControlKey, Host, Input, Module, Page, Part, Section, Value};
use service::{Fixed, Service, Status, System};

/// "Open Wibble at login": the switch (the welcome's last step sends it
/// too).
pub const OPEN: ControlKey = ControlKey::new("open");
/// "Open Login Items", while macOS waits for the user's approval.
const ITEMS: ControlKey = ControlKey::new("items");

/// The states the snapshots draw.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sample {
    Off,
    On,
    NeedsApproval,
    NotFound,
    DiskImage,
    Checkout,
}

pub struct Login {
    service: Box<dyn Service>,
    /// Where the app runs from: only [`Seat::Installed`] asks macOS.
    seat: Seat,
    /// A launch that keeps to itself (a safe boot, a run with its own
    /// support folder): macOS is not asked, and the page says why.
    quiet: bool,
    status: Status,
    /// What macOS answered to the last change, when it refused.
    refused: Option<String>,
    /// Its page was on view at the last poll.
    on_view: bool,
}

impl Login {
    pub fn new() -> Self {
        let mut login = Self::with(Box::new(System), crate::install::seat());
        login.quiet = crate::safe_boot::enabled() || crate::paths::support_moved();
        login
    }

    fn with(service: Box<dyn Service>, seat: Seat) -> Self {
        Self {
            service,
            seat,
            quiet: false,
            status: Status::NotFound,
            refused: None,
            on_view: false,
        }
    }

    /// A made-up login item for the snapshots, started: it reads and
    /// changes nothing of this Mac.
    #[doc(hidden)]
    pub fn sample(sample: Sample) -> Self {
        let (status, seat) = match sample {
            Sample::Off => (Status::Off, Seat::Installed),
            Sample::On => (Status::On, Seat::Installed),
            Sample::NeedsApproval => (Status::NeedsApproval, Seat::Installed),
            Sample::NotFound => (Status::NotFound, Seat::Installed),
            Sample::DiskImage => (Status::NotFound, Seat::DiskImage),
            Sample::Checkout => (Status::NotFound, Seat::Loose),
        };
        let mut login = Self::with(Box::new(Fixed(status)), seat);
        login.look();
        if sample == Sample::NotFound {
            // As after a change macOS refused.
            login.refused = Some("Operation not permitted".to_string());
        }
        login
    }

    /// Whether macOS is asked at all.
    fn reachable(&self) -> bool {
        self.seat == Seat::Installed && !self.quiet
    }

    /// Reads what macOS says; true when it changed.
    fn look(&mut self) -> bool {
        if !self.reachable() {
            return false;
        }
        let status = self.service.status();
        let changed = status != self.status;
        self.status = status;
        changed
    }

    /// Why there is no switch, where the app runs from.
    fn seat_line(&self, tr: &Tr) -> String {
        let key = match self.seat {
            Seat::Loose => "login.seat_loose",
            Seat::DiskImage | Seat::Translocated => "login.seat_temporary",
            Seat::Elsewhere => "login.seat_elsewhere",
            // In Applications, and not asked: this launch keeps to itself.
            Seat::Installed => "login.quiet",
        };
        tr.get(key).to_string()
    }
}

impl Default for Login {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Login {
    fn id(&self) -> &'static str {
        "login"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("login.title").to_string()
    }

    fn start(&mut self, _host: &mut dyn Host) {
        self.look();
    }

    /// As its page opens, macOS is asked again: an approval given in
    /// System Settings (the window closed meanwhile) shows when the user
    /// comes back to it.
    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        let on_view = host.page_shown() == Some(Page::Startup);
        let opened = on_view && !self.on_view;
        self.on_view = on_view;
        if opened && self.look() {
            host.changed(Part::Settings);
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (OPEN, Value::Set(on)) => {
                if !self.reachable() {
                    return;
                }
                self.look();
                if on != self.status.asked() {
                    let done = if on {
                        self.service.register()
                    } else {
                        self.service.unregister()
                    };
                    if let Err(why) = &done {
                        crate::log::warning!("login: macOS refused: {why}");
                    }
                    self.refused = done.err();
                    self.look();
                }
                host.changed(Part::Settings);
            }
            (ITEMS, Value::Press) => self.service.open_settings(),
            _ => {}
        }
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = Vec::new();
        if self.reachable() {
            controls.push(Control::Switch {
                key: OPEN,
                title: tr.get("login.open").to_string(),
                on: self.status.asked(),
                about: None,
            });
            if self.status == Status::NeedsApproval {
                controls.push(Control::Action {
                    key: ITEMS,
                    title: tr.get("login.approval").to_string(),
                    about: Some(tr.get("login.approval_about").to_string()),
                    button: tr.get("login.items").to_string(),
                });
            }
        } else {
            controls.push(Control::Say(self.seat_line(tr)));
        }
        if let Some(why) = &self.refused {
            controls.push(Control::Say(tr.with("login.refused", &[("why", why)])));
            // Refused, and still not found: what the user can do about it.
            if self.status == Status::NotFound {
                controls.push(Control::Say(tr.get("login.not_found").to_string()));
            }
        }
        vec![Section::new(Page::Startup, tr.get("login.title"), controls)]
    }
}
