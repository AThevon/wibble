//! "Report a problem", the core's part: the `report` module's row (in the
//! creature's menu, on Settings › General › About) sends its `OPEN`
//! press, which the core hears as it hears the welcome's; it gathers what
//! the report says ([`facts`]: this build, this Mac, a few choices, the
//! services that are on, the last crash, the end of the log), writes it
//! (`crate::report::compose`) and shows it in its sheet
//! (`ui::report_sheet`), in the middle of the creature's screen. The
//! sheet copies the text and shows the log in Finder by itself; nothing
//! is sent.

use crate::i18n::Tr;
use crate::install::Seat;
use crate::log::{self, Mac, Who};
use crate::module::{Section, Setup};
use crate::report::{self, Facts};
use crate::ui::report_sheet::{ReportSheet, Words};

use super::core::Core;

/// Which services are on, and which are off: the modules that have a main
/// switch, by their ids, in registry order; one with several (the music's
/// two) is on as soon as one is.
pub(crate) fn services(modules: &[(&'static str, Vec<Section>)]) -> (Vec<String>, Vec<String>) {
    let (mut on, mut off) = (Vec::new(), Vec::new());
    for (id, sections) in modules {
        let mains: Vec<bool> = sections
            .iter()
            .filter_map(Section::main_switch)
            .map(|(_, on)| on)
            .collect();
        if mains.is_empty() {
            continue;
        }
        if mains.contains(&true) {
            on.push(id.to_string());
        } else {
            off.push(id.to_string());
        }
    }
    (on, off)
}

/// Where the app runs from, in a word.
pub(crate) fn seat_word(seat: Seat) -> &'static str {
    match seat {
        Seat::Loose => "the checkout",
        Seat::Installed => "Applications",
        Seat::DiskImage => "its disk image",
        Seat::Translocated => "a translocated copy",
        Seat::Elsewhere => "a folder that is not Applications",
    }
}

/// The choices a report names: each one among a list, never a text the
/// user wrote (the wibble's name is not one of them).
pub(crate) fn choices(setup: &Setup, lang: &str) -> Vec<(String, String)> {
    let yes = |on: bool| if on { "yes" } else { "no" }.to_string();
    vec![
        ("Kind".to_string(), setup.kind.to_string()),
        ("Language".to_string(), lang.to_string()),
        (
            "Quality".to_string(),
            format!("{:?}", setup.quality).to_lowercase(),
        ),
        ("Size".to_string(), format!("{:.2}", setup.size)),
        ("Hidden from captures".to_string(), yes(setup.shielded)),
        ("Menu bar icon".to_string(), yes(setup.menu_bar)),
    ]
}

/// The sheet's words.
pub fn words(tr: &Tr) -> Words {
    let to = match report::ADDRESS {
        Some(address) => tr.with("report.sheet_to", &[("address", address)]),
        None => tr.get("report.sheet_to_nobody").to_string(),
    };
    Words {
        title: tr.get("report.sheet_title").to_string(),
        intro: tr.get("report.sheet_intro").to_string(),
        none: tr.get("report.sheet_none").to_string(),
        to,
        copy: tr.get("report.copy").to_string(),
        copied: tr.get("report.copied").to_string(),
        show_log: tr.get("report.show_log").to_string(),
        close: tr.get("report.close").to_string(),
        text_label: tr.get("report.text_label").to_string(),
    }
}

impl Core {
    /// What the report says now.
    fn report_facts(&self) -> Facts {
        let modules: Vec<(&'static str, Vec<Section>)> = self
            .slots
            .iter()
            .map(|slot| (slot.module.id(), slot.module.settings(&self.tr)))
            .collect();
        let (on, off) = services(&modules);
        Facts {
            version: log::VERSION.to_string(),
            mac: Mac::here(),
            seat: seat_word(crate::install::seat()).to_string(),
            safe_boot: crate::safe_boot::enabled(),
            choices: choices(&self.setup, self.tr.lang().code()),
            on,
            off,
            crash: log::last_crash().map(str::to_string),
            log: log::started_in()
                .map(|dir| log::tail(dir, report::LOG_LINES))
                .unwrap_or_default(),
        }
    }

    /// The report's sheet, made anew from what holds now, in the middle
    /// of the creature's screen. The pocket goes; the sheet stays until
    /// it is closed, so the report can be pasted in another app.
    pub(crate) fn open_report(&mut self) {
        let text = report::compose(&self.report_facts(), &Who::here());
        let log = log::started_in().map(|dir| dir.join(log::FILE));
        let sheet = ReportSheet::new(self.main_thread, &words(&self.tr), &text, log);
        sheet.set_shielded(self.setup.shielded);
        let displays = crate::ui::displays::current(self.main_thread);
        let Some(home) = crate::ui::displays::home_of(self.head(), &displays) else {
            return;
        };
        // One sheet at a time: the one before goes first.
        if let Some(before) = self.report.take() {
            before.hide();
        }
        self.pocket.hide();
        self.expression.put_away();
        sheet.show(home.visible);
        self.report = Some(sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::module::{Control, ControlKey, Page};
    use crate::modules::testing::TestHost;

    /// A made-up module's section with a main switch, `on` or not.
    fn switched(on: bool) -> Section {
        let key = ControlKey::new("on");
        Section::new(
            Page::Services,
            "A service",
            vec![Control::Switch {
                key,
                title: "On".to_string(),
                on,
                about: None,
            }],
        )
        .with_main(key)
    }

    #[test]
    fn a_service_is_on_as_soon_as_one_of_its_main_switches_is() {
        let plain = Section::new(Page::About, "No switch", Vec::new());
        let (on, off) = services(&[
            ("creature", vec![plain.clone()]),
            ("agenda", vec![switched(true)]),
            ("battery", vec![switched(false), plain]),
            ("music", vec![switched(false), switched(true)]),
            ("timer", vec![switched(false), switched(false)]),
        ]);
        assert_eq!(on, ["agenda", "music"]);
        assert_eq!(off, ["battery", "timer"]);
    }

    /// The real modules, as they come (nothing started, nothing read):
    /// each service once, by its id, and those without a main switch
    /// left out.
    #[test]
    fn the_real_services_are_listed_once_by_their_ids() {
        let tr = TestHost::new("report").tr;
        let modules: Vec<(&'static str, Vec<Section>)> = crate::modules::all()
            .iter()
            .map(|module| (module.id(), module.settings(&tr)))
            .collect();
        let (on, off) = services(&modules);
        let mut all: Vec<&String> = on.iter().chain(&off).collect();
        let count = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), count, "{on:?} {off:?}");
        for id in ["agenda", "brain", "music", "timer"] {
            assert!(all.contains(&&id.to_string()), "{id}");
        }
        for id in ["creature", "login", "report", "updates"] {
            assert!(!all.contains(&&id.to_string()), "{id}");
        }
        assert!(
            all.iter()
                .all(|id| id.chars().all(|c| c.is_ascii_lowercase() || c == '_')),
            "{all:?}"
        );
    }

    #[test]
    fn the_choices_never_carry_the_name() {
        let setup = Setup {
            name: "Zoé's Plume".to_string(),
            kind: "tiggy",
            ..Setup::default()
        };
        let choices = choices(&setup, "fr");
        let flat = format!("{choices:?}");
        assert!(!flat.contains("Plume") && !flat.contains("Zoé"), "{flat}");
        assert!(choices.contains(&("Kind".to_string(), "tiggy".to_string())));
        assert!(choices.contains(&("Language".to_string(), "fr".to_string())));
        assert!(choices.contains(&("Quality".to_string(), "balanced".to_string())));
        assert!(choices.contains(&("Size".to_string(), "1.00".to_string())));
    }

    #[test]
    fn the_sheet_has_every_word_in_both_languages_and_no_address_yet() {
        for lang in [Lang::En, Lang::Fr] {
            let mut host = TestHost::new("report");
            if lang == Lang::Fr {
                host = host.french();
            }
            let words = words(&host.tr);
            let all = format!("{words:?}");
            assert!(!all.contains("report."), "{all}");
            assert!(!all.contains('\u{2014}'), "{all}");
            assert!(!all.contains("{address}"), "{all}");
            for word in [&words.title, &words.copy, &words.show_log, &words.close] {
                assert!(!word.is_empty());
            }
        }
        let host = TestHost::new("report");
        let to = words(&host.tr).to;
        match report::ADDRESS {
            Some(address) => assert!(to.contains(address), "{to}"),
            None => assert!(to.contains("the person who gave you Wibble"), "{to}"),
        }
    }

    #[test]
    fn every_seat_has_its_word() {
        assert_eq!(seat_word(Seat::Installed), "Applications");
        assert_eq!(seat_word(crate::install::seat()), "the checkout");
    }
}
