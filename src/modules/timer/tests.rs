use std::time::{Duration, Instant};

use super::{CALM, CARD, LENGTH, LESS, MORE, ON, START, STOP, Timer, TimerPrefs};
use crate::module::ui::Dial;
use crate::module::{
    Block, Card, CardAction, Gesture, Icon, MenuItem, MenuKind, MenuPlace, Module, Panel, Part,
    Priority, Stance, Tone, Value,
};
use crate::modules::testing::{TestHost, outline, press};

const MIN: Duration = Duration::from_secs(60);

fn started(host: &mut TestHost) -> Timer {
    let mut timer = Timer::new();
    timer.start(host);
    timer
}

fn card(timer: &Timer, host: &TestHost) -> Card {
    timer.cards(&host.tr).into_iter().next().expect("a card")
}

/// The panel's figure and its main button's key.
fn figure(timer: &Timer, host: &TestHost) -> (String, crate::module::ControlKey) {
    let panel = timer.panel(&host.tr).expect("a panel");
    panel
        .blocks
        .iter()
        .find_map(|block| match block {
            Block::Dial(Dial {
                figure,
                main: Some(main),
                ..
            }) => Some((figure.clone(), main.key)),
            _ => None,
        })
        .expect("a figure")
}

/// Whether − and + can be used, on the card.
fn steppers(timer: &Timer, host: &TestHost) -> (bool, bool) {
    let shown = card(timer, host);
    (shown.actions[1].enabled, shown.actions[2].enabled)
}

fn count(host: &TestHost, part: Part) -> usize {
    host.changed.iter().filter(|p| **p == part).count()
}

#[test]
fn it_waits_with_a_card_a_menu_item_and_its_page() {
    let mut host = TestHost::new("timer");
    let timer = started(&mut host);
    assert_eq!(
        card(&timer, &host),
        Card {
            art: crate::module::Art::gauge(crate::module::Gauge::Ring {
                fill: 0.0,
                label: String::new(),
            }),
            key: CARD,
            title: "Timer".to_string(),
            reading: "25\u{a0}min".to_string(),
            detail: Some("Ready when you are".to_string()),
            tone: Tone::Calm,
            urgency: 0,
            actions: vec![
                CardAction::press(START, "Start"),
                CardAction::press(LESS, "5\u{a0}minutes less").icon(Icon::Minus),
                CardAction::press(MORE, "5\u{a0}minutes more").icon(Icon::Plus),
            ],
        }
    );
    assert_eq!(
        timer.menu(&host.tr),
        [MenuItem {
            key: START,
            title: "Start a focus timer".to_string(),
            glyph: Some(crate::ui::creature_menu::Glyph::Icon(
                crate::module::Icon::Timer
            )),
            kind: MenuKind::Do,
            place: MenuPlace::Tools,
        }]
    );
    assert_eq!(
        outline(&timer.settings(&host.tr)),
        "== Services: Timer (main: on)\n\
         Tile Timer Tools On: none\n\
         Switch on=true on: Offer a focus timer\n\
         Pick chosen=1 length: Usual length [15\u{a0}min, 25\u{a0}min, 45\u{a0}min, \
         60\u{a0}min] (row) | The starting length. A timer stops when Wibble quits.\n\
         Link Page(Reactions): Quiet during a focus timer | In Wibble › Reactions and \
         calm.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n\
         == Reactions: Timer\n\
         Switch on=true calm: Quiet during a focus timer | Fewer reactions, so nothing \
         pulls you away.\n"
    );
    assert!(host.stances.is_empty() && host.gestures.is_empty());
}

#[test]
fn a_run_counts_down_on_the_card_once_a_second() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, START, Value::Press);
    let t = Instant::now();
    let shown = card(&timer, &host);
    assert_eq!(shown.reading, "25:00");
    assert_eq!(shown.detail.as_deref(), Some("Focus time left"));
    assert_eq!(shown.tone, Tone::Active);
    assert_eq!(shown.urgency, 0);
    assert_eq!(shown.actions[0].key, STOP);
    assert_eq!(timer.menu(&host.tr)[0].key, STOP);
    assert_eq!(host.stance_now(), Some(Stance::Calm));
    assert_eq!(figure(&timer, &host), ("25:00".to_string(), STOP));
    let cards = count(&host, Part::Cards);
    // Many ticks within the same second say nothing new.
    for ms in [100, 200, 300] {
        timer.poll(&mut host, t + Duration::from_millis(ms));
    }
    assert_eq!(count(&host, Part::Cards), cards);
    timer.poll(&mut host, t + Duration::from_secs(1));
    assert_eq!(card(&timer, &host).reading, "24:59");
    assert_eq!(count(&host, Part::Cards), cards + 1);
    assert_eq!(figure(&timer, &host).0, "24:59", "the panel too");
    let settings = count(&host, Part::Settings);
    timer.poll(&mut host, t + Duration::from_secs(2));
    assert_eq!(
        count(&host, Part::Settings),
        settings,
        "the page holds only settings"
    );
    timer.poll(&mut host, t + 24 * MIN + Duration::from_secs(30));
    assert_eq!(card(&timer, &host).reading, "0:30");
    // A second Start while running changes nothing.
    press(&mut timer, &mut host, START, Value::Press);
    assert_ne!(card(&timer, &host).reading, "25:00");
}

#[test]
fn the_end_is_joyful_asks_for_the_free_place_then_rests() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, LENGTH, Value::Pick(0));
    press(&mut timer, &mut host, START, Value::Press);
    let end = Instant::now() + 15 * MIN;
    timer.poll(&mut host, end);
    assert_eq!(host.gestures, [Gesture::Done]);
    assert_eq!(host.stance_now(), None, "calm lets go");
    let done = card(&timer, &host);
    assert_eq!(done.reading, "All done!");
    assert_eq!(
        done.detail.as_deref(),
        Some("15\u{a0}min of focus, time for a break")
    );
    assert_eq!(done.tone, Tone::Notice);
    assert!(done.urgency > 0);
    assert_eq!(done.actions[0].title, "Start again");
    assert_eq!(done.actions.len(), 1, "no − nor + beside no length");
    assert_eq!(timer.menu(&host.tr)[0].key, START);
    let panel = timer.panel(&host.tr).unwrap();
    assert_eq!(
        panel.blocks[0],
        Block::Say("All done, well played! Time for a break.".to_string())
    );
    timer.poll(&mut host, end + MIN);
    assert_eq!(host.gestures, [Gesture::Done], "once");
    timer.poll(&mut host, end + 3 * MIN);
    let rested = card(&timer, &host);
    assert_eq!(rested.reading, "15\u{a0}min");
    assert_eq!(rested.urgency, 0);
}

#[test]
fn starting_again_from_done_runs_the_chosen_length() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, START, Value::Press);
    timer.poll(&mut host, Instant::now() + 25 * MIN);
    press(&mut timer, &mut host, LENGTH, Value::Pick(2));
    assert_eq!(
        card(&timer, &host).detail.as_deref(),
        Some("25\u{a0}min of focus, time for a break"),
        "the run that ended keeps its length"
    );
    timer.pressed_at = None;
    press(&mut timer, &mut host, START, Value::Press);
    assert_eq!(card(&timer, &host).reading, "45:00");
    assert_eq!(host.stance_now(), Some(Stance::Calm));
}

#[test]
fn stop_ends_the_run_without_a_word() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, STOP, Value::Press);
    assert!(host.changed.is_empty(), "nothing to stop");
    press(&mut timer, &mut host, START, Value::Press);
    timer.pressed_at = None;
    press(&mut timer, &mut host, STOP, Value::Press);
    assert_eq!(card(&timer, &host).reading, "25\u{a0}min");
    assert_eq!(host.stances, [Some(Stance::Calm), None]);
    timer.poll(&mut host, Instant::now() + 30 * MIN);
    assert!(host.gestures.is_empty(), "a stopped run never ends");
    // A press is the only thing Start and Stop take.
    press(&mut timer, &mut host, START, Value::Set(true));
    assert_eq!(card(&timer, &host).tone, Tone::Calm);
}

#[test]
fn a_run_ends_at_the_wake_when_its_time_passed_in_the_sleep() {
    use std::cell::Cell;
    use std::rc::Rc;
    let slept = Rc::new(Cell::new(Duration::ZERO));
    let asleep = Rc::clone(&slept);
    let mut host = TestHost::new("timer");
    let mut timer = Timer::with_wall(Box::new(move |at| {
        crate::daytime::Moment::of(at) + asleep.get()
    }));
    timer.start(&mut host);
    // 10:00, 25 minutes; at 10:10 the lid closes until 11:00, and the
    // instants (which do not count the sleep) only moved on by a second.
    press(&mut timer, &mut host, START, Value::Press);
    let t = Instant::now();
    timer.poll(&mut host, t + 10 * MIN);
    assert_eq!(card(&timer, &host).reading, "15:00");
    slept.set(50 * MIN);
    timer.poll(&mut host, t + 10 * MIN + Duration::from_secs(1));
    assert_eq!(host.gestures, [Gesture::Done], "over at the wake");
    assert_eq!(card(&timer, &host).reading, "All done!");
    assert_eq!(host.stance_now(), None);
    timer.poll(&mut host, t + 11 * MIN);
    assert_eq!(host.gestures, [Gesture::Done], "once");
    // The done card shows its three minutes from the wake.
    timer.poll(&mut host, t + 13 * MIN + Duration::from_secs(2));
    assert_eq!(card(&timer, &host).reading, "25\u{a0}min");
}

#[test]
fn a_double_click_on_start_does_not_stop_it() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    // The card's Start becomes Stop at once: the second click lands on it.
    press(&mut timer, &mut host, START, Value::Press);
    assert_eq!(card(&timer, &host).actions[0].key, STOP);
    press(&mut timer, &mut host, STOP, Value::Press);
    assert_eq!(card(&timer, &host).reading, "25:00", "still running");
    assert_eq!(host.stances, [Some(Stance::Calm)]);
    // A stop of its own, a moment later, stops it.
    timer.pressed_at = timer.pressed_at.map(|at| at - Duration::from_secs(1));
    press(&mut timer, &mut host, STOP, Value::Press);
    assert_eq!(card(&timer, &host).reading, "25\u{a0}min");
}

#[test]
fn a_length_chosen_while_running_waits_for_the_next_start() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, START, Value::Press);
    press(&mut timer, &mut host, LENGTH, Value::Pick(3));
    assert_eq!(card(&timer, &host).reading, "25:00");
    let (saved, _) = host.prefs.read::<TimerPrefs>("timer");
    assert_eq!(saved.minutes, 60);
    press(&mut timer, &mut host, LENGTH, Value::Pick(9));
    assert_eq!(host.prefs.read::<TimerPrefs>("timer").0.minutes, 60);
}

#[test]
fn calm_follows_its_switch_at_once() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, CALM, Value::Set(false));
    press(&mut timer, &mut host, START, Value::Press);
    assert!(host.stances.is_empty(), "not asked for");
    press(&mut timer, &mut host, CALM, Value::Set(true));
    assert_eq!(host.stance_now(), Some(Stance::Calm));
    press(&mut timer, &mut host, CALM, Value::Set(true));
    assert_eq!(host.stances.len(), 1, "a repeat changes nothing");
    press(&mut timer, &mut host, CALM, Value::Set(false));
    assert_eq!(host.stance_now(), None);
}

#[test]
fn off_takes_the_card_the_menu_and_the_run() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, START, Value::Press);
    press(&mut timer, &mut host, ON, Value::Set(false));
    assert!(timer.cards(&host.tr).is_empty());
    assert!(timer.menu(&host.tr).is_empty());
    assert_eq!(host.stance_now(), None);
    // The switch, its tile and links; its calm on the reactions' page.
    assert_eq!(outline(&timer.settings(&host.tr)).lines().count(), 7);
    assert!(!host.prefs.read::<TimerPrefs>("timer").0.on);
    press(&mut timer, &mut host, START, Value::Press);
    assert!(timer.cards(&host.tr).is_empty(), "not offered, not started");
    timer.poll(&mut host, Instant::now() + 30 * MIN);
    assert!(host.gestures.is_empty());
    press(&mut timer, &mut host, ON, Value::Set(true));
    assert_eq!(card(&timer, &host).reading, "25\u{a0}min");
}

#[test]
fn quitting_lets_go_and_nothing_resumes() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, START, Value::Press);
    timer.quit(&mut host);
    assert_eq!(host.stance_now(), None);
    let mut again = Timer::new();
    again.start(&mut host);
    assert_eq!(card(&again, &host).reading, "25\u{a0}min");
}

#[test]
fn saved_settings_come_back_and_odd_ones_read_as_defaults() {
    let mut host = TestHost::new("timer");
    host.prefs
        .for_module("timer")
        .write(&TimerPrefs {
            on: true,
            minutes: 45,
            calm: false,
        })
        .unwrap();
    let timer = started(&mut host);
    assert_eq!(card(&timer, &host).reading, "45\u{a0}min");
    let mut odd = TestHost::new("timer");
    odd.prefs
        .for_module("timer")
        .write(&TimerPrefs {
            on: true,
            minutes: 7,
            calm: true,
        })
        .unwrap();
    let timer = started(&mut odd);
    assert_eq!(card(&timer, &odd).reading, "25\u{a0}min");
    assert!(outline(&timer.settings(&odd.tr)).contains("Pick chosen=1 length"));
}

#[test]
fn it_speaks_french() {
    let mut host = TestHost::new("timer").french();
    let mut timer = started(&mut host);
    let idle = card(&timer, &host);
    assert_eq!(idle.title, "Minuteur");
    assert_eq!(idle.detail.as_deref(), Some("Prêt quand vous l’êtes"));
    assert_eq!(idle.actions[0].title, "Lancer");
    press(&mut timer, &mut host, START, Value::Press);
    assert_eq!(card(&timer, &host).actions[0].title, "Arrêter");
    assert_eq!(timer.menu(&host.tr)[0].title, "Arrêter le minuteur");
    timer.poll(&mut host, Instant::now() + 25 * MIN);
    let done = card(&timer, &host);
    assert_eq!(done.reading, "C’est fini\u{a0}!");
    assert_eq!(
        done.detail.as_deref(),
        Some("25\u{a0}min de concentration, place à la pause")
    );
    assert!(outline(&timer.settings(&host.tr)).contains("Calme pendant un minuteur"));
}

#[test]
fn a_run_shows_its_clock_over_the_head_then_that_it_is_done() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    assert_eq!(timer.glance(&host.tr), None, "waiting: nothing to show");
    press(&mut timer, &mut host, LENGTH, Value::Pick(0));
    press(&mut timer, &mut host, START, Value::Press);
    let start = Instant::now();
    timer.poll(&mut host, start + Duration::from_secs(3 * 60 + 48));
    let glance = timer.glance(&host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Timer, Priority::Ambient),
        "running: the user knows, nothing to tell"
    );
    assert_eq!(glance.figure, "11:12");
    assert_eq!(glance.words, "Focus timer: about 12\u{a0}min left");
    timer.poll(&mut host, start + 15 * MIN);
    let done = timer.glance(&host.tr).unwrap();
    assert_eq!((done.icon, done.fresh), (Icon::Check, true));
    assert_eq!(done.priority, Priority::Notice, "its end is told");
    assert_ne!(done.key, glance.key);
    assert_eq!(done.figure, "15\u{a0}min");
    assert_eq!(host.remarks.len(), 1);
    assert_eq!(
        host.remarks[0].text,
        "That’s a wrap! Time for a stretch? I’ll wiggle along."
    );
    timer.poll(&mut host, start + 18 * MIN);
    assert_eq!(timer.glance(&host.tr), None, "rested again");
    assert!(count(&host, Part::Glance) >= 3);
}

#[test]
fn the_end_is_said_in_french() {
    let mut host = TestHost::new("timer").french();
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, LENGTH, Value::Pick(0));
    press(&mut timer, &mut host, START, Value::Press);
    let start = Instant::now();
    timer.poll(&mut host, start + 14 * MIN + Duration::from_secs(30));
    assert_eq!(
        timer.glance(&host.tr).unwrap().words,
        "Minuteur\u{a0}: moins d’une minute"
    );
    timer.poll(&mut host, start + 15 * MIN);
    assert_eq!(
        host.remarks[0].text,
        "Et voilà, c’est fini\u{a0}! On s’étire un peu\u{a0}? Moi, je gigote."
    );
}

#[test]
fn its_panel_shows_the_time_its_steppers_and_what_it_is_doing() {
    let mut host = TestHost::new("timer");
    let timer = started(&mut host);
    let panel = timer.panel(&host.tr).unwrap();
    assert_eq!(
        panel,
        Panel {
            size: crate::module::SheetSize::wide(300.0),
            title: "Timer".to_string(),
            blocks: vec![Block::Dial(Dial {
                figure: "25:00".to_string(),
                words: "Ready for 25\u{a0}min of focus.".to_string(),
                caption: "Ready when you are".to_string(),
                left: 1.0,
                running: false,
                less: Some(CardAction::press(LESS, "5\u{a0}minutes less").icon(Icon::Minus)),
                more: Some(CardAction::press(MORE, "5\u{a0}minutes more").icon(Icon::Plus)),
                main: Some(CardAction::press(START, "Start")),
            })],
            per_card: Vec::new(),
        }
    );
    // Running, it says so under the time left, and its ring is full and
    // runs.
    let mut timer = timer;
    press(&mut timer, &mut host, START, Value::Press);
    let dial = timer
        .panel(&host.tr)
        .unwrap()
        .blocks
        .into_iter()
        .find_map(|block| match block {
            Block::Dial(dial) => Some(dial),
            _ => None,
        })
        .expect("a dial");
    assert_eq!(dial.caption, "Focus time left");
    assert!(dial.running);
    assert!(dial.left > 0.99, "{}", dial.left);
}

#[test]
fn less_and_more_change_the_next_run_in_steps_of_five_minutes() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, MORE, Value::Press);
    assert_eq!(card(&timer, &host).reading, "30\u{a0}min");
    assert_eq!(figure(&timer, &host).0, "30:00");
    assert!(count(&host, Part::Cards) > 0);
    for _ in 0..10 {
        press(&mut timer, &mut host, LESS, Value::Press);
    }
    assert_eq!(card(&timer, &host).reading, "5\u{a0}min", "five at least");
    assert_eq!(steppers(&timer, &host), (false, true));
    for _ in 0..30 {
        press(&mut timer, &mut host, MORE, Value::Press);
    }
    assert_eq!(
        card(&timer, &host).reading,
        "120\u{a0}min",
        "two hours at most"
    );
    assert_eq!(steppers(&timer, &host), (true, false));
    // A start runs that length; the usual one is not saved over.
    press(&mut timer, &mut host, START, Value::Press);
    assert_eq!(card(&timer, &host).reading, "120:00");
    let (saved, _) = host.prefs.read::<TimerPrefs>("timer");
    assert_eq!(saved.minutes, 25);
}

#[test]
fn while_it_runs_less_and_more_take_or_add_time_never_ending_it() {
    let mut host = TestHost::new("timer");
    let mut timer = started(&mut host);
    press(&mut timer, &mut host, START, Value::Press);
    let t = Instant::now();
    press(&mut timer, &mut host, MORE, Value::Press);
    timer.poll(&mut host, t + Duration::from_secs(1));
    assert_eq!(card(&timer, &host).reading, "29:59");
    for _ in 0..10 {
        press(&mut timer, &mut host, LESS, Value::Press);
    }
    timer.poll(&mut host, t + Duration::from_secs(2));
    let left = card(&timer, &host).reading;
    // A minute from the press, read two seconds in.
    assert!(["0:58", "0:59", "1:00"].contains(&left.as_str()), "{left}");
    assert!(!steppers(&timer, &host).0, "nothing left to take");
    assert!(
        timer.cards(&host.tr)[0].tone == Tone::Active,
        "still running"
    );
}

#[test]
fn a_run_that_ended_long_before_the_wake_ends_without_a_word() {
    use std::cell::Cell;
    use std::rc::Rc;
    let slept = Rc::new(Cell::new(Duration::ZERO));
    let asleep = Rc::clone(&slept);
    let mut host = TestHost::new("timer");
    let mut timer = Timer::with_wall(Box::new(move |at| {
        crate::daytime::Moment::of(at) + asleep.get()
    }));
    timer.start(&mut host);
    press(&mut timer, &mut host, START, Value::Press);
    let t = Instant::now();
    timer.poll(&mut host, t + 10 * MIN);
    // The lid closed until the next morning.
    slept.set(14 * 60 * MIN);
    timer.poll(&mut host, t + 10 * MIN + Duration::from_secs(1));
    assert!(host.gestures.is_empty(), "no celebration hours late");
    assert!(host.remarks.is_empty());
    assert_eq!(card(&timer, &host).reading, "25\u{a0}min");
}

#[test]
fn a_card_placed_big_shows_today_s_runs_and_the_next_one() {
    use crate::module::Block;
    let host = TestHost::new("timer");
    let mut timer = Timer::new();
    let blocks = timer.card_more(CARD, &host.tr);
    assert!(
        matches!(&blocks[..], [Block::Facts(facts)] if facts.len() == 2),
        "{blocks:?}"
    );
    timer.finished.push((crate::daytime::now_secs(), 25));
    let blocks = timer.card_more(CARD, &host.tr);
    assert!(
        matches!(blocks.last(), Some(Block::Rows(rows)) if rows.len() == 1),
        "{blocks:?}"
    );
}
