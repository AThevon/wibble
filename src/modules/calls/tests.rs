use std::sync::mpsc::Sender;
use std::time::Instant;

use super::watch::{Devices, Mic, User, Watch};
use super::{COUNT_ALL, Calls, CallsPrefs, IGNORE, LEAVE, ON};
use crate::daytime;
use crate::i18n;
use crate::module::{ControlKey, Module, Part, Stance, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, press};
use crate::prefs::Prefs;

fn recorder(id: &str, name: &str) -> User {
    User {
        id: id.to_string(),
        name: name.to_string(),
    }
}

fn mic_used_by(users: &[User]) -> Devices {
    Devices {
        microphone: Some(Mic {
            in_use: !users.is_empty(),
            users: users.to_vec(),
        }),
        camera: Some(false),
    }
}

fn mic(on: bool) -> Option<bool> {
    Some(on)
}

fn camera(on: bool) -> Devices {
    Devices {
        microphone: Some(Mic::default()),
        camera: Some(on),
    }
}

const OFF: Option<bool> = Some(false);
const UNKNOWN: Option<bool> = None;

/// 14:00 on a weekday, on the Mac's clock.
fn two_pm() -> u64 {
    daytime::timestamp(2026, 11, 11, 14, 0).unwrap()
}

/// A started module fed by the test, and its host.
fn fed() -> (Calls, Sender<Stamped<Devices>>, TestHost) {
    let (watcher, tx) = Watcher::fed();
    let mut calls = Calls::with_watcher(watcher);
    let mut host = TestHost::new("calls");
    calls.start(&mut host);
    (calls, tx, host)
}

fn poll(calls: &mut Calls, host: &mut TestHost) {
    calls.poll(host, Instant::now());
}

fn page(calls: &Calls, host: &TestHost) -> String {
    outline(&calls.settings(&host.tr))
}

#[test]
fn macos_own_speech_listener_is_never_a_call() {
    // corespeechd opens the microphone now and then ("Hey Siri", dictation):
    // seen on macOS 27 while music played, it sent the wibble into hiding.
    let speech = recorder("corespeechd", "corespeechd");
    assert_eq!(
        mic_used_by(std::slice::from_ref(&speech)).in_use(&[]),
        Some(false)
    );
    let zoom = recorder("us.zoom.xos", "zoom.us");
    assert_eq!(mic_used_by(&[speech, zoom]).in_use(&[]), Some(true));
}

#[test]
fn ignored_apps_do_not_make_a_call() {
    let krisp = recorder("ai.krisp.krispMac", "Krisp");
    let zoom = recorder("us.zoom.xos", "zoom.us");
    let ignored = vec![krisp.id.clone()];
    assert_eq!(
        mic_used_by(std::slice::from_ref(&krisp)).in_use(&ignored),
        Some(false)
    );
    assert_eq!(
        mic_used_by(std::slice::from_ref(&krisp)).in_use(&[]),
        Some(true)
    );
    assert_eq!(mic_used_by(&[krisp, zoom]).in_use(&ignored), Some(true));
    let unnamed = Devices {
        microphone: Some(Mic {
            in_use: true,
            users: Vec::new(),
        }),
        camera: None,
    };
    assert_eq!(unnamed.in_use(&ignored), Some(true), "users unknown");
    assert_eq!(camera(true).in_use(&ignored), Some(true));
    assert_eq!(Devices::default().in_use(&[]), None);
}

#[test]
fn a_few_seconds_of_microphone_start_a_call() {
    let mut watch = Watch::default();
    assert_eq!(watch.read(OFF, 100), None);
    assert_eq!(watch.read(mic(true), 104), None);
    assert_eq!(watch.read(mic(true), 109), Some(true));
    assert_eq!(watch.read(mic(true), 113), None, "said once");
    assert_eq!(watch.since(), Some(104));
    assert!(watch.in_call());
}

#[test]
fn a_camera_on_its_own_starts_one_too() {
    let mut watch = Watch::default();
    watch.read(camera(true).in_use(&[]), 0);
    assert_eq!(watch.read(camera(true).in_use(&[]), 5), Some(true));
}

#[test]
fn dictation_for_a_moment_is_no_call() {
    let mut watch = Watch::default();
    for (reading, at) in [(mic(true), 100), (OFF, 104), (mic(true), 108), (OFF, 112)] {
        assert_eq!(watch.read(reading, at), None, "at {at}");
    }
    assert!(!watch.in_call());
}

#[test]
fn a_call_ends_after_both_devices_rest_a_while() {
    let mut watch = Watch::default();
    watch.read(mic(true), 0);
    watch.read(mic(true), 5);
    assert_eq!(watch.read(OFF, 20), None);
    assert_eq!(watch.read(mic(true), 24), None, "back on: still the call");
    assert_eq!(watch.read(OFF, 28), None);
    assert_eq!(watch.read(OFF, 40), None);
    assert_eq!(watch.read(OFF, 43), Some(false));
    assert_eq!(watch.read(OFF, 50), None);
    assert_eq!(watch.since(), None);
}

#[test]
fn a_long_call_is_said_only_when_it_starts() {
    let mut watch = Watch::default();
    watch.read(mic(true), 0);
    assert_eq!(watch.read(mic(true), 5), Some(true));
    for at in [100, 125, 600, 3600] {
        assert_eq!(watch.read(mic(true), at), None, "at {at}");
    }
}

#[test]
fn some_readings_the_mac_misses_change_nothing() {
    let mut watch = Watch::default();
    watch.read(mic(true), 0);
    watch.read(mic(true), 5);
    for at in [60, 64, 68, 72] {
        assert_eq!(watch.read(UNKNOWN, at), None);
    }
    assert_eq!(watch.read(mic(true), 76), None, "still in the call");
    assert!(watch.in_call());
}

#[test]
fn a_call_out_of_the_macs_sight_ends() {
    let mut watch = Watch::default();
    watch.read(mic(true), 0);
    watch.read(mic(true), 5);
    for at in [60, 64, 68, 72] {
        assert_eq!(watch.read(UNKNOWN, at), None);
    }
    assert_eq!(watch.read(UNKNOWN, 76), Some(false));
    assert_eq!(watch.read(UNKNOWN, 80), None);
}

#[test]
fn stopping_during_a_call_ends_it() {
    let mut watch = Watch::default();
    assert_eq!(watch.stop(), None);
    watch.read(mic(true), 0);
    watch.read(mic(true), 5);
    assert_eq!(watch.stop(), Some(false));
    assert!(!watch.in_call());
}

#[test]
fn a_call_holds_the_quiet_stance_and_the_switch_lets_go() {
    let (mut calls, tx, mut host) = fed();
    let zoom = [recorder("us.zoom.xos", "zoom.us")];
    let start = two_pm() - 1;
    tx.send(Stamped::new(start, mic_used_by(&zoom))).unwrap();
    tx.send(Stamped::new(start + 6, mic_used_by(&zoom)))
        .unwrap();
    poll(&mut calls, &mut host);
    assert_eq!(host.stances, [Some(Stance::Out)]);
    assert_eq!(
        page(&calls, &host),
        "== Reactions: Calls (main: on)\n\
         Switch on=true on: Quiet during calls | Whenever a microphone or camera is in use, in any app.\n\
         Switch on=true leave: Out of sight meanwhile | Off, it stays in sight, still and quiet.\n\
         Say: In a call since 14:00: the microphone is used by zoom.us.\n\
         Press ignore: Not a call: ignore zoom.us\n"
    );
    press(&mut calls, &mut host, ON, Value::Set(false));
    assert_eq!(host.stances, [Some(Stance::Out), None]);
    let (saved, _) = host.prefs.read::<CallsPrefs>("calls");
    assert!(!saved.on);
    assert_eq!(page(&calls, &host).lines().count(), 2, "the switch alone");
    tx.send(Stamped::new(start + 100, mic_used_by(&zoom)))
        .unwrap();
    tx.send(Stamped::new(start + 110, mic_used_by(&zoom)))
        .unwrap();
    poll(&mut calls, &mut host);
    assert_eq!(host.stances.len(), 2, "off: readings ignored");
    press(&mut calls, &mut host, ON, Value::Set(false));
    assert_eq!(host.stances.len(), 2, "off again changes nothing");
}

#[test]
fn told_to_stay_it_is_quiet_in_sight_and_a_call_under_way_follows_at_once() {
    let (mut calls, tx, mut host) = fed();
    // Out of sight unless told otherwise, for settings saved before too.
    assert!(CallsPrefs::default().leave);
    let old: CallsPrefs = serde_json::from_str(r#"{"on":true,"ignored":["a.b"]}"#).unwrap();
    assert!(old.leave && old.ignored == ["a.b"]);
    let zoom = [recorder("us.zoom.xos", "zoom.us")];
    tx.send(Stamped::new(0, mic_used_by(&zoom))).unwrap();
    tx.send(Stamped::new(6, mic_used_by(&zoom))).unwrap();
    poll(&mut calls, &mut host);
    assert_eq!(host.stances, [Some(Stance::Out)]);
    press(&mut calls, &mut host, LEAVE, Value::Set(false));
    assert_eq!(host.stances, [Some(Stance::Out), Some(Stance::Quiet)]);
    let (saved, _) = host.prefs.read::<CallsPrefs>("calls");
    assert!(saved.on && !saved.leave);
    assert!(page(&calls, &host).contains("Switch on=false leave: Out of sight meanwhile"));
    press(&mut calls, &mut host, LEAVE, Value::Set(true));
    assert_eq!(host.stance_now(), Some(Stance::Out));
    // Outside a call the switch holds nothing.
    let (mut idle, _tx, mut host) = fed();
    press(&mut idle, &mut host, LEAVE, Value::Set(false));
    assert!(host.stances.is_empty());
}

#[test]
fn an_app_holding_the_microphone_all_day_can_be_ignored() {
    let (mut calls, tx, mut host) = fed();
    let krisp = [recorder("ai.krisp.krispMac", "Krisp")];
    tx.send(Stamped::new(0, mic_used_by(&krisp))).unwrap();
    tx.send(Stamped::new(6, mic_used_by(&krisp))).unwrap();
    poll(&mut calls, &mut host);
    assert_eq!(host.stances, [Some(Stance::Out)]);
    assert!(page(&calls, &host).contains("Press ignore: Not a call: ignore Krisp\n"));
    press(&mut calls, &mut host, ControlKey::new(IGNORE), Value::Press);
    let (saved, _) = host.prefs.read::<CallsPrefs>("calls");
    assert_eq!(saved.ignored, ["ai.krisp.krispMac"]);
    assert!(host.changed.contains(&Part::Settings));
    tx.send(Stamped::new(10, mic_used_by(&krisp))).unwrap();
    tx.send(Stamped::new(30, mic_used_by(&krisp))).unwrap();
    poll(&mut calls, &mut host);
    assert_eq!(host.stances, [Some(Stance::Out), None]);
    let text = page(&calls, &host);
    assert!(
        text.ends_with(
            "Say: The microphone of Krisp does not count.\n\
             Press count_all: Count every app again\n"
        ),
        "{text}"
    );
    press(&mut calls, &mut host, COUNT_ALL, Value::Press);
    let (saved, _) = host.prefs.read::<CallsPrefs>("calls");
    assert!(saved.ignored.is_empty());
}

#[test]
fn an_ignore_button_names_the_app_the_user_saw() {
    let (mut calls, tx, mut host) = fed();
    let krisp = recorder("ai.krisp.krispMac", "Krisp");
    let zoom = recorder("us.zoom.xos", "zoom.us");
    tx.send(Stamped::new(0, mic_used_by(std::slice::from_ref(&krisp))))
        .unwrap();
    tx.send(Stamped::new(6, mic_used_by(std::slice::from_ref(&krisp))))
        .unwrap();
    poll(&mut calls, &mut host);
    let shown = page(&calls, &host);
    assert!(
        shown.contains("Press ignore: Not a call: ignore Krisp"),
        "{shown}"
    );
    // Zoom joins before the click lands: the first button is still Krisp's.
    tx.send(Stamped::new(8, mic_used_by(&[zoom, krisp])))
        .unwrap();
    poll(&mut calls, &mut host);
    press(
        &mut calls,
        &mut host,
        ControlKey::new(IGNORE).item(0),
        Value::Press,
    );
    let (saved, _) = host.prefs.read::<CallsPrefs>("calls");
    assert_eq!(saved.ignored, ["ai.krisp.krispMac"]);
    // A button the page never showed does nothing.
    let changes = host.changed.len();
    press(
        &mut calls,
        &mut host,
        ControlKey::new(IGNORE).item(7),
        Value::Press,
    );
    assert_eq!(host.changed.len(), changes);
}

#[test]
fn an_app_nothing_names_is_an_app() {
    let (mut calls, tx, mut host) = fed();
    let nameless = [recorder("coreaudiod-helper", "")];
    tx.send(Stamped::new(0, mic_used_by(&nameless))).unwrap();
    tx.send(Stamped::new(6, mic_used_by(&nameless))).unwrap();
    poll(&mut calls, &mut host);
    let text = page(&calls, &host);
    assert!(text.contains("the microphone is used by an app."), "{text}");
    assert!(text.contains("Not a call: ignore an app"), "{text}");
    let french = TestHost::new("calls").french();
    let text = outline(&calls.settings(&french.tr));
    assert!(text.contains("le micro sert à une app."), "{text}");
}

#[test]
fn the_page_reads_in_french() {
    let (mut calls, tx, host) = fed();
    let mut host = host.french();
    let zoom = [recorder("us.zoom.xos", "zoom.us")];
    let start = two_pm() - 1;
    tx.send(Stamped::new(start, mic_used_by(&zoom))).unwrap();
    tx.send(Stamped::new(start + 6, mic_used_by(&zoom)))
        .unwrap();
    poll(&mut calls, &mut host);
    let text = page(&calls, &host);
    assert!(
        text.starts_with(
            "== Reactions: Appels (main: on)\nSwitch on=true on: Calme pendant les appels"
        ),
        "{text}"
    );
    assert!(
        text.contains("Say: En appel depuis 14:00\u{a0}: le micro sert à zoom.us.\n"),
        "{text}"
    );
    assert!(!text.contains("calls."), "a key without its text: {text}");
}

#[test]
fn unreadable_settings_fall_back_to_on_and_say_so() {
    let mut host = TestHost::new("calls");
    host.prefs.write("calls", &"not an object").unwrap();
    let mut calls = Calls::with_watcher(Watcher::fed().0);
    calls.start(&mut host);
    assert!(calls.prefs.on);
    let problem = host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("The calls settings could not be read, so the defaults apply ("),
        "{problem}"
    );
}

#[test]
fn a_change_that_cannot_be_saved_is_a_problem() {
    let dir = std::env::temp_dir().join(format!("wibble-calls-unsaved-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("an old scratch folder removed");
    }
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    // A file where the settings' folder should be: nothing can be written.
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let mut host = TestHost::new("calls");
    host.prefs = Prefs::open(blocker.join("settings.json"));
    let mut calls = Calls::with_watcher(Watcher::fed().0);
    calls.start(&mut host);
    press(&mut calls, &mut host, ON, Value::Set(false));
    let problem = host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("A change could not be saved ("),
        "{problem}"
    );
    assert!(!calls.prefs.on, "the change holds until Wibble quits");
    std::fs::remove_dir_all(&dir).expect("the scratch folder removed");
}

#[test]
fn the_texts_are_whole_in_both_languages() {
    assert_eq!(
        i18n::check(&[("calls", &super::strings::STRINGS)]),
        Vec::<String>::new()
    );
    let calls = Calls::new();
    assert_eq!(calls.id(), "calls");
    assert_eq!(calls.name(&TestHost::new("calls").french().tr), "Appels");
}

#[test]
#[ignore = "asks Core Audio and Core Media I/O on this Mac; run by hand"]
fn print_the_devices_now() {
    eprintln!(
        "microphone {:?}, camera {:?}",
        super::devices::microphone(),
        super::devices::camera_in_use()
    );
}

#[test]
fn its_reading_is_whether_a_call_is_under_way_and_nothing_while_off() {
    use crate::module::watch::Reading;
    let mut host = TestHost::new("calls");
    let mut calls = Calls::with_watcher(Watcher::new(|| None));
    calls.start(&mut host);
    assert_eq!(calls.readings(), [Reading::Call(false)]);
    calls.status.since = Some(1_000);
    assert_eq!(calls.readings(), [Reading::Call(true)]);
    press(&mut calls, &mut host, ON, Value::Set(false));
    assert_eq!(calls.readings(), []);
}
