use std::cell::RefCell;
use std::rc::Rc;

use super::kit::fake::{Fed, Pipe, Shared};
use super::kit::{self, Access, News};
use super::{Agenda, CARD, Event, Next, ON, OPEN_PRIVACY, REMIND, next};
use crate::daytime::timestamp;
use crate::module::{Card, Gesture, Icon, Module, Part, Priority, Tone, Value};
use crate::modules::testing::{TestHost, find, outline, panel_outline, press};

/// An agenda whose feed is the test's pipe.
fn agenda(pipe: &Shared<Vec<Event>>) -> Agenda {
    let pipe = Rc::clone(pipe);
    Agenda::with(Box::new(move || {
        pipe.borrow_mut().opened += 1;
        Some(Box::new(Fed(Rc::clone(&pipe))) as Box<dyn kit::Feed<Vec<Event>>>)
    }))
}

fn pipe() -> Shared<Vec<Event>> {
    Rc::new(RefCell::new(Pipe::default()))
}

/// 10:00 on a mid-November weekday, local time.
fn ten() -> u64 {
    timestamp(2026, 11, 12, 10, 0).unwrap()
}

fn at(hour: u32, minute: u32) -> u64 {
    timestamp(2026, 11, 12, hour, minute).unwrap()
}

fn tomorrow_at(hour: u32, minute: u32) -> u64 {
    timestamp(2026, 11, 13, hour, minute).unwrap()
}

fn event(id: &str, title: &str, start: u64, minutes: u64) -> Event {
    Event {
        id: id.to_string(),
        title: title.to_string(),
        calendar: "Work".to_string(),
        start,
        end: start + minutes * 60,
        all_day: false,
        declined: false,
        color: None,
    }
}

fn all_day(id: &str, title: &str) -> Event {
    Event {
        all_day: true,
        start: at(0, 0),
        end: tomorrow_at(0, 0),
        ..event(id, title, at(0, 0), 0)
    }
}

/// An agenda turned on, with access and `events` read, ticked at `now`.
fn showing(events: Vec<Event>, now: u64, host: &mut TestHost) -> (Agenda, Shared<Vec<Event>>) {
    let pipe = pipe();
    let mut agenda = agenda(&pipe);
    agenda.start(host);
    press(&mut agenda, host, ON, Value::Set(true));
    pipe.borrow_mut().news = vec![News::Access(Access::Granted), News::Read(events)];
    agenda.tick(now, host);
    (agenda, pipe)
}

fn card(agenda: &Agenda, host: &TestHost) -> Card {
    agenda.cards(&host.tr).into_iter().next().expect("a card")
}

fn texts(card: &Card) -> (String, Option<String>) {
    (card.reading.clone(), card.detail.clone())
}

#[test]
fn it_starts_off_reading_nothing() {
    let pipe = pipe();
    let mut host = TestHost::new("agenda");
    let mut agenda = agenda(&pipe);
    agenda.start(&mut host);
    for second in 0..5 {
        agenda.tick(ten() + second, &mut host);
    }
    assert_eq!(pipe.borrow().opened, 0, "nothing opened while off");
    assert!(agenda.cards(&host.tr).is_empty());
    assert_eq!(
        outline(&agenda.settings(&host.tr)),
        "== Services: Agenda (main: on)\n\
         Tile Calendar Apps Off: Your calendar\n\
         Switch on=false on: Show my next event | From the Calendar app. Nothing leaves your Mac.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n\
         == Permissions: Calendars\n\
         Link Service(\"agenda\") (Off): Calendars | For Agenda · not asked\n"
    );
    assert!(host.problems.is_empty());
}

#[test]
fn turning_it_on_asks_at_once_and_says_so() {
    let pipe = pipe();
    let mut host = TestHost::new("agenda");
    let mut agenda = agenda(&pipe);
    agenda.start(&mut host);
    press(&mut agenda, &mut host, ON, Value::Set(true));
    assert_eq!(
        pipe.borrow().opened,
        1,
        "the question comes with the switch"
    );
    assert_eq!(texts(&card(&agenda, &host)).0, "Looking at your day");
    pipe.borrow_mut().news = vec![News::Access(Access::Asking)];
    agenda.tick(ten(), &mut host);
    assert_eq!(
        texts(&card(&agenda, &host)),
        (
            "Waiting for your answer".to_string(),
            Some("macOS asks if Wibble may see your calendar".to_string())
        )
    );
    // Saved on.
    let (saved, _) = host.prefs.read::<super::AgendaPrefs>("agenda");
    assert!(saved.on);
    // Ticks later, still one feed.
    agenda.tick(ten() + 1, &mut host);
    assert_eq!(pipe.borrow().opened, 1);
    assert!(
        outline(&agenda.settings(&host.tr))
            .contains("Pick chosen=1 remind: Remind me before an event [Off, 5 min, 10 min]")
    );
}

#[test]
fn refused_it_stays_on_says_how_to_allow_and_lets_go_when_off() {
    let pipe = pipe();
    let mut host = TestHost::new("agenda");
    let mut agenda = agenda(&pipe);
    agenda.start(&mut host);
    press(&mut agenda, &mut host, ON, Value::Set(true));
    pipe.borrow_mut().news = vec![News::Access(Access::Refused)];
    agenda.tick(ten(), &mut host);
    assert_eq!(
        host.problems.last().cloned().flatten().as_deref(),
        Some(
            "macOS does not let Wibble see your calendar: allow it in System Settings › \
             Privacy & Security › Calendars."
        )
    );
    let shown = card(&agenda, &host);
    assert_eq!(
        texts(&shown),
        (
            "Cannot see your calendar".to_string(),
            Some("Allow it in Settings".to_string())
        )
    );
    assert_eq!((shown.tone, shown.urgency), (Tone::Calm, 0));
    let sections = agenda.settings(&host.tr);
    assert!(find(&sections, OPEN_PRIVACY).is_some());
    assert!(matches!(
        find(&sections, ON),
        Some(crate::module::Control::Switch { on: true, .. })
    ));
    assert!(host.changed.contains(&Part::Settings));
    press(&mut agenda, &mut host, ON, Value::Set(false));
    assert_eq!(host.problems.last(), Some(&None), "off, nothing is wrong");
    assert!(agenda.cards(&host.tr).is_empty());
    assert!(agenda.feed.is_none(), "off, nothing is read");
}

#[test]
fn the_page_says_what_macos_allows_with_its_system_settings_page() {
    let pipe = pipe();
    let mut host = TestHost::new("agenda");
    let mut agenda = agenda(&pipe);
    agenda.start(&mut host);
    press(&mut agenda, &mut host, ON, Value::Set(true));
    let page = |agenda: &Agenda, host: &TestHost| outline(&agenda.settings(&host.tr));
    // Before macOS answers, it waits, as its tile says, and can ask again.
    let asking = "Action allow_access: Calendars | macOS waits for your answer. [Allow]";
    assert!(
        page(&agenda, &host).contains(asking),
        "{}",
        page(&agenda, &host)
    );
    assert!(page(&agenda, &host).contains("Tile Calendar Apps Waiting"));
    for (access, said) in [
        (Access::Asking, asking),
        (
            Access::Granted,
            "Action open_privacy: Calendars | Allowed. [Open System Settings]",
        ),
        (
            Access::Refused,
            "Action open_privacy: Calendars | Not allowed. Allow Wibble in System Settings › \
             Privacy & Security › Calendars. [Open System Settings]",
        ),
    ] {
        pipe.borrow_mut().news = vec![News::Access(access)];
        agenda.tick(ten(), &mut host);
        let text = page(&agenda, &host);
        assert!(text.contains(said), "{text}");
    }
    // Allow asks again from a new reader.
    let opened = pipe.borrow().opened;
    press(
        &mut agenda,
        &mut host,
        crate::modules::access::ALLOW,
        Value::Press,
    );
    assert_eq!(pipe.borrow().opened, opened + 1);
}

#[test]
fn a_run_from_the_source_never_asks() {
    let pipe = pipe();
    let mut host = TestHost::new("agenda");
    let mut agenda = agenda(&pipe);
    agenda.start(&mut host);
    press(&mut agenda, &mut host, ON, Value::Set(true));
    pipe.borrow_mut().news = vec![News::Access(Access::NoApp)];
    agenda.tick(ten(), &mut host);
    let said = host.problems.last().cloned().flatten().unwrap();
    assert!(said.starts_with("Only the Wibble app can ask"), "{said}");
    assert_eq!(texts(&card(&agenda, &host)).0, "Cannot see your calendar");
}

#[test]
fn the_next_event_is_the_one_starting_within_the_hour() {
    let tomorrow = tomorrow_at(0, 0);
    let review = event("review", "Design review", at(10, 12), 30);
    let lunch = event("lunch", "Lunch", at(12, 30), 60);
    let events = vec![lunch.clone(), review.clone(), all_day("off", "Holiday")];
    assert_eq!(
        next(&events, ten(), tomorrow),
        Next::Starts {
            event: &review,
            minutes: 12
        }
    );
    // During the review, lunch is more than an hour away.
    assert_eq!(next(&events, at(10, 20), tomorrow), Next::During(&review));
    // After it: free until lunch.
    assert_eq!(next(&events, at(10, 45), tomorrow), Next::FreeUntil(&lunch));
    // Seconds before lunch, it starts now (a minute, rounded up).
    assert_eq!(
        next(&events, at(12, 30) - 20, tomorrow),
        Next::Starts {
            event: &lunch,
            minutes: 1
        }
    );
    assert_eq!(
        next(&events, at(12, 30), tomorrow),
        Next::Starts {
            event: &lunch,
            minutes: 0
        }
    );
}

#[test]
fn declined_and_all_day_events_never_lead() {
    let tomorrow = tomorrow_at(0, 0);
    let mut declined = event("no", "Optional sync", at(10, 5), 30);
    declined.declined = true;
    let standup = event("standup", "Standup", tomorrow_at(9, 30), 15);
    let holiday = all_day("off", "Holiday");
    let events = vec![declined, holiday.clone(), standup.clone()];
    assert_eq!(
        next(&events, ten(), tomorrow),
        Next::DayDone {
            tomorrow: Some(&standup),
            all_day: vec![&holiday],
        }
    );
    assert_eq!(
        next(&[], ten(), tomorrow),
        Next::DayDone {
            tomorrow: None,
            all_day: Vec::new(),
        }
    );
}

#[test]
fn the_card_says_it_in_words_in_english_and_french() {
    let review = event("review", "Design review", at(14, 30), 30);
    let lunch = event("lunch", "Lunch with Camille", at(12, 0), 60);
    let events = vec![review.clone(), lunch];
    let cases = [
        (
            at(11, 48),
            "Lunch with Camille in 12\u{a0}min",
            "12\u{a0}pm, Work",
            "Lunch with Camille dans 12\u{a0}min",
            "12\u{a0}h, Work",
        ),
        (
            at(12, 10),
            "Lunch with Camille, until 1\u{a0}pm",
            "Work",
            "Lunch with Camille, jusqu’à 13\u{a0}h",
            "Work",
        ),
        (
            at(13, 10),
            "Free until 2:30\u{a0}pm",
            "Design review, Work",
            "Libre jusqu’à 14\u{a0}h\u{a0}30",
            "Design review, Work",
        ),
        (
            at(15, 10),
            "Nothing else today",
            "Free tomorrow too",
            "Plus rien aujourd’hui",
            "Libre demain aussi",
        ),
    ];
    for (now, en, en_detail, fr, fr_detail) in cases {
        let mut host = TestHost::new("agenda");
        let (agenda, _) = showing(events.clone(), now, &mut host);
        assert_eq!(
            texts(&card(&agenda, &host)),
            (en.to_string(), Some(en_detail.to_string()))
        );
        let french = TestHost::new("agenda").french();
        assert_eq!(
            texts(&card(&agenda, &french)),
            (fr.to_string(), Some(fr_detail.to_string()))
        );
    }
}

#[test]
fn the_day_done_tells_tomorrow_or_the_all_day_events() {
    let standup = event("standup", "Standup", tomorrow_at(9, 0), 15);
    let mut host = TestHost::new("agenda");
    let (agenda, _) = showing(vec![standup.clone()], at(18, 0), &mut host);
    assert_eq!(
        texts(&card(&agenda, &host)).1.as_deref(),
        Some("Tomorrow at 9\u{a0}am: Standup")
    );
    let french = TestHost::new("agenda").french();
    assert_eq!(
        texts(&card(&agenda, &french)).1.as_deref(),
        Some("Demain à 9\u{a0}h\u{a0}: Standup")
    );
    let events = vec![
        standup,
        all_day("a", "Holiday"),
        all_day("b", "Camille’s birthday"),
    ];
    let (agenda, _) = showing(events, at(18, 0), &mut host);
    assert_eq!(
        texts(&card(&agenda, &host)).1.as_deref(),
        Some("All day: Holiday and 1 more")
    );
}

#[test]
fn long_and_missing_titles_stay_short() {
    let mut host = TestHost::new("agenda");
    let long = event(
        "long",
        "Quarterly planning with the whole extended product team",
        at(10, 30),
        60,
    );
    let (agenda, _) = showing(vec![long], ten(), &mut host);
    assert_eq!(
        card(&agenda, &host).reading,
        "Quarterly planning with… in 30\u{a0}min"
    );
    let mut untitled = event("x", "  ", at(10, 30), 60);
    untitled.calendar.clear();
    let (agenda, _) = showing(vec![untitled], ten(), &mut host);
    assert_eq!(
        texts(&card(&agenda, &host)),
        (
            "An event in 30\u{a0}min".to_string(),
            Some("10:30\u{a0}am".to_string())
        )
    );
}

#[test]
fn an_event_within_five_minutes_wants_the_pocket() {
    let mut host = TestHost::new("agenda");
    let review = event("review", "Design review", at(10, 12), 30);
    let (mut agenda, _) = showing(vec![review], ten(), &mut host);
    let shown = card(&agenda, &host);
    assert_eq!(
        (shown.key, shown.tone, shown.urgency),
        (CARD, Tone::Calm, 0)
    );
    agenda.tick(at(10, 7), &mut host);
    let shown = card(&agenda, &host);
    assert_eq!((shown.tone, shown.urgency), (Tone::Notice, 2));
    assert!(shown.actions.is_empty());
    assert!(host.changed.contains(&Part::Cards));
}

#[test]
fn it_looks_up_once_before_each_event() {
    let mut host = TestHost::new("agenda");
    let review = event("review", "Design review", at(10, 12), 30);
    let lunch = event("lunch", "Lunch", at(12, 0), 60);
    let (mut agenda, pipe) = showing(vec![review.clone(), lunch.clone()], ten(), &mut host);
    assert!(host.gestures.is_empty(), "12 min before: not yet");
    for minute in 7..12 {
        agenda.tick(at(10, minute), &mut host);
    }
    assert_eq!(host.gestures, [Gesture::Curious], "once, 5 min before");
    // A new reading of the same events does not look up again.
    pipe.borrow_mut().news = vec![News::Read(vec![review, lunch])];
    agenda.tick(at(10, 11) + 30, &mut host);
    assert_eq!(host.gestures, [Gesture::Curious]);
    // Ten minutes, chosen: lunch gets its look ten minutes before.
    press(&mut agenda, &mut host, REMIND, Value::Pick(2));
    agenda.tick(at(11, 49), &mut host);
    assert_eq!(host.gestures.len(), 1);
    agenda.tick(at(11, 50), &mut host);
    assert_eq!(host.gestures, [Gesture::Curious, Gesture::Curious]);
    let (saved, _) = host.prefs.read::<super::AgendaPrefs>("agenda");
    assert_eq!(saved.remind, 10);
}

#[test]
fn off_it_never_looks_up() {
    let mut host = TestHost::new("agenda");
    let review = event("review", "Design review", at(10, 12), 30);
    let (mut agenda, _) = showing(vec![review], ten(), &mut host);
    press(&mut agenda, &mut host, REMIND, Value::Pick(0));
    for minute in 0..12 {
        agenda.tick(at(10, minute), &mut host);
    }
    assert!(host.gestures.is_empty());
}

#[test]
fn a_day_starts_at_local_midnight() {
    let start = kit::day_start(at(15, 42), 0).unwrap();
    assert_eq!(start, at(0, 0));
    assert_eq!(kit::day_start(at(0, 0), 1).unwrap(), tomorrow_at(0, 0));
    assert_eq!(
        kit::day_start(at(23, 59), 2).unwrap(),
        timestamp(2026, 11, 14, 0, 0).unwrap()
    );
}

#[test]
fn clocks_read_as_people_say_them() {
    let en = TestHost::new("agenda");
    let fr = TestHost::new("agenda").french();
    let cases = [
        (at(0, 0), "12\u{a0}am", "0\u{a0}h"),
        (at(9, 5), "9:05\u{a0}am", "9\u{a0}h\u{a0}05"),
        (at(12, 0), "12\u{a0}pm", "12\u{a0}h"),
        (at(15, 0), "3\u{a0}pm", "15\u{a0}h"),
        (at(23, 30), "11:30\u{a0}pm", "23\u{a0}h\u{a0}30"),
    ];
    for (time, english, french) in cases {
        assert_eq!(kit::clock(time, &en.tr, &super::CLOCK), english);
        assert_eq!(kit::clock(time, &fr.tr, &super::CLOCK), french);
    }
}

#[test]
fn the_next_meeting_shows_over_the_head_soon_in_its_last_minutes() {
    let mut host = TestHost::new("agenda");
    let review = event("review", "Design review", at(10, 12), 30);
    let lunch = event("lunch", "Lunch", at(12, 30), 60);
    let (mut agenda, _) = showing(vec![review, lunch], ten(), &mut host);
    let glance = agenda.glance(&host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Calendar, Priority::Notice)
    );
    assert_eq!(glance.figure, "12\u{a0}min");
    // In the jelly's own words; the card keeps the plain ones.
    assert_eq!(
        glance.words,
        "Design review in 12\u{a0}min. Shall we hop over?"
    );
    assert_eq!(
        agenda.cards(&host.tr)[0].reading,
        "Design review in 12\u{a0}min"
    );
    agenda.tick(at(10, 8), &mut host);
    let glance = agenda.glance(&host.tr).unwrap();
    assert_eq!((glance.priority, glance.stage), (Priority::Soon, 0));
    assert_eq!(glance.figure, "4\u{a0}min");
    // As it starts: the same meeting, one stage further.
    let soon = glance.key;
    agenda.tick(at(10, 11), &mut host);
    let glance = agenda.glance(&host.tr).unwrap();
    assert_eq!((glance.key, glance.stage), (soon, 1));
    assert!(glance.words.starts_with("Design review in 1\u{a0}min."));
    // During it, an ambient glance at its end; after it, the free time.
    agenda.tick(at(10, 20), &mut host);
    assert_eq!(agenda.glance(&host.tr).unwrap().priority, Priority::Ambient);
    agenda.tick(at(10, 45), &mut host);
    let free = agenda.glance(&host.tr).unwrap();
    assert_eq!(free.priority, Priority::Ambient);
    assert!(free.words.starts_with("Free until"), "{}", free.words);
    assert!(host.changed.contains(&Part::Glance));
    let mut french = TestHost::new("agenda").french();
    let review = event("review", "Revue de design", at(10, 12), 30);
    let (agenda, _) = showing(vec![review], ten(), &mut french);
    assert_eq!(
        agenda.glance(&french.tr).unwrap().words,
        "Revue de design dans 12\u{a0}min. On s\u{2019}y rend d\u{2019}un bond\u{a0}?"
    );
}

#[test]
fn the_panel_lists_the_rest_of_today_then_tomorrow_to_read_only() {
    let mut host = TestHost::new("agenda");
    let mut review = event("review", "Design review", at(9, 30), 60);
    review.calendar = String::new();
    let mut declined = event("skip", "Skipped", at(15, 0), 30);
    declined.declined = true;
    let events = vec![
        event("early", "Breakfast", at(8, 0), 30),
        review,
        event("lunch", "Lunch", at(12, 30), 60),
        declined,
        all_day("trip", "Trip"),
        event("standup", "Standup", tomorrow_at(9, 30), 15),
        event("dentist", "Dentist", tomorrow_at(11, 0), 45),
        event("plan", "Planning", tomorrow_at(14, 0), 60),
        event("late", "Fourth", tomorrow_at(16, 0), 60),
    ];
    let (agenda, _) = showing(events, ten(), &mut host);
    // Today hour by hour from the review under way, the all-day one in a
    // line, then tomorrow's first three.
    assert_eq!(
        panel_outline(&agenda.panel(&host.tr).unwrap()),
        "== Agenda\n\
         Day: Today Thursday 12 (6 hours)\n\
         - Design review 570-630\n\
         - Lunch 750-810\n\
         Say: All day: Trip\n\
         Label: Tomorrow\n\
         Say: 9:30\u{a0}am · Standup\n\
         11\u{a0}am · Dentist\n\
         2\u{a0}pm · Planning\n"
    );
    // Its events carry their calendar's colour.
    let Some(crate::module::Block::Day(day)) =
        agenda.panel(&host.tr).unwrap().blocks.first().cloned()
    else {
        panic!("a day");
    };
    assert_eq!(day.now, Some(600));
    assert_eq!(day.events[1].detail.as_deref(), Some("Work"));
    assert_eq!(day.events[0].detail, None, "no calendar name");
    // A full day shows its hours up to the last.
    let mut busy = TestHost::new("agenda").french();
    let day: Vec<_> = (0..7)
        .map(|i| event(&format!("e{i}"), &format!("Event {i}"), at(11 + i, 0), 30))
        .chain([event("standup", "Standup", tomorrow_at(9, 30), 15)])
        .collect();
    let (agenda, _) = showing(day, ten(), &mut busy);
    let outline = panel_outline(&agenda.panel(&busy.tr).unwrap());
    assert!(outline.contains("(9 hours)\n"), "{outline}");
    assert!(outline.contains("- Event 6 1020-1050\n"), "{outline}");
    assert!(outline.contains("Label: Demain\nSay: "), "{outline}");
    assert!(outline.contains(" · Standup"), "{outline}");
    // Nothing on either day, in French.
    let mut french = TestHost::new("agenda").french();
    let (agenda, _) = showing(Vec::new(), ten(), &mut french);
    assert_eq!(
        panel_outline(&agenda.panel(&french.tr).unwrap()),
        "== Agenda\n\
         Label: Aujourd’hui\n\
         Empty: Plus rien aujourd’hui\n\
         Label: Demain\n\
         Empty: Rien pour l’instant\n"
    );
}

#[test]
fn refused_the_panel_says_how_to_allow() {
    let mut host = TestHost::new("agenda");
    let (mut agenda, pipe) = showing(Vec::new(), ten(), &mut host);
    pipe.borrow_mut().news = vec![News::Access(Access::Refused)];
    agenda.tick(ten() + 1, &mut host);
    let panel = agenda.panel(&host.tr).unwrap();
    assert!(panel_outline(&panel).ends_with("Buttons: [Open Privacy & Security]\n"));
    press(&mut agenda, &mut host, ON, Value::Set(false));
    assert_eq!(agenda.panel(&host.tr), None);
}

#[test]
fn a_card_placed_big_lists_the_events_but_the_one_it_reads() {
    let host = TestHost::new("agenda");
    let agenda = Agenda::sample(false);
    let reading = agenda.cards(&host.tr)[0].reading.clone();
    let blocks = agenda.card_more(CARD, &host.tr);
    assert!(!blocks.is_empty());
    for block in &blocks {
        if let crate::module::Block::Rows(rows) = block {
            assert!(rows.iter().all(|row| !reading.starts_with(&row.title)));
        }
    }
}

#[test]
fn its_readings_are_the_next_meetings_soonest_first() {
    use crate::module::watch::Reading;
    let mut host = TestHost::new("agenda");
    let mut declined = event("no", "Declined", at(10, 20), 30);
    declined.declined = true;
    let events = vec![
        event("later", "Review", at(11, 0), 30),
        all_day("day", "Birthday"),
        declined,
        event("past", "Standup", at(9, 0), 15),
        event("soon", "Sync", at(10, 5), 30),
    ];
    let (mut module, _pipe) = showing(events, ten(), &mut host);
    assert_eq!(
        module.readings(),
        [
            Reading::Meeting {
                id: "soon".into(),
                title: "Sync".into(),
                start: at(10, 5),
            },
            Reading::Meeting {
                id: "later".into(),
                title: "Review".into(),
                start: at(11, 0),
            },
        ]
    );
    press(&mut module, &mut host, ON, Value::Set(false));
    assert_eq!(module.readings(), []);
}

#[test]
fn a_date_knows_its_weekday() {
    use crate::daytime::Date;
    // Monday 16 November 2026, Sunday 1 March 2026, Thursday 1 January 2026.
    let day = |year, month, day| super::weekday(Date { year, month, day });
    assert_eq!(day(2026, 11, 16), 0);
    assert_eq!(day(2026, 3, 1), 6);
    assert_eq!(day(2026, 1, 1), 3);
}

#[test]
fn a_day_shows_the_hours_of_its_events_and_now() {
    use super::day_span;
    // 15:00 to 16:00, 16:30 to 17:30, 19:00 to 20:00, now 15:05.
    let events = [(900, 960), (990, 1050), (1140, 1200)];
    assert_eq!(day_span(&events, Some(905), 6), (900, 1260));
    // Nothing left: six hours from now.
    assert_eq!(day_span(&[], Some(605), 6), (600, 960));
    // Late at night, still within the day.
    assert_eq!(day_span(&[(1380, 1440)], Some(1390), 6), (1080, 1440));
}
