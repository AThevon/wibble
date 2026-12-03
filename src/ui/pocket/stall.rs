//! What the creature holds, as a stall ([`Block::Stall`]): a grid of
//! `paper2` tiles, each its picture on top (the small picture kept of an
//! image, else a drawing of its kind: a white page with its extension, in
//! light and dark alike, a folder, a link's arrow, lines of text), its
//! name and where it comes from under it. A press on a tile shows it (in
//! the Finder); under the pointer, two small actions show in its corner
//! (Copy, Let go). A thing on its way leads its words with a `waiting`
//! dot; one gone is drawn quieter. The actions on them all go under the
//! grid. Once the sheet has landed, the tiles fall into place one after
//! the other, a little turned; one that comes while it is open falls in
//! alone (not with Reduce Motion).

use std::cell::Cell;
use std::rc::Rc;

use objc2::AllocAnyThread;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSAppearanceCustomization, NSImage, NSView};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{
    CABasicAnimation, CACurrentMediaTime, CALayer, CAMediaTiming, CAMediaTimingFunction,
    CAShapeLayer, kCAFillModeBackwards, kCAGravityResizeAspectFill, kCAMediaTimingFunctionEaseOut,
};

use super::painted::{Painted, from_top};
use super::panel::{button, dress};
use super::switch::{CardSwitch, Kind};
use crate::module::{CardAction, ControlKey, Stall, StallTile, TileArt};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::motion;
use crate::ui::design::palette::{Mode, Palette, Token};
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::Spring;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{ButtonKind, Paragraph, Pebble, PebbleButton};

/// Columns on a sheet this wide or wider, else two.
const THREE_FROM: f64 = 360.0;
const GAP: f64 = space::S;
/// Inside a tile.
const PAD: f64 = 6.0;
/// The picture's height and corners.
const ART: f64 = 54.0;
const ART_CORNER: f64 = 12.0;
/// Between the picture and the words, and under them.
const WORDS_GAP: f64 = space::S;
const WORDS_PAD: f64 = 10.0;
/// Between the grid and the actions.
const ACTIONS_GAP: f64 = space::M;
/// The `waiting` dot.
const DOT: f64 = 6.0;
/// When the first tile falls (the sheet has landed by then), how long
/// after one tile the next, how far they fall, how turned they start
/// (radians), how long they take to show and their landing; a tile that
/// comes later, after this.
const LANDED: f64 = 0.26;
const STAGGER: f64 = 0.05;
const DROP: f64 = 12.0;
const TURN: f64 = 0.035;
const SHOW: f64 = 0.16;
const LAND: Spring = Spring::new(0.42, 0.62);
const LATE: f64 = 0.05;

struct TileView {
    pebble: Retained<Pebble>,
    art: Retained<Painted>,
    picture: Retained<CALayer>,
    drawing: Retained<CAShapeLayer>,
    extension: Retained<Paragraph>,
    name: Retained<Paragraph>,
    detail: Retained<Paragraph>,
    dot: Retained<Painted>,
    switch: Retained<CardSwitch>,
    actions: Vec<Retained<PebbleButton>>,
    /// What its picture shows.
    kind: std::cell::RefCell<TileArt>,
}

pub struct StallView {
    pub root: Retained<Painted>,
    tiles: Vec<TileView>,
    actions: Vec<Retained<PebbleButton>>,
    entered: Cell<bool>,
    /// Each tile's key, what its press sends.
    keys: Vec<ControlKey>,
    /// The tiles there before it was made again while open: only the
    /// others fall in.
    there: std::cell::RefCell<Option<Vec<ControlKey>>>,
}

impl StallView {
    pub fn new(mtm: MainThreadMarker, stall: &Stall) -> StallView {
        let root = Painted::new(mtm);
        let tiles = stall
            .tiles
            .iter()
            .enumerate()
            .map(|(i, tile)| make_tile(mtm, &root, i, tile))
            .collect();
        let actions = stall
            .actions
            .iter()
            .map(|action| {
                let button = button(mtm, ButtonKind::Tab, action);
                root.addSubview(&button);
                button
            })
            .collect();
        let view = StallView {
            root,
            tiles,
            actions,
            entered: Cell::new(false),
            keys: stall.tiles.iter().map(|tile| tile.show.key).collect(),
            there: std::cell::RefCell::new(None),
        };
        let none: Rc<dyn Fn(ControlKey)> = Rc::new(|_| {});
        view.update(stall, &none);
        view
    }

    pub fn views(&self) -> Vec<Retained<NSView>> {
        vec![Retained::into_super(self.root.clone())]
    }

    /// Each tile's key.
    pub fn keys(&self) -> &[ControlKey] {
        &self.keys
    }

    /// Made again in place of a stall showing the tiles of `there`: those
    /// stay put, the new ones fall in at once.
    pub fn follow(&self, there: Vec<ControlKey>) {
        self.there.replace(Some(there));
    }

    /// What it shows now; a press sends its key through `press`.
    pub fn update(&self, stall: &Stall, press: &Rc<dyn Fn(ControlKey)>) {
        for (view, tile) in self.tiles.iter().zip(&stall.tiles) {
            dress_tile(view, tile, press);
        }
        for (button, action) in self.actions.iter().zip(&stall.actions) {
            dress(button, action);
            arm(button, action, press);
        }
    }

    fn columns(width: f64) -> usize {
        if width >= THREE_FROM { 3 } else { 2 }
    }

    fn tile_height(&self, tile_w: f64) -> f64 {
        let inner = (tile_w - 2.0 * PAD).max(0.0);
        let words = self
            .tiles
            .first()
            .map_or(0.0, |tile| tile.name.fit(inner) + tile.detail.fit(inner));
        (PAD + ART + WORDS_GAP + words + WORDS_PAD).ceil()
    }

    /// Lays it out at `y` (top down), `width` wide; returns its height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let columns = Self::columns(width);
        let tile_w = ((width - GAP * (columns as f64 - 1.0)) / columns as f64).floor();
        let tile_h = self.tile_height(tile_w);
        let rows = self.tiles.len().div_ceil(columns);
        let grid_h = rows as f64 * tile_h + (rows as f64 - 1.0).max(0.0) * GAP;
        let line_h = ButtonKind::Tab.view_height();
        let lines = action_lines(&self.actions, width);
        let actions_h = if self.actions.is_empty() {
            0.0
        } else {
            ACTIONS_GAP + lines.len() as f64 * line_h + (lines.len() as f64 - 1.0) * GAP
        };
        let height = (grid_h + actions_h).ceil();
        self.root
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        for (i, tile) in self.tiles.iter().enumerate() {
            let (row, column) = (i / columns, i % columns);
            let left = column as f64 * (tile_w + GAP);
            let top = row as f64 * (tile_h + GAP);
            place_tile(
                tile,
                from_top(height, left, top, NSSize::new(tile_w, tile_h)),
            );
        }
        // The actions: the last one alone at the end ("Let everything
        // go"), the others from the start.
        let mut top = grid_h + ACTIONS_GAP;
        for line in lines {
            let mut left = 0.0;
            for (k, &i) in line.iter().enumerate() {
                let button = &self.actions[i];
                let w = button.fitting_width();
                let end = k + 1 == line.len() && i + 1 == self.actions.len() && line.len() > 1;
                let at = if end { width - w } else { left };
                button.setFrame(from_top(height, at, top, NSSize::new(w, line_h)));
                left += w + GAP;
            }
            top += line_h + GAP;
        }
        self.come_in(columns);
        height
    }

    /// The tiles fall into place, one after the other, once; made again
    /// while open, only the new ones.
    fn come_in(&self, columns: usize) {
        if self.entered.replace(true) || motion::reduced() {
            return;
        }
        let now = CACurrentMediaTime();
        let there = self.there.borrow();
        let mut late = 0;
        for (i, (tile, key)) in self.tiles.iter().zip(&self.keys).enumerate() {
            let Some(layer) = tile.pebble.layer() else {
                continue;
            };
            let delay = match there.as_ref() {
                Some(there) if there.contains(key) => continue,
                // Come while open: at once, one after the other.
                Some(_) => {
                    late += 1;
                    LATE + (late - 1) as f64 * STAGGER
                }
                // Row by row, a little later along each row.
                None => LANDED + ((i / columns) + (i % columns)) as f64 * STAGGER,
            };
            // It shows quickly, then falls from above (y up), turned a
            // little, and lands with a small bounce.
            let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
            // SAFETY: the values are numbers, the property a layer's scalar.
            unsafe {
                fade.setFromValue(Some(&NSNumber::new_f64(0.0)));
                fade.setToValue(Some(&NSNumber::new_f64(1.0)));
            }
            fade.setDuration(SHOW);
            fade.setBeginTime(now + delay);
            // SAFETY: Core Animation's constants are immutable statics.
            unsafe {
                fade.setFillMode(kCAFillModeBackwards);
                fade.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(
                    kCAMediaTimingFunctionEaseOut,
                )));
            }
            layer.addAnimation_forKey(&fade, Some(&NSString::from_str("opacity")));
            for (path, from) in [
                ("transform.translation.y", DROP),
                ("transform.rotation.z", TURN),
            ] {
                let key = NSString::from_str(path);
                let fall = LAND.animation(&key, from, 0.0);
                fall.setBeginTime(now + delay);
                // SAFETY: the fill mode is an immutable static.
                unsafe { fall.setFillMode(kCAFillModeBackwards) };
                layer.addAnimation_forKey(&fall, Some(&key));
            }
        }
    }
}

/// A press of `button` sends `action`'s key, while it can be used.
fn arm(button: &PebbleButton, action: &CardAction, press: &Rc<dyn Fn(ControlKey)>) {
    let (key, enabled, sent) = (action.key, action.enabled, Rc::clone(press));
    button.set_action(move || {
        if enabled {
            sent(key);
        }
    });
}

/// The actions on lines that hold them, `width` wide.
fn action_lines(actions: &[Retained<PebbleButton>], width: f64) -> Vec<Vec<usize>> {
    let sizes: Vec<f64> = actions.iter().map(|b| b.fitting_width()).collect();
    super::panel::flow(&sizes, width)
}

fn make_tile(mtm: MainThreadMarker, root: &Painted, i: usize, tile: &StallTile) -> TileView {
    let pebble = Pebble::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
        PebbleSize::M,
        Variant::nth(i),
        Token::Paper2,
        Elevation::Raised,
    );
    let art = Painted::new(mtm);
    let art_layer = art.layer_of();
    art_layer.setCornerRadius(ART_CORNER);
    art_layer.setMasksToBounds(true);
    let picture = CALayer::new();
    // SAFETY: Core Animation's gravity constants are immutable statics.
    picture.setContentsGravity(unsafe { kCAGravityResizeAspectFill });
    let drawing = CAShapeLayer::new();
    art_layer.addSublayer(&picture);
    art_layer.addSublayer(&drawing);
    let extension = Paragraph::new(
        mtm,
        "",
        Role::Label.style().uppercase(),
        Token::Error,
        false,
    );
    extension.setAccessibilityElement(false);
    art.addSubview(&extension);
    let name = Paragraph::new(mtm, &tile.name, Role::BodyStrong.style(), Token::Ink, false);
    name.setAccessibilityElement(false);
    let detail = Paragraph::new(mtm, "", Role::Label.style(), Token::Ink2, false);
    detail.setAccessibilityElement(false);
    let dot = Painted::new(mtm);
    dot.layer_of().setCornerRadius(DOT / 2.0);
    {
        let layer = dot.layer_of();
        dot.set_paint(move |palette| {
            layer.setBackgroundColor(Some(&palette.cg(Token::Waiting)));
        });
    }
    let switch = CardSwitch::new(mtm, Kind::Button);
    pebble.addSubview(&art);
    pebble.addSubview(&name);
    pebble.addSubview(&detail);
    pebble.addSubview(&dot);
    pebble.addSubview(&switch);
    let actions: Vec<Retained<PebbleButton>> = tile
        .actions
        .iter()
        .map(|action| {
            let button = PebbleButton::icon_only(mtm, icon_of(action), &action.title);
            button.setHidden(true);
            pebble.addSubview(&button);
            button
        })
        .collect();
    root.addSubview(&pebble);
    TileView {
        pebble,
        art,
        picture,
        drawing,
        extension,
        name,
        detail,
        dot,
        switch,
        actions,
        kind: std::cell::RefCell::new(tile.art.clone()),
    }
}

/// The small action's icon: Copy, else Let go.
fn icon_of(action: &CardAction) -> Icon {
    action.icon.unwrap_or(Icon::Close)
}

fn dress_tile(view: &TileView, tile: &StallTile, press: &Rc<dyn Fn(ControlKey)>) {
    view.name.set_text(&tile.name);
    view.name.setToolTip(Some(&NSString::from_str(&tile.name)));
    view.detail.set_text(&tile.detail);
    view.dot.setHidden(!tile.waiting);
    view.pebble.setAlphaValue(if tile.lost { 0.5 } else { 1.0 });
    view.switch
        .set_spoken(&format!("{}, {}", tile.name, tile.detail), false);
    view.switch.set_hint(&tile.show.title);
    for (button, action) in view.actions.iter().zip(&tile.actions) {
        button.set_spoken(Some(&action.title));
        button.setToolTip(Some(&NSString::from_str(&action.title)));
        arm(button, action, press);
    }
    view.kind.replace(tile.art.clone());
    paint_art(view, &tile.art);
    let (key, enabled, sent) = (tile.show.key, tile.show.enabled, Rc::clone(press));
    let (pebble, buttons) = (view.pebble.clone(), view.actions.clone());
    view.switch.set_handlers(
        move |flags| {
            // Lifted under the pointer, its small actions showing.
            pebble.show(
                flags,
                crate::ui::design::views::skin::Motion::pebble(1.0),
                true,
            );
            for button in &buttons {
                button.setHidden(!(flags.hovered || flags.focused));
            }
        },
        move |_| {
            if enabled {
                sent(key);
            }
        },
    );
}

/// The picture of `art`: the small one on disk, else a drawing.
fn paint_art(view: &TileView, art: &TileArt) {
    let picture = match art {
        TileArt::Picture(path) => {
            let path = NSString::from_str(&path.to_string_lossy());
            NSImage::initWithContentsOfFile(NSImage::alloc(), &path)
        }
        _ => None,
    };
    view.picture.setHidden(picture.is_none());
    if let Some(image) = &picture {
        // SAFETY: an NSImage is a valid layer content on macOS.
        unsafe { view.picture.setContents(Some(image)) };
    }
    let ext = match art {
        TileArt::Document(ext) => ext.clone(),
        _ => String::new(),
    };
    view.extension.set_text(&ext);
    view.extension.setHidden(ext.is_empty());
    // A document is a white page, in light and dark alike: its picture
    // wears the light look, its lines and extension with it.
    let page = matches!(art, TileArt::Document(_)).then(|| Mode::Light.appearance());
    view.art.setAppearance(page.flatten().as_deref());
    let kind = art.clone();
    let (drawing, layer) = (view.drawing.clone(), view.art.layer_of());
    let shown = picture.is_some();
    view.art.set_paint(move |palette| {
        let ground = match kind {
            TileArt::Document(_) => palette.cg(Token::Paper),
            _ => palette.cg(Token::Field),
        };
        layer.setBackgroundColor(Some(&ground));
        drawing.setHidden(shown);
        paint_drawing(&drawing, &kind, palette);
    });
}

fn paint_drawing(drawing: &CAShapeLayer, kind: &TileArt, palette: &Palette) {
    let accent = palette.cg(Token::Accent);
    let lines = palette.rgb(Token::Ink2).cg_alpha(0.45);
    match kind {
        TileArt::Folder => {
            drawing.setFillColor(Some(&accent));
            drawing.setStrokeColor(None);
        }
        TileArt::Link => {
            drawing.setFillColor(None);
            drawing.setStrokeColor(Some(&accent));
            drawing.setLineWidth(1.6);
        }
        _ => {
            drawing.setFillColor(None);
            drawing.setStrokeColor(Some(&lines));
            drawing.setLineWidth(3.0);
        }
    }
}

/// The drawing of `kind` in the picture's box, `size` (y-up).
fn drawing_path(kind: &TileArt, size: CGSize) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let null = std::ptr::null();
    let (w, h) = (size.width, size.height);
    // SAFETY: a fresh path, drawn on once.
    unsafe {
        match kind {
            TileArt::Folder => {
                // A folder: its tab, then its body, in the middle.
                let (fw, fh) = (34.0, 24.0);
                let (x, y) = ((w - fw) / 2.0, (h - fh) / 2.0);
                CGMutablePath::add_rect(
                    Some(&path),
                    null,
                    CGRect::new(CGPoint::new(x, y + fh - 4.0), CGSize::new(fw * 0.42, 6.0)),
                );
                CGMutablePath::add_rect(
                    Some(&path),
                    null,
                    CGRect::new(CGPoint::new(x, y), CGSize::new(fw, fh - 2.0)),
                );
            }
            TileArt::Link => {
                // An arrow to the top right.
                let (cx, cy) = (w / 2.0, h / 2.0);
                CGMutablePath::move_to_point(Some(&path), null, cx - 9.0, cy - 9.0);
                CGMutablePath::add_line_to_point(Some(&path), null, cx + 9.0, cy + 9.0);
                CGMutablePath::move_to_point(Some(&path), null, cx + 1.0, cy + 9.0);
                CGMutablePath::add_line_to_point(Some(&path), null, cx + 9.0, cy + 9.0);
                CGMutablePath::add_line_to_point(Some(&path), null, cx + 9.0, cy + 1.0);
            }
            TileArt::Text => {
                for (k, len) in [0.78, 0.5].into_iter().enumerate() {
                    let y = h - 16.0 - k as f64 * 10.0;
                    CGMutablePath::move_to_point(Some(&path), null, 10.0, y);
                    CGMutablePath::add_line_to_point(Some(&path), null, 10.0 + (w - 20.0) * len, y);
                }
            }
            TileArt::Document(_) => {
                for (k, len) in [0.82, 0.6, 0.6].into_iter().enumerate() {
                    let y = h - 12.0 - k as f64 * 8.0;
                    CGMutablePath::move_to_point(Some(&path), null, 10.0, y);
                    CGMutablePath::add_line_to_point(Some(&path), null, 10.0 + (w - 20.0) * len, y);
                }
            }
            TileArt::Picture(_) => {}
        }
    }
    CFRetained::from(&*path as &CGPath)
}

fn place_tile(tile: &TileView, frame: NSRect) {
    tile.pebble.setFrame(frame);
    let (w, h) = (frame.size.width, frame.size.height);
    let inner = (w - 2.0 * PAD).max(0.0);
    let art = from_top(h, PAD, PAD, NSSize::new(inner, ART));
    tile.art.setFrame(art);
    let size = CGSize::new(inner, ART);
    crate::ui::design::views::skin::quietly(|| {
        tile.picture
            .setFrame(CGRect::new(CGPoint::new(0.0, 0.0), size));
        tile.drawing
            .setFrame(CGRect::new(CGPoint::new(0.0, 0.0), size));
        let kind = tile.kind.borrow().clone();
        tile.drawing.setPath(Some(&drawing_path(&kind, size)));
    });
    let ext_h = tile.extension.fit(inner);
    let ext_w = tile.extension.frame().size.width;
    let _ = ext_h;
    tile.extension
        .setFrameOrigin(NSPoint::new(inner - ext_w - 8.0, 6.0));
    let words_top = PAD + ART + WORDS_GAP;
    let name_h = tile.name.fit(inner);
    tile.name.setFrame(from_top(
        h,
        PAD + 4.0,
        words_top,
        NSSize::new(inner - 8.0, name_h),
    ));
    let lead = if tile.dot.isHidden() { 0.0 } else { DOT + 5.0 };
    let detail_h = tile.detail.fit((inner - 8.0 - lead).max(0.0));
    let detail = from_top(
        h,
        PAD + 4.0 + lead,
        words_top + name_h,
        NSSize::new((inner - 8.0 - lead).max(0.0), detail_h),
    );
    tile.detail.setFrame(detail);
    tile.dot.setFrame(NSRect::new(
        NSPoint::new(PAD + 4.0, detail.origin.y + (detail_h - DOT) / 2.0),
        NSSize::new(DOT, DOT),
    ));
    tile.switch
        .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), frame.size));
    // The small actions in the picture's top right corner.
    let mut right = PAD + inner - 4.0;
    for button in tile.actions.iter().rev() {
        let size = button.frame().size;
        right -= size.width;
        button.setFrameOrigin(NSPoint::new(right, h - PAD - 4.0 - size.height));
        right -= 4.0;
    }
}
