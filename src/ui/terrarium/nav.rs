//! The nav column (docs/design.md): one column on the sheet's left, every
//! group with its icon, and under the group shown its pages, as Finder's
//! sidebar has them (`detail::flow`). A group of one page (Talk,
//! Services) is that page. The line of the page shown wears the side
//! list's accent tint and its habitat's mark; its group's title is
//! strong, its icon in `accent`. A group opens on its first page; the
//! pages of another group fold away and its own unfold at once, with no
//! slide. The arrows up and down walk the pages in nav order, across the
//! groups; the column scrolls when the case is too short for it.
//!
//! To VoiceOver it is a radio group of its lines, named as the strings
//! say ("Sections").

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSAccessibilityRadioGroupRole, NSView};
use objc2_foundation::{NSPoint, NSRect, NSString};

use crate::module::Page;
use crate::ui::design::habitat;
use crate::ui::design::space;
use crate::ui::design::views::{PageScroll, SideEntry};
use crate::ui::detail::flow::{self, Line, NavGroup};

/// The column's width, its lines' inset from its edges, above the first
/// line and under the last, between two lines, after a group's pages.
pub const WIDTH: f64 = space::NAV_COLUMN;
const INSET: f64 = space::S;
const TOP: f64 = space::M;
const BOTTOM: f64 = space::M;
const GAP: f64 = space::XXS;
const AFTER_PAGES: f64 = space::S;
/// How far a page's title steps in: under its group's title (its icon
/// and the gap after it).
const PAGE_STEP: f64 = space::ICON_M + space::S + space::XXS;

/// A group as the nav shows it: its pages, its name, theirs.
#[derive(Clone, Debug, PartialEq)]
pub struct Titled {
    pub nav: NavGroup,
    pub title: String,
    /// Each of `nav.pages`' title, in order.
    pub pages: Vec<String>,
}

/// What a line chosen runs, with its page.
type OnPick = RefCell<Option<Rc<dyn Fn(Page)>>>;

pub struct Nav(Rc<Inner>);

struct Inner {
    mtm: MainThreadMarker,
    me: Weak<Inner>,
    scroll: PageScroll,
    groups: RefCell<Vec<Titled>>,
    /// The lines shown, the page they were laid out for, and the kind
    /// whose silhouette Wibble's line wears.
    lines: RefCell<Vec<(Line, Retained<SideEntry>)>>,
    built: RefCell<Option<(Vec<Line>, String)>>,
    at: Cell<Option<Page>>,
    waiting: RefCell<HashSet<Page>>,
    /// What VoiceOver adds to a line where something waits.
    waiting_words: RefCell<String>,
    on_pick: OnPick,
    /// The lines last taken off, kept until the next are.
    retired: RefCell<Vec<Retained<SideEntry>>>,
}

impl Nav {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Nav {
        let scroll = PageScroll::new(mtm, frame);
        scroll
            .view
            .setAutoresizingMask(objc2_app_kit::NSAutoresizingMaskOptions::empty());
        scroll.document.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        scroll
            .document
            .setAccessibilityRole(Some(unsafe { NSAccessibilityRadioGroupRole }));
        let inner = Rc::new_cyclic(|me| Inner {
            mtm,
            me: me.clone(),
            scroll,
            groups: RefCell::new(Vec::new()),
            lines: RefCell::new(Vec::new()),
            built: RefCell::new(None),
            at: Cell::new(None),
            waiting: RefCell::new(HashSet::new()),
            waiting_words: RefCell::new(String::new()),
            on_pick: RefCell::new(None),
            retired: RefCell::new(Vec::new()),
        });
        let weak = Rc::downgrade(&inner);
        inner.scroll.set_changed(move || {
            if let Some(inner) = weak.upgrade() {
                inner.layout();
            }
        });
        Nav(inner)
    }

    /// Runs `pick(page)` when a line is chosen (a click, Space, Return)
    /// or an arrow walks to `page`.
    pub fn set_on_pick(&self, pick: Rc<dyn Fn(Page)>) {
        self.0.on_pick.replace(Some(pick));
    }

    /// What VoiceOver adds to a line's name while something waits there
    /// ("new answer").
    pub fn set_waiting_words(&self, words: &str) {
        self.0.waiting_words.replace(words.to_string());
    }

    /// What VoiceOver calls the column.
    pub fn set_label(&self, label: &str) {
        self.0
            .scroll
            .document
            .setAccessibilityLabel(Some(&NSString::from_str(label)));
    }

    /// The groups, in order; the lines are made anew when they changed.
    pub fn set_groups(&self, groups: Vec<Titled>) {
        if *self.0.groups.borrow() == groups {
            return;
        }
        self.0.groups.replace(groups);
        self.0.built.replace(None);
        self.0.show();
    }

    /// The groups as the flow reads them.
    pub fn nav_groups(&self) -> Vec<NavGroup> {
        self.0.nav_groups()
    }

    /// Shows `at` as the page on view: its group unfolded, its line
    /// selected. A line that had the keyboard gives it to the new one.
    pub fn select(&self, at: Page) {
        self.0.at.set(Some(at));
        self.0.show();
    }

    /// A `loop` dot on `page`'s line while something new waits there.
    pub fn set_waiting(&self, page: Page, waiting: bool) {
        {
            let mut set = self.0.waiting.borrow_mut();
            if waiting {
                set.insert(page);
            } else {
                set.remove(&page);
            }
        }
        self.0.show();
    }

    /// Gives the keyboard to the line selected.
    pub fn focus(&self) {
        self.0.focus();
    }

    /// Whether one of its lines has the keyboard.
    pub fn has_focus(&self) -> bool {
        self.0.has_focus()
    }

    pub fn set_frame(&self, frame: NSRect) {
        self.0.scroll.view.setFrame(frame);
        self.0.layout();
    }

    /// The habitat changed: Wibble's line wears the new kind's silhouette.
    pub fn retake(&self) {
        self.0.built.replace(None);
        self.0.show();
    }

    pub fn view(&self) -> &NSView {
        &self.0.scroll.view
    }
}

impl Inner {
    fn nav_groups(&self) -> Vec<NavGroup> {
        self.groups.borrow().iter().map(|g| g.nav.clone()).collect()
    }

    /// The lines for the page on view, made anew when they changed, then
    /// marked and laid out.
    fn show(&self) {
        let groups = self.nav_groups();
        let Some(at) = self.at.get() else {
            return;
        };
        let lines = flow::lines(&groups, at);
        let creature = habitat::current().creature.to_string();
        let fresh = Some((lines.clone(), creature.clone()));
        let focused = self.has_focus();
        if *self.built.borrow() != fresh {
            self.build(&lines, &creature);
            self.built.replace(fresh);
        }
        let selected = flow::selected(&groups, at);
        let open = flow::listed(at).group();
        let waiting = self.waiting.borrow();
        for (line, entry) in self.lines.borrow().iter() {
            entry.set_selected(*line == selected);
            entry.set_open(matches!(line, Line::Group(g) if *g == open));
            let waits = match line {
                Line::Page(page) => waiting.contains(page),
                Line::Group(group) => {
                    let pages = groups.iter().find(|g| g.group == *group);
                    // A group folded away tells what waits in its pages.
                    pages.is_some_and(|g| {
                        g.pages.iter().any(|page| waiting.contains(page))
                            && (g.pages.len() == 1 || *group != open)
                    })
                }
            };
            entry.set_waiting(waits, &self.waiting_words.borrow());
        }
        drop(waiting);
        self.layout();
        if focused {
            self.focus();
        } else {
            // A short column: the line selected scrolled into view.
            let lines = self.lines.borrow();
            if let Some((_, entry)) = lines.iter().find(|(_, entry)| entry.is_selected()) {
                entry.scrollRectToVisible(entry.bounds());
            }
        }
    }

    fn build(&self, lines: &[Line], creature: &str) {
        // The lines before stay alive until the next ones are made: the
        // one clicked may still be handling its click.
        let old: Vec<Retained<SideEntry>> = self
            .lines
            .take()
            .into_iter()
            .map(|(_, line)| line)
            .collect();
        for line in &old {
            line.removeFromSuperview();
        }
        self.retired.replace(old);
        let groups = self.groups.borrow();
        let width = self.line_width();
        let mut made = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            let title = match line {
                Line::Group(group) => groups
                    .iter()
                    .find(|g| g.nav.group == *group)
                    .map(|g| g.title.clone()),
                Line::Page(page) => groups.iter().find_map(|g| {
                    let at = g.nav.pages.iter().position(|p| p == page)?;
                    g.pages.get(at).cloned()
                }),
            }
            .unwrap_or_default();
            let entry = SideEntry::new(self.mtm, &title, None, width);
            entry.set_index(index);
            match line {
                Line::Group(group) => entry.set_icon(Some(flow::icon(*group, creature))),
                Line::Page(_) => entry.set_compact(true, PAGE_STEP),
            }
            let me = self.me.clone();
            let line = *line;
            entry.set_action(move || {
                if let Some(inner) = me.upgrade() {
                    inner.pick_line(line);
                }
            });
            let me = self.me.clone();
            entry.set_arrows(Rc::new(move |by| {
                if let Some(inner) = me.upgrade() {
                    inner.walk(by);
                }
            }));
            self.scroll.document.addSubview(&entry);
            made.push((line, entry));
        }
        self.lines.replace(made);
    }

    fn pick_line(&self, line: Line) {
        if let Some(page) = flow::opens(&self.nav_groups(), line) {
            self.pick(page);
        }
    }

    /// The arrows: the page `by` pages away, its line keeping the keyboard.
    fn walk(&self, by: isize) {
        let Some(at) = self.at.get() else {
            return;
        };
        let to = flow::step(&self.nav_groups(), at, by);
        if to != flow::listed(at) {
            self.pick(to);
        }
    }

    fn pick(&self, page: Page) {
        let pick = self.on_pick.borrow().clone();
        if let Some(pick) = pick {
            pick(page);
        }
    }

    fn focus(&self) {
        let lines = self.lines.borrow();
        let selected = lines.iter().find(|(_, entry)| entry.is_selected());
        if let (Some((_, entry)), Some(window)) = (selected, self.scroll.view.window()) {
            let view: &NSView = entry;
            window.makeFirstResponder(Some(view));
            entry.scrollRectToVisible(entry.bounds());
        }
    }

    fn has_focus(&self) -> bool {
        let Some(window) = self.scroll.view.window() else {
            return false;
        };
        let Some(first) = window.firstResponder() else {
            return false;
        };
        self.lines.borrow().iter().any(|(_, entry)| {
            let view: &NSView = entry;
            std::ptr::eq(
                Retained::as_ptr(&first).cast::<()>(),
                (view as *const NSView).cast::<()>(),
            )
        })
    }

    fn line_width(&self) -> f64 {
        (self.scroll.width() - 2.0 * INSET).max(1.0)
    }

    /// Stacks the lines down the column, a little air after a group's
    /// pages.
    fn layout(&self) {
        let width = self.line_width();
        let mut y = TOP;
        let lines = self.lines.borrow();
        for (i, (line, entry)) in lines.iter().enumerate() {
            let height = entry.fit(width);
            entry.setFrameOrigin(NSPoint::new(INSET, y));
            y += height + GAP;
            let last_page = matches!(line, Line::Page(_))
                && !matches!(lines.get(i + 1), Some((Line::Page(_), _)));
            if last_page {
                y += AFTER_PAGES;
            }
        }
        self.scroll.finish(y - GAP + BOTTOM);
    }
}
