use std::cell::RefCell;
use std::rc::Rc;

use super::{
    Due, NUDGE, ON, OPEN_PRIVACY, Pressing, Reminder, Reminders, RemindersPrefs, Standing,
    done_key, pressing,
};
use crate::daytime::timestamp;
use crate::module::{Card, CardAction, Gesture, Icon, Module, Priority, Tone, Value};
use crate::modules::agenda::kit::fake::{Fed, Pipe, Shared};
use crate::modules::agenda::kit::{Access, Feed, News};
use crate::modules::testing::{TestHost, find, outline, panel_outline, press};

fn pipe() -> Shared<Vec<Reminder>> {
    Rc::new(RefCell::new(Pipe::default()))
}

fn reminders(pipe: &Shared<Vec<Reminder>>) -> Reminders {
    let pipe = Rc::clone(pipe);
    Reminders::with(Box::new(move || {
        pipe.borrow_mut().opened += 1;
        Some(Box::new(Fed(Rc::clone(&pipe))) as Box<dyn Feed<Vec<Reminder>>>)
    }))
}

fn at(day: u32, hour: u32, minute: u32) -> u64 {
    timestamp(2026, 11, day, hour, minute).unwrap()
}

/// The 12th, local time.
fn on_12th(hour: u32, minute: u32) -> u64 {
    at(12, hour, minute)
}

fn timed(id: &str, title: &str, due: u64) -> Reminder {
    Reminder {
        id: id.to_string(),
        title: title.to_string(),
        due: Some(Due {
            at: due,
            timed: true,
        }),
    }
}

fn on_day(id: &str, title: &str, day: u32) -> Reminder {
    Reminder {
        id: id.to_string(),
        title: title.to_string(),
        due: Some(Due {
            at: at(day, 0, 0),
            timed: false,
        }),
    }
}

fn undated(id: &str, title: &str) -> Reminder {
    Reminder {
        id: id.to_string(),
        title: title.to_string(),
        due: None,
    }
}

fn showing(
    list: Vec<Reminder>,
    now: u64,
    host: &mut TestHost,
) -> (Reminders, Shared<Vec<Reminder>>) {
    let pipe = pipe();
    let mut module = reminders(&pipe);
    module.start(host);
    press(&mut module, host, ON, Value::Set(true));
    pipe.borrow_mut().news = vec![News::Access(Access::Granted), News::Read(list)];
    module.tick(now, host);
    (module, pipe)
}

fn card(module: &Reminders, host: &TestHost) -> Card {
    module.cards(&host.tr).into_iter().next().expect("a card")
}

fn texts(card: &Card) -> (String, Option<String>) {
    (card.reading.clone(), card.detail.clone())
}

#[test]
fn it_starts_off_reading_nothing() {
    let pipe = pipe();
    let mut host = TestHost::new("reminders");
    let mut module = reminders(&pipe);
    module.start(&mut host);
    module.tick(on_12th(9, 0), &mut host);
    assert_eq!(pipe.borrow().opened, 0);
    assert!(module.cards(&host.tr).is_empty());
    assert_eq!(
        outline(&module.settings(&host.tr)),
        "== Services: Reminders (main: on)\n\
         Tile Checklist Apps Off: Your reminders\n\
         Switch on=false on: Show what is due | From the Reminders app. Nothing leaves your Mac.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n\
         == Permissions: Reminders\n\
         Link Service(\"reminders\") (Off): Reminders | For Reminders · not asked\n"
    );
}

#[test]
fn turning_it_on_asks_at_once_and_a_refusal_says_how_to_allow() {
    let pipe = pipe();
    let mut host = TestHost::new("reminders");
    let mut module = reminders(&pipe);
    module.start(&mut host);
    press(&mut module, &mut host, ON, Value::Set(true));
    assert_eq!(pipe.borrow().opened, 1);
    pipe.borrow_mut().news = vec![News::Access(Access::Asking)];
    module.tick(on_12th(9, 0), &mut host);
    assert_eq!(card(&module, &host).reading, "Waiting for your answer");
    pipe.borrow_mut().news = vec![News::Access(Access::Refused)];
    module.tick(on_12th(9, 1), &mut host);
    let said = host.problems.last().cloned().flatten().unwrap();
    assert!(said.contains("Privacy & Security › Reminders"), "{said}");
    let shown = card(&module, &host);
    assert_eq!(
        texts(&shown),
        (
            "Cannot see your reminders".to_string(),
            Some("Allow it in Settings".to_string())
        )
    );
    assert!(shown.actions.is_empty(), "nothing to tick off");
    assert!(find(&module.settings(&host.tr), OPEN_PRIVACY).is_some());
    press(&mut module, &mut host, ON, Value::Set(false));
    assert_eq!(host.problems.last(), Some(&None));
    assert!(module.feed.is_none());
}

#[test]
fn the_late_ones_come_first_then_today_by_time() {
    let (today, tomorrow) = (on_12th(0, 0), at(13, 0, 0));
    let now = on_12th(14, 0);
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let plants = on_day("plants", "Water the plants", 12);
    let tax = on_day("tax", "Pay the tax", 10);
    let parcel = timed("parcel", "Send the parcel", on_12th(11, 0));
    let next_week = timed("dentist", "Dentist", at(19, 9, 0));
    let someday = undated("book", "Read a book");
    let list = vec![
        plants.clone(),
        bakery.clone(),
        next_week,
        parcel.clone(),
        someday,
        tax.clone(),
    ];
    assert_eq!(
        pressing(&list, now, today, tomorrow),
        Pressing {
            first: Some((&tax, Standing::Late)),
            more_today: 3,
            later: 2,
        }
    );
    let without_tax: Vec<Reminder> = list.into_iter().filter(|r| r.id != "tax").collect();
    assert_eq!(
        pressing(&without_tax, now, today, tomorrow).first,
        Some((&parcel, Standing::WasDue))
    );
    let only_today = vec![plants.clone(), bakery.clone()];
    assert_eq!(
        pressing(&only_today, now, today, tomorrow).first,
        Some((&bakery, Standing::DueAt))
    );
    assert_eq!(
        pressing(std::slice::from_ref(&plants), now, today, tomorrow).first,
        Some((&plants, Standing::Today))
    );
    assert_eq!(
        pressing(&[], now, today, tomorrow),
        Pressing {
            first: None,
            more_today: 0,
            later: 0
        }
    );
}

#[test]
fn the_card_says_it_in_words_in_english_and_french() {
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let plants = on_day("plants", "Water the plants", 12);
    let cases = [
        (
            vec![bakery.clone(), plants.clone()],
            "Call the bakery, due 4\u{a0}pm",
            Some("1 more today"),
            "Call the bakery, à 16\u{a0}h",
            Some("Encore 1 aujourd’hui"),
        ),
        (
            vec![plants.clone(), undated("book", "Read a book")],
            "Water the plants, today",
            Some("1 for later"),
            "Water the plants, aujourd’hui",
            Some("1 pour plus tard"),
        ),
        (
            vec![on_day("tax", "Pay the tax", 11)],
            "Pay the tax, since yesterday",
            None,
            "Pay the tax, depuis hier",
            None,
        ),
        (
            vec![on_day("tax", "Pay the tax", 3)],
            "Pay the tax, still to do",
            None,
            "Pay the tax, encore à faire",
            None,
        ),
        (
            vec![timed("call", "Call Mum", on_12th(9, 30))],
            "Call Mum, was due 9:30\u{a0}am",
            None,
            "Call Mum, prévu à 9\u{a0}h\u{a0}30",
            None,
        ),
        (
            vec![undated("book", "Read a book")],
            "Nothing due today",
            Some("1 for later"),
            "Rien de prévu aujourd’hui",
            Some("1 pour plus tard"),
        ),
    ];
    for (list, en, en_detail, fr, fr_detail) in cases {
        let mut host = TestHost::new("reminders");
        let (module, _) = showing(list, on_12th(14, 0), &mut host);
        assert_eq!(
            texts(&card(&module, &host)),
            (en.to_string(), en_detail.map(str::to_string))
        );
        let french = TestHost::new("reminders").french();
        assert_eq!(
            texts(&card(&module, &french)),
            (fr.to_string(), fr_detail.map(str::to_string))
        );
    }
}

#[test]
fn a_reminder_due_soon_or_late_wants_the_pocket() {
    let mut host = TestHost::new("reminders");
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let (mut module, _) = showing(vec![bakery], on_12th(14, 0), &mut host);
    let shown = card(&module, &host);
    assert_eq!((shown.tone, shown.urgency), (Tone::Calm, 0));
    assert_eq!(
        shown.actions,
        [CardAction::press(done_key("bakery"), "Done")]
    );
    module.tick(on_12th(15, 50), &mut host);
    let shown = card(&module, &host);
    assert_eq!((shown.tone, shown.urgency), (Tone::Notice, 2));
    let (module, _) = showing(
        vec![on_day("tax", "Pay the tax", 3)],
        on_12th(14, 0),
        &mut host,
    );
    assert_eq!(card(&module, &host).urgency, 1);
    let (module, _) = showing(
        vec![on_day("plants", "Water the plants", 12)],
        on_12th(14, 0),
        &mut host,
    );
    assert_eq!(card(&module, &host).urgency, 0);
}

#[test]
fn done_ticks_it_off_and_wibble_is_pleased() {
    let mut host = TestHost::new("reminders");
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let plants = on_day("plants", "Water the plants", 12);
    let (mut module, pipe) = showing(
        vec![bakery.clone(), plants.clone()],
        on_12th(14, 0),
        &mut host,
    );
    assert_eq!(
        card(&module, &host).reading,
        "Call the bakery, due 4\u{a0}pm"
    );
    press(&mut module, &mut host, done_key("bakery"), Value::Press);
    assert_eq!(pipe.borrow().acted, ["bakery"]);
    // At once, the next one; a press again asks nothing more for the bakery.
    assert_eq!(card(&module, &host).reading, "Water the plants, today");
    // A reading made before the store saved it still hides it.
    pipe.borrow_mut().news = vec![News::Read(vec![bakery.clone(), plants.clone()])];
    module.tick(on_12th(14, 0) + 1, &mut host);
    assert_eq!(card(&module, &host).reading, "Water the plants, today");
    assert!(host.gestures.is_empty(), "pleased once it is saved");
    pipe.borrow_mut().news = vec![News::Did(Ok(())), News::Read(vec![plants.clone()])];
    module.tick(on_12th(14, 0) + 2, &mut host);
    assert_eq!(host.gestures, [Gesture::Done]);
    // Saving refused: said, and the reminder comes back with the next reading.
    module.done_at = None;
    press(&mut module, &mut host, done_key("plants"), Value::Press);
    pipe.borrow_mut().news = vec![
        News::Did(Err("the list is read-only".to_string())),
        News::Read(vec![plants]),
    ];
    module.tick(on_12th(14, 0) + 3, &mut host);
    assert_eq!(host.gestures, [Gesture::Done]);
    assert_eq!(
        host.problems.last().cloned().flatten().as_deref(),
        Some("That reminder could not be marked done (the list is read-only).")
    );
    assert_eq!(card(&module, &host).reading, "Water the plants, today");
}

#[test]
fn a_double_click_on_done_ticks_off_one_reminder() {
    let mut host = TestHost::new("reminders");
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let plants = on_day("plants", "Water the plants", 12);
    let (mut module, pipe) = showing(vec![bakery, plants], on_12th(14, 0), &mut host);
    let first = card(&module, &host).actions[0].key;
    assert_eq!(first, done_key("bakery"));
    assert_ne!(first, done_key("plants"));
    // Both clicks reach the module before the pocket draws the next card.
    press(&mut module, &mut host, first, Value::Press);
    press(&mut module, &mut host, first, Value::Press);
    assert_eq!(pipe.borrow().acted, ["bakery"]);
    // The second click lands on the card already showing the plants.
    let next = card(&module, &host).actions[0].key;
    assert_eq!(next, done_key("plants"));
    press(&mut module, &mut host, next, Value::Press);
    assert_eq!(pipe.borrow().acted, ["bakery"], "within the double click");
    // A press of its own, later, ticks the plants off.
    module.done_at = module
        .done_at
        .map(|at| at - std::time::Duration::from_secs(1));
    press(&mut module, &mut host, next, Value::Press);
    assert_eq!(pipe.borrow().acted, ["bakery", "plants"]);
    // A press for a reminder no card shows any more does nothing.
    module.done_at = None;
    press(&mut module, &mut host, first, Value::Press);
    assert_eq!(pipe.borrow().acted, ["bakery", "plants"]);
}

#[test]
fn it_nudges_once_when_a_reminder_comes_due() {
    let mut host = TestHost::new("reminders");
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let late = timed("call", "Call Mum", on_12th(9, 30));
    let (mut module, pipe) = showing(
        vec![bakery.clone(), late.clone()],
        on_12th(14, 0),
        &mut host,
    );
    assert!(
        host.gestures.is_empty(),
        "no nudge for what was already late"
    );
    module.tick(on_12th(15, 59), &mut host);
    assert!(host.gestures.is_empty());
    module.tick(on_12th(16, 0), &mut host);
    assert_eq!(host.gestures, [Gesture::Nudge]);
    pipe.borrow_mut().news = vec![News::Read(vec![bakery, late])];
    module.tick(on_12th(16, 1), &mut host);
    assert_eq!(host.gestures, [Gesture::Nudge], "once");
}

#[test]
fn without_the_nudge_it_stays_still() {
    let mut host = TestHost::new("reminders");
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let (mut module, _) = showing(vec![bakery], on_12th(14, 0), &mut host);
    press(&mut module, &mut host, NUDGE, Value::Set(false));
    let (saved, _) = host.prefs.read::<RemindersPrefs>("reminders");
    assert!(saved.on && !saved.nudge);
    module.tick(on_12th(16, 0), &mut host);
    assert!(host.gestures.is_empty());
    assert!(outline(&module.settings(&host.tr)).contains(
        "Switch on=false nudge: Nudge me when one is due | Wibble gives you a little nudge when \
         a reminder's time comes."
    ));
}

#[test]
fn a_reminder_just_due_is_news_for_half_an_hour_then_only_late() {
    let mut host = TestHost::new("reminders");
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let (mut module, _) = showing(vec![bakery], on_12th(15, 0), &mut host);
    for minute in [0, 10, 30] {
        module.tick(on_12th(16, minute), &mut host);
        let glance = module.glance(&host.tr).unwrap();
        assert_eq!(
            (glance.priority, glance.fresh),
            (Priority::Soon, true),
            "{minute}"
        );
        assert_eq!(card(&module, &host).urgency, 2);
    }
    // Past that, a meeting in 3 minutes outranks it: worth a look, no news.
    for (hour, minute) in [(16, 31), (18, 0), (23, 59)] {
        module.tick(on_12th(hour, minute), &mut host);
        let glance = module.glance(&host.tr).unwrap();
        assert_eq!((glance.priority, glance.fresh), (Priority::Notice, false));
        let shown = card(&module, &host);
        assert_eq!((shown.tone, shown.urgency), (Tone::Notice, 1));
        assert_eq!(shown.reading, "Call the bakery, was due 4\u{a0}pm");
    }
}

#[test]
fn a_reminder_due_soon_shows_over_the_head() {
    let mut host = TestHost::new("reminders");
    let bakery = timed("bakery", "Call the bakery", on_12th(16, 0));
    let (mut module, _) = showing(vec![bakery], on_12th(14, 0), &mut host);
    let glance = module.glance(&host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Todo, Priority::Ambient)
    );
    module.tick(on_12th(15, 50), &mut host);
    let glance = module.glance(&host.tr).unwrap();
    assert_eq!(glance.priority, Priority::Soon);
    assert_eq!(glance.words, card(&module, &host).reading);
    assert!(!glance.figure.is_empty() && glance.figure.chars().count() <= 8);
}

#[test]
fn the_panel_lists_today_and_the_late_ones_each_with_done() {
    let mut host = TestHost::new("reminders");
    let list = vec![
        timed("bakery", "Call the bakery", on_12th(16, 0)),
        timed("vet", "Call the vet", on_12th(9, 15)),
        on_day("plants", "Water the plants", 12),
        on_day("bins", "Take the bins out", 11),
        on_day("tax", "Tax return", 2),
        on_day("next", "Next week", 19),
        undated("book", "Return the book"),
    ];
    let (mut module, pipe) = showing(list, on_12th(14, 0), &mut host);
    assert_eq!(
        panel_outline(&module.panel(&host.tr).unwrap()),
        "== Reminders\n\
         Checks:\n\
         - Tax return (late) [Done]\n\
         - Take the bins out | yesterday (late) [Done]\n\
         - Call the vet | Was due 9:15\u{a0}am (late) [Done]\n\
         - Call the bakery | Due 4\u{a0}pm [Done]\n\
         - Water the plants | Today [Done]\n\
         Empty: 2 more for later, in Reminders\n"
    );
    // A row's "Done" ticks off that reminder, not the card's.
    let card_done = card(&module, &host).actions[0].key;
    assert_eq!(card_done, done_key("tax"));
    press(&mut module, &mut host, done_key("bakery"), Value::Press);
    assert_eq!(pipe.borrow().acted, ["bakery"]);
    assert!(!panel_outline(&module.panel(&host.tr).unwrap()).contains("bakery"));
    // A reminder for later is in no row: its press does nothing.
    module.done_at = None;
    press(&mut module, &mut host, done_key("next"), Value::Press);
    assert_eq!(pipe.borrow().acted, ["bakery"]);
    let french = TestHost::new("reminders").french();
    let panel = panel_outline(&module.panel(&french.tr).unwrap());
    assert!(
        panel.contains("- Call the vet | Prévu à 9\u{a0}h\u{a0}15 (en retard) [Fait]\n"),
        "{panel}"
    );
    assert!(
        panel.ends_with("Empty: Encore 2 pour plus tard, dans Rappels\n"),
        "{panel}"
    );
}

#[test]
fn nothing_due_the_panel_says_so() {
    let mut host = TestHost::new("reminders");
    let (module, _) = showing(
        vec![undated("book", "Return the book")],
        on_12th(14, 0),
        &mut host,
    );
    assert_eq!(
        panel_outline(&module.panel(&host.tr).unwrap()),
        "== Reminders\n\
         Empty: Nothing due today\n\
         Empty: 1 more for later, in Reminders\n"
    );
}

#[test]
fn a_card_placed_big_lists_the_reminders_but_the_one_it_reads() {
    let host = TestHost::new("reminders");
    let reminders = Reminders::sample(false);
    let reading = reminders.cards(&host.tr)[0].reading.clone();
    let blocks = reminders.card_more(super::CARD, &host.tr);
    let rows: Vec<&crate::module::Row> = blocks
        .iter()
        .filter_map(|block| match block {
            crate::module::Block::Rows(rows) => Some(rows),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|row| !reading.starts_with(&row.title)));
}
