use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use serde_json::json;

use super::away::Look;
use super::engine::Memo;
use super::form::{Choice, Form};
use super::{
    AWAY_MINUTES, BACK, CARD, CHOOSE, CLEAR, EDIT, EVERY, HOUR_MORE, LESS, MORE, MOST, NEW, NUDGE,
    ON, REMOVE, REPEAT, SEEN, SET, TEXT, Watches, WatchesPrefs, call_of, option_key,
};
use crate::daytime::timestamp;
use crate::i18n::Address;
use crate::module::watch::{self, Condition, Kind, Reading, Repeat, Span, Tool, Window};
use crate::module::{Call, Card, Module, Part, Survey, Surveyed, Tone, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, panel_outline, press};

/// 10:00 on a mid-November weekday, local time.
fn ten() -> u64 {
    timestamp(2026, 11, 12, 10, 0).unwrap()
}

/// What a test drives: the module on its own clock, its host, the tick.
struct Rig {
    module: Watches,
    host: TestHost,
    clock: Rc<Cell<u64>>,
    tick: Instant,
}

impl Rig {
    fn new() -> Rig {
        Rig::on(TestHost::new("watches"))
    }

    /// A module started on `host` (its settings as they are), at 10:00.
    fn on(host: TestHost) -> Rig {
        Rig::at(host, ten())
    }

    fn at(mut host: TestHost, time: u64) -> Rig {
        let clock = Rc::new(Cell::new(time));
        let wall = Rc::clone(&clock);
        let mut module = Watches::with_clock(move || wall.get());
        module.start(&mut host);
        Rig {
            module,
            host,
            clock,
            tick: Instant::now(),
        }
    }

    /// The same settings read by a new module, `later` seconds on: Wibble
    /// quit and launched again.
    fn relaunched(self, later: u64) -> Rig {
        let mut host = TestHost::new("watches");
        host.prefs = self.host.prefs;
        Rig::at(host, self.clock.get() + later)
    }

    fn press(&mut self, key: crate::module::ControlKey) {
        press(&mut self.module, &mut self.host, key, Value::Press);
    }

    /// `seconds` pass, then a poll.
    fn pass(&mut self, seconds: u64) {
        self.clock.set(self.clock.get() + seconds);
        self.tick += Duration::from_secs(seconds);
        self.module.poll(&mut self.host, self.tick);
    }

    /// The modules read `survey` from now on; six seconds pass (a survey
    /// is asked for), then a tick (it is read).
    fn read(&mut self, survey: Survey) {
        self.host.survey = Some(survey);
        self.pass(6);
        self.pass(0);
    }

    fn panel(&self) -> String {
        panel_outline(&self.module.panel(&self.host.tr).expect("a panel"))
    }

    fn card(&self) -> Card {
        self.module.cards(&self.host.tr).remove(0)
    }

    /// Sets a rule as another module would, from its JSON.
    fn add(&mut self, rule: serde_json::Value) {
        press(
            &mut self.module,
            &mut self.host,
            watch::ADD,
            Value::Text(rule.to_string()),
        );
    }

    /// The panel as it shows once opened (which is seeing what fired).
    fn panel_after_open(&mut self) -> String {
        self.host.panel_open = true;
        self.pass(0);
        self.panel()
    }

    fn saved(&self) -> WatchesPrefs {
        self.host.prefs.read::<WatchesPrefs>("watches").0
    }
}

fn module(id: &'static str, name: &str, readings: Vec<Reading>) -> Surveyed {
    Surveyed {
        id,
        name: name.into(),
        cards: Vec::new(),
        glance: None,
        menu: Vec::new(),
        readings,
    }
}

fn quota(used: f32) -> Reading {
    Reading::Quota {
        tool: Tool::Claude,
        account: 0,
        span: Span::FiveHours,
        used,
        resets_at: None,
    }
}

/// Claude Code's quota at `used`, the battery at `battery` (on battery),
/// the network on; the disk and the calendar off.
fn mac(used: f32, battery: u8) -> Survey {
    Survey {
        modules: vec![
            module("agenda", "Calendar", Vec::new()),
            module("agents", "Coding agents", vec![quota(used)]),
            module(
                "battery",
                "Battery",
                vec![Reading::Battery {
                    percent: battery,
                    plugged: false,
                    charging: false,
                    charged: false,
                }],
            ),
            module("disk", "Disk", Vec::new()),
            module("network", "Network", vec![Reading::Online(true)]),
        ],
    }
}

fn kind_key(kind: Kind) -> crate::module::ControlKey {
    CHOOSE.item(Kind::ALL.iter().position(|k| *k == kind).unwrap() as u32)
}

#[test]
fn it_is_on_with_an_empty_card_that_opens_on_the_sentence_to_finish() {
    let rig = Rig::new();
    assert_eq!(rig.host.problems, Vec::<Option<String>>::new());
    let card = rig.card();
    assert_eq!(card.key, CARD);
    assert_eq!(
        (card.title.as_str(), card.reading.as_str()),
        ("Watches", "No watch")
    );
    assert_eq!(card.detail.as_deref(), Some("Open to set one"));
    assert_eq!((card.tone, card.urgency), (Tone::Calm, 0));
    assert!(card.actions.is_empty(), "the card opens its panel");
    // Before a survey, only the clock is sure to be there.
    assert_eq!(
        rig.panel(),
        "== Watches\n\
         Prompt: Tell me when… [At a time of day]\n"
    );
    assert_eq!(
        outline(&rig.module.settings(&rig.host.tr)),
        "== Services: Watches (main: on)\n\
         Tile Bell Tools On: none\n\
         Switch on=true on: Watch what you ask for | It tells you when something happens. Never with the AI.\n\
         Say: It gets your attention and says it in a bubble that stays until Seen, even with bubbles set to Never. Away, you find it on your return.\n\
         Switch on=true nudge: A small sign now and then until you have seen it | Every two to \
         three minutes for half an hour, then the bubble just stays.\n\
         Say: A watch needs its service on: the battery, the coding agents, the calendar and the \
         others each bring theirs.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
}

#[test]
fn the_choice_offers_what_the_modules_read_and_names_those_that_are_off() {
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    rig.read(mac(62.4, 82));
    assert_eq!(
        rig.panel(),
        "== Watches\n\
         Prompt: Tell me when… [A coding agent's quota fills up] [A quota starts afresh] \
         [A coding agent goes quiet] [The battery runs low] [The battery is charged] \
         [The network is lost] [The network is back] [At a time of day]\n\
         Say: More watches with Disk and Calendar: to turn on in Services.\n"
    );
}

#[test]
fn a_watch_is_set_step_by_step_from_the_form() {
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    rig.read(mac(62.4, 82));
    rig.press(kind_key(Kind::Quota));
    assert_eq!(
        rig.panel(),
        "== Watches\n\
         Label: A coding agent's quota fills up\n\
         Sentences:\n\
         - Tell when: [Claude Code] quota at [90%] [the fullest] [once] | Now: 62% (draft)\n\
         Buttons: [Watch for it] [Back]\n"
    );
    // Nothing is set before the button.
    assert!(rig.module.watches.is_empty() && rig.saved().watches.is_empty());
    for _ in 0..8 {
        rig.press(MORE);
    }
    rig.press(option_key(Choice::Window, 1));
    rig.press(REPEAT.item(1));
    let Form::Edit(draft) = &rig.module.form else {
        panic!("still on the rule");
    };
    assert_eq!(
        draft.when,
        Condition::Quota {
            tool: Tool::Claude,
            percent: 98,
            window: Window::FiveHours,
        }
    );
    assert!(rig.panel().contains(
        "- Tell when: [Claude Code] quota at [98%] [the 5-hour one] [every time] | Now: 62% \
         (draft)\n"
    ));
    rig.press(SET);
    let list = rig.panel();
    assert!(
        list.starts_with(
            "== Watches\n\
             Sentences:\n\
             - Tell when: [Claude Code] quota at [98%] [the 5-hour one] [every time] | Now: 62%\n\
             Prompt: Tell me when… [A coding agent's quota fills up]"
        ),
        "{list}"
    );
    let saved = rig.saved();
    assert_eq!(saved.watches.len(), 1);
    assert_eq!(saved.watches[0]["rule"]["when"], "quota");
    assert_eq!(saved.watches[0]["rule"]["percent"], 98);
    assert_eq!(saved.watches[0]["rule"]["repeat"], true);
    assert_eq!(saved.next_id, 2);
    let card = rig.card();
    assert_eq!(card.reading, "1 watch");
    assert_eq!(
        card.detail.as_deref(),
        Some("Claude Code 5-hour quota at 98%")
    );
    assert!(rig.host.changed.contains(&Part::Cards));
    // Back leads back without setting anything.
    rig.press(kind_key(Kind::BatteryLow));
    rig.press(LESS);
    rig.press(BACK);
    assert_eq!(rig.module.form, Form::List);
    assert!(rig.panel().contains("Prompt: Tell me when…"));
    assert_eq!(rig.module.watches.len(), 1);
    // A pill of a set watch opens it to change it, in place.
    let id = rig.module.watches[0].id;
    rig.press(EDIT.item(id));
    assert!(
        rig.panel()
            .contains("[98%] [the 5-hour one] [every time] | Now: 62% (draft)")
    );
    rig.press(LESS);
    rig.press(SET);
    assert_eq!(rig.module.watches.len(), 1, "changed, not added");
    assert!(matches!(
        rig.module.watches[0].rule.when,
        Condition::Quota { percent: 97, .. }
    ));
    assert_eq!(rig.module.watches.len(), 1);
    // Removed.
    let id = rig.module.watches[0].id;
    rig.press(REMOVE.item(id));
    assert!(rig.module.watches.is_empty() && rig.saved().watches.is_empty());
    assert_eq!(rig.card().reading, "No watch");
}

#[test]
fn a_condition_that_holds_already_is_said_and_tells_the_next_time() {
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    rig.read(mac(62.0, 15));
    rig.press(kind_key(Kind::BatteryLow));
    assert!(
        rig.panel()
            .contains("Say: This is so already: it will tell the next time.\n")
    );
    rig.press(SET);
    assert_eq!(
        rig.panel(),
        "== Watches\n\
         Say: This is so already: it will tell the next time.\n\
         Sentences:\n\
         - Tell when: battery at [20%] or less [once] | Now: 15% · tells next time\n\
         Prompt: Tell me when… [A coding agent's quota fills up] [A quota starts afresh] \
         [A coding agent goes quiet] [The battery runs low] [The battery is charged] \
         [The network is lost] [The network is back] [At a time of day]\n\
         Say: More watches with Disk and Calendar: to turn on in Services.\n"
    );
    rig.read(mac(62.0, 14));
    assert!(rig.module.fired.is_empty() && rig.host.alert.is_none());
    rig.read(mac(62.0, 30));
    rig.read(mac(62.0, 20));
    assert_eq!(rig.module.fired.len(), 1);
}

#[test]
fn a_clock_watch_takes_an_hour_and_a_few_words() {
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    rig.press(kind_key(Kind::Clock));
    // The next full hour, to begin with.
    assert_eq!(
        rig.panel(),
        "== Watches\n\
         Label: At a time of day\n\
         Sentences:\n\
         - Tell when: at [11\u{a0}am] [once] (draft)\n\
         Buttons: [-1\u{a0}h] [+1\u{a0}h]\n\
         Editor: \"\"\n\
         Buttons: [Watch for it] [Back]\n"
    );
    for _ in 0..6 {
        rig.press(HOUR_MORE);
    }
    rig.press(MORE);
    press(
        &mut rig.module,
        &mut rig.host,
        TEXT,
        Value::Text("  call \n Paul ".into()),
    );
    assert!(
        rig.panel()
            .contains("- Tell when: at [5:05\u{a0}pm] : call Paul [once] (draft)\n")
    );
    rig.press(SET);
    assert_eq!(
        rig.module.watches[0].rule.when,
        Condition::Clock {
            at: 17 * 60 + 5,
            text: "call Paul".into(),
        }
    );
    assert_eq!(
        rig.module.watches[0].memo,
        Memo::Due(timestamp(2026, 11, 12, 17, 5).unwrap())
    );
    // A clock watch asks for no survey once the panel is closed.
    rig.host.panel_open = false;
    rig.pass(1);
    let wanted = rig.host.surveys_wanted;
    rig.pass(3600);
    rig.pass(30);
    assert_eq!(rig.host.surveys_wanted, wanted);
    assert!(rig.module.fired.is_empty());
    // At its time it tells, and being once, ends.
    rig.clock.set(timestamp(2026, 11, 12, 17, 5).unwrap());
    rig.pass(0);
    assert_eq!(rig.host.alerts_set, 1);
    assert_eq!(rig.host.alert.as_ref().map(|a| a.call), Some(Call::Ring));
    assert!(
        rig.host.gestures.is_empty(),
        "the alert calls, not a gesture"
    );
    assert!(rig.module.watches.is_empty());
    let card = rig.card();
    assert_eq!(card.reading, "It is 5:05\u{a0}pm: call Paul");
    assert_eq!(card.detail.as_deref(), Some("Today, 5:05\u{a0}pm"));
    assert_eq!((card.tone, card.urgency), (Tone::Notice, 2));
}

#[test]
fn words_written_as_the_watch_is_set_are_still_its_message() {
    // The box saves as it loses the keyboard: after the button's press.
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    rig.press(kind_key(Kind::Clock));
    rig.press(SET);
    press(
        &mut rig.module,
        &mut rig.host,
        TEXT,
        Value::Text("stand up".into()),
    );
    assert!(
        matches!(&rig.module.watches[0].rule.when, Condition::Clock { text, .. } if text == "stand up")
    );
    assert_eq!(rig.saved().watches[0]["rule"]["text"], "stand up");
    // Later words are no one's.
    rig.press(NEW);
    press(
        &mut rig.module,
        &mut rig.host,
        TEXT,
        Value::Text("other".into()),
    );
    assert!(
        matches!(&rig.module.watches[0].rule.when, Condition::Clock { text, .. } if text == "stand up")
    );
}

#[test]
fn a_rule_set_by_text_is_read_again_strictly() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98 }));
    assert_eq!(rig.module.watches.len(), 1);
    assert_eq!(
        rig.module.watches[0].rule.when,
        Condition::Quota {
            tool: Tool::Claude,
            percent: 98,
            window: Window::Any,
        }
    );
    // Not of the catalog, not a rule, not JSON: nothing is set.
    rig.add(json!({ "when": "stock_price", "percent": 3 }));
    rig.add(json!({ "when": "quota", "tool": "claude" }));
    rig.add(json!("battery_low"));
    press(
        &mut rig.module,
        &mut rig.host,
        watch::ADD,
        Value::Text("tell me when it rains".into()),
    );
    assert_eq!(rig.module.watches.len(), 1);
    // Out of bounds: not a rule either, never one near it.
    rig.add(json!({ "when": "battery_low", "percent": 400 }));
    assert_eq!(rig.module.watches.len(), 1);
    rig.add(json!({ "when": "battery_low", "percent": 95 }));
    assert_eq!(
        rig.module.watches[1].rule.when,
        Condition::BatteryLow { percent: 95 }
    );
    // "In 20 minutes", at 10:00.
    rig.add(json!({ "when": "clock", "in": 20, "text": "tea" }));
    assert_eq!(
        rig.module.watches[2].rule.when,
        Condition::Clock {
            at: 10 * 60 + 20,
            text: "tea".into(),
        }
    );
    // Off: nothing is set.
    press(&mut rig.module, &mut rig.host, ON, Value::Set(false));
    rig.add(json!({ "when": "mac_hot" }));
    assert_eq!(rig.module.watches.len(), 3);
    assert!(rig.module.cards(&rig.host.tr).is_empty());
    assert_eq!(rig.module.panel(&rig.host.tr), None);
}

#[test]
fn the_same_condition_is_not_watched_twice_nor_more_than_twelve() {
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    let low = json!({ "when": "battery_low", "percent": 20 });
    rig.add(low.clone());
    rig.add(low);
    assert_eq!(rig.module.watches.len(), 1);
    // Asked again for every time: the one there takes it.
    rig.add(json!({ "when": "battery_low", "percent": 20, "repeat": true }));
    assert_eq!(rig.module.watches.len(), 1);
    assert_eq!(rig.module.watches[0].rule.repeat, Repeat::Every);
    assert_eq!(rig.saved().watches[0]["rule"]["repeat"], true);
    for gb in 1..=20 {
        rig.add(json!({ "when": "disk_free", "gb": gb }));
    }
    assert_eq!(rig.module.watches.len(), MOST);
    assert_eq!(rig.card().reading, "12 watches");
    // From the form, it says why.
    rig.press(NEW);
    rig.press(kind_key(Kind::MacHot));
    rig.press(SET);
    assert_eq!(rig.module.watches.len(), MOST);
    assert!(
        rig.panel()
            .contains("Say: 12 watches at most: remove one first.\n")
    );
    rig.press(NEW);
    rig.press(kind_key(Kind::BatteryLow));
    rig.press(SET);
    assert!(rig.panel().contains("Say: That one is watched already.\n"));
}

#[test]
fn a_survey_is_asked_for_only_while_a_watch_reads_a_module() {
    let mut rig = Rig::new();
    rig.pass(10);
    rig.pass(10);
    assert_eq!(rig.host.surveys_wanted, 0, "no watch, no survey");
    rig.add(json!({ "when": "clock", "at": "17:00" }));
    rig.pass(10);
    assert_eq!(rig.host.surveys_wanted, 0, "the clock needs none");
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.pass(0);
    assert_eq!(rig.host.surveys_wanted, 1, "at once for a new watch");
    // Not again before it was read, then every five seconds.
    rig.pass(10);
    assert_eq!(rig.host.surveys_wanted, 1);
    rig.host.survey = Some(mac(10.0, 80));
    rig.pass(0);
    assert_eq!(rig.host.surveys_wanted, 2, "read, and ten seconds went by");
    rig.pass(0);
    rig.pass(EVERY.as_secs() - 1);
    assert_eq!(rig.host.surveys_wanted, 2);
    rig.pass(1);
    assert_eq!(rig.host.surveys_wanted, 3);
    // Off: none.
    press(&mut rig.module, &mut rig.host, ON, Value::Set(false));
    rig.pass(0);
    rig.pass(60);
    rig.pass(60);
    assert_eq!(rig.host.surveys_wanted, 3);
}

#[test]
fn a_watch_that_fires_is_kept_in_the_trace_and_its_card_says_it() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98 }));
    rig.add(json!({ "when": "battery_low", "percent": 20, "repeat": true }));
    rig.read(mac(97.0, 50));
    assert!(rig.module.fired.is_empty() && rig.host.alert.is_none());
    rig.read(mac(98.6, 50));
    // One alert, the card asks for the pocket's free place, the watch
    // that tells once is over.
    assert_eq!(rig.host.alerts_set, 1);
    assert!(rig.host.alert.is_some());
    let card = rig.card();
    assert_eq!(card.reading, "The Claude Code quota is at 98%.");
    assert_eq!(card.detail.as_deref(), Some("Today, 10\u{a0}am"));
    assert_eq!((card.tone, card.urgency), (Tone::Notice, 2));
    assert_eq!(rig.module.watches.len(), 1);
    let saved = rig.saved();
    assert_eq!(saved.watches.len(), 1);
    assert_eq!(saved.fired.len(), 1);
    assert_eq!(saved.fired[0]["seen"], false);
    assert_eq!(saved.fired[0]["value"], "98");
    // Nothing is told twice.
    rig.read(mac(99.0, 50));
    assert_eq!(rig.host.alerts_set, 1);
    // Opening the panel is seeing it: the card calms down, the trace
    // stays, the alert is let go of.
    rig.host.panel_open = true;
    rig.pass(0);
    assert_eq!(rig.host.alert, None);
    assert_eq!(rig.card().tone, Tone::Calm);
    assert_eq!(rig.card().reading, "1 watch");
    assert_eq!(
        rig.card().detail.as_deref(),
        Some("10\u{a0}am · Claude Code quota at 98%")
    );
    assert_eq!(rig.saved().fired[0]["seen"], true);
    rig.pass(0);
    assert_eq!(
        rig.panel(),
        "== Watches\n\
         Sentences:\n\
         - Tell when: battery at [20%] or less [every time] | Now: 50%\n\
         Prompt: Tell me when… [A coding agent's quota fills up] [A quota starts afresh] \
         [A coding agent goes quiet] [The battery runs low] [The battery is charged] \
         [The network is lost] [The network is back] [At a time of day]\n\
         Say: More watches with Disk and Calendar: to turn on in Services.\n\
         Label: Already told\n\
         Rows:\n\
         - The Claude Code quota is at 98%. | Today, 10\u{a0}am\n\
         Buttons: [Clear]\n"
    );
    // Every time: told, then again only after it went away.
    rig.read(mac(99.0, 19));
    rig.read(mac(99.0, 21));
    rig.read(mac(99.0, 18));
    assert_eq!(rig.module.fired.len(), 2);
    // The panel open is not having seen it (the user may be in the form
    // or looking elsewhere): it is held, to show once the pocket shuts.
    assert!(!rig.module.fired[0].seen);
    assert!(rig.host.alert.is_some());
    rig.press(SEEN);
    rig.read(mac(99.0, 40));
    rig.read(mac(99.0, 20));
    assert_eq!(rig.module.fired.len(), 3);
    assert_eq!(rig.module.watches.len(), 1, "it stays");
    assert!(rig.panel().contains("- The battery is at 20%. | Today"));
    // Cleared.
    rig.press(CLEAR);
    assert!(rig.module.fired.is_empty() && rig.saved().fired.is_empty());
    assert!(!rig.panel().contains("Already told"));
}

#[test]
fn several_watches_firing_together_make_one_sign() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 90 }));
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.add(json!({ "when": "network_lost" }));
    rig.read(mac(95.0, 10));
    assert_eq!(rig.module.fired.len(), 2);
    assert_eq!(rig.host.alerts_set, 1, "never a burst");
    assert_eq!(
        rig.host.alert.as_ref().map(|a| a.text.as_str()),
        Some(
            "The battery is at 10%. Psst, that’s the one you had me watching! And one more, in \
             the Watches card."
        )
    );
    // The newest first.
    assert_eq!(
        rig.card().reading,
        "The battery is at 10%.",
        "{:?}",
        rig.module.fired
    );
}

#[test]
fn the_watches_and_the_trace_are_read_back_at_the_next_launch() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98, "repeat": true }));
    rig.add(json!({ "when": "clock", "at": "17:00", "text": "call Paul", "repeat": true }));
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.read(mac(50.0, 15));
    assert_eq!(rig.module.fired.len(), 1);
    let before = rig.module.watches.clone();
    let mut rig = rig.relaunched(60);
    assert_eq!(rig.host.problems, Vec::<Option<String>>::new());
    assert_eq!(rig.module.watches.len(), 2);
    for (read, was) in rig.module.watches.iter().zip(&before) {
        assert_eq!(
            (read.id, &read.rule, read.armed),
            (was.id, &was.rule, was.armed)
        );
        assert!(read.fresh);
    }
    assert_eq!(
        rig.module.watches[1].memo,
        Memo::Due(timestamp(2026, 11, 12, 17, 0).unwrap())
    );
    assert_eq!(rig.module.fired.len(), 1);
    assert_eq!(rig.card().reading, "The battery is at 15%.");
    // A new watch takes a new id.
    rig.add(json!({ "when": "mac_hot" }));
    assert_eq!(rig.module.watches[2].id, 4);
}

#[test]
fn a_watch_that_cannot_be_read_does_not_take_the_others_with_it() {
    let mut host = TestHost::new("watches");
    let good = |id: u32, percent: u8| {
        json!({ "id": id, "set_at": 5, "armed": true,
            "rule": { "when": "battery_low", "percent": percent } })
    };
    let prefs = json!({
        "on": true,
        "next_id": 2,
        "watches": [
            good(1, 20),
            { "id": 2, "rule": { "when": "moon_phase" } },
            "not a watch",
            good(1, 30),
            good(7, 40),
        ],
        "fired": [
            { "at": 10, "rule": { "when": "network_back" }, "seen": false },
            { "at": 11, "rule": { "when": "nothing" } },
        ],
    });
    host.prefs.for_module("watches").write(&prefs).unwrap();
    let rig = Rig::on(host);
    let ids: Vec<u32> = rig.module.watches.iter().map(|w| w.id).collect();
    assert_eq!(
        ids,
        [1, 7],
        "the unknown one, the odd one and the twin are left out"
    );
    assert_eq!(rig.module.next_id, 8);
    assert_eq!(rig.module.fired.len(), 1);
    assert!(rig.module.fired[0].seen, "long ago: no news any more");
    assert_eq!(rig.card().tone, Tone::Calm);
}

#[test]
fn a_launch_tells_a_level_that_holds_once_and_makes_no_event_up() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 90 }));
    rig.add(json!({ "when": "battery_low", "percent": 20, "repeat": true }));
    rig.add(json!({ "when": "network_back", "repeat": true }));
    let offline = |used, battery| {
        let mut survey = mac(used, battery);
        survey.modules[4].readings = vec![Reading::Online(false)];
        survey
    };
    // The battery told before the quit; the network was lost.
    rig.read(offline(50.0, 15));
    rig.read(offline(50.0, 15));
    rig.read(offline(50.0, 15));
    assert_eq!(rig.module.fired.len(), 1);
    // Wibble closed for two hours: the quota passed its line, the battery
    // is still low, the network came back.
    let mut rig = rig.relaunched(7200);
    rig.pass(0);
    // The battery, told before the quit and not seen, is still news;
    // nothing new before a reading.
    assert_eq!(rig.host.alerts_set, 1);
    assert_eq!(rig.module.fired.len(), 1);
    rig.read(mac(95.0, 14));
    assert_eq!(rig.host.alerts_set, 2, "the quota, and one more");
    assert_eq!(rig.module.fired.len(), 2);
    assert_eq!(rig.card().reading, "The Claude Code quota is at 95%.");
    // The battery was told already, the network's return was not seen.
    rig.read(mac(96.0, 13));
    rig.read(mac(96.0, 13));
    assert_eq!(rig.module.fired.len(), 2);
    assert_eq!(rig.host.alerts_set, 2);
}

#[test]
fn a_clock_time_missed_while_closed_is_told_late_or_only_kept() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "clock", "at": "10:30", "text": "tea" }));
    rig.add(json!({ "when": "clock", "at": "11:30", "text": "standup", "repeat": true }));
    // Launched again at 12:10: tea is 100 minutes late, standup 40.
    let mut rig = rig.relaunched(130 * 60);
    rig.pass(1);
    assert_eq!(rig.host.alerts_set, 1, "one alert: standup, late");
    assert_eq!(
        rig.host.alert.as_ref().map(|a| a.text.as_str()),
        Some("It was 11:30\u{a0}am: standup."),
        "said as past, without \"right on time\""
    );
    assert_eq!(rig.module.fired.len(), 2);
    let told: Vec<(String, bool, bool)> = rig
        .module
        .fired
        .iter()
        .map(|f| (Watches::told(f, f.at, &rig.host.tr), f.seen, f.missed))
        .collect();
    assert!(told.contains(&("It is 11:30\u{a0}am: standup".to_string(), false, false)));
    assert!(told.contains(&(
        "It is 10:30\u{a0}am: tea (missed: Wibble was closed)".to_string(),
        true,
        true
    )));
    // The one-time watch is over, the daily one waits for tomorrow.
    assert_eq!(rig.module.watches.len(), 1);
    assert_eq!(
        rig.module.watches[0].memo,
        Memo::Due(timestamp(2026, 11, 13, 11, 30).unwrap())
    );
    assert_eq!(rig.card().reading, "It was 11:30\u{a0}am: standup");
}

#[test]
fn what_fired_unseen_is_still_news_for_a_day() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.read(mac(10.0, 15));
    assert_eq!(rig.card().tone, Tone::Notice);
    let rig = rig.relaunched(3600);
    assert_eq!(rig.card().tone, Tone::Notice, "an hour later, still to see");
    let rig = rig.relaunched(30 * 3600);
    assert_eq!(rig.card().tone, Tone::Calm);
    assert_eq!(rig.module.fired.len(), 1, "kept in the trace");
    assert_eq!(rig.card().reading, "No watch");
}

#[test]
fn a_spell_is_not_counted_through_the_macs_sleep() {
    let busy = |cpu: f32| Survey {
        modules: vec![module("system", "System", vec![Reading::Cpu { busy: cpu }])],
    };
    let mut rig = Rig::new();
    rig.add(json!({ "when": "cpu_busy", "percent": 80, "minutes": 2 }));
    rig.read(busy(0.9));
    rig.read(busy(0.9));
    // Two hours with the lid closed, then still busy.
    rig.pass(7200);
    rig.read(busy(0.9));
    assert!(rig.module.fired.is_empty(), "the count starts again");
    for _ in 0..20 {
        rig.read(busy(0.9));
    }
    assert_eq!(rig.module.fired.len(), 1);
}

#[test]
fn a_watch_waits_while_its_module_is_off_and_says_so() {
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    rig.add(json!({ "when": "disk_free", "gb": 10 }));
    rig.read(mac(50.0, 50));
    assert!(
        rig.panel().contains(
            "- Tell when: less than [10\u{a0}GB] free on the disk [once] | Waiting: Disk service off\n"
        ),
        "{}",
        rig.panel()
    );
    assert!(rig.module.fired.is_empty());
    assert!(rig.module.watches[0].armed);
}

#[test]
fn closing_the_panel_leaves_the_form() {
    let mut rig = Rig::new();
    rig.host.panel_open = true;
    rig.pass(0);
    rig.add(json!({ "when": "mac_hot" }));
    rig.press(kind_key(Kind::Clock));
    assert!(matches!(rig.module.form, Form::Edit(_)));
    rig.host.panel_open = false;
    rig.pass(0);
    assert_eq!(rig.module.form, Form::List);
    assert!(
        rig.panel()
            .starts_with("== Watches\nSentences:\n- Tell when: the Mac running hot [once]")
    );
}

#[test]
fn in_french_it_says_guets_with_its_spaces() {
    let mut rig = Rig::on(TestHost::new("watches").french());
    rig.host.panel_open = true;
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98 }));
    rig.add(json!({ "when": "clock", "at": "17:05", "text": "appeler Paul", "repeat": true }));
    rig.read(mac(62.0, 80));
    assert_eq!(
        rig.panel(),
        "== Guets\n\
         Sentences:\n\
         - Prévenir quand\u{a0}: quota de [Claude Code] à [98\u{a0}%] [le plus plein] [une fois] \
         | Maintenant\u{a0}: 62\u{a0}%\n\
         - Prévenir quand\u{a0}: à [17\u{a0}h\u{a0}05] : appeler Paul [à chaque fois]\n\
         Prompt: Prévenir quand… [Le quota d’un agent de code se remplit] [Un quota repart de \
         zéro] [Un agent de code se tait] [La batterie baisse] [La batterie est chargée] [Le \
         réseau est perdu] [Le réseau revient] [À une heure précise]\n\
         Say: D’autres guets avec Disk et Calendar\u{a0}: à allumer dans Services.\n"
    );
    rig.read(mac(98.0, 80));
    assert_eq!(rig.card().title, "Guets");
    assert!(
        rig.panel()
            .contains("- Le quota de Claude Code est à 98\u{a0}%. | Aujourd’hui, 10\u{a0}h\n"),
        "{}",
        rig.panel()
    );
    let info = rig.module.catalogue(&rig.host.tr);
    assert_eq!(info[0].title, "Guets");
    assert_eq!(info[0].about, "Ce que vous lui avez demandé de guetter.");
}

#[test]
fn a_card_placed_big_lists_the_watches_without_buttons() {
    let mut rig = Rig::new();
    assert!(rig.module.card_more(CARD, &rig.host.tr).is_empty());
    rig.add(json!({ "when": "battery_low", "percent": 20, "repeat": true }));
    rig.read(mac(10.0, 15));
    let more = rig.module.card_more(CARD, &rig.host.tr);
    let text = panel_outline(&crate::module::Panel {
        size: Default::default(),
        title: String::new(),
        blocks: more,
        per_card: Vec::new(),
    });
    assert_eq!(
        text,
        "== \n\
         Rows:\n\
         - Battery at 20% or less | Every time · now: 15% · tells next time\n\
         Label: Already told\n\
         Rows:\n\
         - The battery is at 15%. | Today, 10\u{a0}am\n"
    );
}

/// The user at the keyboard, `idle` seconds after their last touch.
fn at_the_mac(idle: f64) -> Look {
    Look {
        idle,
        locked: false,
        asleep: false,
    }
}

/// A rig whose looks at the user's presence are sent by the test.
fn watched() -> (Rig, std::sync::mpsc::Sender<Stamped<Look>>) {
    let (looks, feed) = Watcher::fed();
    let clock = Rc::new(Cell::new(ten()));
    let wall = Rc::clone(&clock);
    let mut module = Watches::with(move || wall.get(), looks, AWAY_MINUTES * 60);
    let mut host = TestHost::new("watches");
    module.start(&mut host);
    let rig = Rig {
        module,
        host,
        clock,
        tick: Instant::now(),
    };
    (rig, feed)
}

#[test]
fn the_alert_stays_until_a_click_which_sees_everything() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98 }));
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.read(mac(98.4, 50));
    let alert = rig.host.alert.clone().expect("an alert");
    assert_eq!(
        alert.text,
        "The Claude Code quota is at 98%. Psst, that’s the one you had me watching!"
    );
    assert_eq!(
        (alert.call, alert.renudge, alert.seen),
        (Call::Knock, true, SEEN)
    );
    // An hour on it is still held, the same alert (no new call): nothing
    // lets go of it but the user. Its words now say when it was.
    for _ in 0..60 {
        rig.pass(60);
        rig.pass(0);
        assert!(rig.host.alert.is_some());
    }
    let later = rig.host.alert.clone().expect("still held");
    assert_eq!(later.serial, alert.serial);
    assert_eq!(
        later.text,
        "The Claude Code quota is at 98%. That was at 10\u{a0}am."
    );
    assert_eq!(rig.host.alerts_set, 2, "the words changed once");
    // A second watch fires meanwhile: a new alert (the call plays again),
    // one bubble for both.
    rig.read(mac(98.4, 12));
    let both = rig.host.alert.clone().expect("an alert");
    assert_ne!(both.serial, alert.serial);
    assert_eq!(
        both.text,
        "The battery is at 12%. Psst, that’s the one you had me watching! And one more, in the \
         Watches card."
    );
    // The click on the creature: everything is seen, kept in the trace.
    rig.press(SEEN);
    assert_eq!(rig.host.alert, None);
    assert_eq!(rig.card().tone, Tone::Calm);
    assert_eq!(rig.module.fired.len(), 2);
    assert!(rig.saved().fired.iter().all(|fired| fired["seen"] == true));
    // Seen again changes nothing, and nothing comes back by itself.
    let set = rig.host.alerts_set;
    rig.press(SEEN);
    rig.pass(600);
    assert_eq!((rig.host.alert.as_ref(), rig.host.alerts_set), (None, set));
}

#[test]
fn three_and_more_are_counted_in_the_one_bubble() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 90 }));
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.add(json!({ "when": "clock", "in": 1, "text": "tea" }));
    rig.read(mac(95.0, 10));
    rig.pass(120);
    let alert = rig.host.alert.clone().expect("an alert");
    assert!(
        alert.text.ends_with("And 2 more, in the Watches card."),
        "{}",
        alert.text
    );
    assert_eq!(alert.call, Call::Ring, "the newest one's call");
}

#[test]
fn the_alert_is_said_in_each_kinds_voice_tu_vous_and_english() {
    let fire = |host: TestHost| {
        let mut rig = Rig::on(host);
        rig.add(json!({ "when": "battery_charged", "percent": 80 }));
        let mut survey = mac(10.0, 50);
        survey.modules[2].readings = vec![Reading::Battery {
            percent: 60,
            plugged: true,
            charging: true,
            charged: false,
        }];
        rig.read(survey.clone());
        survey.modules[2].readings = vec![Reading::Battery {
            percent: 80,
            plugged: true,
            charging: true,
            charged: false,
        }];
        rig.read(survey);
        rig.host.alert.clone().expect("an alert").text
    };
    assert_eq!(
        fire(TestHost::new("watches")),
        "The battery is charged to 80%. And hop, watched and done!"
    );
    let mut french = TestHost::new("watches").french();
    french.tr.set_address(Address::Tu);
    assert_eq!(
        fire(french),
        "La batterie est chargée à 80\u{a0}%. Et hop, guetté, c’est fait\u{a0}!"
    );
    let mut sprig = TestHost::new("watches").french();
    sprig.tr.set_kind("sprig");
    sprig.tr.set_address(Address::Tu);
    assert_eq!(
        fire(sprig),
        "La batterie est chargée à 80\u{a0}%. J’ai veillé dessus pour toi, et c’est bien arrivé."
    );
    let mut polite = TestHost::new("watches").french();
    polite.tr.set_kind("sprig");
    polite.tr.set_address(Address::Vous);
    assert_eq!(
        fire(polite),
        "La batterie est chargée à 80\u{a0}%. J’ai veillé dessus pour vous, et c’est bien arrivé."
    );
}

#[test]
fn each_kind_of_watch_has_its_call() {
    assert_eq!(call_of(Kind::Quota), Call::Knock);
    assert_eq!(call_of(Kind::NetworkLost), Call::Knock);
    assert_eq!(call_of(Kind::MeetingIn), Call::Ring);
    assert_eq!(call_of(Kind::Clock), Call::Ring);
    assert_eq!(call_of(Kind::BatteryCharged), Call::Cheer);
    assert_eq!(call_of(Kind::AgentQuiet), Call::Cheer);
}

#[test]
fn away_the_alert_waits_and_plays_at_the_return() {
    let (mut rig, looks) = watched();
    let look = |look: Look| looks.send(Stamped::new(0, look)).unwrap();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98 }));
    // The user left ten minutes ago; the quota passes its line.
    look(at_the_mac(600.0));
    rig.read(mac(98.4, 50));
    assert_eq!(rig.module.fired.len(), 1);
    assert_eq!(rig.host.alert, None, "nobody to tell");
    assert_eq!(rig.card().tone, Tone::Notice, "the card keeps it");
    // Still away, the screen locked, then asleep.
    look(Look {
        locked: true,
        ..at_the_mac(900.0)
    });
    look(Look {
        asleep: true,
        ..at_the_mac(1200.0)
    });
    rig.pass(600);
    assert_eq!(rig.host.alert, None);
    // Back: it is held now, to play whole.
    look(at_the_mac(1.0));
    rig.pass(3);
    let alert = rig.host.alert.clone().expect("held at the return");
    assert!(alert.text.starts_with("The Claude Code quota is at 98%."));
    // Gone again before seeing it: let go of, and held again later (the
    // core plays the call again for an alert held anew).
    look(Look {
        locked: true,
        ..at_the_mac(0.0)
    });
    rig.pass(3);
    assert_eq!(rig.host.alert, None);
    look(at_the_mac(2.0));
    rig.pass(3);
    assert_eq!(rig.host.alert, Some(alert));
    assert!(!rig.module.fired[0].seen, "never seen by being away");
}

#[test]
fn a_launch_holds_one_alert_for_what_is_still_news() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 90 }));
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.read(mac(95.0, 10));
    assert_eq!(rig.module.fired.len(), 2);
    // Quit without seeing them, launched again an hour later.
    let mut rig = rig.relaunched(3600);
    rig.pass(0);
    assert_eq!(rig.host.alerts_set, 1, "one bubble, not two");
    let alert = rig.host.alert.clone().expect("still news");
    assert!(alert.text.contains("And one more"), "{}", alert.text);
    // Two days later it is no news: the trace keeps it, nothing calls.
    let mut rig = rig.relaunched(48 * 3600);
    rig.pass(0);
    assert_eq!((rig.host.alert.as_ref(), rig.host.alerts_set), (None, 0));
    assert_eq!(rig.module.fired.len(), 2);
}

#[test]
fn the_small_sign_is_a_setting_and_off_the_module_holds_nothing() {
    let mut rig = Rig::new();
    press(&mut rig.module, &mut rig.host, NUDGE, Value::Set(false));
    assert!(!rig.saved().nudge);
    rig.add(json!({ "when": "battery_low", "percent": 20 }));
    rig.read(mac(10.0, 15));
    assert_eq!(rig.host.alert.as_ref().map(|a| a.renudge), Some(false));
    press(&mut rig.module, &mut rig.host, NUDGE, Value::Set(true));
    assert_eq!(rig.host.alert.as_ref().map(|a| a.renudge), Some(true));
    // Read back at the next launch.
    press(&mut rig.module, &mut rig.host, NUDGE, Value::Set(false));
    let mut rig = rig.relaunched(60);
    rig.pass(0);
    assert_eq!(rig.host.alert.as_ref().map(|a| a.renudge), Some(false));
    // Turned off, it lets go; the trace is kept.
    press(&mut rig.module, &mut rig.host, ON, Value::Set(false));
    assert_eq!(rig.host.alert, None);
    press(&mut rig.module, &mut rig.host, ON, Value::Set(true));
    assert!(rig.host.alert.is_some());
}

#[test]
fn once_its_bubble_is_out_a_still_keyboard_does_not_take_it_back_a_lock_does() {
    let (mut rig, looks) = watched();
    let look = |look: Look| looks.send(Stamped::new(0, look)).unwrap();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98 }));
    look(at_the_mac(2.0));
    rig.read(mac(98.4, 50));
    let alert = rig.host.alert.clone().expect("told at once");
    // The user reads, watches a video: nothing touched for twenty
    // minutes. The bubble stays, the very same alert (no call again).
    for idle in [300.0, 600.0, 1200.0] {
        look(at_the_mac(idle));
        rig.pass(3);
        let held = rig.host.alert.clone().expect("it stays until a click");
        assert_eq!(held.serial, alert.serial);
    }
    // A touch changes nothing either.
    look(at_the_mac(1.0));
    rig.pass(3);
    assert_eq!(
        rig.host.alert.as_ref().map(|a| a.serial),
        Some(alert.serial)
    );
    // The session locked: gone for sure, it is taken back, and held
    // again at the return (the core then plays the call once more).
    look(Look {
        locked: true,
        ..at_the_mac(0.0)
    });
    rig.pass(3);
    assert_eq!(rig.host.alert, None);
    look(at_the_mac(1.0));
    rig.pass(3);
    assert!(rig.host.alert.is_some());
    assert!(!rig.module.fired[0].seen);
}

#[test]
fn a_watch_that_fires_with_the_form_open_still_holds_its_alert() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "quota", "tool": "claude", "percent": 98 }));
    rig.read(mac(60.0, 50));
    // The user is setting another watch: the list is not even in sight.
    rig.host.panel_open = true;
    rig.pass(0);
    rig.press(NEW);
    rig.read(mac(98.4, 50));
    assert_eq!(rig.module.fired.len(), 1);
    assert!(!rig.module.fired[0].seen);
    assert!(rig.host.alert.is_some(), "held for when the pocket shuts");
    // Shut, it is still there; opening the panel again is seeing it.
    rig.host.panel_open = false;
    rig.pass(0);
    assert!(rig.host.alert.is_some());
    assert_eq!(rig.card().tone, Tone::Notice);
    rig.host.panel_open = true;
    rig.pass(0);
    assert_eq!(rig.host.alert, None);
}

#[test]
fn a_meeting_told_late_says_where_it_stands_then() {
    let (mut rig, looks) = watched();
    let look = |look: Look| looks.send(Stamped::new(0, look)).unwrap();
    rig.add(json!({ "when": "meeting_in", "minutes": 5 }));
    let start = ten() + 600;
    let mut survey = mac(10.0, 50);
    survey.modules[0].readings = vec![Reading::Meeting {
        id: "a".into(),
        title: "Design review".into(),
        start,
    }];
    // Away since before; it fires five minutes ahead, nobody to tell.
    look(at_the_mac(900.0));
    rig.read(survey.clone());
    rig.pass(300);
    rig.pass(0);
    assert_eq!(rig.module.fired.len(), 1);
    assert_eq!(rig.host.alert, None);
    // Back two minutes before it starts: what is left, not "in 5 min".
    rig.pass(174);
    look(at_the_mac(1.0));
    rig.pass(0);
    let text = rig.host.alert.clone().expect("back").text;
    assert!(
        text.starts_with("Design review starts in 2\u{a0}min."),
        "{text}"
    );
    // Not clicked; half an hour later it began, and says so.
    rig.pass(1800);
    assert_eq!(
        rig.host.alert.as_ref().map(|a| a.text.as_str()),
        Some("Design review began at 10:10\u{a0}am.")
    );
    // The trace keeps what was said then, beside its time.
    assert!(
        rig.panel_after_open()
            .contains("- Design review starts in 5\u{a0}min. | Today, 10:05\u{a0}am"),
    );
}

#[test]
fn a_clock_time_found_late_after_a_sleep_is_noted_at_its_time_and_said_as_past() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "clock", "at": "10:30", "text": "call Paul" }));
    // The Mac slept from 10:00 to 12:30, Wibble running.
    rig.pass(150 * 60);
    assert_eq!(
        rig.host.alert.as_ref().map(|a| a.text.as_str()),
        Some("It was 10:30\u{a0}am: call Paul.")
    );
    assert_eq!(rig.module.fired[0].at, ten() + 30 * 60, "its own time");
    assert!(!rig.module.fired[0].missed);
}

#[test]
fn a_watch_that_keeps_telling_does_not_push_out_what_was_never_seen() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "clock", "at": "10:01", "text": "call Paul" }));
    rig.add(json!({ "when": "battery_low", "percent": 20, "repeat": true }));
    rig.read(mac(10.0, 50));
    rig.pass(120);
    assert_eq!(rig.module.fired.len(), 1, "the reminder, not seen");
    // The battery dips and recovers thirty times, each seen in passing.
    for _ in 0..30 {
        rig.read(mac(10.0, 15));
        for fired in &mut rig.module.fired {
            if fired.rule.when.kind() == Kind::BatteryLow {
                fired.seen = true;
            }
        }
        rig.read(mac(10.0, 50));
    }
    assert_eq!(rig.module.fired.len(), super::TRACE);
    let kept: Vec<_> = rig
        .module
        .fired
        .iter()
        .filter(|fired| fired.rule.when.kind() == Kind::Clock)
        .collect();
    assert_eq!(kept.len(), 1, "the reminder is still in the trace");
    assert!(!kept[0].seen);
    assert!(rig.host.alert.is_some());
}

#[test]
fn a_phrase_is_cut_at_its_slots_for_its_pills() {
    use super::words::{slots, small};
    assert_eq!(
        slots("{tool} quota at {pct}"),
        [
            Err("tool".to_string()),
            Ok(" quota at ".to_string()),
            Err("pct".to_string())
        ]
    );
    assert_eq!(
        slots("the Mac running hot"),
        [Ok("the Mac running hot".to_string())]
    );
    assert_eq!(small("Once"), "once");
    assert_eq!(small("À chaque fois"), "à chaque fois");
}

#[test]
fn a_rule_being_made_has_its_pills_lit_and_a_set_one_opens_on_a_pill() {
    let mut rig = Rig::new();
    rig.add(json!({ "when": "battery_charged", "percent": 80 }));
    let id = rig.module.watches[0].id;
    let set = rig.module.pieces(
        &rig.module.watches[0].rule.clone(),
        &rig.host.tr,
        false,
        Some(EDIT.item(id)),
    );
    for piece in &set {
        if let crate::module::Piece::Pill {
            press, less, more, ..
        } = piece
        {
            assert_eq!(press.as_ref().map(|a| a.key), Some(EDIT.item(id)));
            assert!(less.is_none() && more.is_none());
        }
    }
    rig.press(EDIT.item(id));
    let Form::Edit(rule) = rig.module.form.clone() else {
        panic!("open to change it");
    };
    let live = rig.module.pieces(&rule, &rig.host.tr, true, None);
    let steppers = live
        .iter()
        .filter(|piece| {
            matches!(
                piece,
                crate::module::Piece::Pill {
                    less: Some(_),
                    more: Some(_),
                    ..
                }
            )
        })
        .count();
    assert_eq!(steppers, 1, "the percentage between - and +");
}
