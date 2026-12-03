use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::{FILE, Licences, NOTICES, TEXTS, components};
use crate::module::{Control, Link, Module, Page, Value};
use crate::modules::testing::{TestHost, find, outline, press};

/// A module with the file at `file`, and what it was asked to open.
fn rig(file: Option<&str>) -> (Licences, Rc<RefCell<Vec<PathBuf>>>) {
    let opened: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
    let seen = Rc::clone(&opened);
    let module = Licences::with(
        file.map(PathBuf::from),
        Box::new(move |path: &Path| seen.borrow_mut().push(path.to_path_buf())),
    );
    (module, opened)
}

#[test]
fn about_links_to_a_page_of_its_own() {
    let host = TestHost::new("licences");
    let (module, _) = rig(None);
    let sections = module.settings(&host.tr);
    assert_eq!(sections[0].page, Page::About);
    assert_eq!(sections[0].title, "Licences");
    assert!(matches!(
        sections[0].controls.as_slice(),
        [Control::Link {
            to: Link::Page(Page::Licences),
            ..
        }]
    ));
    assert!(sections[1..].iter().all(|s| s.page == Page::Licences));
    assert_eq!(Page::Licences.parent(), Some(Page::About));
}

#[test]
fn the_page_says_what_is_wibbles_and_lists_the_rest_by_name() {
    let host = TestHost::new("licences");
    let (module, _) = rig(Some("/made/up/notices.txt"));
    let page = outline(&module.settings(&host.tr));
    assert!(page.contains("under the MIT licence"), "{page}");
    assert!(page.contains("all rights reserved"), "{page}");
    // One line per licence, every piece under it by name.
    assert!(
        page.contains("Say: Bricolage Grotesque, Fraunces, Fredoka, "),
        "{page}"
    );
    assert!(
        page.contains("Spline Sans Mono: SIL Open Font License 1.1\n"),
        "{page}"
    );
    assert_eq!(page.matches("SIL Open Font License 1.1").count(), 1);
    assert!(page.contains("Say: Sparkle "), "{page}");
    assert!(
        page.contains("Say: The Rust standard library ") && page.contains(", serde 1."),
        "{page}"
    );
    assert!(page.contains("Say: zlib-rs "), "{page}");
    assert!(!page.contains("licences."), "a missing key: {page}");
    let french = TestHost::new("licences").french();
    let page = outline(&module.settings(&french.tr));
    assert!(page.contains("== Licences: Polices"), "{page}");
    assert!(page.contains("tous droits réservés"), "{page}");
    assert!(!page.contains("licences."), "a missing key: {page}");
}

#[test]
fn the_full_texts_open_only_where_the_file_is() {
    let mut host = TestHost::new("licences");
    let (mut module, opened) = rig(Some("/made/up/notices.txt"));
    let sections = module.settings(&host.tr);
    assert!(matches!(
        find(&sections, TEXTS),
        Some(Control::Action { button, .. }) if button == "Open"
    ));
    press(&mut module, &mut host, TEXTS, Value::Press);
    assert_eq!(
        opened.borrow().as_slice(),
        [PathBuf::from("/made/up/notices.txt")]
    );

    // Not there: no button, a line that names the file, nothing opened.
    let (mut module, opened) = rig(None);
    let sections = module.settings(&host.tr);
    assert!(find(&sections, TEXTS).is_none());
    assert!(outline(&sections).contains(FILE));
    press(&mut module, &mut host, TEXTS, Value::Press);
    assert!(opened.borrow().is_empty());
}

#[test]
fn the_list_is_read_from_the_notices() {
    let groups = components(
        "Title\n\nCOMPONENTS\n-----\n\nFonts (2)\n  Karla | OFL | Someone\n  Lora | OFL | Else \
         | with a bar\n\nRust (1)\n  serde 1.0 | MIT | https://example.com\n\nLICENCE \
         TEXTS\n-----\n  not | an | item\n",
    );
    let titles: Vec<&str> = groups.iter().map(|g| g.title.as_str()).collect();
    assert_eq!(titles, ["Fonts", "Rust"]);
    assert_eq!(groups[0].items.len(), 2);
    assert_eq!(groups[0].items[1].from, "Else | with a bar");
    assert_eq!(groups[1].items[0].name, "serde 1.0");
    assert_eq!(groups[1].items[0].licence, "MIT");
    assert!(components("no list here").is_empty());
}

/// The `name` and `version` of every package of `Cargo.lock` but Wibble.
fn locked() -> Vec<(String, String)> {
    let lock = include_str!("../../../Cargo.lock");
    let mut packages = Vec::new();
    let mut name = None;
    for line in lock.lines() {
        if let Some(value) = line.strip_prefix("name = ") {
            name = Some(value.trim_matches('"').to_string());
        } else if let (Some(value), Some(of)) = (line.strip_prefix("version = "), name.take()) {
            packages.push((of, value.trim_matches('"').to_string()));
        }
    }
    packages.retain(|(name, _)| name != "wibble");
    packages
}

/// The notices are written by `scripts/notices.py`: a dependency added,
/// removed or moved to another version asks for it to be run again.
#[test]
fn the_notices_name_every_crate_of_the_lockfile_at_its_version() {
    let groups = components(NOTICES);
    let rust = groups
        .iter()
        .find(|g| g.title == "Rust")
        .expect("a Rust group");
    let locked = locked();
    assert!(locked.len() > 20, "the lockfile was read: {locked:?}");
    for (name, version) in &locked {
        let label = format!("{name} {version}");
        assert!(
            rust.items.iter().any(|item| item.name == label),
            "{label} is not in {FILE}: run scripts/notices.py"
        );
    }
    // And nothing that is no longer linked (the standard library aside).
    assert_eq!(
        rust.items.len(),
        locked.len() + 1,
        "{FILE} lists crates the lockfile no longer has: run scripts/notices.py"
    );
    // Each one's text is there: no licence named without its words.
    for item in groups.iter().flat_map(|g| &g.items) {
        assert!(
            !item.licence.is_empty() && !item.from.is_empty(),
            "{item:?}"
        );
    }
    for words in [
        "SIL OPEN FONT LICENSE Version 1.1",
        "Permission is hereby granted, free of charge",
        "This software is provided 'as-is'",
        "UNICODE LICENSE V3",
        "Copyright (c) 2006-2013 Andy Matuschak.",
    ] {
        assert!(NOTICES.contains(words), "{words}");
    }
}

#[test]
fn every_font_of_the_app_is_in_the_notices() {
    let groups = components(NOTICES);
    let fonts = groups
        .iter()
        .find(|g| g.title == "Fonts")
        .expect("a Fonts group");
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts");
    let faces = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".ttf"))
        .count();
    assert_eq!(fonts.items.len(), faces);
    assert!(
        fonts
            .items
            .iter()
            .all(|f| f.licence == "SIL Open Font License 1.1")
    );
}

#[test]
fn no_em_dash_in_the_notices() {
    assert!(!NOTICES.contains('\u{2014}'));
}
