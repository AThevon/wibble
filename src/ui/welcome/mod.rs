//! The welcome: the detail view's first place on a first launch (and
//! whenever Settings runs it again), one step at a time. The egg hatches,
//! the user picks which wibble (its own egg hatching again for another),
//! names it and picks its colour, fills its pocket (chips to start from,
//! a switch per card, the pocket shown above the wibble as it will be)
//! and whether it gets a brain, then meets each permission the pocket's
//! cards need (why, a button that asks macOS now, a link to System
//! Settings, where it stands, live), and learns how it works. Every step
//! can be skipped; nothing blocks.
//!
//! Drawn from a [`Screen`] the core builds (`app::welcome`), sending back
//! an [`Act`]: the page holds no state of its own but the name being
//! typed. On the left (on top in a narrow window) the drawing
//! ([`art::Art`]); on the right the step's title, its words and its
//! controls, scrolling when the window is small; at the bottom Back,
//! Skip and the main button. A new step comes in with a short slide and
//! fade from the side it comes from (a fade only with Reduce Motion), the
//! keyboard on its first control, VoiceOver told its title. `?` shows the
//! keys over the page.

pub mod art;
pub mod hatch;
pub mod screen;

use std::cell::RefCell;
use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityAnnouncementKey,
    NSAccessibilityAnnouncementRequestedNotification, NSAccessibilityPostNotificationWithUserInfo,
    NSAutoresizingMaskOptions, NSEvent, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CABasicAnimation, CAMediaTiming, CAShapeLayer, CATransaction};

use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::Spring;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, IconView, PageScroll, Paragraph, Pebble, PebbleButton, SettingsRow,
    Surface, Toggle, skin,
};
use crate::ui::pocket::help::{HelpView, KeyLine};
use crate::ui::pocket_editor::options::{Opt, OptionList};
use crate::ui::settings_page::text_box::TextBox;
use crate::ui::terrarium::click::ClickView;
use crate::ui::top_down::TopDownView;
use art::{Art, Scene};
pub use screen::{Act, CardRow, Choice, Page, Sample, Screen, Standing, Tip, Words};

/// Around the page, and above the bottom bar.
const SIDE: f64 = 28.0;
const TOP: f64 = 24.0;
const BAR: f64 = space::HEIGHT_M;
const BAR_GAP: f64 = 18.0;
/// The drawing's column at its widest, and the gap after it.
const ART_MOST: f64 = 300.0;
const ART_GAP: f64 = 28.0;
/// The words' column at its widest (about 62 characters of body type).
const COLUMN_MOST: f64 = 460.0;
/// On the pocket's step the drawing takes about half the width, up to
/// this, so the pocket over the wibble is read card by card; its switches
/// take the rest.
const POCKET_ART_MOST: f64 = 460.0;
const POCKET_ART_SHARE: f64 = 0.5;
/// Room kept at the right of the words' column for the overlay scroller,
/// which would otherwise run over the switches at their end.
const SCROLLER_GUTTER: f64 = 14.0;
/// The brain's drawing, in its corner, at its widest.
const BRAIN_ART_MOST: f64 = 220.0;
/// Below this width, the drawing goes over the words.
const TWO_COLUMNS: f64 = 600.0;
/// Between the parts of a step, top down.
const AFTER_PROGRESS: f64 = 18.0;
const AFTER_TITLE: f64 = 10.0;
const AFTER_BODY: f64 = 20.0;
/// The progress dots: a dot, the current one's pill, the gap.
const DOT: f64 = 6.0;
const PILL: f64 = 20.0;
const DOT_GAP: f64 = 6.0;
/// How deep the words' column fades at an edge with more past it.
const EDGE_FADE: f64 = 28.0;
/// Below this height of room, a narrow window keeps the drawing only on the
/// steps that show the jelly itself (hello, colour), and smaller.
const SHORT_ROOM: f64 = 420.0;
/// How far a new step slides in from.
const SLIDE: f64 = 18.0;

/// A tip's icon, what to do and what it does.
type TipViews = (Retained<IconView>, Retained<Paragraph>, Retained<Paragraph>);
/// A card of the pocket's step: its row, its icon, its switch, and over
/// the icon and the words the area a click on which flips the switch too.
type CardViews = (
    Retained<SettingsRow>,
    Retained<IconView>,
    Retained<Toggle>,
    Retained<ClickView>,
);

/// What the page's controls call.
pub struct WelcomeHandlers {
    pub act: Rc<dyn Fn(Act)>,
}

struct Inner {
    mtm: MainThreadMarker,
    root: Retained<TopDownView>,
    art: Art,
    /// Over the drawing: a click skips the hatching.
    art_click: Retained<ClickView>,
    /// The name under the jelly, as typed.
    tag: Retained<Pebble>,
    tag_text: Retained<Paragraph>,
    scroll: PageScroll,
    progress: Retained<TopDownView>,
    dots: RefCell<Vec<Retained<CAShapeLayer>>>,
    title: Retained<Paragraph>,
    body: Retained<Paragraph>,
    field: Retained<TextBox>,
    ideas: RefCell<Vec<Retained<PebbleButton>>>,
    options: RefCell<OptionList>,
    detail: Retained<Paragraph>,
    state: Retained<Pebble>,
    state_dot: Retained<CAShapeLayer>,
    state_text: Retained<Paragraph>,
    allow: Retained<PebbleButton>,
    open: Retained<PebbleButton>,
    tips: RefCell<Vec<TipViews>>,
    /// The pocket's step: "Start from" and its chips, "Cards in the
    /// pocket" and a row per card.
    chips_label: Retained<Paragraph>,
    chips: RefCell<Vec<Retained<PebbleButton>>>,
    rows_label: Retained<Paragraph>,
    cards: RefCell<Vec<CardViews>>,
    skip_all: Retained<PebbleButton>,
    back: Retained<PebbleButton>,
    skip: Retained<PebbleButton>,
    next: Retained<PebbleButton>,
    keys: Retained<PebbleButton>,
    /// Round, at the column's foot while more is below: says so, and goes
    /// there.
    more: Retained<PebbleButton>,
    help: RefCell<Option<HelpView>>,
    /// Under the keys' overlay, over the whole page: everything dims
    /// evenly, and the overlay's paper stands out on it.
    scrim: Retained<ClickView>,
    act: RefCell<Rc<dyn Fn(Act)>>,
    shown: RefCell<Option<Screen>>,
    /// Itself, for the closures the page makes later.
    me: RefCell<std::rc::Weak<Inner>>,
}

/// The page; [`WelcomePage::view`] goes in the detail view.
pub struct WelcomePage(Rc<Inner>);

/// Where the drawing of the last step is on screen: the real wibble
/// stands there, its feet on `feet`, within `area`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageSpot {
    pub feet: NSPoint,
    pub area: NSRect,
}

impl WelcomePage {
    pub fn new(mtm: MainThreadMarker, frame: NSRect, handlers: WelcomeHandlers) -> WelcomePage {
        let root = TopDownView::new(mtm, frame);
        let art = Art::new(mtm);
        root.addSubview(art.view());
        let art_click = ClickView::new(mtm, NSRect::ZERO);
        root.addSubview(&art_click);
        let tag = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(80.0, space::HEIGHT_S)),
            PebbleSize::S,
            Variant::B,
            Token::Paper2,
            Elevation::Raised,
        );
        let tag_text = Paragraph::new(mtm, "", Role::Body.style().weight(600.0), Token::Ink, false);
        tag.addSubview(&tag_text);
        root.addSubview(&tag);
        let scroll = PageScroll::new(mtm, frame);
        scroll
            .view
            .setAutoresizingMask(NSAutoresizingMaskOptions::empty());
        // What runs past the bottom bar fades out, which also says there
        // is more below.
        scroll.set_edge_fade(EDGE_FADE);
        root.addSubview(&scroll.view);
        let doc = &scroll.document;
        let progress = TopDownView::new(mtm, NSRect::ZERO);
        progress.setWantsLayer(true);
        doc.addSubview(&progress);
        let title = Paragraph::new(
            mtm,
            "",
            Role::Display.style().weight(500.0),
            Token::Ink,
            true,
        );
        title.setAccessibilityElement(true);
        doc.addSubview(&title);
        let body = Paragraph::new(mtm, "", Role::Body.style(), Token::Ink2, true);
        doc.addSubview(&body);
        let field = TextBox::one_line(mtm, 260.0, "", "", "");
        field.set_surface(Surface::Paper);
        field.set_max_chars(crate::module::Setup::NAME_MAX);
        doc.addSubview(&field);
        let options = OptionList::new(mtm, "", Surface::Paper);
        doc.addSubview(&options.view);
        let detail = Paragraph::new(mtm, "", Role::Small.style(), Token::Ink2, true);
        doc.addSubview(&detail);
        let state = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(200.0, space::HEIGHT_M)),
            PebbleSize::M,
            Variant::C,
            Token::Paper2,
            Elevation::Flat,
        );
        let state_dot = CAShapeLayer::new();
        if let Some(layer) = state.layer() {
            layer.addSublayer(&state_dot);
        }
        let state_text = Paragraph::new(mtm, "", Role::Body.style(), Token::Ink, true);
        state.addSubview(&state_text);
        doc.addSubview(&state);
        let allow = PebbleButton::new(mtm, ButtonKind::Primary, ButtonContent::default());
        doc.addSubview(&allow);
        let open = PebbleButton::small(mtm, "", Some(Icon::External), "");
        doc.addSubview(&open);
        let skip_all = PebbleButton::small(mtm, "", None, "");
        doc.addSubview(&skip_all);
        let label = || Paragraph::new(mtm, "", Role::Label.style(), Token::Ink2, true);
        let chips_label = label();
        doc.addSubview(&chips_label);
        let rows_label = label();
        doc.addSubview(&rows_label);
        // Back and Skip, the two quiet ways on, at one size.
        let back = PebbleButton::small(mtm, "", None, "");
        root.addSubview(&back);
        let keys = PebbleButton::small(mtm, "?", None, "");
        root.addSubview(&keys);
        let skip = PebbleButton::small(mtm, "", None, "");
        root.addSubview(&skip);
        let next = PebbleButton::new(mtm, ButtonKind::Primary, ButtonContent::default());
        root.addSubview(&next);
        let scrim = ClickView::new(mtm, NSRect::ZERO);
        scrim.setWantsLayer(true);
        scrim.setHidden(true);
        root.addSubview(&scrim);
        let more = PebbleButton::icon_only(mtm, Icon::Down, "");
        more.setHidden(true);
        root.addSubview(&more);
        let inner = Rc::new(Inner {
            mtm,
            root,
            art,
            art_click,
            tag,
            tag_text,
            scroll,
            progress,
            dots: RefCell::new(Vec::new()),
            title,
            body,
            field,
            ideas: RefCell::new(Vec::new()),
            options: RefCell::new(options),
            detail,
            state,
            state_dot,
            state_text,
            allow,
            open,
            tips: RefCell::new(Vec::new()),
            chips_label,
            chips: RefCell::new(Vec::new()),
            rows_label,
            cards: RefCell::new(Vec::new()),
            skip_all,
            back,
            skip,
            next,
            keys,
            more,
            scrim,
            help: RefCell::new(None),
            act: RefCell::new(handlers.act),
            shown: RefCell::new(None),
            me: RefCell::new(std::rc::Weak::new()),
        });
        inner.me.replace(Rc::downgrade(&inner));
        Inner::wire(&inner);
        inner.set_frame(frame);
        WelcomePage(inner)
    }

    pub fn view(&self) -> &NSView {
        &self.0.root
    }

    /// Sends what the user does to `handlers` from now on.
    pub fn set_handlers(&self, handlers: WelcomeHandlers) {
        self.0.act.replace(handlers.act);
    }

    pub fn set_frame(&self, frame: NSRect) {
        self.0.set_frame(frame);
    }

    /// Shows `screen`: built again only where it changed; a new step
    /// slides in.
    pub fn render(&self, screen: &Screen) {
        self.0.render(screen);
    }

    /// A key no view took: `?` shows or hides the keys, Return goes on.
    /// True when used.
    pub fn key(&self, event: &NSEvent) -> bool {
        let keys = event
            .charactersIgnoringModifiers()
            .map(|keys| keys.to_string())
            .unwrap_or_default();
        let typed = event
            .characters()
            .map(|c| c.to_string())
            .unwrap_or_default();
        if typed == "?" {
            self.0.toggle_help();
            return true;
        }
        match keys.as_str() {
            "\r" => {
                self.0.go_on();
                true
            }
            _ => false,
        }
    }

    /// Esc: the keys' overlay goes first. True when it did.
    pub fn escape(&self) -> bool {
        self.0.hide_help()
    }

    /// Puts the keyboard on the step's first control.
    pub fn focus(&self) {
        self.0.focus();
    }

    /// The name being typed now (sent with the main button).
    pub fn typed_name(&self) -> String {
        self.0.field.text()
    }

    /// The hatching held at `t` seconds, for snapshots.
    pub fn hatch_at(&self, t: f64) {
        self.0.art.pose_at(t);
    }

    /// Everything where it ends, nothing moving: for snapshots.
    pub fn settle(&self) {
        self.0.art.settle();
        if let Some(layer) = self.0.scroll.view.layer() {
            layer.removeAllAnimations();
        }
        for dot in self.0.dots.borrow().iter() {
            dot.removeAllAnimations();
        }
    }

    /// Lets the egg hatch again: a welcome run once more, drawn anew.
    pub fn rewind(&self) {
        self.0.shown.replace(None);
        self.0.art.set_live(false);
        self.0.art.rewind();
    }

    /// Where the real wibble may stand on the last step, in screen
    /// points: the drawing's feet and its box. `None` on another step, or
    /// with no drawing (a small screen).
    pub fn stage_on_screen(&self) -> Option<StageSpot> {
        let tips = matches!(
            self.0.shown.borrow().as_ref().map(|s| &s.page),
            Some(Page::Tips { .. })
        );
        let view = self.0.art.view();
        let frame = view.frame();
        if !tips || view.isHidden() || frame.size.width <= 0.0 || frame.size.height <= 0.0 {
            return None;
        }
        let window = view.window()?;
        let (x, y) = self.0.art.feet();
        let feet = view.convertRect_toView(NSRect::new(NSPoint::new(x, y), NSSize::ZERO), None);
        let area = view.convertRect_toView(view.bounds(), None);
        let feet = window.convertRectToScreen(feet).origin;
        let area = window.convertRectToScreen(area);
        Some(StageSpot { feet, area })
    }

    /// The real wibble stands where the drawing is (`live`): the drawing
    /// fades out, its ripples stop; or it comes back.
    pub fn set_live(&self, live: bool) {
        self.0.art.set_live(live);
    }

    /// Shows the keys' overlay: for snapshots.
    pub fn show_keys(&self) {
        self.0.toggle_help();
    }

    /// Shows `name` in the name's box as if typed: for snapshots.
    pub fn type_name(&self, name: &str) {
        self.0.field.type_text(name);
        self.0.name_typed();
    }
}

impl Inner {
    fn send(&self, act: Act) {
        let act_on = Rc::clone(&self.act.borrow());
        act_on(act);
    }

    fn wire(inner: &Rc<Inner>) {
        let send = |act: Act| {
            let weak = Rc::downgrade(inner);
            move || {
                if let Some(inner) = weak.upgrade() {
                    inner.send(act.clone());
                }
            }
        };
        inner.back.set_action(send(Act::Back));
        inner.skip.set_action(send(Act::Skip));
        inner.skip_all.set_action(send(Act::SkipAll));
        inner.allow.set_action(send(Act::Allow));
        inner.open.set_action(send(Act::Open));
        let weak = Rc::downgrade(inner);
        inner.next.set_action(move || {
            if let Some(inner) = weak.upgrade() {
                inner.go_on();
            }
        });
        let weak = Rc::downgrade(inner);
        inner.keys.set_action(move || {
            if let Some(inner) = weak.upgrade() {
                inner.toggle_help();
            }
        });
        let weak = Rc::downgrade(inner);
        inner.art_click.set_action(
            move || {
                if let Some(inner) = weak.upgrade() {
                    inner.art.finish_hatch();
                }
            },
            None,
        );
        let weak = Rc::downgrade(inner);
        inner.field.set_edited(move || {
            if let Some(inner) = weak.upgrade() {
                inner.name_typed();
            }
        });
        let weak = Rc::downgrade(inner);
        inner.field.set_save(move |text| {
            if let Some(inner) = weak.upgrade() {
                // Return on the name's step, the box still has the keyboard:
                // on to the next step. Not when it lets the keyboard go as
                // the next step comes (that step is shown by then).
                let naming = matches!(
                    inner.shown.borrow().as_ref().map(|s| &s.page),
                    Some(Page::Name { .. })
                );
                inner.send(Act::Name(text));
                if naming && inner.field.is_editing() {
                    inner.send(Act::Next);
                }
            }
        });
        let weak = Rc::downgrade(inner);
        inner.options.borrow().set_action(move |index| {
            if let Some(inner) = weak.upgrade() {
                let act = match inner.shown.borrow().as_ref().map(|s| &s.page) {
                    Some(Page::Kind { .. }) => Act::Kind(index),
                    Some(Page::Colour { .. }) => Act::Theme(index),
                    Some(Page::Brain { .. }) => Act::Brain(index),
                    Some(Page::Address { .. }) => Act::Address(index),
                    Some(Page::Login { .. }) => Act::Login(index),
                    _ => return,
                };
                inner.options.borrow().select(Some(index));
                inner.send(act);
            }
        });
        // A click beside the keys' overlay puts it away too.
        let weak = Rc::downgrade(inner);
        inner.scrim.set_action(
            move || {
                if let Some(inner) = weak.upgrade() {
                    inner.hide_help();
                }
            },
            None,
        );
        let weak = Rc::downgrade(inner);
        inner.more.set_action(move || {
            if let Some(inner) = weak.upgrade() {
                // A short step down, what was at the foot still in sight.
                let step = (inner.scroll.visible_height() - 2.0 * EDGE_FADE).max(40.0);
                inner.scroll.scroll_to(inner.scroll.offset() + step);
            }
        });
        let weak = Rc::downgrade(inner);
        inner.scroll.set_scrolled(move || {
            if let Some(inner) = weak.upgrade() {
                inner.place_more();
            }
        });
        let weak = Rc::downgrade(inner);
        inner.scroll.set_changed(move || {
            if let Some(inner) = weak.upgrade() {
                inner.art.restyle();
                inner.paint_dots();
                inner.paint_state();
                inner.layout();
            }
        });
    }

    /// The main button: the name typed goes first on its step; the
    /// hatching is skipped on the first.
    fn go_on(&self) {
        let page = self.shown.borrow().as_ref().map(|s| s.page.clone());
        match page {
            Some(Page::Hello { .. } | Page::Kind { .. }) if !self.art.hatched() => {
                self.art.finish_hatch();
            }
            Some(Page::Name { .. }) => {
                self.send(Act::Name(self.field.text()));
                self.send(Act::Next);
            }
            Some(_) => self.send(Act::Next),
            None => {}
        }
    }

    /// The name under the jelly follows what is typed.
    fn name_typed(&self) {
        self.send(Act::Typing);
        let typed = crate::module::Setup::tidy_name(&self.field.text());
        let shown = if typed.is_empty() {
            self.shown
                .borrow()
                .as_ref()
                .map(|s| match &s.page {
                    Page::Name { hint, .. } => hint.clone(),
                    _ => s.name.clone(),
                })
                .unwrap_or_default()
        } else {
            typed
        };
        if self.tag_text.text() != shown {
            self.tag_text.set_text(&shown);
            self.place_tag();
        }
    }

    fn set_frame(&self, frame: NSRect) {
        self.root.setFrame(frame);
        self.layout();
    }

    fn render(&self, screen: &Screen) {
        if self.shown.borrow().as_ref() == Some(screen) {
            return;
        }
        let old = self.shown.replace(Some(screen.clone()));
        let new_step = old.as_ref().is_none_or(|old| old.id != screen.id);
        let forward = old.as_ref().is_none_or(|old| screen.at >= old.at);
        let theme_changed = old.as_ref().is_none_or(|old| old.theme != screen.theme);
        // Another kind on stage: drawn as itself, its colours with it.
        let kind_changed = old.as_ref().is_some_and(|old| old.kind != screen.kind);
        if theme_changed || kind_changed {
            self.art.paint(screen.theme);
        }
        self.fill(screen, new_step);
        self.layout();
        if new_step {
            self.hide_help();
            self.slide_in(forward && old.is_some());
            self.announce(screen);
            // The egg hatches on the first step, or on the kind's when
            // the welcome starts again there (once: hatched, it stays).
            if matches!(screen.page, Page::Hello { .. } | Page::Kind { .. }) {
                self.art.hatch();
            }
            self.focus();
        }
        // Another kind chosen on its step: its own egg hatches anew, a
        // hatch under way started over (never two at once).
        if kind_changed && matches!(screen.page, Page::Kind { .. }) {
            self.art.replay();
        }
    }

    /// Every view's words and whether it shows, for `screen`.
    fn fill(&self, screen: &Screen, new_step: bool) {
        let words = &screen.words;
        set_button(&self.back, &words.back);
        set_button(&self.skip, &words.skip);
        set_button(&self.next, &words.next);
        self.more.set_spoken(Some(&words.more));
        self.more.setToolTip(Some(&NSString::from_str(&words.more)));
        self.keys.set_spoken(Some(&words.keys_hint));
        self.keys
            .setToolTip(Some(&NSString::from_str(&words.keys_hint)));
        self.back.setHidden(screen.at == 0);
        let last = screen.at + 1 == screen.of;
        // The first step has its own way out, the last nothing to skip.
        self.skip
            .setHidden(last || matches!(screen.page, Page::Hello { .. }));
        self.progress
            .setAccessibilityLabel(Some(&NSString::from_str(&words.progress)));
        self.progress.setAccessibilityElement(true);
        self.build_dots(screen.at, screen.of);
        let page = &screen.page;
        let (title, body) = title_and_body(page);
        self.title.set_text(title);
        self.title
            .setAccessibilityLabel(Some(&NSString::from_str(title)));
        self.body.set_text(body);
        // The step's own controls.
        let is = |shown: bool, view: &NSView| view.setHidden(!shown);
        is(matches!(page, Page::Hello { .. }), &self.skip_all);
        is(matches!(page, Page::Name { .. }), &self.field);
        is(matches!(page, Page::Name { .. }), &self.tag);
        is(
            matches!(
                page,
                Page::Kind { .. }
                    | Page::Address { .. }
                    | Page::Colour { .. }
                    | Page::Brain { .. }
                    | Page::Login { .. }
            ),
            &self.options.borrow().view,
        );
        // A line under the options only when it says something.
        is(
            matches!(
                page,
                Page::Brain { detail, .. }
                    | Page::Login { detail, .. }
                    | Page::Pocket { detail, .. } if !detail.is_empty()
            ),
            &self.detail,
        );
        let pocket = matches!(page, Page::Pocket { .. });
        is(pocket, &self.chips_label);
        is(pocket, &self.rows_label);
        is(matches!(page, Page::Allow { .. }), &self.state);
        is(
            matches!(page, Page::Allow { open: Some(_), .. }),
            &self.open,
        );
        is(
            matches!(page, Page::Allow { allow: Some(_), .. }),
            &self.allow,
        );
        let mut next_kind = ButtonKind::Primary;
        let scene = match page {
            Page::Hello { skip_all, .. } => {
                set_button(&self.skip_all, skip_all);
                Scene::Hatch
            }
            Page::Kind {
                options: choices,
                chosen,
                ..
            } => {
                let opts = choices
                    .iter()
                    .map(|choice| Opt::new(choice.title.clone()).note(choice.note.clone()))
                    .collect();
                let mut options = self.options.borrow_mut();
                options.set_options(opts);
                options.set_label(title);
                options.select(Some(*chosen));
                drop(options);
                // The egg, hatched: the wibble chosen, and its own egg
                // anew for another.
                Scene::Hatch
            }
            Page::Brain {
                options: choices,
                chosen,
                detail,
                ..
            } => {
                let opts = choices
                    .iter()
                    .map(|choice| {
                        Opt::new(choice.title.clone())
                            .note(choice.note.clone())
                            .state(choice.state.clone())
                    })
                    .collect();
                let mut options = self.options.borrow_mut();
                options.set_options(opts);
                options.set_label(title);
                options.select(Some(*chosen));
                drop(options);
                self.detail.set_text(detail);
                Scene::Badge(Icon::Chat, Standing::Waiting)
            }
            Page::Name {
                value,
                hint,
                ideas,
                label,
                ..
            } => {
                self.field.set_placeholder(hint);
                self.field
                    .setAccessibilityLabel(Some(&NSString::from_str(label)));
                if new_step {
                    self.field.set_value(value);
                }
                self.build_ideas(ideas);
                self.name_typed();
                Scene::Jelly
            }
            Page::Address {
                options: choices,
                chosen,
                ..
            } => {
                let opts = choices
                    .iter()
                    .map(|choice| Opt::new(choice.title.clone()).note(choice.note.clone()))
                    .collect();
                let mut options = self.options.borrow_mut();
                options.set_options(opts);
                options.set_label(title);
                options.select(Some(*chosen));
                drop(options);
                Scene::Jelly
            }
            Page::Colour { themes, chosen, .. } => {
                let opts = themes.iter().map(|name| Opt::new(name.clone())).collect();
                let mut options = self.options.borrow_mut();
                options.set_options(opts);
                options.set_label(title);
                options.select(Some(*chosen));
                drop(options);
                self.swatches(true);
                Scene::Jelly
            }
            Page::Pocket {
                chips_label,
                chips,
                chip,
                rows_label,
                rows,
                detail,
                preview,
                columns,
                ..
            } => {
                self.chips_label.set_text(chips_label);
                self.rows_label.set_text(rows_label);
                self.build_chips(chips, *chip);
                self.build_cards(rows);
                self.detail.set_text(detail);
                self.art.set_samples(preview, *columns);
                Scene::Pocket(preview.len())
            }
            Page::Login {
                options: choices,
                chosen,
                detail,
                ..
            } => {
                let opts = choices
                    .iter()
                    .map(|choice| Opt::new(choice.title.clone()).note(choice.note.clone()))
                    .collect();
                let mut options = self.options.borrow_mut();
                options.set_options(opts);
                options.set_label(title);
                options.select(Some(*chosen));
                drop(options);
                self.detail.set_text(detail);
                Scene::Jelly
            }
            Page::Allow {
                icon,
                state,
                state_line,
                allow,
                asking,
                open,
                ..
            } => {
                // While macOS asks, the button waits: pressed again it
                // would ask nothing more.
                self.allow.set_enabled(!*asking);
                self.breathe(*asking);
                self.state_text.set_text(state_line);
                self.state
                    .setAccessibilityLabel(Some(&NSString::from_str(state_line)));
                self.state.setAccessibilityElement(true);
                if let Some(allow) = allow {
                    set_button(&self.allow, allow);
                    next_kind = ButtonKind::Secondary;
                }
                if let Some(open) = open {
                    set_small(&self.open, open);
                }
                self.paint_state_for(*state);
                Scene::Badge(*icon, *state)
            }
            Page::Tips { rows, .. } => {
                self.build_tips(rows);
                Scene::Wave
            }
        };
        self.next.set_kind(next_kind);
        for (_, gesture, does) in self.tips.borrow().iter() {
            gesture.setHidden(!matches!(page, Page::Tips { .. }));
            does.setHidden(!matches!(page, Page::Tips { .. }));
        }
        for (icon, _, _) in self.tips.borrow().iter() {
            icon.setHidden(!matches!(page, Page::Tips { .. }));
        }
        for idea in self.ideas.borrow().iter() {
            idea.setHidden(!matches!(page, Page::Name { .. }));
        }
        for chip in self.chips.borrow().iter() {
            chip.setHidden(!pocket);
        }
        for (row, icon, _, click) in self.cards.borrow().iter() {
            row.setHidden(!pocket);
            icon.setHidden(!pocket);
            click.setHidden(!pocket);
        }
        self.art_click
            .setHidden(!matches!(page, Page::Hello { .. } | Page::Kind { .. }));
        self.art.show(scene, !new_step || scene != Scene::Hatch);
    }

    /// The colours' options each with a dot of its theme's colour, drawn
    /// where the options draw their glyph... as a small layer of its own
    /// at the start of each row.
    /// The colours' dots at the end of their rows, on the colour's step
    /// only (`shown`); on another step the rows are other options, and
    /// their dots go.
    fn swatches(&self, shown: bool) {
        const SIZE: f64 = 16.0;
        let options = self.options.borrow();
        for (index, row) in options.rows().iter().enumerate() {
            row.set_trailing(if shown { SIZE + space::S } else { 0.0 });
            let Some(layer) = row.layer() else {
                continue;
            };
            if !shown {
                // SAFETY: the sublayers are copied out before any is removed.
                let old: Vec<_> = unsafe { layer.sublayers() }
                    .map(|layers| {
                        layers
                            .iter()
                            .filter(|l| l.name().is_some_and(|n| n.to_string() == "wibble-swatch"))
                            .collect()
                    })
                    .unwrap_or_default();
                for dot in old {
                    dot.removeFromSuperlayer();
                }
                continue;
            }
            let palette = palette::for_view(&self.root);
            let body = art::dot(index, palette.mode);
            let name = NSString::from_str("wibble-swatch");
            // SAFETY: the sublayers are read, not mutated while iterated.
            let old = unsafe { layer.sublayers() }.and_then(|layers| {
                layers
                    .iter()
                    .find(|l| l.name().is_some_and(|n| n.to_string() == "wibble-swatch"))
            });
            let dot = old
                .and_then(|l| l.downcast::<CAShapeLayer>().ok())
                .unwrap_or_else(|| {
                    let dot = CAShapeLayer::new();
                    dot.setName(Some(&name));
                    layer.addSublayer(&dot);
                    dot
                });
            let height = row.frame().size.height;
            let size = SIZE;
            let frame = CGRect::new(
                CGPoint::new(
                    row.frame().size.width - space::M - size,
                    (height - size) / 2.0,
                ),
                CGSize::new(size, size),
            );
            // A colour close to the page's (Midnight at night) gets a
            // ring, so its dot still shows.
            let faint = body.contrast(palette.rgb(Token::Paper)) < 1.8;
            skin::quietly(|| {
                dot.setPath(Some(&pebble::path(frame, Radii::uniform(size / 2.0))));
                dot.setFillColor(Some(&body.cg()));
                dot.setStrokeColor(faint.then(|| palette.cg(Token::Ink2)).as_deref());
                dot.setLineWidth(if faint { 1.5 } else { 0.0 });
            });
        }
    }

    fn build_ideas(&self, ideas: &[String]) {
        let mut built = self.ideas.borrow_mut();
        let same = built.len() == ideas.len()
            && built.iter().zip(ideas).all(|(button, idea)| {
                button
                    .accessibilityLabel()
                    .is_some_and(|l| l.to_string() == *idea)
            });
        if same {
            return;
        }
        for button in built.drain(..) {
            button.removeFromSuperview();
        }
        for (index, idea) in ideas.iter().enumerate() {
            let button = PebbleButton::small(self.mtm, idea, None, idea);
            button.set_index(index);
            let field = self.field.clone();
            let weak_field = objc2::rc::Weak::new(&*field);
            let idea_text = idea.clone();
            let me = self.me.borrow().clone();
            button.set_action(move || {
                if let (Some(field), Some(inner)) = (weak_field.load(), me.upgrade()) {
                    field.type_text(&idea_text);
                    inner.name_typed();
                    field.focus();
                }
            });
            self.scroll.document.addSubview(&button);
            built.push(button);
        }
    }

    /// The pocket's chips, the one it is marked.
    fn build_chips(&self, chips: &[String], chosen: Option<usize>) {
        let mut built = self.chips.borrow_mut();
        let same = built.len() == chips.len()
            && built.iter().zip(chips).all(|(button, chip)| {
                button
                    .accessibilityLabel()
                    .is_some_and(|l| l.to_string() == *chip)
            });
        if !same {
            for button in built.drain(..) {
                button.removeFromSuperview();
            }
            for (index, chip) in chips.iter().enumerate() {
                let button = PebbleButton::small(self.mtm, chip, None, chip);
                button.set_index(index);
                let me = self.me.borrow().clone();
                button.set_action(move || {
                    if let Some(inner) = me.upgrade() {
                        inner.send(Act::Chip(index));
                    }
                });
                self.scroll.document.addSubview(&button);
                built.push(button);
            }
        }
        for (index, button) in built.iter().enumerate() {
            let kind = if Some(index) == chosen {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            };
            button.set_kind(kind);
        }
    }

    /// A row per card of the pocket's step, its switch as `rows` say.
    fn build_cards(&self, rows: &[CardRow]) {
        let mut built = self.cards.borrow_mut();
        if built.len() != rows.len() {
            for (row, icon, _, click) in built.drain(..) {
                row.removeFromSuperview();
                icon.removeFromSuperview();
                click.removeFromSuperview();
            }
            for (index, card) in rows.iter().enumerate() {
                let toggle = Toggle::new(self.mtm, &card.title, card.on);
                let me = self.me.borrow().clone();
                toggle.set_action(move |_| {
                    if let Some(inner) = me.upgrade() {
                        inner.send(Act::Card(index));
                    }
                });
                let row = SettingsRow::new(
                    self.mtm,
                    &card.title,
                    card.note.as_deref().unwrap_or(""),
                    Some(&toggle),
                );
                let icon = IconView::new(self.mtm, card.icon, space::ICON_S, Token::Ink2);
                // The whole row flips its switch, not only the switch: a
                // click on its icon or its words goes through it, so the
                // switch moves and VoiceOver still reads one toggle.
                let click = ClickView::new(self.mtm, NSRect::ZERO);
                let flip = toggle.clone();
                click.set_action(move || flip.press(), None);
                click.setAccessibilityElement(false);
                self.scroll.document.addSubview(&row);
                self.scroll.document.addSubview(&icon);
                self.scroll.document.addSubview(&click);
                built.push((row, icon, toggle, click));
            }
        }
        for ((row, _, toggle, _), card) in built.iter().zip(rows) {
            row.set_title(&card.title);
            row.set_explanation(card.note.as_deref().unwrap_or(""));
            if toggle.is_on() != card.on {
                toggle.set_on(card.on);
            }
            toggle.set_enabled(card.enabled);
        }
    }

    fn build_tips(&self, rows: &[Tip]) {
        let mut tips = self.tips.borrow_mut();
        let same = tips.len() == rows.len()
            && tips.iter().zip(rows).all(|((_, gesture, does), row)| {
                gesture.text() == row.gesture && does.text() == row.does
            });
        if same {
            return;
        }
        for (icon, gesture, does) in tips.drain(..) {
            icon.removeFromSuperview();
            gesture.removeFromSuperview();
            does.removeFromSuperview();
        }
        for row in rows {
            let icon = IconView::new(self.mtm, row.icon, space::ICON_M, Token::Accent);
            let gesture = Paragraph::new(
                self.mtm,
                &row.gesture,
                Role::BodyStrong.style(),
                Token::Ink,
                true,
            );
            let does = Paragraph::new(self.mtm, &row.does, Role::Body.style(), Token::Ink2, true);
            let doc = &self.scroll.document;
            doc.addSubview(&icon);
            doc.addSubview(&gesture);
            doc.addSubview(&does);
            tips.push((icon, gesture, does));
        }
    }

    /// The progress: a dot per step, a pill for this one.
    fn build_dots(&self, at: usize, of: usize) {
        let Some(layer) = self.progress.layer() else {
            return;
        };
        let mut dots = self.dots.borrow_mut();
        while dots.len() < of {
            let dot = CAShapeLayer::new();
            layer.addSublayer(&dot);
            dots.push(dot);
        }
        while dots.len() > of {
            if let Some(dot) = dots.pop() {
                dot.removeFromSuperlayer();
            }
        }
        let mut x = 0.0;
        let animate = !motion::reduced();
        for (index, dot) in dots.iter().enumerate() {
            let width = if index == at { PILL } else { DOT };
            let frame = CGRect::new(CGPoint::new(x, 0.0), CGSize::new(width, DOT));
            let path = pebble::path(frame, Radii::uniform(DOT / 2.0));
            if animate && dot.path().is_some() {
                let morph =
                    CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("path")));
                // SAFETY: a path for the path key.
                unsafe {
                    morph.setFromValue(dot.path().as_deref().map(|p| {
                        let p: &AnyObject = p.as_ref();
                        p
                    }));
                }
                morph.setDuration(0.26);
                dot.addAnimation_forKey(&morph, Some(&NSString::from_str("morph")));
            }
            skin::quietly(|| dot.setPath(Some(&path)));
            x += width + DOT_GAP;
        }
        drop(dots);
        self.paint_dots_at(at);
    }

    fn paint_dots(&self) {
        let at = self.shown.borrow().as_ref().map_or(0, |s| s.at);
        self.paint_dots_at(at);
    }

    fn paint_dots_at(&self, at: usize) {
        let palette = palette::for_view(&self.progress);
        skin::quietly(|| {
            for (index, dot) in self.dots.borrow().iter().enumerate() {
                let token = if index <= at {
                    Token::Accent
                } else {
                    Token::Hint
                };
                dot.setFillColor(Some(&palette.cg(token)));
            }
        });
    }

    fn paint_state(&self) {
        let state = match self.shown.borrow().as_ref().map(|s| &s.page) {
            Some(Page::Allow { state, .. }) => *state,
            _ => return,
        };
        self.paint_state_for(state);
    }

    /// The state's dot: allowed in the accent, waiting quiet, refused in
    /// the loop's colour (never alarming).
    fn paint_state_for(&self, state: Standing) {
        let palette = palette::for_view(&self.state);
        let token = match state {
            Standing::Granted => Token::Accent,
            Standing::Waiting => Token::Hint,
            // A calm warm red, clearly not the good news.
            Standing::Refused => Token::Error,
        };
        skin::quietly(|| {
            self.state_dot.setFillColor(Some(&palette.cg(token)));
            // Not asked yet: a ring, so the quiet dot still shows on the pill.
            let ring = state == Standing::Waiting;
            self.state_dot
                .setStrokeColor(ring.then(|| palette.cg(Token::Ink2)).as_deref());
            self.state_dot.setLineWidth(if ring { 1.0 } else { 0.0 });
        });
    }

    /// The state's dot breathing while macOS asks (still under Reduce
    /// Motion).
    fn breathe(&self, on: bool) {
        let key = NSString::from_str("asking");
        if !on || motion::reduced() {
            self.state_dot.removeAnimationForKey(&key);
            return;
        }
        // SAFETY: reads the layer's animation under a key it owns.
        if unsafe { self.state_dot.animationForKey(&key) }.is_some() {
            return;
        }
        let pulse = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
        // SAFETY: numbers, as an opacity animation takes.
        unsafe {
            pulse.setFromValue(Some(&NSNumber::new_f64(1.0)));
            pulse.setToValue(Some(&NSNumber::new_f64(0.35)));
        }
        pulse.setDuration(0.8);
        pulse.setAutoreverses(true);
        pulse.setRepeatCount(f32::INFINITY);
        self.state_dot.addAnimation_forKey(&pulse, Some(&key));
    }

    /// Everything placed for the root's size.
    fn layout(&self) {
        let size = self.root.frame().size;
        let (w, h) = (size.width, size.height);
        let Some(screen) = self.shown.borrow().clone() else {
            return;
        };
        // The bottom bar.
        let bar_y = h - SIDE + 8.0 - BAR;
        let back_w = self.back.fitting_width();
        let back_h = self.back.frame().size.height;
        self.back
            .setFrame(rect(SIDE, bar_y + (BAR - back_h) / 2.0, back_w, back_h));
        let next_w = self.next.fitting_width();
        let next_x = w - SIDE - next_w;
        self.next.setFrame(rect(next_x, bar_y, next_w, BAR));
        let skip_size = self.skip.frame().size;
        let skip_w = self.skip.fitting_width();
        self.skip.setFrame(rect(
            next_x - space::M - skip_w,
            bar_y + (BAR - skip_size.height) / 2.0,
            skip_w,
            skip_size.height,
        ));
        let keys_size = self.keys.frame().size;
        let keys_x = if self.back.isHidden() {
            SIDE
        } else {
            SIDE + back_w + space::M
        };
        self.keys.setFrame(rect(
            keys_x,
            bar_y + (BAR - keys_size.height) / 2.0,
            self.keys.fitting_width(),
            keys_size.height,
        ));
        let room = (bar_y - BAR_GAP - TOP).max(40.0);
        // The drawing beside the words, or over them when narrow.
        let two = w >= TWO_COLUMNS;
        let named = matches!(screen.page, Page::Name { .. });
        let tag_room = if named {
            space::HEIGHT_S + space::S
        } else {
            0.0
        };
        let pocket_step = matches!(screen.page, Page::Pocket { .. });
        // The brain's step reads more than it shows: its drawing keeps a
        // corner, a quarter of the width at the top left, the options the
        // rest.
        let brain_step = matches!(screen.page, Page::Brain { .. });
        let (art, column) = if two && brain_step {
            let art_w = (w * 0.25).min(BRAIN_ART_MOST);
            let art_h = (art_w * art::BOX.1 / art::BOX.0).min(room * 0.5);
            let column_x = SIDE + art_w + ART_GAP;
            let column_w = (w - column_x - SIDE).min(COLUMN_MOST + 100.0);
            (
                rect(SIDE, TOP, art_w, art_h),
                rect(column_x, TOP, column_w, room),
            )
        } else if two {
            let art_w = if pocket_step {
                (w * POCKET_ART_SHARE).min(POCKET_ART_MOST)
            } else {
                (w * 0.38).min(ART_MOST)
            };
            let column_x = SIDE + art_w + ART_GAP;
            let column_w = (w - column_x - SIDE).min(COLUMN_MOST);
            let art_h = (room - tag_room).min(art_w * art::BOX.1 / art::BOX.0);
            let art_y = TOP + (room - art_h - tag_room) / 2.0;
            (
                rect(SIDE, art_y, art_w, art_h),
                rect(column_x, TOP, column_w, room),
            )
        } else {
            // Short of room, the steps with much to read leave the
            // drawing out (the name's field says the name already); those
            // showing the jelly itself keep it, smaller.
            let about_it = matches!(
                screen.page,
                Page::Hello { .. } | Page::Kind { .. } | Page::Colour { .. }
            );
            let short = room < SHORT_ROOM;
            let art_h = if short && !about_it {
                0.0
            } else if short {
                (room * 0.22).clamp(56.0, 88.0)
            } else if pocket_step {
                // The pocket's cards read best a little bigger.
                (room * 0.34).clamp(96.0, 180.0)
            } else {
                (room * 0.26).clamp(64.0, 120.0)
            };
            let tag_room = if art_h > 0.0 { tag_room } else { 0.0 };
            let column_w = (w - 2.0 * SIDE).min(COLUMN_MOST);
            let column_x = (w - column_w) / 2.0;
            let below = if art_h > 0.0 {
                art_h + tag_room + space::M
            } else {
                0.0
            };
            (
                rect((w - art_h * 1.1) / 2.0, TOP, art_h * 1.1, art_h),
                rect(column_x, TOP + below, column_w, (room - below).max(40.0)),
            )
        };
        // No drawing, no name under it.
        self.tag
            .setHidden(!named || art.size.height <= 0.0 || art.size.width <= 0.0);
        self.art.view().setHidden(art.size.height <= 0.0);
        // The art view is y-up inside a top-down root: flip its frame.
        self.art.set_frame(art);
        self.art_click.setFrame(art);
        self.place_tag();
        self.scroll.view.setFrame(column);
        let width = (self.scroll.width().min(column.size.width) - SCROLLER_GUTTER).max(60.0);
        let mut y = 0.0;
        let place = |view: &NSView, y: &mut f64, height: f64, gap: f64| {
            view.setFrame(rect(0.0, *y, width, height));
            *y += height + gap;
        };
        // Progress.
        let dots = self.dots.borrow().len();
        let progress_w = if dots == 0 {
            0.0
        } else {
            PILL + (dots - 1) as f64 * (DOT + DOT_GAP)
        };
        self.progress.setFrame(rect(0.0, y + 2.0, progress_w, DOT));
        y += DOT + AFTER_PROGRESS;
        let title_h = self.title.fit(width);
        self.title.setFrameOrigin(NSPoint::new(0.0, y));
        y += title_h + AFTER_TITLE;
        // A step with no body (its title says it all): no line left for it.
        let body_shown = !title_and_body(&screen.page).1.is_empty();
        self.body.setHidden(!body_shown);
        if body_shown {
            let body_h = self.body.fit(width);
            self.body.setFrameOrigin(NSPoint::new(0.0, y));
            y += body_h + AFTER_BODY;
        } else {
            y += AFTER_BODY - AFTER_TITLE;
        }
        match &screen.page {
            Page::Hello { .. } => {
                let w_skip = self.skip_all.fitting_width();
                let hs = self.skip_all.frame().size.height;
                self.skip_all.setFrame(rect(0.0, y, w_skip, hs));
                y += hs;
            }
            Page::Name { .. } => {
                let field_w = width.min(320.0);
                let field_h = self.field.box_height();
                self.field.setFrame(rect(0.0, y, field_w, field_h));
                y += field_h + space::M;
                let mut x = 0.0;
                for idea in self.ideas.borrow().iter() {
                    let bw = idea.fitting_width();
                    let bh = idea.frame().size.height;
                    if x > 0.0 && x + bw > width {
                        x = 0.0;
                        y += bh + space::S;
                    }
                    idea.setFrame(rect(x, y, bw, bh));
                    x += bw + space::S;
                }
                if let Some(first) = self.ideas.borrow().first() {
                    y += first.frame().size.height;
                }
            }
            Page::Colour { .. } => {
                let height = self.options.borrow().fit(width.min(340.0));
                self.options
                    .borrow()
                    .view
                    .setFrameOrigin(NSPoint::new(0.0, y));
                y += height;
            }
            Page::Kind { .. } | Page::Address { .. } => {
                let height = self.options.borrow().fit(width);
                self.options
                    .borrow()
                    .view
                    .setFrameOrigin(NSPoint::new(0.0, y));
                y += height;
            }
            Page::Pocket { .. } => {
                let label_h = self.chips_label.fit(width);
                self.chips_label.setFrameOrigin(NSPoint::new(0.0, y));
                y += label_h + space::S;
                let mut x = 0.0;
                for chip in self.chips.borrow().iter() {
                    let bw = chip.fitting_width();
                    let bh = chip.frame().size.height;
                    if x > 0.0 && x + bw > width {
                        x = 0.0;
                        y += bh + space::S;
                    }
                    chip.setFrame(rect(x, y, bw, bh));
                    x += bw + space::S;
                }
                if let Some(first) = self.chips.borrow().first() {
                    y += first.frame().size.height;
                }
                y += space::L;
                let label_h = self.rows_label.fit(width);
                self.rows_label.setFrameOrigin(NSPoint::new(0.0, y));
                y += label_h + space::XS;
                let icon_w = space::ICON_S + space::M;
                for (row, icon, toggle, click) in self.cards.borrow().iter() {
                    let row_h = row.fit((width - icon_w).max(80.0));
                    row.setFrameOrigin(NSPoint::new(icon_w, y));
                    // Up to the switch, which takes its own clicks.
                    let switch_w = toggle.frame().size.width + space::S;
                    click.setFrame(rect(0.0, y, (width - switch_w).max(0.0), row_h));
                    let line = Role::Body.style().line_height;
                    icon.setFrame(rect(
                        0.0,
                        y + (line - space::ICON_S) / 2.0 + space::S,
                        space::ICON_S,
                        space::ICON_S,
                    ));
                    y += row_h;
                }
                if !self.detail.isHidden() {
                    y += space::M;
                    let detail_h = self.detail.fit(width);
                    self.detail.setFrameOrigin(NSPoint::new(0.0, y));
                    y += detail_h;
                }
            }
            Page::Brain { .. } | Page::Login { .. } => {
                let height = self.options.borrow().fit(width);
                self.options
                    .borrow()
                    .view
                    .setFrameOrigin(NSPoint::new(0.0, y));
                y += height + space::M;
                let detail_h = self.detail.fit(width);
                self.detail.setFrameOrigin(NSPoint::new(0.0, y));
                y += detail_h;
            }
            Page::Allow { .. } => {
                // Where it stands, on a quiet pebble with its dot.
                let inner = width - 2.0 * space::L - space::M - DOT * 1.5;
                let text_h = self.state_text.fit(inner.max(40.0));
                // While a question is left, room for two lines all along:
                // the buttons under it stay put as the state changes.
                let line = Role::Body.style().line_height;
                let reserved = if self.allow.isHidden() {
                    line
                } else {
                    2.0 * line
                };
                let text_box = text_h.max(reserved);
                let state_h = (text_box + 2.0 * space::M).max(space::HEIGHT_M);
                place(&self.state, &mut y, state_h, space::L);
                self.state_text.setFrameOrigin(NSPoint::new(
                    space::L + DOT * 1.5 + space::M - space::XS,
                    (state_h - text_h) / 2.0,
                ));
                let dot = DOT * 1.5;
                skin::quietly(|| {
                    // The pebble's layer is y-up.
                    let frame = CGRect::new(
                        CGPoint::new(space::L, (state_h - dot) / 2.0),
                        CGSize::new(dot, dot),
                    );
                    self.state_dot
                        .setPath(Some(&pebble::path(frame, Radii::uniform(dot / 2.0))));
                });
                let mut x = 0.0;
                if !self.allow.isHidden() {
                    let aw = self.allow.fitting_width();
                    self.allow.setFrame(rect(0.0, y, aw, BAR));
                    x = aw + space::M;
                }
                if self.open.isHidden() {
                    if x > 0.0 {
                        y += BAR;
                    }
                } else {
                    let ow = self.open.fitting_width();
                    let oh = self.open.frame().size.height;
                    if x > 0.0 && x + ow > width {
                        y += BAR + space::S;
                        x = 0.0;
                    }
                    let line = if x > 0.0 { BAR } else { oh };
                    self.open.setFrame(rect(x, y + (line - oh) / 2.0, ow, oh));
                    y += line;
                }
            }
            Page::Tips { .. } => {
                let icon_w = space::ICON_M + space::M;
                for (icon, gesture, does) in self.tips.borrow().iter() {
                    let words = (width - icon_w).max(60.0);
                    let gh = gesture.fit(words);
                    let dh = does.fit(words);
                    icon.setFrame(rect(
                        0.0,
                        y + (Role::BodyStrong.style().line_height - space::ICON_M) / 2.0,
                        space::ICON_M,
                        space::ICON_M,
                    ));
                    gesture.setFrameOrigin(NSPoint::new(icon_w, y));
                    does.setFrameOrigin(NSPoint::new(icon_w, y + gh));
                    y += gh + dh + space::L;
                }
            }
        }
        // Only the colour's options wear its dots.
        self.swatches(matches!(screen.page, Page::Colour { .. }));
        self.scroll.finish(y + space::S);
        self.place_more();
        if let Some(help) = self.help.borrow().as_ref() {
            let size = help.fit(NSSize::new((w - 2.0 * SIDE).min(420.0), 0.0));
            help.pebble.setFrame(rect(
                (w - size.width) / 2.0,
                (h - size.height) / 2.0,
                size.width,
                size.height,
            ));
        }
    }

    /// The round "more below" in the middle of the bottom bar, under the
    /// words' column, shown only while something is below (and room is
    /// left between the bar's buttons).
    fn place_more(&self) {
        let column = self.scroll.view.frame();
        let size = self.more.frame().size;
        let side = size.width.max(size.height);
        let bar = self.next.frame();
        let frame = rect(
            column.origin.x + (column.size.width - side) / 2.0,
            bar.origin.y + (bar.size.height - side) / 2.0,
            side,
            side,
        );
        self.more.setFrame(frame);
        let left = self.keys.frame();
        let right = if self.skip.isHidden() {
            bar
        } else {
            self.skip.frame()
        };
        let room = left.origin.x + left.size.width + space::M <= frame.origin.x
            && frame.origin.x + side + space::M <= right.origin.x;
        let help = self.help.borrow().is_some();
        self.more
            .setHidden(!self.scroll.more_below() || help || !room);
    }

    /// The name's pebble under the jelly, its text in its middle.
    fn place_tag(&self) {
        let art = self.art.view().frame();
        let text_w = self.tag_text.natural_width().min(220.0);
        let text_h = self.tag_text.fit(text_w);
        let w = text_w + 2.0 * space::M;
        let h = space::HEIGHT_S.max(text_h + space::XS);
        self.tag.setFrame(rect(
            art.origin.x + (art.size.width - w) / 2.0,
            art.origin.y + self.art.ground() + space::L,
            w,
            h,
        ));
        self.tag_text
            .setFrameOrigin(NSPoint::new(space::M, (h - text_h) / 2.0));
    }

    /// The new step comes in from the side it comes from.
    fn slide_in(&self, forward: bool) {
        let Some(layer) = self.scroll.view.layer().or_else(|| {
            self.scroll.view.setWantsLayer(true);
            self.scroll.view.layer()
        }) else {
            return;
        };
        if motion::reduced() {
            crate::ui::design::spring::fade(&layer);
            return;
        }
        let from = if forward { SLIDE } else { -SLIDE };
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        let slide =
            Spring::SETTLE.animation(&NSString::from_str("transform.translation.x"), from, 0.0);
        layer.addAnimation_forKey(&slide, Some(&NSString::from_str("slide")));
        let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
        // SAFETY: NSNumber values for a scalar key path.
        unsafe {
            fade.setFromValue(Some(&NSNumber::new_f64(0.0)));
            fade.setToValue(Some(&NSNumber::new_f64(1.0)));
        }
        fade.setDuration(0.18);
        layer.addAnimation_forKey(&fade, Some(&NSString::from_str("fade")));
        CATransaction::commit();
    }

    /// VoiceOver says the new step's title and where it is.
    fn announce(&self, screen: &Screen) {
        let title = match &screen.page {
            Page::Hello { title, .. }
            | Page::Kind { title, .. }
            | Page::Name { title, .. }
            | Page::Address { title, .. }
            | Page::Colour { title, .. }
            | Page::Pocket { title, .. }
            | Page::Brain { title, .. }
            | Page::Login { title, .. }
            | Page::Allow { title, .. }
            | Page::Tips { title, .. } => title.clone(),
        };
        let words = NSString::from_str(&format!("{title}. {}", screen.words.progress));
        // SAFETY: AppKit's notification and key constants are immutable statics.
        let (note, key) = unsafe {
            (
                NSAccessibilityAnnouncementRequestedNotification,
                NSAccessibilityAnnouncementKey,
            )
        };
        let info: Retained<NSDictionary<NSString, AnyObject>> =
            NSDictionary::from_slices(&[key], &[&*words as &AnyObject]);
        // SAFETY: the element is a live view; the user info holds a string
        // under the announcement key, as AppKit wants.
        unsafe {
            NSAccessibilityPostNotificationWithUserInfo(&self.root, note, Some(&info));
        }
    }

    /// The keyboard on the step's first control.
    fn focus(&self) {
        let Some(window) = self.root.window() else {
            return;
        };
        let page = self.shown.borrow().as_ref().map(|s| s.page.clone());
        match page {
            Some(Page::Name { .. }) => self.field.focus(),
            // Nothing else takes the keyboard by itself (no ring drawn
            // where nobody pointed): Return goes on, Tab reaches the rest.
            Some(_) => {
                window.makeFirstResponder(None);
            }
            None => {}
        }
    }

    fn toggle_help(&self) {
        if self.hide_help() {
            return;
        }
        let Some(screen) = self.shown.borrow().clone() else {
            return;
        };
        let keys: Vec<KeyLine> = screen
            .words
            .keys
            .iter()
            .map(|(cap, does)| KeyLine {
                cap: cap.clone(),
                does: does.clone(),
            })
            .collect();
        let me = self.me.borrow().clone();
        let help = HelpView::new(self.mtm, &screen.words.keys_title, &keys, move || {
            if let Some(inner) = me.upgrade() {
                inner.hide_help();
            }
        });
        help.pebble.setHidden(false);
        // The scrim over everything, the overlay over the scrim.
        let palette = palette::for_view(&self.root);
        let shade = match palette.mode {
            palette::Mode::Light => 0.16,
            palette::Mode::Dark => 0.45,
        };
        if let Some(layer) = self.scrim.layer() {
            layer.setBackgroundColor(Some(
                &crate::ui::design::color::Rgb::hex(0x0B0B1A).cg_alpha(shade),
            ));
        }
        self.scrim.setFrame(self.root.bounds());
        self.scrim.removeFromSuperview();
        self.root.addSubview(&self.scrim);
        self.scrim.setHidden(false);
        self.root.addSubview(&help.pebble);
        // What it covers fades under it.
        self.dim(true);
        self.help.replace(Some(help));
        self.layout();
        if let Some(help) = self.help.borrow().as_ref()
            && let Some(layer) = help.pebble.layer()
        {
            crate::ui::design::spring::fade(&layer);
        }
    }

    /// The page faded under the keys' overlay, or back.
    fn dim(&self, dimmed: bool) {
        let alpha = if dimmed { 0.35 } else { 1.0 };
        self.scroll.view.setAlphaValue(alpha);
        self.art.view().setAlphaValue(alpha);
        self.tag.setAlphaValue(alpha);
    }

    /// Puts the keys away; true when they showed.
    fn hide_help(&self) -> bool {
        match self.help.take() {
            Some(help) => {
                let shown = !help.pebble.isHidden();
                help.pebble.removeFromSuperview();
                self.scrim.setHidden(true);
                self.dim(false);
                shown
            }
            None => false,
        }
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w.max(0.0), h.max(0.0)))
}

/// A button's label, and VoiceOver's words, `label`; its width follows.
fn set_button(button: &PebbleButton, label: &str) {
    button.set_content(ButtonContent {
        label: label.to_string(),
        icon: None,
        count: None,
    });
    button.set_spoken(Some(label));
    let height = button.frame().size.height;
    button.setFrameSize(NSSize::new(button.fitting_width(), height));
}

/// A small button with the External icon after its label.
fn set_small(button: &PebbleButton, label: &str) {
    button.set_content(ButtonContent {
        label: label.to_string(),
        icon: None,
        count: None,
    });
    button.set_trailing_icon(Some(Icon::External));
    button.set_spoken(Some(label));
    let height = button.frame().size.height;
    button.setFrameSize(NSSize::new(button.fitting_width(), height));
}

/// A page's title and the line under it (a permission's why); the line
/// is empty on a step whose title says it all.
fn title_and_body(page: &Page) -> (&str, &str) {
    match page {
        Page::Hello { title, body, .. }
        | Page::Kind { title, body, .. }
        | Page::Name { title, body, .. }
        | Page::Address { title, body, .. }
        | Page::Colour { title, body, .. }
        | Page::Pocket { title, body, .. }
        | Page::Brain { title, body, .. }
        | Page::Login { title, body, .. }
        | Page::Tips { title, body, .. } => (title.as_str(), body.as_str()),
        Page::Allow { title, why, .. } => (title.as_str(), why.as_str()),
    }
}
