//! The app's menu bar menus. They never show (an accessory app has no menu
//! bar of its own) but give Cmd+, Cmd+N, Cmd+Q, Cmd+W, Esc and the Edit
//! keys to a key Wibble panel.
//!
//! The menus are laid out as data first ([`layout`]), then made into
//! `NSMenu`s: Wibble's own commands run closures through
//! [`ClosureTarget`]s; the Edit commands go to the first responder (a text
//! box) through AppKit's standard selectors.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::NSString;

use crate::i18n::Tr;
use crate::ui::target::ClosureTarget;

pub struct MainMenuActions {
    pub settings: Rc<dyn Fn()>,
    /// Posts `NewTalk`.
    pub new_talk: Rc<dyn Fn()>,
    /// Posts `CloseDetail`.
    pub close: Rc<dyn Fn()>,
    /// Posts `Escape`.
    pub escape: Rc<dyn Fn()>,
    pub quit: Rc<dyn Fn()>,
}

thread_local! {
    /// The targets of the installed menus' items: an item holds its target
    /// weakly, so they live here until the menus are replaced.
    static TARGETS: RefCell<Vec<Retained<ClosureTarget>>> = const { RefCell::new(Vec::new()) };
}

/// What an entry does when chosen or when its key is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    Settings,
    /// A new conversation, where one shows.
    NewTalk,
    Quit,
    Close,
    Escape,
    /// An AppKit action sent down the responder chain.
    Edit(Edit),
}

/// The text editing commands, which the first responder (a text box) takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl Edit {
    fn action(self) -> Sel {
        match self {
            Edit::Undo => sel!(undo:),
            Edit::Redo => sel!(redo:),
            Edit::Cut => sel!(cut:),
            Edit::Copy => sel!(copy:),
            Edit::Paste => sel!(paste:),
            Edit::SelectAll => sel!(selectAll:),
        }
    }
}

/// Which modifier keys go with an entry's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chord {
    None,
    Command,
    ShiftCommand,
}

#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Command {
        title: &'static str,
        key: &'static str,
        chord: Chord,
        does: Does,
    },
    Gap,
}

/// One menu of the bar: its title and its entries.
type Menu = (&'static str, Vec<Entry>);

const fn command(title: &'static str, key: &'static str, chord: Chord, does: Does) -> Entry {
    Entry::Command {
        title,
        key,
        chord,
        does,
    }
}

/// The bar's menus in `tr`'s language: Wibble's, Edit, Window.
fn layout(tr: &Tr) -> Vec<Menu> {
    use Chord::{Command, ShiftCommand};
    let edit = |key: &'static str, letter: &'static str, chord: Chord, what: Edit| {
        command(tr.get(key), letter, chord, Does::Edit(what))
    };
    vec![
        (
            tr.get("core.menu.app"),
            vec![
                command(tr.get("core.menu.settings"), ",", Command, Does::Settings),
                command(tr.get("core.talk.new"), "n", Command, Does::NewTalk),
                Entry::Gap,
                command(tr.get("core.menu.quit"), "q", Command, Does::Quit),
            ],
        ),
        (
            tr.get("core.menu.edit"),
            vec![
                edit("core.menu.undo", "z", Command, Edit::Undo),
                edit("core.menu.redo", "z", ShiftCommand, Edit::Redo),
                Entry::Gap,
                edit("core.menu.cut", "x", Command, Edit::Cut),
                edit("core.menu.copy", "c", Command, Edit::Copy),
                edit("core.menu.paste", "v", Command, Edit::Paste),
                edit("core.menu.select_all", "a", Command, Edit::SelectAll),
            ],
        ),
        (
            tr.get("core.menu.window"),
            vec![
                command(tr.get("core.menu.close"), "w", Command, Does::Close),
                // Esc alone: the path a borderless panel has to hear it.
                command(
                    tr.get("core.menu.cancel"),
                    "\u{1b}",
                    Chord::None,
                    Does::Escape,
                ),
            ],
        ),
    ]
}

fn modifiers(chord: Chord) -> NSEventModifierFlags {
    match chord {
        Chord::None => NSEventModifierFlags::empty(),
        Chord::Command => NSEventModifierFlags::Command,
        Chord::ShiftCommand => NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
    }
}

/// The AppKit action an entry sends, `fire:` for Wibble's own.
fn action_of(does: Does) -> Sel {
    match does {
        Does::Edit(what) => what.action(),
        Does::Settings | Does::NewTalk | Does::Quit | Does::Close | Does::Escape => sel!(fire:),
    }
}

/// Installs the app's menu bar menus. Calling it again replaces them
/// (language change).
pub fn install(mtm: MainThreadMarker, tr: &Tr, actions: MainMenuActions) {
    let menu_bar = NSMenu::new(mtm);
    let mut targets = Vec::new();
    for (title, entries) in layout(tr) {
        let name = NSString::from_str(title);
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &name);
        for entry in entries {
            let item = match entry {
                Entry::Gap => NSMenuItem::separatorItem(mtm),
                Entry::Command {
                    title,
                    key,
                    chord,
                    does,
                } => {
                    let item = menu_item(mtm, title, key, chord, Some(action_of(does)));
                    let run = match does {
                        Does::Settings => Some(Rc::clone(&actions.settings)),
                        Does::NewTalk => Some(Rc::clone(&actions.new_talk)),
                        Does::Quit => Some(Rc::clone(&actions.quit)),
                        Does::Close => Some(Rc::clone(&actions.close)),
                        Does::Escape => Some(Rc::clone(&actions.escape)),
                        Does::Edit(_) => None,
                    };
                    if let Some(run) = run {
                        let target = ClosureTarget::new(mtm, move || run());
                        target.wire(&item);
                        targets.push(target);
                    }
                    item
                }
            };
            menu.addItem(&item);
        }
        let holder = menu_item(mtm, title, "", Chord::None, None);
        holder.setSubmenu(Some(&menu));
        menu_bar.addItem(&holder);
    }
    NSApplication::sharedApplication(mtm).setMainMenu(Some(&menu_bar));
    // The old menus are gone from the bar: their targets may go too.
    TARGETS.with(|kept| kept.replace(targets));
}

/// A menu item as AppKit keeps it.
type MadeItem = Retained<NSMenuItem>;

fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    key: &str,
    chord: Chord,
    action: Option<Sel>,
) -> MadeItem {
    let (title, key) = (NSString::from_str(title), NSString::from_str(key));
    // SAFETY: every action given here takes one sender argument, as an
    // action must (or there is none); the item is fresh and initialised once.
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &title, action, &key)
    };
    item.setKeyEquivalentModifierMask(modifiers(chord));
    item
}

#[cfg(test)]
mod tests {
    use super::{Chord, Does, Edit, Entry, layout};
    use crate::i18n::{Lang, Tr, core};

    fn commands(lang: Lang) -> Vec<(&'static str, &'static str, Chord, Does)> {
        let tr = Tr::new(lang, &[&core::STRINGS]);
        layout(&tr)
            .into_iter()
            .flat_map(|(_, entries)| entries)
            .filter_map(|entry| match entry {
                Entry::Command {
                    title,
                    key,
                    chord,
                    does,
                } => Some((title, key, chord, does)),
                Entry::Gap => None,
            })
            .collect()
    }

    fn key_of(does: Does) -> (&'static str, Chord) {
        let found = commands(Lang::En).into_iter().find(|c| c.3 == does);
        found
            .map(|(_, key, chord, _)| (key, chord))
            .expect("an entry")
    }

    #[test]
    fn wibbles_commands_have_their_usual_keys() {
        assert_eq!(key_of(Does::Settings), (",", Chord::Command));
        assert_eq!(key_of(Does::NewTalk), ("n", Chord::Command));
        assert_eq!(key_of(Does::Quit), ("q", Chord::Command));
        assert_eq!(key_of(Does::Close), ("w", Chord::Command));
        assert_eq!(key_of(Does::Escape), ("\u{1b}", Chord::None));
        assert_eq!(key_of(Does::Edit(Edit::Redo)), ("z", Chord::ShiftCommand));
        assert_eq!(key_of(Does::Edit(Edit::Paste)), ("v", Chord::Command));
    }

    #[test]
    fn no_two_entries_share_a_key() {
        let mut taken = Vec::new();
        for (_, key, chord, _) in commands(Lang::En) {
            assert!(!taken.contains(&(key, chord)), "{key:?} {chord:?} twice");
            taken.push((key, chord));
        }
    }

    #[test]
    fn the_menus_speak_the_language() {
        let tr = Tr::new(Lang::Fr, &[&core::STRINGS]);
        let titles: Vec<&str> = layout(&tr).iter().map(|(title, _)| *title).collect();
        assert_eq!(titles, ["Wibble", "Édition", "Fenêtre"]);
        let french = commands(Lang::Fr);
        assert!(
            french
                .iter()
                .any(|c| c.0 == "Réglages…" && c.3 == Does::Settings)
        );
        assert!(
            french
                .iter()
                .any(|c| c.0 == "Nouvelle conversation" && c.3 == Does::NewTalk)
        );
        // Every title is a text of the table, never a key left untranslated.
        assert!(french.iter().all(|c| !c.0.starts_with("core.")));
    }
}
