use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::time::Instant;

use super::{
    AGAIN, CLEAR, Clipboard, ClipboardPrefs, History, KEEP, KEPT, ON, OPEN_PRIVACY, SHOW_CARD,
    Seen, TEXT_MAX, admit, copy_key, tidy, veiled,
};
use crate::module::{CardAction, Module, Part, Tone, Value};
use crate::modules::sensing::{Sampler, Stamped};
use crate::modules::testing::{TestHost, find, outline, panel_outline, press};

/// What the module asked of the pasteboard, and the way to feed it.
#[derive(Default)]
struct Fake {
    /// `read_now` for each watch started.
    started: Vec<bool>,
    feed: Option<Sender<Stamped<Seen>>>,
    put: Vec<String>,
}

type Shared = Rc<RefCell<Fake>>;

fn clipboard(fake: &Shared) -> Clipboard {
    let (watched, written) = (Rc::clone(fake), Rc::clone(fake));
    Clipboard::with(
        Box::new(move |read_now, _own| {
            let (sampler, tx) = Sampler::manual();
            let mut fake = watched.borrow_mut();
            fake.started.push(read_now);
            fake.feed = Some(tx);
            Some(sampler)
        }),
        Box::new(move |text| {
            written.borrow_mut().put.push(text.to_string());
            Some(42)
        }),
    )
}

/// Feeds `seen` to the watch and polls once.
fn copy(module: &mut Clipboard, fake: &Shared, host: &mut TestHost, seen: Seen) {
    let tx = fake.borrow().feed.clone().expect("a watch");
    tx.send(Stamped::new(0, seen)).unwrap();
    module.poll(host, Instant::now());
}

fn text(t: &str) -> Seen {
    Seen::Text(t.to_string())
}

/// On, with "Show copied text on the card": the card in clear too.
fn turned_on(fake: &Shared, host: &mut TestHost) -> Clipboard {
    let mut module = veiled_on(fake, host);
    press(&mut module, host, SHOW_CARD, Value::Set(true));
    module
}

/// On, as it comes: the card as dots.
fn veiled_on(fake: &Shared, host: &mut TestHost) -> Clipboard {
    let mut module = clipboard(fake);
    module.start(host);
    press(&mut module, host, ON, Value::Set(true));
    module.poll(host, Instant::now());
    module
}

#[test]
fn it_starts_off_watching_nothing() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = clipboard(&fake);
    module.start(&mut host);
    module.poll(&mut host, Instant::now());
    assert!(fake.borrow().started.is_empty());
    assert!(module.cards(&host.tr).is_empty());
    assert!(module.menu(&host.tr).is_empty());
    assert_eq!(
        outline(&module.settings(&host.tr)),
        "== Services: Clipboard history (main: on)\n\
         Tile Clipboard Advanced Off: What you copy in other apps\n\
         Switch on=false on: Keep what I copy | The last 20 texts copied, never passwords, on this Mac only.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n\
         == Permissions: Paste from other apps\n\
         Link Service(\"clipboard\") (Off): Paste from other apps | For Clipboard history · not \
         asked\n"
    );
}

#[test]
fn turned_on_it_reads_what_is_there_at_once() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = turned_on(&fake, &mut host);
    assert_eq!(
        fake.borrow().started,
        [true],
        "macOS asks while the user looks"
    );
    let shown = module.cards(&host.tr).remove(0);
    assert_eq!(
        (shown.title.as_str(), shown.reading.as_str()),
        ("Clipboard", "Nothing copied yet")
    );
    assert!(shown.actions.is_empty());
    copy(
        &mut module,
        &fake,
        &mut host,
        text("  Hello there\nsecond line  "),
    );
    let shown = module.cards(&host.tr).remove(0);
    assert_eq!(shown.reading, "Hello there");
    assert_eq!(shown.detail, None);
    assert_eq!(shown.tone, Tone::Calm);
    assert_eq!(shown.actions, [CardAction::press(AGAIN, "Copy again")]);
    assert!(host.changed.contains(&Part::Cards));
    assert!(
        !outline(&module.settings(&host.tr)).contains("Hello there"),
        "what was copied is not a setting"
    );
    // Not saved: "Keep the history" is off.
    let (saved, _) = host.prefs.read::<ClipboardPrefs>("clipboard");
    assert!(saved.on && saved.history.is_empty());
}

#[test]
fn a_launch_with_it_on_reads_only_new_copies() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    host.prefs
        .write(
            "clipboard",
            &ClipboardPrefs {
                on: true,
                ..ClipboardPrefs::default()
            },
        )
        .unwrap();
    let mut module = clipboard(&fake);
    module.start(&mut host);
    module.poll(&mut host, Instant::now());
    assert_eq!(fake.borrow().started, [false]);
}

#[test]
fn the_history_keeps_twenty_each_once_newest_first() {
    let mut history = History::default();
    for i in 0..25 {
        assert!(history.push(format!("text {i}")));
    }
    assert_eq!(history.items().len(), KEPT);
    assert_eq!(history.items()[0], "text 24");
    assert_eq!(history.items()[KEPT - 1], "text 5");
    // The same text again changes nothing; an older one comes back first.
    assert!(!history.push("text 24".to_string()));
    assert!(history.push("text 10".to_string()));
    assert_eq!(history.items()[0], "text 10");
    assert_eq!(history.items().len(), KEPT);
    assert_eq!(
        history.items().iter().filter(|t| *t == "text 10").count(),
        1
    );
}

#[test]
fn secrets_images_and_password_managers_are_never_kept() {
    let text = "public.utf8-plain-text";
    assert!(admit(&[text], &[]));
    assert!(admit(&[text, "public.html"], &["com.apple.Safari"]));
    assert!(!admit(&["public.png"], &[]), "an image");
    assert!(!admit(&["public.file-url"], &[]), "a file");
    for marker in [
        "org.nspasteboard.ConcealedType",
        "org.nspasteboard.TransientType",
        "org.nspasteboard.AutoGeneratedType",
        "com.agilebits.onepassword",
    ] {
        assert!(!admit(&[text, marker], &["com.apple.Safari"]), "{marker}");
    }
    for app in [
        "com.1password.1password",
        "com.bitwarden.desktop",
        "com.apple.Passwords",
        "org.keepassxc.keepassxc",
        "com.example.SuperPasswordVault",
    ] {
        assert!(!admit(&[text], &[app]), "{app}");
        // Copied there, then Cmd+Tab before the next look: the app in
        // front at the look before counts as much as the one now.
        assert!(!admit(&[text], &[app, "com.apple.Safari"]), "{app} then");
        assert!(!admit(&[text], &["com.apple.Safari", app]), "{app} now");
    }
    assert!(!admit(
        &[text],
        &["com.apple.keychainaccess", "com.apple.finder"]
    ));
    assert!(admit(&[text], &["com.apple.Safari", "com.apple.finder"]));
}

#[test]
fn texts_are_kept_as_copied_and_cut_only_when_huge() {
    assert_eq!(tidy("  hello \n"), Some("  hello \n".to_string()));
    assert_eq!(tidy(" \n\t "), None);
    let long = "é".repeat(TEXT_MAX + 50);
    assert_eq!(tidy(&long).unwrap().chars().count(), TEXT_MAX);
}

#[test]
fn copy_again_puts_it_back_without_adding_it() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = turned_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, text("first"));
    copy(&mut module, &fake, &mut host, text("second"));
    let shown = module.cards(&host.tr).remove(0);
    assert_eq!(
        (shown.reading.as_str(), shown.detail.as_deref()),
        ("second", Some("1 more"))
    );
    press(&mut module, &mut host, AGAIN, Value::Press);
    assert_eq!(fake.borrow().put, ["second"]);
    assert_eq!(
        module.own.load(Ordering::SeqCst),
        42,
        "its own copy is not read"
    );
    assert_eq!(module.history.items(), ["second", "first"]);
    let french = TestHost::new("clipboard").french();
    let shown = module.cards(&french.tr).remove(0);
    assert_eq!(
        (shown.title.as_str(), shown.detail.as_deref()),
        ("Presse-papiers", Some("1 autre"))
    );
    assert_eq!(shown.actions[0].title, "Recopier");
    copy(&mut module, &fake, &mut host, text("third"));
    let shown = module.cards(&host.tr).remove(0);
    assert_eq!(shown.detail.as_deref(), Some("2 more"));
}

#[test]
fn the_panel_lists_the_history_and_copies_any_back_without_adding_it() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = turned_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, text("first"));
    copy(&mut module, &fake, &mut host, text("second\nand more"));
    copy(&mut module, &fake, &mut host, text("third"));
    assert_eq!(
        panel_outline(&module.panel(&host.tr).unwrap()),
        "== Clipboard\n\
         Clips: third [Copy again] just now\n\
         - second\n\
         - first\n\
         Kept: 3 of 20 kept [Clear the history]\n"
    );
    // The row of "first", pressed after a new copy moved the rows.
    copy(&mut module, &fake, &mut host, text("fourth"));
    press(&mut module, &mut host, copy_key("first"), Value::Press);
    assert_eq!(fake.borrow().put, ["first"]);
    assert_eq!(module.own.load(Ordering::SeqCst), 42, "not read again");
    assert_eq!(
        module.history.items(),
        ["fourth", "third", "second\nand more", "first"]
    );
    // A text no longer kept copies nothing.
    press(&mut module, &mut host, copy_key("gone"), Value::Press);
    assert_eq!(fake.borrow().put, ["first"]);
    // Clear, at the end of the list.
    press(&mut module, &mut host, CLEAR, Value::Press);
    assert!(module.history.items().is_empty());
    let french = TestHost::new("clipboard").french();
    copy(&mut module, &fake, &mut host, text("un"));
    assert_eq!(
        panel_outline(&module.panel(&french.tr).unwrap()),
        "== Presse-papiers\n\
         Clips: un [Recopier] à l’instant\n\
         Kept: 1 sur 20 gardées [Effacer l’historique]\n"
    );
}

#[test]
fn a_copy_says_how_long_ago_and_a_link_is_told_from_a_text() {
    let host = TestHost::new("clipboard");
    let tr = &host.tr;
    let at = 1_000_000;
    assert_eq!(super::ago(at + 30, at, tr), "just now");
    assert_eq!(super::ago(at + 125, at, tr), "2 min ago");
    assert_eq!(super::ago(at + 3 * 3_600 + 5, at, tr), "3 h ago");
    assert_eq!(super::ago(at + 30 * 3_600, at, tr), "yesterday");
    assert_eq!(super::ago(at + 4 * 86_400, at, tr), "4 days ago");
    assert_eq!(super::ago(at, at + 10, tr), "just now", "a clock gone back");
    assert!(super::is_link("https://github.com/AThevon/wibble/pull/42"));
    assert!(super::is_link("  www.example.com  "));
    assert!(!super::is_link("https://example.com and more"));
    assert!(!super::is_link("Facture 2026-118"));
    // The time comes with the copy, never from the disk.
    let mut history = super::History::default();
    history.push_at("one".into(), Some(at));
    history.push_at("two".into(), None);
    history.push_at("one".into(), Some(at + 60));
    assert_eq!(history.items(), ["one", "two"]);
    assert_eq!((history.time(0), history.time(1)), (Some(at + 60), None));
    assert_eq!(super::History::from(vec!["kept".into()]).time(0), None);
}

#[test]
fn skipped_copies_change_nothing() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = turned_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, text("kept"));
    let before = host.changed.len();
    copy(&mut module, &fake, &mut host, Seen::Skipped);
    assert_eq!(host.changed.len(), before);
    assert_eq!(module.history.items(), ["kept"]);
}

#[test]
fn kept_after_quitting_only_when_asked() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = veiled_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, text("one"));
    press(&mut module, &mut host, KEEP, Value::Set(true));
    copy(&mut module, &fake, &mut host, text("two"));
    let (saved, _) = host.prefs.read::<ClipboardPrefs>("clipboard");
    assert_eq!(saved.history, ["two", "one"]);
    // A new launch finds it.
    let mut again = clipboard(&fake);
    again.start(&mut host);
    assert_eq!(again.history.items(), ["two", "one"]);
    assert_eq!(
        again.cards(&host.tr)[0].reading,
        veiled("two"),
        "kept from view"
    );
    // Off: the saved copy goes at once.
    press(&mut again, &mut host, KEEP, Value::Set(false));
    let (saved, _) = host.prefs.read::<ClipboardPrefs>("clipboard");
    assert!(saved.history.is_empty());
    assert_eq!(
        again.history.items(),
        ["two", "one"],
        "kept until Wibble quits"
    );
}

#[test]
fn clearing_and_turning_off_let_everything_go() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = turned_on(&fake, &mut host);
    press(&mut module, &mut host, KEEP, Value::Set(true));
    copy(&mut module, &fake, &mut host, text("one"));
    let menu = module.menu(&host.tr);
    assert_eq!(menu.len(), 1);
    assert_eq!(
        (menu[0].key, menu[0].title.as_str()),
        (CLEAR, "Clear clipboard history")
    );
    press(&mut module, &mut host, CLEAR, Value::Press);
    assert!(module.history.items().is_empty());
    assert!(module.menu(&host.tr).is_empty());
    let (saved, _) = host.prefs.read::<ClipboardPrefs>("clipboard");
    assert!(saved.history.is_empty());
    assert_eq!(
        panel_outline(&module.panel(&host.tr).unwrap()),
        "== Clipboard\nEmpty: Copy some text and it shows here\n"
    );
    copy(&mut module, &fake, &mut host, text("two"));
    press(&mut module, &mut host, ON, Value::Set(false));
    assert!(module.history.items().is_empty());
    assert!(module.sampler.is_none(), "off, nothing is watched");
    let (saved, _) = host.prefs.read::<ClipboardPrefs>("clipboard");
    assert!(!saved.on && saved.history.is_empty());
}

#[test]
fn refused_it_says_how_to_allow_and_recovers() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = turned_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, Seen::Refused);
    let said = host.problems.last().cloned().flatten().unwrap();
    assert!(said.contains("Paste from Other Apps"), "{said}");
    let shown = module.cards(&host.tr).remove(0);
    assert_eq!(
        (shown.reading.as_str(), shown.detail.as_deref()),
        ("Cannot read what you copy", Some("Allow it in Settings"))
    );
    // The page says it is not allowed, and its button opens the page that allows it.
    let page = outline(&module.settings(&host.tr));
    assert!(page.contains("Not allowed"), "{page}");
    assert!(find(&module.settings(&host.tr), OPEN_PRIVACY).is_some());
    copy(&mut module, &fake, &mut host, text("allowed now"));
    assert_eq!(host.problems.last(), Some(&None));
    let page = outline(&module.settings(&host.tr));
    assert!(page.contains("macOS asks each time"), "{page}");
    assert!(find(&module.settings(&host.tr), OPEN_PRIVACY).is_some());
}

#[test]
fn a_long_first_line_is_cut_on_the_card() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = turned_on(&fake, &mut host);
    copy(
        &mut module,
        &fake,
        &mut host,
        text("\n\nhttps://example.com/a/very/long/path/that/goes/on/and/on?query=1\nmore"),
    );
    assert_eq!(
        module.cards(&host.tr)[0].reading,
        "https://example.com/a/very/lo…"
    );
}

#[test]
fn a_card_placed_big_shows_three_copies_without_their_buttons_in_the_card() {
    let host = crate::modules::testing::TestHost::new("clipboard");
    let clipboard = Clipboard::sample(false);
    let blocks = clipboard.card_more(super::CARD, &host.tr);
    // Kept from view as the card is, the copy the card reads left out.
    let titles: Vec<String> = blocks
        .iter()
        .flat_map(|block| match block {
            crate::module::Block::Rows(rows) => rows.iter().map(|r| r.title.clone()).collect(),
            _ => Vec::new(),
        })
        .collect();
    let kept = clipboard.history.items();
    assert_eq!(
        titles,
        [veiled(&kept[1]), veiled(&kept[2]), veiled(&kept[3])]
    );
    let rows = blocks
        .iter()
        .find_map(|block| match block {
            crate::module::Block::Rows(rows) => Some(rows.len()),
            _ => None,
        })
        .unwrap_or(0);
    assert!((1..=3).contains(&rows), "{blocks:?}");
    assert!(
        !blocks
            .iter()
            .any(|block| matches!(block, crate::module::Block::Buttons(_)))
    );
}

#[test]
fn the_card_reads_as_dots_and_the_panel_in_clear() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = veiled_on(&fake, &mut host);
    copy(
        &mut module,
        &fake,
        &mut host,
        text("my address, 12 Lilac Street"),
    );
    copy(&mut module, &fake, &mut host, text("hunter2"));
    // Dots: a few, as many as the first line has characters, never more
    // than twelve, never the text.
    assert_eq!(veiled("hunter2"), "\u{2022}".repeat(7));
    assert_eq!(veiled("ab"), "\u{2022}".repeat(3));
    assert_eq!(veiled("my address, 12 Lilac Street"), "\u{2022}".repeat(12));
    let card = &module.cards(&host.tr)[0];
    assert_eq!(card.reading, veiled("hunter2"));
    assert_eq!(card.detail.as_deref(), Some("1 more"));
    // The panel, opened on purpose: the texts, with no button to ask.
    assert_eq!(
        panel_outline(&module.panel(&host.tr).unwrap()),
        "== Clipboard\n\
         Clips: hunter2 [Copy again] just now\n\
         - my address, 12 Lilac Street\n\
         Kept: 2 of 20 kept [Clear the history]\n"
    );
    // Opening or closing it changes nothing of the card.
    for open in [true, false] {
        host.panel_open = open;
        host.changed.clear();
        module.poll(&mut host, Instant::now());
        assert!(host.changed.is_empty());
        assert_eq!(module.cards(&host.tr)[0].reading, veiled("hunter2"));
    }
    // Copy again works without showing anything.
    press(&mut module, &mut host, AGAIN, Value::Press);
    assert_eq!(fake.borrow().put, ["hunter2"]);
}

#[test]
fn the_card_shows_the_text_only_once_its_setting_is_on() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    let mut module = veiled_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, text("first"));
    copy(&mut module, &fake, &mut host, text("hunter2"));
    // Off as it comes, and said so on its page.
    assert!(!ClipboardPrefs::default().show_on_card);
    let page = outline(&module.settings(&host.tr));
    assert!(
        page.contains("Switch on=false show_card: Show copied text on the card | Off, the card"),
        "{page}"
    );
    let more = |module: &Clipboard, host: &TestHost| -> Vec<String> {
        module
            .card_more(super::CARD, &host.tr)
            .iter()
            .flat_map(|block| match block {
                crate::module::Block::Rows(rows) => rows.iter().map(|r| r.title.clone()).collect(),
                _ => Vec::new(),
            })
            .collect()
    };
    assert_eq!(more(&module, &host), [veiled("first")]);
    // On: the card reads it, its rows when placed big too; saved.
    host.changed.clear();
    press(&mut module, &mut host, SHOW_CARD, Value::Set(true));
    assert!(host.changed.contains(&Part::Cards));
    assert_eq!(module.cards(&host.tr)[0].reading, "hunter2");
    assert_eq!(more(&module, &host), ["first"]);
    let (saved, _) = host.prefs.read::<ClipboardPrefs>("clipboard");
    assert!(saved.show_on_card);
    let french = TestHost::new("clipboard").french();
    let page = outline(&module.settings(&french.tr));
    assert!(
        page.contains("Switch on=true show_card: Afficher le texte copié sur la carte"),
        "{page}"
    );
    // Off again: dots.
    press(&mut module, &mut host, SHOW_CARD, Value::Set(false));
    assert_eq!(module.cards(&host.tr)[0].reading, veiled("hunter2"));
    assert_eq!(more(&module, &host), [veiled("first")]);
    // Settings saved before the switch existed read as off.
    let old: ClipboardPrefs = serde_json::from_str(r#"{"on":true,"keep":false}"#).unwrap();
    assert!(!old.show_on_card);
}

#[test]
fn nothing_shows_in_clear_during_a_call_or_a_screen_share() {
    let fake = Shared::default();
    let mut host = TestHost::new("clipboard");
    // The card set to show the text, the panel in clear as always.
    let mut module = turned_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, text("older"));
    copy(&mut module, &fake, &mut host, text("hunter2"));
    assert_eq!(module.cards(&host.tr)[0].reading, "hunter2");
    assert!(panel_outline(&module.panel(&host.tr).unwrap()).contains("Clips: hunter2 ["));
    // A call begins: dots everywhere on the next poll.
    host.in_call = true;
    host.changed.clear();
    module.poll(&mut host, Instant::now());
    assert_eq!(host.changed, [Part::Cards]);
    assert_eq!(module.cards(&host.tr)[0].reading, veiled("hunter2"));
    let more = module.card_more(super::CARD, &host.tr);
    assert!(!format!("{more:?}").contains("older"), "{more:?}");
    // The panel says why.
    assert_eq!(
        panel_outline(&module.panel(&host.tr).unwrap()),
        format!(
            "== Clipboard\n\
             Say: Kept from view during a call or a screen share. Copy still works.\n\
             Clips: {} [Copy again] just now\n\
             - {}\n\
             Kept: 2 of 20 kept [Clear the history]\n",
            veiled("hunter2"),
            veiled("older")
        )
    );
    // The setting turned on during the call shows nothing either.
    press(&mut module, &mut host, SHOW_CARD, Value::Set(false));
    press(&mut module, &mut host, SHOW_CARD, Value::Set(true));
    assert_eq!(module.cards(&host.tr)[0].reading, veiled("hunter2"));
    // Copy still works.
    press(&mut module, &mut host, copy_key("hunter2"), Value::Press);
    press(&mut module, &mut host, AGAIN, Value::Press);
    assert_eq!(fake.borrow().put, ["hunter2", "hunter2"]);
    // The call over: as before it, on the next poll.
    host.in_call = false;
    host.changed.clear();
    module.poll(&mut host, Instant::now());
    assert_eq!(host.changed, [Part::Cards]);
    assert_eq!(module.cards(&host.tr)[0].reading, "hunter2");
    assert!(panel_outline(&module.panel(&host.tr).unwrap()).contains("Clips: hunter2 ["));
    // The setting turned on right as a call begins, before any poll saw
    // it: nothing.
    let mut host = TestHost::new("clipboard");
    let mut module = veiled_on(&fake, &mut host);
    copy(&mut module, &fake, &mut host, text("hunter2"));
    host.in_call = true;
    press(&mut module, &mut host, SHOW_CARD, Value::Set(true));
    assert_eq!(module.cards(&host.tr)[0].reading, veiled("hunter2"));
}
