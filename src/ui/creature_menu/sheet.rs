//! One sheet of the menu: a level-3 pebble of rows (docs/design.md). A
//! row is an icon and a title, with a chevron when it opens a submenu or a
//! switch when it turns something on; groups are parted by space alone.
//! The row under the pointer or the keyboard sits on a quiet pebble that
//! slides from row to row (spring.select), squashes on a press and wears
//! the focus ring when the keyboard put it there.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityFocusedUIElementChangedNotification,
    NSAccessibilityPostNotification, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::CALayer;

use super::glyphs::Glyph;
use super::model::{Item, Kind};
use super::view::MenuItem;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::typography::Role;
use crate::ui::design::views::skin::{self, Flags, Line, Motion, Skin};
use crate::ui::design::views::{Pebble, Toggle};

/// A row you choose: an M pebble's height.
const ROW: f64 = space::HEIGHT_M;
/// A line of information: an S pebble's.
const NOTE: f64 = space::HEIGHT_S;
/// Between two groups, in place of a line.
const GROUP_GAP: f64 = space::L;
/// From the sheet's edge to its rows.
const PAD: f64 = space::M;
/// From a row's edge to its icon, title or switch.
const INSET: f64 = space::M;
/// Between the icon and the title, and the title and what ends the row.
const GAP: f64 = space::PEBBLE_GAP;
/// Menu icons, 16 pt (docs/design.md).
pub const ICON: f64 = space::L;
/// The narrowest and the widest a sheet gets; a longer title is cut.
const MIN_WIDTH: f64 = 4.0 * space::XXXL;
const MAX_WIDTH: f64 = 7.0 * space::XXXL;

/// A swatch of the colours row: its diameter, and the space between two.
const SWATCH: f64 = 20.0;
const SWATCH_GAP: f64 = space::S;
/// The ring round the swatch worn: its gap to the swatch and its width.
const RING_GAP: f64 = 3.0;
const RING: f64 = 2.0;

/// The quiet pebble under the row in hand: still, it only squashes.
const HIGHLIGHT_MOTION: Motion = Motion {
    lift: 0.0,
    tilt: 0.0,
    squash: true,
};

/// A row's place in the sheet (y-up) and what it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub frame: NSRect,
    pub selectable: bool,
    pub submenu: bool,
}

/// One text line of the sheet and the token it is drawn in.
struct Text {
    line: Line,
    text: String,
    color: Token,
}

pub struct Sheet {
    /// The sheet itself; everything else is in it.
    pub pebble: Retained<Pebble>,
    highlight: Retained<NSView>,
    skin: Skin,
    content: Retained<NSView>,
    pub rows: Vec<Row>,
    texts: RefCell<Vec<Text>>,
    icons: Vec<(Retained<CALayer>, Token)>,
    /// What is painted in a kind's own colour, not the menu's ink: its
    /// layer, the kind (its habitat) and the theme.
    owns: Vec<(Retained<CALayer>, &'static str, usize)>,
    /// The rows of swatches: the row, each swatch's frame in the sheet,
    /// the ring round the one worn.
    swatch_rows: Vec<(usize, Vec<NSRect>, Retained<CALayer>)>,
    switches: Vec<(usize, Retained<Toggle>)>,
    /// Each row's item, none for a gap.
    items: Vec<Option<Retained<MenuItem>>>,
    hot: Cell<Option<usize>>,
    flags: Cell<Flags>,
}

impl Sheet {
    /// A sheet of `items`, its corners `variant`'s; `press` is told the
    /// index of a row VoiceOver pressed.
    pub fn new(
        mtm: MainThreadMarker,
        items: &[Item],
        variant: Variant,
        palette: &Palette,
        press: Rc<dyn Fn(usize)>,
    ) -> Sheet {
        let with_icons = items.iter().any(|item| item.glyph.is_some());
        let lead = INSET + if with_icons { ICON + GAP } else { 0.0 };
        // The titles, measured, then the widest row sets the width.
        let mut texts: Vec<Text> = Vec::new();
        let mut widest: f64 = 0.0;
        for item in items {
            let (role, color) = match item.kind {
                Kind::Note => (Role::Figure, Token::Ink2),
                _ => (Role::Body, Token::Ink),
            };
            let mut line = Line::new(role.style());
            line.set(&item.title, palette, color);
            let trailing = match item.kind {
                Kind::Submenu(_) => GAP + ICON,
                Kind::Switch { .. } => GAP + toggle_size(mtm).width,
                Kind::Choice { .. } => GAP + ICON,
                _ => 0.0,
            };
            match &item.kind {
                Kind::Gap => {}
                Kind::Swatches { names, .. } => {
                    let row = names.len() as f64 * (SWATCH + SWATCH_GAP) - SWATCH_GAP;
                    widest = widest.max(INSET + row + 2.0 * (RING_GAP + RING) + INSET);
                }
                _ => widest = widest.max(lead + line.size.width + trailing + INSET),
            }
            texts.push(Text {
                line,
                text: item.title.clone(),
                color,
            });
        }
        let width = (widest + 2.0 * PAD).clamp(MIN_WIDTH, MAX_WIDTH).ceil();
        let height = 2.0 * PAD + items.iter().map(row_height).sum::<f64>();
        let size = NSSize::new(width, height);

        let pebble = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), size),
            PebbleSize::L,
            variant,
            Token::Paper,
            Elevation::Floating,
        );
        let highlight = NSView::initWithFrame(
            NSView::alloc(mtm),
            NSRect::new(NSPoint::new(PAD, 0.0), NSSize::new(width - 2.0 * PAD, ROW)),
        );
        let skin = Skin::new(&highlight);
        highlight.setHidden(true);
        pebble.addSubview(&highlight);
        let content = NSView::initWithFrame(
            NSView::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), size),
        );
        content.setWantsLayer(true);
        pebble.addSubview(&content);
        let host = content.layer().expect("a view that wants a layer has one");

        // Top to bottom, in the sheet's y-up coordinates.
        let mut rows = Vec::with_capacity(items.len());
        let mut icons_made = Vec::new();
        let mut owns = Vec::new();
        let mut swatch_rows = Vec::new();
        let mut switches = Vec::new();
        let mut accessible = Vec::new();
        let mut top = height - PAD;
        let right = width - PAD - INSET;
        for (index, (item, text)) in items.iter().zip(texts.iter_mut()).enumerate() {
            let h = row_height(item);
            let frame = NSRect::new(
                NSPoint::new(PAD, top - h),
                NSSize::new(width - 2.0 * PAD, h),
            );
            let mid = top - h / 2.0;
            top -= h;
            rows.push(Row {
                frame,
                selectable: item.selectable(),
                submenu: item.submenu_items().is_some(),
            });
            if matches!(item.kind, Kind::Gap) {
                accessible.push(None);
                continue;
            }
            let x = PAD + INSET;
            if let Kind::Swatches {
                habitat,
                names,
                chosen,
                ..
            } = &item.kind
            {
                // The colours of the kind's themes, the one worn ringed.
                let mut frames = Vec::with_capacity(names.len());
                let mut left = x + RING_GAP + RING;
                for theme in 0..names.len() {
                    let dot = Glyph::KindDot(habitat)
                        .layer(SWATCH, swatch_color(habitat, theme, palette));
                    let frame = NSRect::new(
                        NSPoint::new(left, (mid - SWATCH / 2.0).round()),
                        NSSize::new(SWATCH, SWATCH),
                    );
                    dot.setFrame(square(left, mid, SWATCH));
                    host.addSublayer(&dot);
                    owns.push((dot, *habitat, theme));
                    frames.push(frame);
                    left += SWATCH + SWATCH_GAP;
                }
                let ring = CALayer::new();
                ring.setBorderWidth(RING);
                ring.setBorderColor(Some(&palette.rgb(Token::Ink).cg()));
                let outer = SWATCH + 2.0 * RING_GAP + 2.0 * RING;
                ring.setCornerRadius(outer / 2.0);
                if let Some(at) = frames.get(*chosen) {
                    ring.setFrame(CGRect::new(
                        CGPoint::new(at.origin.x - RING_GAP - RING, at.origin.y - RING_GAP - RING),
                        CGSize::new(outer, outer),
                    ));
                } else {
                    ring.setHidden(true);
                }
                host.addSublayer(&ring);
                let label = format!(
                    "{}: {}",
                    item.title,
                    names.get(*chosen).map_or("", String::as_str)
                );
                let pressed = {
                    let press = press.clone();
                    Rc::new(move || press(index)) as Rc<dyn Fn()>
                };
                let element = MenuItem::new(mtm, frame, &label, Some(pressed));
                element.setAccessibilityHelp(Some(&NSString::from_str(&names.join(", "))));
                pebble.addSubview(&element);
                accessible.push(Some(element));
                swatch_rows.push((index, frames, ring));
                continue;
            }
            if let Some(glyph) = item.glyph {
                match glyph {
                    Glyph::KindDot(kind) => {
                        let dot = glyph.layer(ICON, swatch_color(kind, 0, palette));
                        dot.setFrame(square(x, mid, ICON));
                        host.addSublayer(&dot);
                        owns.push((dot, kind, 0));
                    }
                    _ => {
                        let icon = glyph.layer(ICON, palette.rgb(Token::Ink));
                        icon.setFrame(square(x, mid, ICON));
                        host.addSublayer(&icon);
                        icons_made.push((icon, Token::Ink));
                    }
                }
            }
            let mut end = right;
            match &item.kind {
                Kind::Submenu(_) => {
                    let chevron = Icon::Chevron.layer(ICON, palette.rgb(Token::Ink2));
                    chevron.setFrame(square(end - ICON, mid, ICON));
                    host.addSublayer(&chevron);
                    icons_made.push((chevron, Token::Ink2));
                    end -= ICON + GAP;
                }
                Kind::Choice { chosen: true, .. }
                    if !matches!(item.glyph, Some(Glyph::Radio(_))) =>
                {
                    // The one chosen, marked at the row's end.
                    let check = Icon::Check.layer(ICON, palette.rgb(Token::Ink));
                    check.setFrame(square(end - ICON, mid, ICON));
                    host.addSublayer(&check);
                    icons_made.push((check, Token::Ink));
                    end -= ICON + GAP;
                }
                Kind::Choice { .. } => end -= ICON + GAP,
                Kind::Switch { on, .. } => {
                    let toggle = Toggle::new(mtm, &item.title, *on);
                    // The menu item speaks for it.
                    toggle.setAccessibilityElement(false);
                    let size = toggle.frame().size;
                    toggle.setFrameOrigin(NSPoint::new(
                        end - size.width,
                        (mid - size.height / 2.0).round(),
                    ));
                    pebble.addSubview(&toggle);
                    switches.push((index, toggle));
                    end -= size.width + GAP;
                }
                _ => {}
            }
            text.line.limit(end - (PAD + lead));
            text.line.place(PAD + lead, mid);
            host.addSublayer(&text.line.layer);

            let pressed = item.selectable().then(|| {
                let press = press.clone();
                Rc::new(move || press(index)) as Rc<dyn Fn()>
            });
            let element = MenuItem::new(mtm, frame, &item.title, pressed);
            match &item.kind {
                Kind::Switch { on, .. } => {
                    let state = if *on { "on" } else { "off" };
                    let value = NSString::from_str(state);
                    // SAFETY: a string is a valid accessibility value.
                    unsafe { element.setAccessibilityValue(Some(&value)) };
                }
                Kind::Submenu(_) => {
                    element.setAccessibilityHelp(Some(&NSString::from_str("Opens a submenu")));
                }
                Kind::Choice { chosen, .. } => {
                    element.setAccessibilitySelected(*chosen);
                    let value = NSString::from_str(if *chosen { "chosen" } else { "" });
                    // SAFETY: a string is a valid accessibility value.
                    unsafe { element.setAccessibilityValue(Some(&value)) };
                }
                _ => {}
            }
            pebble.addSubview(&element);
            accessible.push(Some(element));
        }

        let sheet = Sheet {
            pebble,
            highlight,
            skin,
            content,
            rows,
            texts: RefCell::new(texts),
            icons: icons_made,
            owns,
            swatch_rows,
            switches,
            items: accessible,
            hot: Cell::new(None),
            flags: Cell::new(Flags::default()),
        };
        sheet.restyle(palette);
        sheet
    }

    pub fn size(&self) -> NSSize {
        self.pebble.frame().size
    }

    /// The selectable row at `point`, in the sheet's coordinates.
    pub fn row_at(&self, point: NSPoint) -> Option<usize> {
        self.rows.iter().position(|row| {
            row.selectable
                && point.x >= row.frame.origin.x
                && point.x < row.frame.origin.x + row.frame.size.width
                && point.y >= row.frame.origin.y
                && point.y < row.frame.origin.y + row.frame.size.height
        })
    }

    /// Whether `point`, in the sheet's coordinates, is on it.
    pub fn holds(&self, point: NSPoint) -> bool {
        let size = self.size();
        point.x >= 0.0 && point.y >= 0.0 && point.x < size.width && point.y < size.height
    }

    pub fn hot(&self) -> Option<usize> {
        self.hot.get()
    }

    /// Puts the quiet pebble under row `index` (or takes it away), sliding
    /// there from the row it was under when `animated`; `ring` shows the
    /// focus ring, for the keyboard.
    pub fn set_hot(&self, index: Option<usize>, ring: bool, animated: bool) {
        let previous = self.hot.replace(index);
        let Some(index) = index else {
            self.highlight.setHidden(true);
            self.set_flags(Flags::default(), false);
            self.select_item(None);
            return;
        };
        let to = self.rows[index].frame;
        let from = self.highlight.frame();
        let shown = !self.highlight.isHidden();
        if previous != Some(index) || !shown {
            self.highlight.setFrame(to);
            self.shape(index);
            self.highlight.setHidden(false);
            if let Some(layer) = self.highlight.layer() {
                if animated && shown && previous.is_some() {
                    spring::set(
                        &layer,
                        "transform.translation.y",
                        from.origin.y - to.origin.y,
                    );
                    spring::animate(&layer, "transform.translation.y", 0.0, Spring::SELECT);
                } else {
                    spring::set(&layer, "transform.translation.y", 0.0);
                }
            }
            self.select_item(Some(index));
        }
        let flags = Flags {
            focused: ring,
            pressed: false,
            ..Flags::default()
        };
        self.set_flags(flags, animated);
    }

    /// Squashes the quiet pebble while the row is pressed.
    pub fn press(&self, pressed: bool) {
        let flags = Flags {
            pressed,
            ..self.flags.get()
        };
        self.set_flags(flags, true);
    }

    /// Slides row `index`'s switch over, as choosing it flips it.
    pub fn flip(&self, index: usize) {
        if let Some((_, toggle)) = self.switches.iter().find(|(i, _)| *i == index) {
            let on = !toggle.is_on();
            toggle.set_on(on);
            // VoiceOver hears the new state from the menu item.
            if let Some(item) = self.item(index) {
                let value = NSString::from_str(if on { "on" } else { "off" });
                // SAFETY: a string is a valid accessibility value.
                unsafe { item.setAccessibilityValue(Some(&value)) };
            }
        }
    }

    /// The swatch of row `index` at `local` (the sheet's coordinates), if
    /// the row is one of swatches.
    pub fn swatch_at(&self, index: usize, local: NSPoint) -> Option<usize> {
        let (_, frames, _) = self.swatch_rows.iter().find(|(row, ..)| *row == index)?;
        // A little room round each, for the pointer.
        let slack = SWATCH_GAP / 2.0;
        frames.iter().position(|frame| {
            local.x >= frame.origin.x - slack && local.x < frame.origin.x + frame.size.width + slack
        })
    }

    /// The menu item VoiceOver knows row `index` by.
    pub fn item(&self, index: usize) -> Option<&MenuItem> {
        self.items.get(index)?.as_deref()
    }

    /// Paints it again in `palette` (its view's, once it is shown: until
    /// then the view has no appearance of its own).
    pub fn restyle(&self, palette: &Palette) {
        for text in self.texts.borrow_mut().iter_mut() {
            let width = text.line.size.width;
            let frame = text.line.layer.frame();
            text.line.set(&text.text, palette, text.color);
            text.line.limit(width);
            skin::quietly(|| text.line.layer.setFrame(frame));
        }
        skin::quietly(|| {
            for (icon, token) in &self.icons {
                icons::recolor(icon, palette.rgb(*token));
            }
            for (layer, habitat, theme) in &self.owns {
                icons::recolor(layer, swatch_color(habitat, *theme, palette));
            }
            for (_, _, ring) in &self.swatch_rows {
                ring.setBorderColor(Some(&palette.rgb(Token::Ink).cg()));
            }
        });
        if let Some(index) = self.hot.get() {
            self.shape(index);
        }
        self.skin.paint(palette, Token::Paper2, None, None);
        self.skin
            .show(self.flags.get(), HIGHLIGHT_MOTION, palette.mode, false);
        let scale = skin::backing_scale(&self.pebble);
        if let Some(layer) = self.content.layer() {
            skin::set_scale(&layer, scale);
        }
        skin::set_scale(&self.skin.body, scale);
    }

    fn shape(&self, index: usize) {
        let bounds = self.highlight.bounds();
        let radii = Radii::of(PebbleSize::M, Variant::nth(index));
        self.skin.shape(bounds, bounds, radii, None, None);
        let palette = palette::for_view(&self.pebble);
        self.skin.paint(&palette, Token::Paper2, None, None);
    }

    fn set_flags(&self, flags: Flags, animated: bool) {
        self.flags.set(flags);
        let mode = palette::for_view(&self.pebble).mode;
        self.skin.show(flags, HIGHLIGHT_MOTION, mode, animated);
    }

    fn select_item(&self, index: Option<usize>) {
        for item in self.items.iter().flatten() {
            item.setAccessibilitySelected(false);
        }
        if let Some(item) = index.and_then(|index| self.item(index)) {
            item.setAccessibilitySelected(true);
            let element: &AnyObject = item;
            // SAFETY: the element is a view, which VoiceOver can focus.
            unsafe {
                NSAccessibilityPostNotification(
                    element,
                    NSAccessibilityFocusedUIElementChangedNotification,
                )
            };
        }
    }
}

/// From the sheet's top to its first row's middle (level with the pointer
/// as it opens).
pub fn first_row_mid() -> f64 {
    PAD + ROW / 2.0
}

/// From a sheet's top to its first row's top.
pub fn first_row_top() -> f64 {
    PAD
}

/// Theme `theme` of kind `habitat`, as the settings' swatches show it:
/// its accent, in the menu's light or dark.
fn swatch_color(habitat: &str, theme: usize, palette: &Palette) -> crate::ui::design::color::Rgb {
    Palette::new(crate::ui::design::habitat::of(habitat), theme, palette.mode).rgb(Token::Accent)
}

fn row_height(item: &Item) -> f64 {
    match item.kind {
        Kind::Gap => GROUP_GAP,
        Kind::Note => NOTE,
        _ => ROW,
    }
}

/// A `size` square centered on `mid` (y-up), its left edge at `x`.
fn square(x: f64, mid: f64, size: f64) -> CGRect {
    CGRect::new(
        CGPoint::new(x, (mid - size / 2.0).round()),
        CGSize::new(size, size),
    )
}

/// A switch's size, as the shared one is drawn.
fn toggle_size(mtm: MainThreadMarker) -> NSSize {
    thread_local! {
        static SIZE: Cell<Option<NSSize>> = const { Cell::new(None) };
    }
    if let Some(size) = SIZE.get() {
        return size;
    }
    let size = Toggle::new(mtm, "", false).frame().size;
    SIZE.set(Some(size));
    size
}
