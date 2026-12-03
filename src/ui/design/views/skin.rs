//! The layers every pebble-shaped view is drawn with, and the states they
//! show. A view keeps one [`Skin`] at the bottom of its layer: the crisp
//! shadow, then the body (fill, edge, focus ring and the view's content
//! layers), which hover lifts and tilts and a press squashes.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AllocAnyThread, MainThreadOnly};
use objc2_app_kit::{
    NSAttributedStringNSStringDrawing, NSColor, NSFont, NSScreen, NSTrackingArea,
    NSTrackingAreaOptions, NSView,
};
use objc2_core_foundation::{CFAttributedString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGColor;
use objc2_core_text::CTLine;
use objc2_foundation::{NSArray, NSAttributedString, NSNumber, NSString};
use objc2_quartz_core::{
    CAKeyframeAnimation, CALayer, CAMediaTiming, CAShapeLayer, CATextLayer, CATransaction,
    kCAFillRuleEvenOdd,
};

use crate::ui::design::elevation::{HOVER_LIFT, HOVER_TILT, Shadow};
use crate::ui::design::palette::{Mode, Palette, Token};
use crate::ui::design::pebble::{self, Radii};
use crate::ui::design::space::{FOCUS_OFFSET, FOCUS_WIDTH};
use crate::ui::design::spring::{self, SQUASH, Spring};
use crate::ui::design::typography::TextStyle;

/// The five states every component is drawn in (docs/design.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    Default,
    Hover,
    Focus,
    Pressed,
    Disabled,
}

impl State {
    pub const ALL: [State; 5] = [
        State::Default,
        State::Hover,
        State::Focus,
        State::Pressed,
        State::Disabled,
    ];

    pub fn name(self) -> &'static str {
        match self {
            State::Default => "default",
            State::Hover => "hover",
            State::Focus => "focus",
            State::Pressed => "pressed",
            State::Disabled => "disabled",
        }
    }
}

/// The paper a component sits on: it takes the other one, so it never
/// melts into what is under it (a row on the sheet is `paper2`, a row on a
/// card is `paper`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Surface {
    /// The sheet.
    #[default]
    Paper,
    /// A card, a peek.
    Paper2,
}

impl Surface {
    /// The fill of a quiet pebble (a row, a secondary button) on it.
    pub fn quiet_fill(self) -> Token {
        match self {
            Surface::Paper => Token::Paper2,
            Surface::Paper2 => Token::Paper,
        }
    }

    /// The color under it.
    pub fn token(self) -> Token {
        match self {
            Surface::Paper => Token::Paper,
            Surface::Paper2 => Token::Paper2,
        }
    }
}

/// A 1.5 pt `ink2` line inside a control whose fill is its surface's
/// (an empty box, a switch off): it keeps the 3:1 boundary of docs/design.md.
pub const RIM: Edge = Edge {
    color: Token::Ink2,
    gap: -RIM_WIDTH,
    width: RIM_WIDTH,
};
const RIM_WIDTH: f64 = 1.5;

/// Has `view` told when the pointer enters and leaves it (and moves in it,
/// with `moves`), while its window is key.
pub fn track_pointer(view: &NSView, moves: bool) {
    let mut options = NSTrackingAreaOptions::MouseEnteredAndExited
        | NSTrackingAreaOptions::ActiveInKeyWindow
        | NSTrackingAreaOptions::InVisibleRect;
    if moves {
        options |= NSTrackingAreaOptions::MouseMoved;
    }
    let owner: &AnyObject = view;
    // SAFETY: the area belongs to the view, which outlives it, and carries no user info.
    let area = unsafe {
        NSTrackingArea::initWithRect_options_owner_userInfo(
            NSTrackingArea::alloc(),
            view.bounds(),
            options,
            Some(owner),
            None,
        )
    };
    view.addTrackingArea(&area);
}

/// What a view is doing, from which its look follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub disabled: bool,
}

impl Flags {
    /// The flags that show `state` on its own.
    pub fn showing(state: State) -> Flags {
        Flags {
            hovered: state == State::Hover,
            pressed: state == State::Pressed,
            focused: state == State::Focus,
            disabled: state == State::Disabled,
        }
    }
}

/// A line drawn along the shape: inside it when `gap` is negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub color: Token,
    pub gap: f64,
    pub width: f64,
}

/// How a skin moves for its flags: which of the state motions it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Hover lift, in points (0 for none).
    pub lift: f64,
    /// Hover tilt, in degrees, signed.
    pub tilt: f64,
    /// Whether a press squashes it.
    pub squash: bool,
}

impl Motion {
    /// A pebble's: lift, tilt the way `sign` says, squash.
    pub fn pebble(sign: f64) -> Motion {
        Motion {
            lift: HOVER_LIFT,
            tilt: HOVER_TILT * sign.signum(),
            squash: true,
        }
    }

    pub const STILL: Motion = Motion {
        lift: 0.0,
        tilt: 0.0,
        squash: false,
    };
}

pub struct Skin {
    /// The shadow and the body together: what scales the whole pebble.
    pub root: Retained<CALayer>,
    shadow: Retained<CAShapeLayer>,
    /// What hover and press move; content layers go in it.
    pub body: Retained<CALayer>,
    fill: Retained<CAShapeLayer>,
    edge: Retained<CAShapeLayer>,
    focus: Retained<CAShapeLayer>,
    /// A 1 pt `loopink` line outside the ring in light, where `loop` alone
    /// would not stand out from pale paper.
    focus_edge: Retained<CAShapeLayer>,
}

/// Whether `point` is in `rect`, edges included.
pub fn inside(rect: CGRect, point: CGPoint) -> bool {
    point.x >= rect.origin.x
        && point.y >= rect.origin.y
        && point.x <= rect.origin.x + rect.size.width
        && point.y <= rect.origin.y + rect.size.height
}

/// Runs `change` with Core Animation's implicit animations off.
pub fn quietly<R>(change: impl FnOnce() -> R) -> R {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    let result = change();
    CATransaction::commit();
    result
}

/// The scale `view` is shown at: its window's, else the main screen's.
pub fn backing_scale(view: &NSView) -> f64 {
    if let Some(window) = view.window() {
        return window.backingScaleFactor();
    }
    NSScreen::mainScreen(view.mtm()).map_or(2.0, |screen| screen.backingScaleFactor())
}

/// Sets `scale` on `layer` and everything in it, so text and shapes stay
/// sharp on a Retina screen.
pub fn set_scale(layer: &CALayer, scale: f64) {
    layer.setContentsScale(scale);
    // SAFETY: the sublayers are read, not mutated while iterated.
    if let Some(sublayers) = unsafe { layer.sublayers() } {
        for sublayer in sublayers.iter() {
            set_scale(&sublayer, scale);
        }
    }
}

fn even_odd(layer: &CAShapeLayer) {
    // SAFETY: Core Animation's fill rule constants are immutable statics.
    layer.setFillRule(unsafe { kCAFillRuleEvenOdd });
}

impl Skin {
    /// A skin added at the bottom of `view`'s layer, under its subviews.
    pub fn new(view: &NSView) -> Skin {
        view.setWantsLayer(true);
        view.setClipsToBounds(false);
        let host = view.layer().expect("a view that wants a layer has one");
        let skin = Skin {
            root: CALayer::new(),
            shadow: CAShapeLayer::new(),
            body: CALayer::new(),
            fill: CAShapeLayer::new(),
            edge: CAShapeLayer::new(),
            focus: CAShapeLayer::new(),
            focus_edge: CAShapeLayer::new(),
        };
        for ring in [&skin.edge, &skin.focus, &skin.focus_edge] {
            even_odd(ring);
        }
        skin.focus.setHidden(true);
        skin.focus_edge.setHidden(true);
        skin.root.addSublayer(&skin.shadow);
        skin.root.addSublayer(&skin.body);
        skin.body.addSublayer(&skin.fill);
        skin.body.addSublayer(&skin.edge);
        skin.body.addSublayer(&skin.focus);
        skin.body.addSublayer(&skin.focus_edge);
        host.insertSublayer_atIndex(&skin.root, 0);
        skin
    }

    /// Shapes the skin as a pebble filling `rect` (in the view's
    /// coordinates), with its shadow and edge, if any.
    pub fn shape(
        &self,
        bounds: CGRect,
        rect: CGRect,
        radii: Radii,
        shadow: Option<Shadow>,
        edge: Option<Edge>,
    ) {
        quietly(|| {
            self.root.setFrame(bounds);
            let local = CGRect::new(CGPoint::ZERO, rect.size);
            self.body.setBounds(local);
            self.body.setPosition(CGPoint::new(
                rect.origin.x + rect.size.width / 2.0,
                rect.origin.y + rect.size.height / 2.0,
            ));
            let path = pebble::path(local, radii);
            self.fill.setPath(Some(&path));
            self.shadow.setPath(Some(&path));
            let offset = shadow.map_or(0.0, |shadow| shadow.offset);
            self.shadow.setFrame(CGRect::new(
                CGPoint::new(rect.origin.x, rect.origin.y - offset),
                rect.size,
            ));
            self.shadow.setHidden(shadow.is_none());
            match edge {
                Some(edge) => {
                    self.edge
                        .setPath(Some(&pebble::ring(local, radii, edge.gap, edge.width)));
                    self.edge.setHidden(false);
                }
                None => self.edge.setHidden(true),
            }
            self.focus
                .setPath(Some(&pebble::ring(local, radii, FOCUS_OFFSET, FOCUS_WIDTH)));
            self.focus_edge.setPath(Some(&pebble::ring(
                local,
                radii,
                FOCUS_OFFSET + FOCUS_WIDTH,
                1.0,
            )));
        });
    }

    /// Colors the skin from `palette`.
    pub fn paint(
        &self,
        palette: &Palette,
        fill: Token,
        shadow: Option<Shadow>,
        edge: Option<Edge>,
    ) {
        quietly(|| {
            self.fill.setFillColor(Some(&palette.cg(fill)));
            if let Some(shadow) = shadow {
                self.shadow.setFillColor(Some(&palette.cg(shadow.color)));
            }
            if let Some(edge) = edge {
                self.edge.setFillColor(Some(&palette.cg(edge.color)));
            }
            self.focus.setFillColor(Some(&palette.cg(Token::Loop)));
            self.focus_edge
                .setFillColor(Some(&palette.cg(Token::LoopInk)));
            self.focus_edge
                .setHidden(self.focus.isHidden() || palette.mode == Mode::Dark);
        });
    }

    /// Draws no paper nor edge (`bare`): what is in the body is written
    /// straight on what lies under it (a sticky note's text box).
    pub fn set_unboxed(&self, bare: bool) {
        quietly(|| {
            self.fill.setHidden(bare);
            self.edge.setHidden(bare);
            self.shadow.setHidden(bare);
        });
    }

    /// Paints the edge alone in `color` (a field's hairline, faint or in
    /// accent), whatever [`Skin::paint`] gave it.
    pub fn paint_edge(&self, color: &CGColor) {
        quietly(|| self.edge.setFillColor(Some(color)));
    }

    /// Paints the shadow and its outline (a floating pebble's edge, drawn
    /// in the shadow's color) in `color`.
    pub fn paint_cast(&self, color: &CGColor) {
        quietly(|| {
            self.shadow.setFillColor(Some(color));
            self.edge.setFillColor(Some(color));
        });
    }

    /// Eases the shadow and its outline from `from` to `to`: `from` until
    /// `start`, `to` from `end` (fractions of `duration`), in the
    /// transaction open around it.
    pub fn ease_cast(&self, from: &CGColor, to: &CGColor, start: f64, end: f64, duration: f64) {
        ease_color([&self.shadow, &self.edge], from, to, (start, end), duration);
    }

    /// Eases the fill from `from` to `to` the same way.
    pub fn ease_fill(&self, from: &CGColor, to: &CGColor, start: f64, end: f64, duration: f64) {
        ease_color([&self.fill], from, to, (start, end), duration);
    }

    /// The fill's color as set.
    pub fn fill_color(&self) -> Option<Retained<CGColor>> {
        self.fill.fillColor()
    }

    /// Paints the fill alone in `color`, whatever [`Skin::paint`] gave it
    /// (snapshots: a fill part of the way through an ease).
    pub fn set_fill_color(&self, color: &CGColor) {
        quietly(|| self.fill.setFillColor(Some(color)));
    }

    /// The fill's color as shown on screen now (its presentation, part of
    /// the way through an ease), else as set; and whether an ease of it
    /// is still playing.
    pub fn shown_fill_color(&self) -> (Option<Retained<CGColor>>, bool) {
        // SAFETY: the presentation copy is only read, on the main thread.
        let shown = unsafe { self.fill.presentationLayer() }
            .and_then(|layer| layer.downcast::<CAShapeLayer>().ok())
            .and_then(|layer| layer.fillColor());
        let key = NSString::from_str("fillColor");
        // SAFETY: only looked up, on the main thread.
        let easing = unsafe { self.fill.animationForKey(&key) }.is_some();
        (shown.or_else(|| self.fill.fillColor()), easing)
    }

    /// Hides the fill (something behind draws it), or shows it again;
    /// the shadow goes with a `None` one.
    pub fn set_bare(&self, bare: bool) {
        quietly(|| self.fill.setHidden(bare));
    }

    /// Moves to what `flags` show, on springs, or at once when `animated`
    /// is false (a snapshot, the first layout).
    pub fn show(&self, flags: Flags, motion: Motion, mode: Mode, animated: bool) {
        let active = !flags.disabled;
        let pressed = active && flags.pressed && motion.squash;
        let hovered = active && flags.hovered && !pressed;
        let (sx, sy) = if pressed { SQUASH } else { (1.0, 1.0) };
        let lift = if hovered { motion.lift } else { 0.0 };
        let tilt = if hovered {
            motion.tilt.to_radians()
        } else {
            0.0
        };
        let shadow = if pressed || flags.disabled { 0.0 } else { 1.0 };
        let moves: [(&CALayer, &str, f64, Spring); 5] = [
            (&self.body, "transform.scale.x", sx, Spring::PRESS),
            (&self.body, "transform.scale.y", sy, Spring::PRESS),
            (&self.body, "transform.translation.y", lift, Spring::HOVER),
            (&self.body, "transform.rotation.z", tilt, Spring::HOVER),
            (&self.shadow, "opacity", shadow, Spring::PRESS),
        ];
        for (layer, key, to, spring) in moves {
            if animated {
                spring::animate(layer, key, to, spring);
            } else {
                spring::set(layer, key, to);
            }
        }
        quietly(|| {
            self.body.setOpacity(if flags.disabled { 0.5 } else { 1.0 });
            let focused = flags.focused && active;
            self.focus.setHidden(!focused);
            self.focus_edge.setHidden(!focused || mode == Mode::Dark);
        });
    }
}

/// Eases `layers`' fill from `from` to `to`: `from` until `start`, `to`
/// from `end` (fractions of `duration`), in the transaction open around it.
fn ease_color<const N: usize>(
    layers: [&CAShapeLayer; N],
    from: &CGColor,
    to: &CGColor,
    (start, end): (f64, f64),
    duration: f64,
) {
    let key = NSString::from_str("fillColor");
    for layer in layers {
        let animation = CAKeyframeAnimation::animationWithKeyPath(Some(&key));
        let colors: [&AnyObject; 4] = [from.as_ref(), from.as_ref(), to.as_ref(), to.as_ref()];
        let values = NSArray::from_slice(&colors);
        let times = [0.0, start, end.max(start), 1.0].map(NSNumber::new_f64);
        let times = NSArray::from_retained_slice(&times);
        // SAFETY: colors for a color key path, and as many times as values.
        unsafe {
            animation.setValues(Some(&values));
            animation.setKeyTimes(Some(&times));
        }
        animation.setDuration(duration);
        layer.addAnimation_forKey(&animation, Some(&key));
    }
}

/// A text layer for one line of `style`, sized to it.
pub struct Line {
    pub layer: Retained<CATextLayer>,
    pub style: TextStyle,
    /// As drawn: its text's, or less once [`limit`](Self::limit)ed.
    pub size: CGSize,
    /// Its text's whole size.
    natural: CGSize,
    /// How much higher and lower than its font the line reaches, as the
    /// layer draws it: an emoji's font stands taller than the text's, and
    /// lowers the line's baseline in the layer by as much.
    reach: (f64, f64),
    /// What it was last set to, to cut it again.
    text: String,
    color: Option<Retained<NSColor>>,
}

/// How much higher and lower than `font` the line `string` reaches as
/// Core Text lays it out, a text layer's way (an emoji's font in it): 0
/// for a line all in `font`.
fn reach(string: &NSAttributedString, font: &NSFont) -> (f64, f64) {
    // SAFETY: NSAttributedString is toll-free bridged to CFAttributedString.
    let bridged: &CFAttributedString =
        unsafe { &*(string as *const NSAttributedString).cast::<CFAttributedString>() };
    // SAFETY: a valid attributed string; the bounds are written to locals.
    let line = unsafe { CTLine::with_attributed_string(bridged) };
    let (mut ascent, mut descent, mut leading) = (0.0, 0.0, 0.0);
    // SAFETY: valid pointers to the three locals.
    unsafe { line.typographic_bounds(&mut ascent, &mut descent, &mut leading) };
    let above = (ascent - font.ascender()).max(0.0).ceil();
    let below = (descent + font.descender()).max(0.0).ceil();
    (above, below)
}

impl Line {
    pub fn new(style: TextStyle) -> Line {
        let layer = CATextLayer::new();
        layer.setWrapped(false);
        Line {
            layer,
            style,
            size: CGSize::ZERO,
            natural: CGSize::ZERO,
            reach: (0.0, 0.0),
            text: String::new(),
            color: None,
        }
    }

    /// Sets the text and its color; the size follows.
    pub fn set(&mut self, text: &str, palette: &Palette, color: Token) {
        self.set_rgb(text, palette.rgb(color));
    }

    /// As [`Line::set`], in a color of its own rather than a role's.
    pub fn set_rgb(&mut self, text: &str, color: crate::ui::design::color::Rgb) {
        let color = color.ns();
        let string = self.style.attributed(text, &color);
        let size = string.size();
        self.size = CGSize::new(size.width.ceil(), size.height.ceil());
        self.natural = self.size;
        self.reach = reach(&string, &self.style.font());
        self.text = text.to_string();
        self.color = Some(color);
        quietly(|| {
            // SAFETY: a text layer takes an attributed string.
            unsafe { self.layer.setString(Some(&string)) };
            self.layer
                .setBounds(CGRect::new(CGPoint::ZERO, self.drawn()));
        });
    }

    /// The layer's size: the line's, and what an emoji reaches past it.
    fn drawn(&self) -> CGSize {
        let (above, below) = self.reach;
        CGSize::new(self.size.width, self.size.height + above + below)
    }

    /// Cuts the line at its end, with an ellipsis, past `width` (and
    /// gives it back its whole text when it has the room again).
    pub fn limit(&mut self, width: f64) {
        let Some(color) = self.color.clone() else {
            return;
        };
        let width = width.max(0.0).floor();
        let fits = |text: &str| self.style.attributed(text, &color).size().width.ceil() <= width;
        let shown = if self.natural.width <= width {
            self.text.clone()
        } else {
            // The longest start of the text that fits with its ellipsis.
            let chars: Vec<char> = self.text.chars().collect();
            let cut = |n: usize| format!("{}…", chars[..n].iter().collect::<String>().trim_end());
            let (mut low, mut high) = (0, chars.len());
            while low < high {
                let mid = (low + high).div_ceil(2);
                if fits(&cut(mid)) {
                    low = mid;
                } else {
                    high = mid - 1;
                }
            }
            if low == 0 { String::new() } else { cut(low) }
        };
        let string = self.style.attributed(&shown, &color);
        let size = string.size();
        self.size = CGSize::new(
            size.width.ceil(),
            size.height.ceil().max(self.natural.height),
        );
        self.reach = reach(&string, &self.style.font());
        quietly(|| {
            // SAFETY: a text layer takes an attributed string.
            unsafe { self.layer.setString(Some(&string)) };
            self.layer
                .setBounds(CGRect::new(CGPoint::ZERO, self.drawn()));
        });
    }

    /// Places the line with its left edge at `x` and its capitals centered
    /// on `mid_y` (y-up).
    pub fn place(&self, x: f64, mid_y: f64) {
        let font = self.style.font();
        let baseline = mid_y - font.capHeight() / 2.0;
        // The layer draws its first line's baseline one ascender below its
        // top: the tallest of its fonts' (an emoji's), so the same baseline
        // as a line without one.
        let top = baseline + font.ascender() + self.reach.0;
        let drawn = self.drawn();
        quietly(|| {
            self.layer.setFrame(CGRect::new(
                CGPoint::new(x.round(), top - drawn.height),
                drawn,
            ))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::design::typography::Role;

    #[test]
    fn a_line_with_an_emoji_reaches_past_its_font_and_one_without_does_not() {
        let style = Role::Body.style();
        let font = style.font();
        let black = NSColor::blackColor();
        let plain = reach(&style.attributed("Call the garage", &black), &font);
        assert_eq!(plain, (0.0, 0.0));
        for text in [
            "Call the garage \u{1F4DE}",
            "\u{1F1EB}\u{1F1F7}",
            "Sun \u{2600}\u{FE0F}",
        ] {
            let (above, below) = reach(&style.attributed(text, &black), &font);
            assert!(above > 0.0 && below > 0.0, "{text}: {above} {below}");
        }
    }
}
