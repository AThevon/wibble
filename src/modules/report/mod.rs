//! "Report a problem": a row in the creature's menu and on Settings ›
//! General › About that opens the report (`crate::report`), a text the
//! user reads, copies and sends by hand. The module only offers the way
//! in: on [`OPEN`] it asks the core for the sheet (`Host::show`,
//! `app::report`), since
//! the report says which services are on and only the core knows them
//! all. Nothing is ever sent by Wibble.
//!
//! After a crash (`crate::log` kept its trace), the next launch says so
//! once, in a bubble, a little after it started, and the About page keeps
//! a line about it until the report is opened or Wibble quits. The
//! report itself carries the last crash whole for as long as no other
//! replaces it: written days and launches later, it still says where. A test or
//! an example has no log and never crashed.

mod strings;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use crate::i18n::{Strings, Tr};
use crate::module::{
    Control, ControlKey, Host, Icon, Input, MenuItem, MenuKind, MenuPlace, Module, Page, Part,
    Remark, Section, Sheet, Value,
};
use crate::ui::creature_menu::Glyph;

/// "Report a problem…" in the menu and on the page: the core is asked
/// for the report.
pub const OPEN: ControlKey = ControlKey::new("open");

/// How long after the launch the crash of the run before is told.
const TELL_AFTER: Duration = Duration::from_secs(20);

pub struct Report {
    /// The run before this one crashed, and the report was not opened
    /// since.
    crashed: bool,
    /// When to say so, once.
    tell_at: Option<Instant>,
}

impl Report {
    pub fn new() -> Self {
        Self::after(crate::log::crashed_last_run())
    }

    /// As after a run that `crashed` or not.
    fn after(crashed: bool) -> Self {
        Self {
            crashed,
            tell_at: None,
        }
    }

    /// A module as after a crash, for the snapshots.
    #[doc(hidden)]
    pub fn sample_after_crash() -> Self {
        Self::after(true)
    }
}

impl Default for Report {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Report {
    fn id(&self) -> &'static str {
        "report"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("report.title").to_string()
    }

    fn start(&mut self, _host: &mut dyn Host) {
        if self.crashed {
            self.tell_at = Some(Instant::now() + TELL_AFTER);
        }
    }

    fn poll(&mut self, host: &mut dyn Host, now: Instant) {
        if self.tell_at.is_some_and(|at| now >= at) {
            self.tell_at = None;
            // Said whatever the day or the pace: it happened once, and
            // is said once.
            let text = host.tr().with("report.say_crashed", &[]);
            host.remark(Remark::asked(text));
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        if (input.key, &input.value) != (OPEN, &Value::Press) {
            return;
        }
        host.show(Sheet::Report);
        if self.crashed {
            // The report is on view (the core shows it): told.
            self.crashed = false;
            self.tell_at = None;
            host.changed(Part::Settings);
        }
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = Vec::new();
        if self.crashed {
            controls.push(Control::Say(tr.get("report.crashed").to_string()));
        }
        controls.push(Control::Action {
            key: OPEN,
            title: tr.get("report.open_title").to_string(),
            about: Some(tr.get("report.open_about").to_string()),
            button: tr.get("report.open").to_string(),
        });
        vec![Section::new(Page::About, tr.get("report.title"), controls)]
    }

    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        vec![MenuItem {
            key: OPEN,
            title: tr.get("report.menu").to_string(),
            glyph: Some(Glyph::Icon(Icon::Mail)),
            kind: MenuKind::Do,
            place: MenuPlace::More,
        }]
    }
}
