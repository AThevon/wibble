//! What the menu holds, apart from how it is drawn: items, their groups,
//! and how the keyboard moves among them.

use std::rc::Rc;

use super::glyphs::Glyph;

/// What choosing an item runs; it should only send (an event, a feature's
/// mailbox), as the menu is closing.
pub type Run = Rc<dyn Fn()>;

pub enum Kind {
    Action(Run),
    /// Turns something on or off: a switch shows which, and choosing it
    /// flips it.
    Switch {
        on: bool,
        run: Run,
    },
    /// One of a few choices (a size, a kind, a brain): choosing it keeps
    /// the menu open, the mark moving to it, unless it `closes` it (the
    /// wibble's own looks: its kind, colour and size, seen on it at once);
    /// `chosen` is the one now.
    Choice {
        chosen: bool,
        closes: bool,
        run: Run,
    },
    /// A row of round swatches, the colours of `habitat`'s themes (the
    /// kind of wibble's): choosing one keeps the menu open. `names` are
    /// the themes' names, for VoiceOver. `closes`: choosing one closes the
    /// menu instead.
    Swatches {
        closes: bool,
        habitat: &'static str,
        names: Vec<String>,
        chosen: usize,
        pick: Rc<dyn Fn(usize)>,
    },
    /// Opens a submenu beside it (one level deep).
    Submenu(Vec<Item>),
    /// A quiet line of information, not chosen.
    Note,
    /// The space between two groups (the menu has no lines).
    Gap,
}

pub struct Item {
    pub title: String,
    pub glyph: Option<Glyph>,
    pub kind: Kind,
}

impl Item {
    pub fn action(title: &str, glyph: Option<Glyph>, run: impl Fn() + 'static) -> Item {
        Item {
            title: title.to_string(),
            glyph,
            kind: Kind::Action(Rc::new(run)),
        }
    }

    pub fn switch(title: &str, glyph: Option<Glyph>, on: bool, run: impl Fn() + 'static) -> Item {
        Item {
            title: title.to_string(),
            glyph,
            kind: Kind::Switch {
                on,
                run: Rc::new(run),
            },
        }
    }

    /// A choice that keeps the menu open: `chosen` marks it.
    pub fn choice(
        title: &str,
        glyph: Option<Glyph>,
        chosen: bool,
        run: impl Fn() + 'static,
    ) -> Item {
        Item {
            title: title.to_string(),
            glyph,
            kind: Kind::Choice {
                chosen,
                closes: false,
                run: Rc::new(run),
            },
        }
    }

    /// The colours of `habitat`'s themes as a row of swatches, `chosen`
    /// marked; `title` names the row ("Colour").
    pub fn swatches(
        title: &str,
        habitat: &'static str,
        names: Vec<String>,
        chosen: usize,
        pick: impl Fn(usize) + 'static,
    ) -> Item {
        Item {
            title: title.to_string(),
            glyph: None,
            kind: Kind::Swatches {
                closes: false,
                habitat,
                names,
                chosen,
                pick: Rc::new(pick),
            },
        }
    }

    /// The same choice or swatches, closing the menu once chosen, as an
    /// action does.
    pub fn closing(mut self) -> Item {
        if let Kind::Choice { closes, .. } | Kind::Swatches { closes, .. } = &mut self.kind {
            *closes = true;
        }
        self
    }

    pub fn submenu(title: &str, glyph: Option<Glyph>, items: Vec<Item>) -> Item {
        Item {
            title: title.to_string(),
            glyph,
            kind: Kind::Submenu(tidy(items)),
        }
    }

    pub fn note(title: &str) -> Item {
        Item {
            title: title.to_string(),
            glyph: None,
            kind: Kind::Note,
        }
    }

    pub fn gap() -> Item {
        Item {
            title: String::new(),
            glyph: None,
            kind: Kind::Gap,
        }
    }

    /// Whether the pointer and the keyboard can land on it.
    pub fn selectable(&self) -> bool {
        matches!(
            self.kind,
            Kind::Action(_)
                | Kind::Switch { .. }
                | Kind::Choice { .. }
                | Kind::Swatches { .. }
                | Kind::Submenu(_)
        )
    }

    pub fn submenu_items(&self) -> Option<&[Item]> {
        match &self.kind {
            Kind::Submenu(items) => Some(items),
            _ => None,
        }
    }
}

/// The items with no gap first, last or twice in a row, and no empty
/// submenu.
pub fn tidy(items: Vec<Item>) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::with_capacity(items.len());
    for item in items {
        let empty = item.submenu_items().is_some_and(<[Item]>::is_empty);
        let gap = matches!(item.kind, Kind::Gap);
        let after_gap = out.last().is_none_or(|last| matches!(last.kind, Kind::Gap));
        if empty || (gap && after_gap) {
            continue;
        }
        out.push(item);
    }
    if out
        .last()
        .is_some_and(|last| matches!(last.kind, Kind::Gap))
    {
        out.pop();
    }
    out
}

/// The next selectable item after `from` (or before it, going back),
/// round the end; the first (or last) one from `None`.
pub fn step(items: &[Item], from: Option<usize>, forward: bool) -> Option<usize> {
    let n = items.len();
    if n == 0 {
        return None;
    }
    let start = match (from, forward) {
        (Some(i), true) => i + 1,
        (Some(i), false) => i + n - 1,
        (None, true) => 0,
        (None, false) => n - 1,
    };
    (0..n)
        .map(|k| {
            if forward {
                (start + k) % n
            } else {
                (start + n - k) % n
            }
        })
        .find(|&i| items[i].selectable())
}

/// The first or the last selectable item.
pub fn end(items: &[Item], last: bool) -> Option<usize> {
    step(items, None, !last)
}

/// The selectable item whose title starts with what was typed. The same
/// letter pressed again goes to the next one starting with it; a longer
/// run is looked for from the top.
pub fn typed(items: &[Item], typed: &str, current: Option<usize>) -> Option<usize> {
    let typed = typed.to_lowercase();
    let mut letters = typed.chars();
    let first = letters.next()?;
    let repeated = letters.all(|c| c == first);
    let starts = |i: &usize| {
        let item = &items[*i];
        item.selectable()
            && if repeated {
                item.title.to_lowercase().starts_with(first)
            } else {
                item.title.to_lowercase().starts_with(&typed)
            }
    };
    let n = items.len();
    if repeated {
        let from = current.map_or(0, |i| i + 1);
        (0..n).map(|k| (from + k) % n).find(starts)
    } else {
        (0..n).find(starts)
    }
}

/// What choosing an item does with the menu.
pub enum Choosing {
    /// Its submenu opens.
    Open,
    /// The menu closes, then it runs: an action.
    Close(Run),
    /// It runs, the menu open, the switch flipped at once.
    Flip(Run),
    /// It runs, the menu open: a choice, a swatch; the app sends the
    /// marks again.
    Stay(Run),
    /// Nothing to choose: a note, a gap, no row.
    Nothing,
}

/// What choosing `item` does: only an action closes the menu. For a row
/// of swatches, `under` is the one under the pointer, else (the keyboard,
/// VoiceOver) the next one round is picked.
pub fn choosing(item: Option<&Item>, under: Option<usize>) -> Choosing {
    match item.map(|item| &item.kind) {
        Some(Kind::Submenu(_)) => Choosing::Open,
        Some(Kind::Action(run)) => Choosing::Close(run.clone()),
        Some(Kind::Switch { run, .. }) => Choosing::Flip(run.clone()),
        Some(Kind::Choice { run, closes, .. }) if *closes => Choosing::Close(run.clone()),
        Some(Kind::Choice { run, .. }) => Choosing::Stay(run.clone()),
        Some(Kind::Swatches {
            names,
            chosen,
            pick,
            closes,
            ..
        }) => {
            let at = under.unwrap_or((chosen + 1) % names.len().max(1));
            let pick = pick.clone();
            let run: Run = Rc::new(move || pick(at));
            if *closes {
                Choosing::Close(run)
            } else {
                Choosing::Stay(run)
            }
        }
        Some(Kind::Note | Kind::Gap) | None => Choosing::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Item> {
        tidy(vec![
            Item::gap(),
            Item::action("Serve a bubbleberry", None, || {}),
            Item::action("Roll a marble", None, || {}),
            Item::submenu("Toys", None, vec![]),
            Item::gap(),
            Item::gap(),
            Item::submenu("Play", None, vec![Item::action("Roll", None, || {})]),
            Item::switch("Focus mode", None, true, || {}),
            Item::gap(),
            Item::note("Version 90220bc"),
            Item::action("Réglages…", None, || {}),
            Item::action("Quit Wibble", None, || {}),
            Item::gap(),
        ])
    }

    fn titles(items: &[Item]) -> Vec<&str> {
        items
            .iter()
            .map(|item| match item.kind {
                Kind::Gap => "-",
                _ => item.title.as_str(),
            })
            .collect()
    }

    #[test]
    fn gaps_only_part_groups_and_empty_submenus_go() {
        assert_eq!(
            titles(&sample()),
            [
                "Serve a bubbleberry",
                "Roll a marble",
                "-",
                "Play",
                "Focus mode",
                "-",
                "Version 90220bc",
                "Réglages…",
                "Quit Wibble",
            ]
        );
    }

    #[test]
    fn arrows_skip_gaps_and_notes_and_wrap() {
        let items = sample();
        assert_eq!(step(&items, None, true), Some(0));
        assert_eq!(step(&items, None, false), Some(8));
        assert_eq!(step(&items, Some(1), true), Some(3));
        assert_eq!(step(&items, Some(4), true), Some(7));
        assert_eq!(step(&items, Some(7), false), Some(4));
        assert_eq!(step(&items, Some(8), true), Some(0));
        assert_eq!(step(&items, Some(0), false), Some(8));
        assert_eq!(end(&items, true), Some(8));
        assert_eq!(step(&[], None, true), None);
    }

    #[test]
    fn typing_finds_by_title() {
        let items = sample();
        assert_eq!(typed(&items, "f", None), Some(4));
        assert_eq!(typed(&items, "Q", None), Some(8));
        // "s" then "s" again: no second one, back to the same.
        assert_eq!(typed(&items, "s", None), Some(0));
        assert_eq!(typed(&items, "ss", Some(0)), Some(0));
        // "ro" is searched from the top, wherever the focus is.
        assert_eq!(typed(&items, "ro", Some(4)), Some(1));
        // Notes are not found.
        assert_eq!(typed(&items, "ver", None), None);
        assert_eq!(typed(&items, "", None), None);
    }

    #[test]
    fn the_wibbles_looks_close_the_menu_once_chosen() {
        let kind = Item::choice("Sprig", None, false, || {}).closing();
        assert!(matches!(choosing(Some(&kind), None), Choosing::Close(_)));
        let colour = Item::swatches("Colour", "jelly", vec!["Lagoon".into()], 0, |_| {}).closing();
        assert!(matches!(
            choosing(Some(&colour), Some(0)),
            Choosing::Close(_)
        ));
        // A choice that is not about its looks keeps the menu open.
        let how = Item::choice("Completely", None, false, || {});
        assert!(matches!(choosing(Some(&how), None), Choosing::Stay(_)));
    }

    #[test]
    fn only_an_action_closes_the_menu() {
        use std::cell::RefCell;
        let ran: Rc<RefCell<Vec<String>>> = Rc::default();
        let says = |what: &'static str| {
            let ran = ran.clone();
            move || ran.borrow_mut().push(what.to_string())
        };
        let picked = ran.clone();
        let items = [
            Item::action("Quit Wibble", None, says("quit")),
            Item::switch("Focus mode", None, false, says("focus")),
            Item::choice("Completely", None, false, says("whole")),
            Item::swatches(
                "Colour",
                "jelly",
                vec!["Lagoon".into(), "Coral".into(), "Moss".into()],
                1,
                move |at| picked.borrow_mut().push(format!("theme {at}")),
            ),
            Item::note("How"),
        ];
        let run = |choosing: Choosing| match choosing {
            Choosing::Close(run) => {
                run();
                "closes"
            }
            Choosing::Flip(run) | Choosing::Stay(run) => {
                run();
                "stays"
            }
            Choosing::Open => "opens",
            Choosing::Nothing => "nothing",
        };
        assert_eq!(run(choosing(Some(&items[0]), None)), "closes");
        assert_eq!(run(choosing(Some(&items[1]), None)), "stays");
        assert_eq!(run(choosing(Some(&items[2]), None)), "stays");
        // The swatch under the pointer, else the next one round.
        assert_eq!(run(choosing(Some(&items[3]), Some(0))), "stays");
        assert_eq!(run(choosing(Some(&items[3]), None)), "stays");
        assert_eq!(run(choosing(Some(&items[4]), None)), "nothing");
        assert_eq!(run(choosing(None, None)), "nothing");
        assert_eq!(
            *ran.borrow(),
            ["quit", "focus", "whole", "theme 0", "theme 2"]
        );
    }
}
