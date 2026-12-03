//! What the detail view holds: its places, and the nav of groups and
//! pages that leads to them. Pure.
//!
//! The nav is one column: every group with its icon, top to bottom
//! (`module::Group`), and under the group shown, its pages (Finder's
//! sidebar): a group of one page (Talk, Services) is that page. Talk is
//! the first group while a module holds a conversation; without it,
//! nothing else moves. A page reached by a link rather than the nav (the
//! memories, from Memory) has no line: its parent's is the one selected.

use crate::module::{Group, Page};
use crate::ui::design::Icon;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// The conversation with the brain, while a module holds one.
    Talk,
    /// The settings, on the page shown last (the first at first).
    Settings,
    /// A page of the settings (Wibble › Looks...).
    Page(Page),
    /// The welcome, alone in the view while it runs.
    Welcome,
}

/// The nav entries the window starts with, in order (Talk joins them
/// while a module holds a conversation).
pub fn entries() -> Vec<Place> {
    vec![Place::Settings]
}

/// The nav column shows with the settings (their groups); never over the
/// welcome.
pub fn shows_nav(entries: &[Place]) -> bool {
    entries.contains(&Place::Settings)
}

/// Whether the sheet shows the place's title over its page: not over a
/// page with headings of its own (every page of the settings).
pub fn has_header(place: Place) -> bool {
    match place {
        Place::Talk => true,
        Place::Settings | Place::Page(_) | Place::Welcome => false,
    }
}

/// The key of its title in the core strings.
pub fn title_key(place: Place) -> &'static str {
    match place {
        Place::Talk => "core.detail.talk",
        Place::Settings => "core.detail.settings",
        Place::Page(page) => page.title_key(),
        Place::Welcome => "core.detail.welcome",
    }
}

/// A line of the nav: a group (its icon and name), or a page of the
/// group shown, under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Line {
    Group(Group),
    Page(Page),
}

/// A group as the nav has it: the pages it lists, in order (those
/// reached by a link left out).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavGroup {
    pub group: Group,
    pub pages: Vec<Page>,
}

impl NavGroup {
    /// A group of one page is that page: it has no line of its own.
    fn unfolds(&self) -> bool {
        self.pages.len() > 1
    }
}

/// The page whose line stands for `at`: its own, or its parent's for a
/// page reached by a link.
pub fn listed(at: Page) -> Page {
    at.parent().unwrap_or(at)
}

/// The nav's lines, top to bottom: every group, and under the one
/// showing `at`, its pages when it has several.
pub fn lines(groups: &[NavGroup], at: Page) -> Vec<Line> {
    let open = listed(at).group();
    let mut lines = Vec::new();
    for group in groups {
        lines.push(Line::Group(group.group));
        if group.group == open && group.unfolds() {
            lines.extend(group.pages.iter().map(|&page| Line::Page(page)));
        }
    }
    lines
}

/// The line selected while `at` shows: its page's, its group's for a
/// group of one page.
pub fn selected(groups: &[NavGroup], at: Page) -> Line {
    let page = listed(at);
    let unfolds = groups
        .iter()
        .find(|g| g.group == page.group())
        .is_some_and(NavGroup::unfolds);
    if unfolds {
        Line::Page(page)
    } else {
        Line::Group(page.group())
    }
}

/// The page a line opens: its own, a group's first.
pub fn opens(groups: &[NavGroup], line: Line) -> Option<Page> {
    match line {
        Line::Page(page) => Some(page),
        Line::Group(group) => groups
            .iter()
            .find(|g| g.group == group)
            .and_then(|g| g.pages.first().copied()),
    }
}

/// The page `by` pages from `at` in nav order, across the groups (the
/// arrows in the nav), staying at either end.
pub fn step(groups: &[NavGroup], at: Page, by: isize) -> Page {
    let pages: Vec<Page> = groups
        .iter()
        .flat_map(|g| g.pages.iter().copied())
        .collect();
    let here = listed(at);
    let Some(index) = pages.iter().position(|&page| page == here) else {
        return pages.first().copied().unwrap_or(at);
    };
    let to = index.saturating_add_signed(by).min(pages.len() - 1);
    pages[to]
}

/// The icon of `group`'s line; Wibble's is the silhouette of the kind
/// `creature` on the desktop.
pub fn icon(group: Group, creature: &str) -> Icon {
    match group {
        Group::Wibble => Icon::kind(creature),
        other => other.icon(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, Tr, core};

    fn groups(talk: bool) -> Vec<NavGroup> {
        let mut groups = Vec::new();
        if talk {
            groups.push(NavGroup {
                group: Group::Talk,
                pages: vec![Page::Talk],
            });
        }
        groups.push(NavGroup {
            group: Group::Wibble,
            pages: vec![Page::Looks, Page::Character, Page::Reactions, Page::Hiding],
        });
        groups.push(NavGroup {
            group: Group::Services,
            pages: vec![Page::Services],
        });
        groups.push(NavGroup {
            group: Group::Brain,
            pages: vec![Page::Mind, Page::Memory, Page::Conversations],
        });
        groups
    }

    #[test]
    fn the_nav_shows_with_the_settings_and_never_over_the_welcome() {
        assert_eq!(entries(), vec![Place::Settings]);
        assert!(shows_nav(&entries()));
        assert!(shows_nav(&[Place::Talk, Place::Settings]));
        assert!(!shows_nav(&[Place::Welcome]));
        assert!(!shows_nav(&[]));
        // The settings' pages bring their own headings; Talk has its title.
        assert!(!has_header(Place::Settings));
        assert!(!has_header(Place::Page(Page::Looks)));
        assert!(has_header(Place::Talk));
    }

    #[test]
    fn the_group_shown_unfolds_its_pages_under_it() {
        let groups = groups(true);
        assert_eq!(
            lines(&groups, Page::Character),
            vec![
                Line::Group(Group::Talk),
                Line::Group(Group::Wibble),
                Line::Page(Page::Looks),
                Line::Page(Page::Character),
                Line::Page(Page::Reactions),
                Line::Page(Page::Hiding),
                Line::Group(Group::Services),
                Line::Group(Group::Brain),
            ]
        );
        // A group of one page never unfolds: it is that page.
        assert_eq!(lines(&groups, Page::Services).len(), 4);
        assert_eq!(
            selected(&groups, Page::Services),
            Line::Group(Group::Services)
        );
        assert_eq!(selected(&groups, Page::Talk), Line::Group(Group::Talk));
        assert_eq!(selected(&groups, Page::Hiding), Line::Page(Page::Hiding));
    }

    #[test]
    fn a_page_reached_by_a_link_selects_its_parent() {
        let groups = groups(false);
        assert_eq!(selected(&groups, Page::Memories), Line::Page(Page::Memory));
        assert!(lines(&groups, Page::Memories).contains(&Line::Page(Page::Memory)));
        assert!(!lines(&groups, Page::Memories).contains(&Line::Page(Page::Memories)));
    }

    #[test]
    fn talk_comes_first_and_nothing_else_moves_without_it() {
        let with: Vec<Line> = lines(&groups(true), Page::Looks);
        let without: Vec<Line> = lines(&groups(false), Page::Looks);
        assert_eq!(with[0], Line::Group(Group::Talk));
        assert_eq!(&with[1..], &without[..]);
    }

    #[test]
    fn a_group_opens_on_its_first_page() {
        let groups = groups(true);
        assert_eq!(
            opens(&groups, Line::Group(Group::Wibble)),
            Some(Page::Looks)
        );
        assert_eq!(opens(&groups, Line::Group(Group::Talk)), Some(Page::Talk));
        assert_eq!(opens(&groups, Line::Page(Page::Hiding)), Some(Page::Hiding));
        assert_eq!(opens(&groups, Line::Group(Group::General)), None);
    }

    #[test]
    fn the_arrows_walk_the_pages_across_the_groups_and_stop_at_the_ends() {
        let groups = groups(true);
        assert_eq!(step(&groups, Page::Talk, 1), Page::Looks);
        assert_eq!(step(&groups, Page::Hiding, 1), Page::Services);
        assert_eq!(step(&groups, Page::Services, -1), Page::Hiding);
        assert_eq!(step(&groups, Page::Talk, -1), Page::Talk);
        assert_eq!(step(&groups, Page::Conversations, 1), Page::Conversations);
        // From the memories, as from Memory.
        assert_eq!(step(&groups, Page::Memories, 1), Page::Conversations);
        // A page not in the nav: the first one.
        assert_eq!(step(&groups, Page::About, 1), Page::Talk);
    }

    #[test]
    fn every_place_has_a_title_in_both_languages_and_every_group_an_icon() {
        for lang in [Lang::En, Lang::Fr] {
            let tr = Tr::new(lang, &[&core::STRINGS]);
            let places = [Place::Talk, Place::Settings, Place::Welcome]
                .into_iter()
                .chain(Page::ALL.into_iter().map(Place::Page));
            for place in places {
                let title = tr.get(title_key(place));
                assert!(
                    !title.is_empty() && !title.starts_with("core."),
                    "{place:?}"
                );
            }
        }
        assert_eq!(icon(Group::Wibble, "caillou"), Icon::Caillou);
        assert_eq!(icon(Group::Wibble, "jelly"), Icon::Wibble);
        assert_eq!(icon(Group::Wibble, "someone new"), Icon::Wibble);
        assert_eq!(icon(Group::Privacy, "jelly"), Icon::Shield);
        assert_eq!(icon(Group::Pocket, "jelly"), Icon::Pocket);
        assert_eq!(icon(Group::Services, "jelly"), Icon::Plug);
    }
}
