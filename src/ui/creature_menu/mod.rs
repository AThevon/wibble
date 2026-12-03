//! The creature's right-click menu, drawn rather than AppKit's
//! (docs/design.md): a level-3 sheet of rows beside the creature, kept on screen, its
//! submenus sliding out from behind it (spring.select). The pointer and
//! the keyboard both drive it: arrows, Return, Esc, Right and Left in and
//! out of a submenu, letters to jump to an item. A click outside or Esc
//! closes it; with Reduce Motion it fades rather than slides. VoiceOver
//! reads it as a menu of menu items.
//!
//! What it holds is built from the Play submenu and the modules' items by
//! `app::menu`; the app's menu bar stays AppKit's own (`ui::main_menu`).

mod glyphs;
mod model;
mod place;
mod sheet;
pub mod view;

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::rc::{Rc, Weak};

use block2::RcBlock;
use objc2::{MainThreadMarker, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
    NSApplication, NSEvent, NSEventMask, NSScreen, NSView, NSWindow, NSWindowOrderingMode,
};
use objc2_foundation::{NSPoint, NSRect};

pub use glyphs::Glyph;
use model::Choosing;
#[cfg(test)]
pub use model::tidy;
pub use model::{Item, Kind};
pub use view::{Input, Key};

use crate::ui::design::palette;
use crate::ui::design::pebble::Variant;
use crate::ui::design::space;
use crate::ui::design::spring::{self, Spring};
use place::Side;
use sheet::Sheet;
use view::{MenuPanel, MenuView};

/// Around the sheets, inside the panel: room for their shadow and for the
/// first steps of their slide.
const MARGIN: f64 = space::S;
/// How far the menu comes from as it opens, towards the creature.
const ARRIVE: f64 = space::S;
/// How far a submenu slides out from behind the menu.
const SLIDE: f64 = space::XL;
/// Letters typed within this many seconds of each other make one search.
const TYPE_PAUSE: f64 = 1.0;
/// A pointer heading for the open submenu, at most this steep, crosses the
/// rows on its way without switching submenus.
const AIM_SLOPE: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    Main,
    Sub,
}

/// Where the menu is while open, in screen points.
#[derive(Clone, Copy, Debug)]
struct Placed {
    visible: NSRect,
    main: NSRect,
    side: Side,
}

struct Submenu {
    parent: usize,
    sheet: Sheet,
    frame: NSRect,
    side: Side,
}

struct Inner {
    /// The menu itself, for what its sheets and monitors call back.
    me: Weak<Inner>,
    mtm: MainThreadMarker,
    panel: Retained<MenuPanel>,
    root: Retained<MenuView>,
    items: RefCell<Vec<Item>>,
    /// What the items were last set from, to leave an equal set alone.
    signature: RefCell<Option<String>>,
    main: RefCell<Option<Sheet>>,
    sub: RefCell<Option<Submenu>>,
    placed: Cell<Option<Placed>>,
    /// The sheet the keyboard is in.
    level: Cell<Level>,
    pressed: Cell<Option<(Level, usize)>>,
    typed: RefCell<String>,
    typed_at: Cell<f64>,
    /// The pointer's last place on screen, to see where it heads.
    pointer: Cell<Option<NSPoint>>,
    /// Where the last click let go, in the panel: which swatch it chose.
    released: Cell<Option<NSPoint>>,
    monitors: RefCell<Vec<Retained<AnyObject>>>,
    shown: Cell<bool>,
    /// The window that had the keyboard before the menu took it (the detail
    /// view), to give it back when the menu is done.
    before: RefCell<Option<objc2::rc::Weak<NSWindow>>>,
    /// Told when the menu closes because another window or app took the keyboard.
    on_resign: Rc<dyn Fn()>,
}

/// The menu; clones are the same menu.
#[derive(Clone)]
pub struct CreatureMenu(Rc<Inner>);

impl CreatureMenu {
    /// `on_resign` runs when the menu closes because another window or app
    /// took the keyboard: the app then checks whether its own windows lost
    /// the focus with it.
    pub fn new(mtm: MainThreadMarker, on_resign: Rc<dyn Fn()>) -> CreatureMenu {
        let panel = MenuPanel::new(mtm);
        let root = MenuView::new(mtm);
        panel.setContentView(Some(&root));
        let inner = Rc::new_cyclic(|me| Inner {
            me: me.clone(),
            mtm,
            panel,
            root,
            items: RefCell::new(Vec::new()),
            signature: RefCell::new(None),
            main: RefCell::new(None),
            sub: RefCell::new(None),
            placed: Cell::new(None),
            level: Cell::new(Level::Main),
            pressed: Cell::new(None),
            typed: RefCell::new(String::new()),
            typed_at: Cell::new(f64::NEG_INFINITY),
            pointer: Cell::new(None),
            released: Cell::new(None),
            monitors: RefCell::new(Vec::new()),
            shown: Cell::new(false),
            before: RefCell::new(None),
            on_resign,
        });
        let weak = Rc::downgrade(&inner);
        inner.root.set_handler(move |input| {
            if let Some(inner) = weak.upgrade() {
                inner.input(input);
            }
        });
        let weak = Rc::downgrade(&inner);
        // Another app took the keyboard: the menu closes, and the app
        // checks again whether its own windows lost the focus with it.
        inner.panel.on_resign(move || {
            if let Some(inner) = weak.upgrade()
                && inner.shown.get()
            {
                inner.close();
                inner.before.take();
                (inner.on_resign)();
            }
        });
        CreatureMenu(inner)
    }

    /// What the menu offers from now on. `signature` says what they were
    /// made from: an equal one leaves the menu as it is (refilling it
    /// under the pointer would lose the row in hand).
    pub fn set_items(&self, items: Vec<Item>, signature: String) {
        let inner = &self.0;
        if inner.signature.borrow().as_deref() == Some(signature.as_str()) {
            return;
        }
        inner.signature.replace(Some(signature));
        inner.items.replace(model::tidy(items));
        inner.rebuild();
    }

    /// Opens the menu beside `creature` (its body on screen), level with
    /// `pointer`, on the screen under the pointer.
    pub fn open(&self, creature: NSRect, pointer: NSPoint) {
        let inner = &self.0;
        inner.close();
        let visible = visible_frame(inner.mtm, pointer);
        if !inner.stage(creature, pointer, visible) {
            return;
        }
        let key = NSApplication::sharedApplication(inner.mtm).keyWindow();
        inner.before.replace(
            key.filter(|key| !std::ptr::eq(&**key, &***inner.panel))
                .map(|key| objc2::rc::Weak::from_retained(&key)),
        );
        inner.shown.set(true);
        inner.panel.orderFrontRegardless();
        inner.panel.makeKeyWindow();
        inner.panel.makeFirstResponder(Some(&inner.root));
        inner.watch_clicks();
        if let Some(main) = inner.main.borrow().as_ref() {
            let from = match inner.placed.get().map(|placed| placed.side) {
                Some(Side::Left) => ARRIVE,
                _ => -ARRIVE,
            };
            slide_in(&main.pebble, from);
        }
    }

    /// Whether it is open: the window it took the keyboard from has not
    /// lost the focus.
    pub fn is_open(&self) -> bool {
        self.0.shown.get()
    }

    /// Hides the menu from screen sharing and screenshots, or shows it there.
    pub fn set_shielded(&self, on: bool) {
        crate::ui::privacy::shield(&self.0.panel, on);
    }

    /// Lays the menu out as `open` would, without showing its panel: for
    /// a snapshot, drawn from [`view`](Self::view). False when it holds
    /// nothing.
    #[allow(dead_code)] // the snapshots'
    pub fn stage(&self, creature: NSRect, pointer: NSPoint, visible: NSRect) -> bool {
        self.0.stage(creature, pointer, visible)
    }

    /// Acts as on `input` from the menu's view (keys, for a snapshot).
    #[allow(dead_code)] // the snapshots'
    pub fn send(&self, input: Input) {
        self.0.input(input);
    }

    /// The view the sheets are in.
    #[allow(dead_code)] // the snapshots'
    pub fn view(&self) -> Retained<NSView> {
        Retained::into_super(self.0.root.clone())
    }
}

/// The visible part of the screen `point` is on.
fn visible_frame(mtm: MainThreadMarker, point: NSPoint) -> NSRect {
    let screens = NSScreen::screens(mtm);
    let on = screens.iter().find(|screen| {
        let frame = screen.frame();
        point.x >= frame.origin.x
            && point.y >= frame.origin.y
            && point.x <= frame.origin.x + frame.size.width
            && point.y <= frame.origin.y + frame.size.height
    });
    on.or_else(|| NSScreen::mainScreen(mtm))
        .map_or(NSRect::ZERO, |screen| screen.visibleFrame())
}

/// Slides `view` in from `dx` points aside, fading in, on spring.select
/// (with Reduce Motion, `spring::animate` fades it instead).
fn slide_in(view: &NSView, dx: f64) {
    let Some(layer) = view.layer() else { return };
    spring::set(&layer, "transform.translation.x", dx);
    spring::set(&layer, "opacity", 0.0);
    spring::animate(&layer, "transform.translation.x", 0.0, Spring::SELECT);
    spring::animate(&layer, "opacity", 1.0, Spring::SELECT);
}

impl Inner {
    fn stage(&self, creature: NSRect, pointer: NSPoint, visible: NSRect) -> bool {
        self.close_sub();
        if let Some(old) = self.main.take() {
            old.pebble.removeFromSuperview();
        }
        if self.items.borrow().is_empty() {
            return false;
        }
        let main = self.build(None);
        let (frame, side) = place::menu(
            main.size(),
            creature,
            pointer,
            sheet::first_row_mid(),
            visible,
        );
        self.root.addSubview(&main.pebble);
        self.main.replace(Some(main));
        self.placed.set(Some(Placed {
            visible,
            main: frame,
            side,
        }));
        self.level.set(Level::Main);
        self.layout();
        true
    }

    /// A sheet of the menu's items, or of the submenu under row `parent`.
    fn build(&self, parent: Option<usize>) -> Sheet {
        let items = self.items.borrow();
        let (shown, variant, level) = match parent {
            None => (&items[..], Variant::A, Level::Main),
            Some(row) => (
                items[row].submenu_items().unwrap_or_default(),
                Variant::B,
                Level::Sub,
            ),
        };
        let palette = palette::for_view(&self.root);
        let weak = self.me.clone();
        let press = Rc::new(move |index| {
            if let Some(inner) = weak.upgrade() {
                inner.choose(level, index, false);
            }
        });
        Sheet::new(self.mtm, shown, variant, &palette, press)
    }

    /// Sizes the panel round the sheets and puts each at its place.
    fn layout(&self) {
        let Some(placed) = self.placed.get() else {
            return;
        };
        let sub = self.sub.borrow();
        let around = match sub.as_ref() {
            Some(sub) => place::union(placed.main, sub.frame),
            None => placed.main,
        };
        let frame = place::outset(around, MARGIN);
        self.panel.setFrame_display(frame, self.shown.get());
        self.root
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), frame.size));
        let local = |rect: NSRect| {
            NSPoint::new(
                rect.origin.x - frame.origin.x,
                rect.origin.y - frame.origin.y,
            )
        };
        if let Some(main) = self.main.borrow().as_ref() {
            main.pebble.setFrameOrigin(local(placed.main));
        }
        if let Some(sub) = sub.as_ref() {
            sub.sheet.pebble.setFrameOrigin(local(sub.frame));
        }
    }

    fn input(&self, input: Input) {
        match input {
            Input::Move(point) => self.hover(point),
            Input::Exit => self.leave(),
            Input::Down(point) => self.down(point),
            Input::Drag(point) => self.drag(point),
            Input::Up(point) => self.up(point),
            Input::Key(key) => self.key(key),
            Input::Restyle => self.restyle(),
        }
    }

    /// The sheet at `point` (the view's coordinates) and the row there.
    fn locate(&self, point: NSPoint) -> Option<(Level, Option<usize>)> {
        let in_sheet = |sheet: &Sheet| {
            let origin = sheet.pebble.frame().origin;
            let local = NSPoint::new(point.x - origin.x, point.y - origin.y);
            sheet.holds(local).then(|| sheet.row_at(local))
        };
        if let Some(row) = self.main.borrow().as_ref().and_then(in_sheet) {
            return Some((Level::Main, row));
        }
        let sub = self.sub.borrow();
        let row = sub.as_ref().and_then(|sub| in_sheet(&sub.sheet))?;
        Some((Level::Sub, row))
    }

    fn on_screen(&self, point: NSPoint) -> NSPoint {
        let origin = self.panel.frame().origin;
        NSPoint::new(point.x + origin.x, point.y + origin.y)
    }

    /// Whether the pointer, from `from` to `to`, heads for the open
    /// submenu (so the rows it crosses on the way leave it open).
    fn aiming(&self, from: Option<NSPoint>, to: NSPoint) -> bool {
        let Some(from) = from else { return false };
        let Some(side) = self.sub.borrow().as_ref().map(|sub| sub.side) else {
            return false;
        };
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let towards = match side {
            Side::Right => dx > 0.0,
            Side::Left => dx < 0.0,
        };
        towards && dy.abs() <= dx.abs() * AIM_SLOPE
    }

    fn hover(&self, point: NSPoint) {
        let screen = self.on_screen(point);
        let before = self.pointer.replace(Some(screen));
        let parent = self.sub.borrow().as_ref().map(|sub| sub.parent);
        match self.locate(point) {
            Some((Level::Main, row)) => {
                if parent.is_some() && row != parent && self.aiming(before, screen) {
                    return;
                }
                let Some(index) = row else { return };
                self.level.set(Level::Main);
                if let Some(main) = self.main.borrow().as_ref() {
                    main.set_hot(Some(index), false, true);
                }
                let opens = self.main_row(index).is_some_and(|row| row.submenu);
                if opens {
                    self.open_sub(index);
                } else {
                    self.close_sub();
                }
            }
            Some((Level::Sub, row)) => {
                self.level.set(Level::Sub);
                if let Some(sub) = self.sub.borrow().as_ref()
                    && (row.is_some() || sub.sheet.hot().is_some())
                {
                    sub.sheet.set_hot(row, false, true);
                }
                if let (Some(main), Some(parent)) = (self.main.borrow().as_ref(), parent) {
                    main.set_hot(Some(parent), false, true);
                }
            }
            None => self.leave(),
        }
    }

    /// The pointer left the sheets: nothing in hand, but an open
    /// submenu's row.
    fn leave(&self) {
        if let Some(sub) = self.sub.borrow().as_ref() {
            sub.sheet.set_hot(None, false, true);
            return;
        }
        if let Some(main) = self.main.borrow().as_ref() {
            main.set_hot(None, false, true);
        }
    }

    fn main_row(&self, index: usize) -> Option<sheet::Row> {
        self.main
            .borrow()
            .as_ref()
            .and_then(|main| main.rows.get(index).copied())
    }

    /// Runs `f` on the sheet at `level`, if it is there.
    fn with_sheet<R>(&self, level: Level, f: impl FnOnce(&Sheet) -> R) -> Option<R> {
        match level {
            Level::Main => self.main.borrow().as_ref().map(f),
            Level::Sub => self.sub.borrow().as_ref().map(|sub| f(&sub.sheet)),
        }
    }

    fn down(&self, point: NSPoint) {
        match self.locate(point) {
            Some((level, Some(index))) => {
                self.pressed.set(Some((level, index)));
                self.with_sheet(level, |sheet| {
                    sheet.set_hot(Some(index), false, true);
                    sheet.press(true);
                });
            }
            Some((_, None)) => {}
            // In the panel's margin, off the sheets.
            None => self.dismiss(),
        }
    }

    fn drag(&self, point: NSPoint) {
        let Some((level, index)) = self.pressed.get() else {
            return;
        };
        let on = self.locate(point) == Some((level, Some(index)));
        self.with_sheet(level, |sheet| sheet.press(on));
    }

    fn up(&self, point: NSPoint) {
        let Some((level, index)) = self.pressed.take() else {
            return;
        };
        self.with_sheet(level, |sheet| sheet.press(false));
        if self.locate(point) == Some((level, Some(index))) {
            self.released.set(Some(point));
            self.choose(level, index, false);
            self.released.set(None);
        }
    }

    /// The items of the sheet at `level`, borrowed for `f`.
    fn with_items<R>(&self, level: Level, f: impl FnOnce(&[Item]) -> R) -> R {
        let items = self.items.borrow();
        match level {
            Level::Main => f(&items),
            Level::Sub => {
                let parent = self.sub.borrow().as_ref().map(|sub| sub.parent);
                let shown = parent
                    .and_then(|parent| items.get(parent))
                    .and_then(Item::submenu_items)
                    .unwrap_or_default();
                f(shown)
            }
        }
    }

    fn key(&self, key: Key) {
        let level = self.level.get();
        let hot = self.with_sheet(level, Sheet::hot).flatten();
        let key = match key {
            // Space types while a search is under way; else it chooses.
            Key::Space(at)
                if !self.typed.borrow().is_empty() && at - self.typed_at.get() < TYPE_PAUSE =>
            {
                Key::Type(" ".to_string(), at)
            }
            Key::Space(_) => Key::Choose,
            other => other,
        };
        if !matches!(key, Key::Type(..)) {
            self.typed.borrow_mut().clear();
        }
        let moved = match key {
            Key::Up | Key::Down => {
                self.with_items(level, |items| model::step(items, hot, key == Key::Down))
            }
            Key::Home | Key::End => {
                self.with_items(level, |items| model::end(items, key == Key::End))
            }
            Key::Type(text, at) => {
                if at - self.typed_at.get() > TYPE_PAUSE {
                    self.typed.borrow_mut().clear();
                }
                self.typed_at.set(at);
                self.typed.borrow_mut().push_str(&text);
                let typed = self.typed.borrow().clone();
                self.with_items(level, |items| model::typed(items, &typed, hot))
            }
            Key::Right => {
                match hot {
                    Some(index)
                        if level == Level::Main
                            && self.main_row(index).is_some_and(|row| row.submenu) =>
                    {
                        self.enter_sub(index);
                    }
                    None => self.focus(
                        level,
                        self.with_items(level, |items| model::end(items, false)),
                    ),
                    _ => {}
                }
                return;
            }
            Key::Left => {
                if level == Level::Sub {
                    let parent = self.sub.borrow().as_ref().map(|sub| sub.parent);
                    self.close_sub();
                    self.focus(Level::Main, parent);
                }
                return;
            }
            Key::Choose => {
                if let Some(index) = hot {
                    self.choose(level, index, true);
                }
                return;
            }
            Key::Close => {
                self.dismiss();
                return;
            }
            Key::Space(_) => return,
        };
        if moved.is_some() {
            if level == Level::Main {
                self.close_sub();
            }
            self.focus(level, moved);
        }
    }

    /// The keyboard's row: on `index` of the sheet at `level`, ringed.
    fn focus(&self, level: Level, index: Option<usize>) {
        self.level.set(level);
        self.with_sheet(level, |sheet| sheet.set_hot(index, true, true));
    }

    /// Opens row `index`'s submenu and takes the keyboard into it.
    fn enter_sub(&self, index: usize) {
        self.open_sub(index);
        let first = self.with_items(Level::Sub, |items| model::end(items, false));
        if let Some(main) = self.main.borrow().as_ref() {
            main.set_hot(Some(index), false, true);
        }
        self.focus(Level::Sub, first);
    }

    /// Chooses row `index` of the sheet at `level`: a submenu opens, an
    /// action runs once the menu is closed; a switch, a choice or a swatch
    /// does its part and the menu stays open, its marks redrawn as the
    /// app tells what changed.
    fn choose(&self, level: Level, index: usize, keyboard: bool) {
        // A click on a row of swatches picks the one under it; the
        // keyboard and VoiceOver the next one round.
        let under = self.released.get().filter(|_| !keyboard).and_then(|point| {
            self.with_sheet(level, |sheet| {
                let origin = sheet.pebble.frame().origin;
                let local = NSPoint::new(point.x - origin.x, point.y - origin.y);
                sheet.swatch_at(index, local)
            })
            .flatten()
        });
        let then = self.with_items(level, |items| model::choosing(items.get(index), under));
        match then {
            Choosing::Open if level == Level::Main => {
                if keyboard {
                    self.enter_sub(index);
                } else {
                    self.open_sub(index);
                }
            }
            Choosing::Close(run) => {
                self.dismiss();
                run();
            }
            Choosing::Flip(run) => {
                self.with_sheet(level, |sheet| sheet.flip(index));
                run();
            }
            Choosing::Stay(run) => run(),
            Choosing::Open | Choosing::Nothing => {}
        }
    }

    /// Opens the submenu of the menu's row `parent`, sliding out from
    /// behind the menu, in place of any other.
    fn open_sub(&self, parent: usize) {
        if self.sub.borrow().as_ref().map(|sub| sub.parent) == Some(parent) {
            return;
        }
        self.close_sub();
        let (Some(placed), Some(row)) = (self.placed.get(), self.main_row(parent)) else {
            return;
        };
        let sheet = self.build(Some(parent));
        let row_on_screen = NSRect::new(
            NSPoint::new(
                placed.main.origin.x + row.frame.origin.x,
                placed.main.origin.y + row.frame.origin.y,
            ),
            row.frame.size,
        );
        let (frame, side) = place::submenu(
            sheet.size(),
            row_on_screen,
            placed.main,
            placed.side,
            sheet::first_row_top(),
            placed.visible,
        );
        // Under the menu, so it comes out from behind it.
        match self.main.borrow().as_ref() {
            Some(main) => self.root.addSubview_positioned_relativeTo(
                &sheet.pebble,
                NSWindowOrderingMode::Below,
                Some(&main.pebble),
            ),
            None => self.root.addSubview(&sheet.pebble),
        }
        let pebble = sheet.pebble.clone();
        self.sub.replace(Some(Submenu {
            parent,
            sheet,
            frame,
            side,
        }));
        self.layout();
        let from = match side {
            Side::Right => -SLIDE,
            Side::Left => SLIDE,
        };
        slide_in(&pebble, from);
    }

    /// Opens the submenu of row `parent` again where it was, without its
    /// slide: the menu redrawn under a choice made in it.
    fn open_sub_still(&self, parent: usize) {
        self.open_sub(parent);
        if let Some(sub) = self.sub.borrow().as_ref()
            && let Some(layer) = sub.sheet.pebble.layer()
        {
            layer.removeAllAnimations();
            spring::set(&layer, "transform.translation.x", 0.0);
            spring::set(&layer, "opacity", 1.0);
        }
    }

    fn close_sub(&self) {
        let Some(sub) = self.sub.take() else { return };
        sub.sheet.pebble.removeFromSuperview();
        self.level.set(Level::Main);
        self.layout();
    }

    /// Closes the menu after a choice, Esc or a click in Wibble, and gives
    /// the keyboard back to the window that had it (the chat stays open,
    /// as under the system menu the menu replaced).
    fn dismiss(&self) {
        self.close();
        let before = self.before.take().and_then(|before| before.load());
        if let Some(window) = before.filter(|window| window.isVisible()) {
            window.makeKeyWindow();
        }
    }

    /// Closes the menu, if open, and forgets its sheets.
    fn close(&self) {
        let was_shown = self.shown.replace(false);
        for monitor in self.monitors.take() {
            // SAFETY: each monitor was added by `watch_clicks` and is removed once.
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
        if was_shown {
            self.panel.orderOut(None);
        }
        if let Some(sub) = self.sub.take() {
            sub.sheet.pebble.removeFromSuperview();
        }
        if let Some(main) = self.main.take() {
            main.pebble.removeFromSuperview();
        }
        self.placed.set(None);
        self.level.set(Level::Main);
        self.pressed.set(None);
        self.typed.borrow_mut().clear();
        self.pointer.set(None);
    }

    /// New items while open: the menu is drawn again where it is, the
    /// keyboard's row kept.
    fn rebuild(&self) {
        let Some(placed) = self.placed.get() else {
            return;
        };
        let hot = self.main.borrow().as_ref().and_then(Sheet::hot);
        // An open submenu stays open on its row, its row in hand kept: a
        // choice made in it (a size, a colour) redraws it in place.
        let open_sub = self
            .sub
            .borrow()
            .as_ref()
            .map(|sub| (sub.parent, sub.sheet.hot()));
        let level = self.level.get();
        self.close_sub();
        if let Some(old) = self.main.take() {
            old.pebble.removeFromSuperview();
        }
        if self.items.borrow().is_empty() {
            self.close();
            return;
        }
        let main = self.build(None);
        let size = main.size();
        let top = placed.main.origin.y + placed.main.size.height;
        // Kept on screen if it grew (a switch's note, a call started).
        let frame = place::inside(
            NSRect::new(NSPoint::new(placed.main.origin.x, top - size.height), size),
            placed.visible,
        );
        self.root.addSubview(&main.pebble);
        let selectable = |index: usize| main.rows.get(index).is_some_and(|row| row.selectable);
        if let Some(index) = hot.filter(|&index| selectable(index)) {
            main.set_hot(Some(index), false, false);
        }
        self.main.replace(Some(main));
        self.placed.set(Some(Placed {
            main: frame,
            ..placed
        }));
        self.layout();
        if let Some((parent, sub_hot)) = open_sub {
            let still = self
                .items
                .borrow()
                .get(parent)
                .is_some_and(|item| item.submenu_items().is_some());
            if still {
                self.open_sub_still(parent);
                if let Some(sub) = self.sub.borrow().as_ref()
                    && let Some(index) =
                        sub_hot.filter(|&i| sub.sheet.rows.get(i).is_some_and(|row| row.selectable))
                {
                    sub.sheet.set_hot(Some(index), false, false);
                }
                self.level.set(level);
            }
        }
    }

    fn restyle(&self) {
        let palette = palette::for_view(&self.root);
        if let Some(main) = self.main.borrow().as_ref() {
            main.restyle(&palette);
        }
        if let Some(sub) = self.sub.borrow().as_ref() {
            sub.sheet.restyle(&palette);
        }
    }

    /// Closes the menu on a click anywhere else: in another of the app's
    /// windows (the creature's, which never takes the keyboard) or in
    /// another app's.
    fn watch_clicks(&self) {
        let mask =
            NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown | NSEventMask::OtherMouseDown;
        let ours = self.panel.windowNumber();
        let weak = self.me.clone();
        let local = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            // SAFETY: AppKit hands the monitor a live event.
            let number = unsafe { event.as_ref() }.windowNumber();
            if number != ours
                && let Some(inner) = weak.upgrade()
            {
                inner.dismiss();
            }
            event.as_ptr()
        });
        let weak = self.me.clone();
        let global = RcBlock::new(move |_event: NonNull<NSEvent>| {
            if let Some(inner) = weak.upgrade() {
                inner.close();
                inner.before.take();
                (inner.on_resign)();
            }
        });
        let mut monitors = self.monitors.borrow_mut();
        // SAFETY: the handler returns the event it was given, unchanged.
        if let Some(monitor) =
            unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &local) }
        {
            monitors.push(monitor);
        }
        if let Some(monitor) = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &global)
        {
            monitors.push(monitor);
        }
    }
}
