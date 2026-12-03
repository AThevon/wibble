use std::time::{Duration, Instant};

use super::{OPEN, Report, TELL_AFTER};
use crate::module::{Control, MenuKind, MenuPlace, Module, Page, Part, Sheet, Value};
use crate::modules::testing::{TestHost, find, outline, press};

#[test]
fn the_way_in_is_on_about_and_in_the_menu() {
    let mut host = TestHost::new("report");
    let mut module = Report::after(false);
    module.start(&mut host);
    let sections = module.settings(&host.tr);
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].page, Page::About);
    assert_eq!(sections[0].title, "Report a problem");
    assert!(
        matches!(find(&sections, OPEN), Some(Control::Action { button, .. }) if button == "See the report"),
        "{}",
        outline(&sections)
    );
    assert!(
        !outline(&sections).contains("stopped without warning"),
        "no crash, no line about one"
    );
    let menu = module.menu(&host.tr);
    assert_eq!(menu.len(), 1);
    assert_eq!(menu[0].key, OPEN);
    assert_eq!(menu[0].title, "Report a problem…");
    assert_eq!(menu[0].kind, MenuKind::Do);
    assert_eq!(menu[0].place, MenuPlace::More);
}

#[test]
fn a_run_that_did_not_crash_says_nothing() {
    let mut host = TestHost::new("report");
    let mut module = Report::after(false);
    module.start(&mut host);
    module.poll(&mut host, Instant::now() + Duration::from_secs(3_600));
    assert!(host.remarks.is_empty());
    press(&mut module, &mut host, OPEN, Value::Press);
    assert!(host.changed.is_empty());
    // The core is asked for the report, crash or not.
    assert_eq!(host.sheets, [Sheet::Report]);
}

#[test]
fn after_a_crash_it_says_so_once_a_little_after_the_launch() {
    let mut host = TestHost::new("report");
    let mut module = Report::after(true);
    let started = Instant::now();
    module.start(&mut host);
    module.poll(&mut host, started + Duration::from_secs(1));
    assert!(host.remarks.is_empty(), "not as it launches");
    let later = started + TELL_AFTER + Duration::from_secs(2);
    module.poll(&mut host, later);
    assert_eq!(host.remarks.len(), 1);
    let remark = &host.remarks[0];
    assert!(remark.asked && !remark.welcome);
    assert!(remark.text.contains("Report a problem"), "{}", remark.text);
    // Once.
    module.poll(&mut host, later + Duration::from_secs(600));
    assert_eq!(host.remarks.len(), 1);
}

#[test]
fn the_page_keeps_a_line_about_the_crash_until_the_report_is_opened() {
    let mut host = TestHost::new("report");
    let mut module = Report::after(true);
    let started = Instant::now();
    module.start(&mut host);
    let sections = module.settings(&host.tr);
    assert!(
        outline(&sections).contains("stopped without warning"),
        "{}",
        outline(&sections)
    );
    // Opened before the bubble: it is told, the bubble never comes.
    press(&mut module, &mut host, OPEN, Value::Press);
    assert_eq!(host.changed, [Part::Settings]);
    assert!(!outline(&module.settings(&host.tr)).contains("stopped without warning"));
    module.poll(&mut host, started + TELL_AFTER + Duration::from_secs(60));
    assert!(host.remarks.is_empty());
    // Opened again: nothing changes, but the report shows again.
    press(&mut module, &mut host, OPEN, Value::Press);
    assert_eq!(host.changed, [Part::Settings]);
    assert_eq!(host.sheets, [Sheet::Report, Sheet::Report]);
}

#[test]
fn a_test_never_crashed_and_french_has_every_word() {
    // No log in a test: the module made as the app makes it never
    // crashed.
    let mut host = TestHost::new("report").french();
    let mut module = Report::new();
    module.start(&mut host);
    let page = outline(&module.settings(&host.tr));
    assert!(page.contains("Signaler un problème"), "{page}");
    assert!(page.contains("Voir le rapport"), "{page}");
    assert!(!page.contains("report."), "{page}");
    assert_eq!(module.menu(&host.tr)[0].title, "Signaler un problème…");
    let crashed = Report::sample_after_crash();
    assert!(outline(&crashed.settings(&host.tr)).contains("sans prévenir"));
}
