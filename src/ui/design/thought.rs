//! The bubbles over the creature (docs/design.md): a
//! floating pebble with a tail down to its head, holding "…" while something
//! works (one dot swollen in turn, the pulse), a `!` on `loop` when
//! something waits, or a glance at what a module noticed (a [`Badge`]: an
//! icon and a short figure, on `loop` when it needs the user soon). No pixel
//! art. The shapes are pure geometry, y up, drawn by Core Graphics in the
//! creature's window, or by layers.

use objc2::rc::Retained;
use objc2_app_kit::NSColor;
use objc2_core_foundation::{CFAttributedString, CFRetained, CFString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGContext, CGLineCap, CGLineJoin, CGMutablePath, CGPath};
use objc2_core_text::{CTLine, kCTForegroundColorFromContextAttributeName};
use objc2_foundation::{NSMutableAttributedString, NSNumber, NSRange, NSString};

use crate::ui::design::color::Rgb;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::{GRID, Icon, STROKE};
use crate::ui::design::palette::{Palette, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::typography::{Role, TextStyle};

/// From the body's bottom edge to the tail's tip.
pub const TAIL: f64 = 8.0;
/// The tail's width where it meets the body.
const TAIL_WIDTH: f64 = 12.0;
/// The "…" bubble's body, and the `!` one's.
const DOTS_BODY: CGSize = CGSize::new(46.0, 28.0);
const BANG_BODY: CGSize = CGSize::new(30.0, 30.0);
const DOT: f64 = 3.2;
const DOT_GAP: f64 = 11.0;
/// How much the dot of the moment swells: the pulse's top.
const SWELL: f64 = 1.5;

/// What a bubble over the creature says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thought {
    /// Something works: the `n`th dot (1 to 3) is the swollen one.
    Dots(u8),
    /// Something waits: a reply, news.
    Bang,
}

/// The body's corners: a small pebble's.
pub fn radii() -> Radii {
    Radii::of(PebbleSize::S, Variant::B)
}

/// The bubble's outline: the pebble filling `body` and a rounded tail from
/// its bottom edge at `tail_x` down to `tip`, as one shape (y up).
pub fn outline(body: CGRect, radii: Radii, tip: CGPoint) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    pebble::add_segments(&path, &pebble::outline(body, radii));
    let base = body.origin.y + 1.0;
    let half = TAIL_WIDTH / 2.0;
    let x = tip.x.clamp(
        body.origin.x + half + 6.0,
        body.origin.x + body.size.width - half - 6.0,
    );
    let null = std::ptr::null();
    // Clockwise, as the pebble's outline goes: where they overlap, the
    // nonzero rule fills both rather than cutting a seam between them.
    // SAFETY: a null transform is the identity; the path is new and mutable.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), null, x + half, base);
        CGMutablePath::add_quad_curve_to_point(
            Some(&path),
            null,
            x + 2.0,
            base - TAIL * 0.3,
            tip.x,
            tip.y,
        );
        CGMutablePath::add_quad_curve_to_point(
            Some(&path),
            null,
            x - 1.0,
            base - TAIL * 0.4,
            x - half,
            base,
        );
        CGMutablePath::close_subpath(Some(&path));
    }
    CFRetained::from(&*path as &CGPath)
}

/// The body of `thought`'s bubble whose tail ends at `tip`, centered over it.
pub fn body(thought: Thought, tip: CGPoint) -> CGRect {
    let size = match thought {
        Thought::Dots(_) => DOTS_BODY,
        Thought::Bang => BANG_BODY,
    };
    CGRect::new(CGPoint::new(tip.x - size.width / 2.0, tip.y + TAIL), size)
}

/// The dots' centers and radii in `body`, the `n`th swollen.
pub fn dots(body: CGRect, n: u8) -> [(CGPoint, f64); 3] {
    let mid = CGPoint::new(
        body.origin.x + body.size.width / 2.0,
        body.origin.y + body.size.height / 2.0,
    );
    let swollen = usize::from(n.clamp(1, 3)) - 1;
    std::array::from_fn(|i| {
        let x = mid.x + (i as f64 - 1.0) * DOT_GAP;
        let r = if i == swollen { DOT * SWELL } else { DOT };
        (CGPoint::new(x, mid.y), r)
    })
}

fn fill_color(ctx: &CGContext, color: Rgb) {
    let unit = |c: u8| f64::from(c) / 255.0;
    CGContext::set_rgb_fill_color(Some(ctx), unit(color.r), unit(color.g), unit(color.b), 1.0);
}

fn fill_path(ctx: &CGContext, path: &CGPath) {
    CGContext::begin_path(Some(ctx));
    CGContext::add_path(Some(ctx), Some(path));
    CGContext::fill_path(Some(ctx));
}

/// Draws `thought`'s bubble, its tail's tip at `tip` (y up), in `palette`:
/// a floating pebble on its crisp shadow, outlined in dark.
pub fn draw(ctx: &CGContext, thought: Thought, tip: CGPoint, palette: &Palette) {
    let body = body(thought, tip);
    let fill = match thought {
        Thought::Dots(_) => Token::Paper,
        Thought::Bang => Token::Loop,
    };
    CGContext::save_g_state(Some(ctx));
    // The whole silhouette, tail and all: one piece of paper.
    draw_paper(ctx, body, tip, palette, fill);
    match thought {
        Thought::Dots(n) => {
            fill_color(ctx, palette.rgb(Token::Ink));
            for (center, r) in dots(body, n) {
                let dot = CGRect::new(
                    CGPoint::new(center.x - r, center.y - r),
                    CGSize::new(2.0 * r, 2.0 * r),
                );
                fill_path(ctx, &pebble::path(dot, Radii::uniform(r)));
            }
        }
        Thought::Bang => {
            fill_color(ctx, palette.rgb(Token::LoopInk));
            let mid = body.origin.x + body.size.width / 2.0;
            let bar = CGRect::new(
                CGPoint::new(mid - 2.0, body.origin.y + 12.0),
                CGSize::new(4.0, 12.0),
            );
            fill_path(ctx, &pebble::path(bar, Radii::uniform(2.0)));
            let dot = CGRect::new(
                CGPoint::new(mid - 2.2, body.origin.y + 5.0),
                CGSize::new(4.4, 4.4),
            );
            fill_path(ctx, &pebble::path(dot, Radii::uniform(2.2)));
        }
    }
    CGContext::restore_g_state(Some(ctx));
}

/// A glance over the creature's head: what a module noticed, as an icon
/// and a short figure ("18%", "12 min"), the figure possibly empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub icon: Icon,
    pub figure: String,
    /// It needs the user soon: drawn on `loop`, as the `!`.
    pub urgent: bool,
}

/// The badge's height: a small pebble's.
pub const BADGE_HEIGHT: f64 = 26.0;
const BADGE_ICON: f64 = 15.0;
const BADGE_PAD: f64 = 9.0;
const BADGE_GAP: f64 = 5.0;

/// The figure's style.
pub(crate) fn figure_style() -> TextStyle {
    Role::Figure.style()
}

/// The figure as one line of Core Text, its color taken from the context.
pub(crate) fn figure_line(text: &str) -> Option<CFRetained<CTLine>> {
    if text.is_empty() {
        return None;
    }
    let plain = figure_style().attributed(text, &NSColor::blackColor());
    let marked = NSMutableAttributedString::from_attributed_nsstring(&plain);
    // SAFETY: Core Text's attribute names are immutable statics; a CFString
    // is an NSString (toll-free bridged).
    let key: &NSString = unsafe {
        &*(kCTForegroundColorFromContextAttributeName as *const CFString).cast::<NSString>()
    };
    let yes = NSNumber::new_bool(true);
    // SAFETY: the range is the whole string; the value is a boolean, as the key wants.
    unsafe {
        marked.addAttribute_value_range(key, &yes, NSRange::new(0, marked.length()));
    }
    let retained: Retained<NSMutableAttributedString> = marked;
    // SAFETY: an NSAttributedString is a CFAttributedString (toll-free bridged).
    let cf: &CFAttributedString =
        unsafe { &*Retained::as_ptr(&retained).cast::<CFAttributedString>() };
    // SAFETY: the string is valid for the call; Core Text copies it.
    Some(unsafe { CTLine::with_attributed_string(cf) })
}

/// How wide the figure is drawn.
pub(crate) fn figure_width(line: Option<&CTLine>) -> f64 {
    line.map_or(0.0, |line| {
        // SAFETY: null out-pointers ask only for the width.
        unsafe {
            line.typographic_bounds(
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        }
        .ceil()
    })
}

/// The badge's body for a figure `width` wide (0: none), its tail ending at
/// `tip`, centered over it.
pub fn badge_body_for(width: f64, tip: CGPoint) -> CGRect {
    let inner = if width > 0.0 {
        BADGE_ICON + BADGE_GAP + width
    } else {
        BADGE_ICON
    };
    let size = CGSize::new(
        (inner + 2.0 * BADGE_PAD).max(BADGE_HEIGHT + 4.0),
        BADGE_HEIGHT,
    );
    CGRect::new(CGPoint::new(tip.x - size.width / 2.0, tip.y + TAIL), size)
}

/// `badge`'s body, its tail ending at `tip`.
pub fn badge_body(badge: &Badge, tip: CGPoint) -> CGRect {
    let line = figure_line(&badge.figure);
    badge_body_for(figure_width(line.as_deref()), tip)
}

/// Draws `badge` in its bubble, its tail's tip at `tip` (y up), in `palette`.
pub fn draw_badge(ctx: &CGContext, badge: &Badge, tip: CGPoint, palette: &Palette) {
    let line = figure_line(&badge.figure);
    let body = badge_body_for(figure_width(line.as_deref()), tip);
    let (fill, ink) = if badge.urgent {
        (Token::Loop, Token::LoopInk)
    } else {
        (Token::Paper, Token::Ink)
    };
    CGContext::save_g_state(Some(ctx));
    draw_paper(ctx, body, tip, palette, fill);
    let left = match &line {
        Some(_) => body.origin.x + BADGE_PAD,
        None => body.origin.x + (body.size.width - BADGE_ICON) / 2.0,
    };
    let mid = body.origin.y + body.size.height / 2.0;
    icon(
        ctx,
        badge.icon,
        CGPoint::new(left, mid - BADGE_ICON / 2.0),
        palette.rgb(ink),
    );
    if let Some(line) = line {
        fill_color(ctx, palette.rgb(ink));
        let cap = figure_style().font().capHeight();
        let baseline = (mid - cap / 2.0).round();
        let c = Some(ctx);
        CGContext::set_text_position(c, left + BADGE_ICON + BADGE_GAP, baseline);
        // SAFETY: the context is live and y-up, as Core Text draws.
        unsafe { line.draw(ctx) };
    }
    CGContext::restore_g_state(Some(ctx));
}

/// `icon` drawn `BADGE_ICON` square from `corner` (y up), in `color`.
fn icon(ctx: &CGContext, icon: Icon, corner: CGPoint, color: Rgb) {
    let (fill, stroke) = icon.paths(BADGE_ICON);
    let c = Some(ctx);
    CGContext::save_g_state(c);
    CGContext::translate_ctm(c, corner.x, corner.y);
    fill_color(ctx, color);
    fill_path(ctx, &fill);
    let unit = |v: u8| f64::from(v) / 255.0;
    CGContext::set_rgb_stroke_color(c, unit(color.r), unit(color.g), unit(color.b), 1.0);
    CGContext::set_line_width(c, STROKE * BADGE_ICON / GRID);
    CGContext::set_line_cap(c, CGLineCap::Round);
    CGContext::set_line_join(c, CGLineJoin::Round);
    CGContext::begin_path(c);
    CGContext::add_path(c, Some(&stroke));
    CGContext::stroke_path(c);
    CGContext::restore_g_state(c);
}

/// The bubble's paper: its shadow (and outline in dark), then its fill;
/// the speech bubble's too.
pub fn draw_paper(ctx: &CGContext, body: CGRect, tip: CGPoint, palette: &Palette, fill: Token) {
    let shape = outline(body, radii(), tip);
    if let Some(shadow) = Elevation::Floating.shadow(palette.mode) {
        CGContext::save_g_state(Some(ctx));
        CGContext::translate_ctm(Some(ctx), 0.0, -shadow.offset);
        fill_color(ctx, palette.rgb(shadow.color));
        fill_path(ctx, &shape);
        CGContext::restore_g_state(Some(ctx));
        if shadow.outline {
            let ring = outline(
                pebble::inset(body, -1.0),
                radii().grown(1.0),
                CGPoint::new(tip.x, tip.y - 1.0),
            );
            fill_color(ctx, palette.rgb(shadow.color));
            fill_path(ctx, &ring);
        }
    }
    fill_color(ctx, palette.rgb(fill));
    fill_path(ctx, &shape);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_badge_grows_with_its_figure_and_sits_over_its_tip() {
        let tip = CGPoint::new(90.0, 160.0);
        let alone = badge_body_for(0.0, tip);
        let short = badge_body_for(20.0, tip);
        let long = badge_body_for(48.0, tip);
        assert_eq!(alone.size.height, BADGE_HEIGHT);
        assert!(alone.size.width < short.size.width && short.size.width < long.size.width);
        assert_eq!(long.size.width - short.size.width, 28.0);
        for body in [alone, short, long] {
            assert_eq!(body.origin.y, 160.0 + TAIL);
            assert_eq!(body.origin.x + body.size.width / 2.0, 90.0);
        }
        // A figure of seven letters fits over the tiny creature (108 points).
        assert!(badge_body_for(7.0 * 7.2, tip).size.width < 108.0);
    }

    #[test]
    fn the_bubble_sits_over_its_tip_and_its_tail_reaches_it() {
        let tip = CGPoint::new(90.0, 160.0);
        let body = body(Thought::Dots(1), tip);
        assert_eq!(body.origin.y, 160.0 + TAIL);
        assert_eq!(body.origin.x + body.size.width / 2.0, 90.0);
        let shape = outline(body, radii(), tip);
        let bounds = CGPath::bounding_box(Some(&shape));
        assert!((bounds.origin.y - tip.y).abs() < 0.01, "{bounds:?}");
        // Body and tail are one piece: no seam where they overlap.
        let seam = CGPoint::new(tip.x, body.origin.y + 0.5);
        // SAFETY: a null transform is the identity.
        assert!(unsafe { CGPath::contains_point(Some(&shape), std::ptr::null(), seam, false) });
    }

    #[test]
    fn the_dot_of_the_moment_swells() {
        let body = body(Thought::Dots(2), CGPoint::new(0.0, 0.0));
        let dots = dots(body, 2);
        assert!(dots[1].1 > dots[0].1 && dots[0].1 == dots[2].1);
        assert_eq!(dots[2].0.x - dots[0].0.x, 2.0 * DOT_GAP);
    }
}
