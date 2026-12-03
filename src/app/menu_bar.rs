//! The menu bar icon, the app's side: where the user finds the wibble
//! again once it hid, went to another screen or was simply lost under a
//! window. What its menu offers is pure ([`entries`]); choosing an entry
//! only posts a signal that already exists (hide, come back, the pocket's
//! shortcut, Settings, a module's control, quit), so the icon does
//! nothing the creature's own menu cannot.
//!
//! From the top: Show (while it hides) or Hide and Sleep for an hour
//! (while it is out), the pocket, a gap, Settings, "Check for updates…"
//! when the `updates` module offers it, a gap, Quit. While the welcome
//! runs the wibble is not on the desktop yet: one entry brings the
//! welcome back instead.
//!
//! The icon is there while `Setup::menu_bar` is on (the default) and
//! drawn as the silhouette of the kind on the desktop, a template image
//! macOS tints for a light or a dark bar (`ui::status_item`).

use crate::i18n::Tr;
use crate::module::{ControlKey, HideFor, Input, MenuKind, Value};
use crate::ui::design::Icon;
use crate::ui::detail::flow::Place;
use crate::ui::status_item::{Row, StatusItem};

use super::core::Core;
use super::signals::{Post, Signal};

/// The module whose "Check for updates…" the menu repeats.
const UPDATES: &str = "updates";

/// What an entry does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Back from hiding.
    Show,
    /// Out of the way until called.
    Hide,
    /// Out of the way for an hour, then back on its own.
    Sleep,
    /// The pocket out (the pocket's shortcut, from the menu).
    Pocket,
    /// The welcome's window back over everything.
    Welcome,
    Settings,
    /// The `updates` module's check, by its control.
    Updates(ControlKey),
    Quit,
}

impl Does {
    /// The signal it posts.
    pub fn signal(self) -> Signal {
        match self {
            Does::Show => Signal::ComeBack,
            Does::Hide => Signal::Hide(Some(HideFor::UntilCalled)),
            Does::Sleep => Signal::Hide(Some(HideFor::Hour)),
            // The shortcut's own way: the pocket, or the welcome while it
            // runs.
            Does::Pocket | Does::Welcome => Signal::Summon,
            Does::Settings => Signal::OpenDetail(Place::Settings),
            Does::Updates(key) => Signal::Module {
                module: UPDATES,
                input: Input {
                    key,
                    value: Value::Press,
                },
            },
            Does::Quit => Signal::Quit,
        }
    }
}

/// One line of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Do { title: String, does: Does },
    Gap,
}

/// Where the wibble is, for the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whereabouts {
    /// On the desktop.
    Out,
    /// Hiding at an edge.
    Hidden,
    /// Not there yet: the welcome runs, or it is on its way in after it.
    Welcome,
}

/// The menu for a wibble that is `whereabouts`, with the updates' check
/// (its control and its title) when that module offers one.
pub fn entries(
    tr: &Tr,
    whereabouts: Whereabouts,
    updates: Option<(ControlKey, &str)>,
) -> Vec<Entry> {
    let entry = |key: &'static str, does: Does| Entry::Do {
        title: tr.with(key, &[]),
        does,
    };
    let mut entries = match whereabouts {
        Whereabouts::Out => vec![
            entry("core.bar.hide", Does::Hide),
            entry("core.bar.sleep", Does::Sleep),
            entry("core.bar.pocket", Does::Pocket),
        ],
        Whereabouts::Hidden => vec![
            entry("core.bar.show", Does::Show),
            entry("core.bar.pocket", Does::Pocket),
        ],
        Whereabouts::Welcome => vec![entry("core.bar.welcome", Does::Welcome)],
    };
    entries.push(Entry::Gap);
    entries.push(entry("core.menu.settings", Does::Settings));
    if let Some((key, title)) = updates {
        entries.push(Entry::Do {
            title: title.to_string(),
            does: Does::Updates(key),
        });
    }
    entries.push(Entry::Gap);
    entries.push(entry("core.menu.quit", Does::Quit));
    entries
}

/// What the icon shows now: compared each tick, without a word built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shown {
    icon: Icon,
    whereabouts: Whereabouts,
}

/// The core's menu bar icon.
#[derive(Default)]
pub(crate) struct MenuBar {
    item: Option<StatusItem>,
    shown: Option<Shown>,
    /// The words may have changed (a language, a name, a module's menu):
    /// the menu is written again on the next tick.
    stale: bool,
}

/// Whether the icon is in the menu bar: as Settings say (`chosen`), and
/// always while the wibble hides completely (`whole`), the way to call it
/// back.
pub(crate) fn icon_shown(chosen: bool, whole: bool) -> bool {
    chosen || whole
}

impl MenuBar {
    /// The menu's words are to be written again.
    pub(crate) fn restring(&mut self) {
        self.stale = true;
    }
}

impl Core {
    /// Every tick: the icon there or not as the setup says, as the kind
    /// on the desktop, its menu following where the wibble is.
    pub(crate) fn tend_menu_bar(&mut self) {
        // Hidden completely, its icon is the way back: there even if
        // turned off, gone again once it is back.
        if !icon_shown(
            self.setup.menu_bar,
            self.hiding.whole && self.creature.is_hidden(),
        ) {
            if self.menu_bar.item.take().is_some() {
                self.menu_bar.shown = None;
            }
            return;
        }
        let whereabouts = if self.welcome.is_some()
            || self.creature.is_backstage()
            || self.creature.is_arriving()
        {
            Whereabouts::Welcome
        } else if self.creature.is_hidden() {
            Whereabouts::Hidden
        } else {
            Whereabouts::Out
        };
        let shown = Shown {
            icon: Icon::kind(self.kind.id),
            whereabouts,
        };
        if self.menu_bar.item.is_some()
            && self.menu_bar.shown == Some(shown)
            && !self.menu_bar.stale
        {
            return;
        }
        let item = self
            .menu_bar
            .item
            .get_or_insert_with(|| StatusItem::new(self.main_thread));
        item.set_icon(shown.icon);
        item.set_label(self.tr.name());
        let updates = self
            .slots
            .iter()
            .find(|slot| slot.module.id() == UPDATES)
            .and_then(|slot| {
                slot.module
                    .menu(&self.tr)
                    .into_iter()
                    .find(|item| item.kind == MenuKind::Do)
            });
        let updates = updates.as_ref().map(|item| (item.key, item.title.as_str()));
        item.set_rows(rows(entries(&self.tr, whereabouts, updates), &self.post));
        self.menu_bar.shown = Some(shown);
        self.menu_bar.stale = false;
    }
}

/// The entries as the status item's rows, each posting its signal.
fn rows(entries: Vec<Entry>, post: &Post) -> Vec<Row> {
    entries
        .into_iter()
        .map(|entry| match entry {
            Entry::Gap => Row::Gap,
            Entry::Do { title, does } => {
                let post = post.clone();
                Row::Do {
                    title,
                    run: std::rc::Rc::new(move || post.send(does.signal())),
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::signals::Inbox;
    use crate::i18n::Lang;

    fn tr(lang: Lang) -> Tr {
        Tr::new(lang, &[&crate::i18n::core::STRINGS])
    }

    #[test]
    fn hidden_completely_its_icon_is_there_to_call_it_back() {
        assert!(icon_shown(true, false));
        assert!(!icon_shown(false, false), "turned off");
        assert!(icon_shown(false, true), "the way back while nothing shows");
        assert!(icon_shown(true, true));
    }

    fn titles(entries: &[Entry]) -> Vec<&str> {
        entries
            .iter()
            .map(|entry| match entry {
                Entry::Gap => "-",
                Entry::Do { title, .. } => title.as_str(),
            })
            .collect()
    }

    const CHECK: ControlKey = ControlKey::new("check");

    #[test]
    fn out_on_the_desktop_it_offers_to_hide_it_or_send_it_to_sleep() {
        let entries = entries(
            &tr(Lang::En),
            Whereabouts::Out,
            Some((CHECK, "Check for updates…")),
        );
        assert_eq!(
            titles(&entries),
            [
                "Hide Wibble",
                "Sleep for an hour",
                "Open the pocket",
                "-",
                "Settings…",
                "Check for updates…",
                "-",
                "Quit Wibble",
            ]
        );
    }

    #[test]
    fn hidden_it_offers_to_show_it_first() {
        let entries = entries(&tr(Lang::En), Whereabouts::Hidden, None);
        assert_eq!(
            titles(&entries),
            [
                "Show Wibble",
                "Open the pocket",
                "-",
                "Settings…",
                "-",
                "Quit Wibble",
            ],
            "no check without the updater"
        );
        assert_eq!(
            entries[0],
            Entry::Do {
                title: "Show Wibble".to_string(),
                does: Does::Show
            }
        );
    }

    #[test]
    fn during_the_welcome_it_brings_the_welcome_back() {
        let entries = entries(&tr(Lang::En), Whereabouts::Welcome, None);
        assert_eq!(
            titles(&entries),
            ["Back to the welcome", "-", "Settings…", "-", "Quit Wibble"]
        );
    }

    #[test]
    fn it_reads_in_french_with_the_name_given() {
        let mut tr = tr(Lang::Fr);
        tr.set_name("Plume");
        let entries = entries(&tr, Whereabouts::Out, None);
        assert_eq!(
            titles(&entries),
            [
                "Cacher Plume",
                "Dormir une heure",
                "Ouvrir la poche",
                "-",
                "Réglages…",
                "-",
                "Quitter Wibble",
            ]
        );
    }

    fn name(signal: &Signal) -> String {
        match signal {
            Signal::ComeBack => "come back".to_string(),
            Signal::Hide(Some(HideFor::UntilCalled)) => "hide until called".to_string(),
            Signal::Hide(Some(HideFor::Hour)) => "hide an hour".to_string(),
            Signal::Summon => "summon".to_string(),
            Signal::OpenDetail(Place::Settings) => "settings".to_string(),
            Signal::Module { module, input } => {
                format!("{module} {} {:?}", input.key.id, input.value)
            }
            Signal::Quit => "quit".to_string(),
            _ => "other".to_string(),
        }
    }

    #[test]
    fn each_entry_posts_a_signal_the_core_already_knows() {
        for (does, signal) in [
            (Does::Show, "come back"),
            (Does::Hide, "hide until called"),
            (Does::Sleep, "hide an hour"),
            (Does::Pocket, "summon"),
            (Does::Welcome, "summon"),
            (Does::Settings, "settings"),
            (Does::Updates(CHECK), "updates check Press"),
            (Does::Quit, "quit"),
        ] {
            assert_eq!(name(&does.signal()), signal, "{does:?}");
        }
    }

    #[test]
    fn a_row_chosen_posts_its_signal_once() {
        let (inbox, post) = Inbox::new();
        let rows = rows(entries(&tr(Lang::En), Whereabouts::Out, None), &post);
        let Row::Do { title, run } = &rows[1] else {
            panic!("the second row is a gap");
        };
        assert_eq!(title, "Sleep for an hour");
        run();
        let posted: Vec<String> = inbox.take().map(|signal| name(&signal)).collect();
        assert_eq!(posted, ["hide an hour"]);
        assert!(matches!(rows[3], Row::Gap));
    }
}
