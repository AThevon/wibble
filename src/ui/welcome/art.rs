//! The welcome's drawing, in cut paper like the rest of the window: the
//! wibble on screen in two dimensions, in the colours of the theme it
//! wears: the jelly (its gumdrop body, the porthole through it, its eyes,
//! cheeks, freckles, antenna and loop) or the caillou (a rounded stone, its
//! speckles, the geode on its top with its agate rim and three crystals,
//! its eyes, blush, little arms and legs) or the tiggy (a round tiger cub,
//! its ears, stripes, cream muzzle and belly, whiskers, a smirk, little
//! arms and legs and a striped tail curling up) or the melow (a round
//! melon, its stripes or netting, big sunglasses with a sunset in them, brows
//! over them, a relaxed smile, its curly stem and leaf, its hands behind
//! its head and its little feet) or the sprig (a round-bellied clay pot,
//! its rolled rim and painted band, a sweet face on its front, stubby
//! arms and legs, three big round leaves and a closed bud on a stem out
//! of its soil); the egg it hatches from
//! ([`hatch`]: a cream egg, for the caillou a stone nodule cracking open
//! like a geode, the caillou climbing out without a stretch, for the tiggy
//! a striped egg it claws open from inside and pounces out of, for the
//! melow an egg with a retro sunset on it that splits along a lazy wave,
//! the melow rising out of it unhurried, for the sprig a seed, striped
//! like a sunflower's, whose coat splits along its seam as the sprig
//! sprouts up out of it, stretching), a small pocket of
//! cards over its head for the modes, a big pebble with an icon for a
//! permission, and ripples round it for "click me". Flat colours and
//! crisp shadows, never a gradient or a blur.
//!
//! Everything is drawn in a box of [`BOX`] units, y up, scaled to the
//! view and centered in it; the paths are built again when the view
//! changes size, so they stay sharp.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_core_foundation::{CFRetained, CGFloat, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};
use objc2_foundation::{NSArray, NSNumber, NSRect, NSString, NSValue};
use objc2_quartz_core::{
    CABasicAnimation, CAKeyframeAnimation, CALayer, CAMediaTiming, CAShapeLayer, CATransaction,
    CATransform3D, NSValueCATransform3DAdditions, kCALineCapRound, kCALineJoinRound,
};

use super::hatch::{self, Part, Pose};
use super::screen::{Sample, Standing};
use crate::creature::kind;
use crate::creature::palette::{Palette as Colours, THEMES};
use crate::ui::design::color::Rgb;
use crate::ui::design::habitat;
use crate::ui::design::icons::Icon;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::spring::Spring;
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::skin::{self, Line};

/// The drawing's box, in units.
pub const BOX: (f64, f64) = (160.0, 150.0);
/// The egg's shell, and its shadow.
const SHELL: Rgb = Rgb::hex(0xFFF3DC);
const SHELL_CAST: Rgb = Rgb::hex(0xE6D2AE);
/// The egg's size, its crack's height over its middle.
const EGG: (f64, f64) = (68.0, 88.0);
const CRACK_AT: f64 = 6.0;
/// When the pointer clicks the jelly, from its coming in: the pocket pops
/// out right after.
const CLICK_AT: f64 = 0.62;
/// The most cards the pocket's drawing holds: as many as a pocket does.
pub const CARDS: usize = 20;
/// A card of that pocket at full size, and the gap between two: three
/// across fill the drawing's width.
const CARD: (f64, f64) = (48.0, 30.0);
const CARD_GAP: f64 = 5.0;
/// Where the pocket's lowest row ends over the wibble's head, from its
/// feet, at full size; the wibble's scale under a pocket at full size.
const POCKET_OVER: f64 = 76.0;
const POCKET_FEET: f64 = 8.0;
const POCKET_WIBBLE: f64 = 0.6;
/// The least a crowded pocket shrinks to, the wibble with it: tiny, but
/// still a pocket of cards over a wibble.
const POCKET_LEAST: f64 = 0.38;

/// How much a pocket of `cards` in `columns` shrinks, the wibble under it
/// too, from 1 (up to six cards, full size): enough for it all to fit in
/// the drawing, and a little more with each card past six, for the fun
/// of it, down to [`POCKET_LEAST`].
pub fn pocket_fit(cards: usize, columns: usize) -> f64 {
    if cards == 0 {
        return 1.0;
    }
    let columns = columns.max(1);
    let rows = cards.div_ceil(columns) as f64;
    let columns = columns as f64;
    let width = columns * CARD.0 + (columns - 1.0) * CARD_GAP;
    let height = rows * CARD.1 + (rows - 1.0) * CARD_GAP;
    let across = (BOX.0 - 4.0) / width;
    let up = (BOX.1 - 4.0 - POCKET_FEET) / (POCKET_OVER + height);
    let crowd = 1.0 / (1.0 + 0.07 * cards.saturating_sub(6) as f64);
    across.min(up).min(crowd).clamp(POCKET_LEAST, 1.0)
}

/// Which part of a pose a layer follows.
type PartOf = fn(&Pose) -> Part;

/// Which wibble the drawing shows: the kind on screen's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Figure {
    Jelly,
    Caillou,
    Melow,
    Sprig,
    Tiggy,
}

impl Figure {
    fn current() -> Figure {
        let creature = habitat::current().creature;
        if creature.eq_ignore_ascii_case(kind::CAILLOU.id) {
            Figure::Caillou
        } else if creature.eq_ignore_ascii_case(kind::TIGGY.id) {
            Figure::Tiggy
        } else if creature.eq_ignore_ascii_case(kind::MELOW.id) {
            Figure::Melow
        } else if creature.eq_ignore_ascii_case(kind::SPRIG.id) {
            Figure::Sprig
        } else {
            Figure::Jelly
        }
    }

    /// The egg's two halves in the hatch's pose: the melow's, a big round
    /// melon rising where the top was, and the sprig's seed, its leaves
    /// sprouting through it, toss the top well off to the side and fade
    /// both before its head or its feet reach them.
    fn shell(self, pose: &Pose) -> (Part, Part) {
        if !matches!(self, Figure::Melow | Figure::Sprig) {
            return (pose.top, pose.bottom);
        }
        // Seconds since the split: the top flies off 46 points a second.
        let u = pose.top.dx / 46.0;
        let mut top = pose.top;
        top.dx *= 4.0;
        top.dy *= 0.6;
        top.turn *= 1.6;
        top.alpha *= 1.0 - fade(u, 0.01, 0.08);
        let mut bottom = pose.bottom;
        bottom.alpha *= 1.0 - fade(u, 0.0, 0.07);
        (top, bottom)
    }

    /// Its part of the hatch's pose.
    fn part(self, pose: &Pose) -> Part {
        match self {
            Figure::Jelly => pose.jelly,
            Figure::Caillou => stone(pose.jelly),
            Figure::Tiggy => pounce(pose.jelly),
            Figure::Melow => chill(pose.jelly),
            Figure::Sprig => sprout(pose.jelly),
        }
    }
}

/// The colours of the kind on screen's colour `theme` (its eight slots,
/// then its two extra: the caillou's agate rim and geode bowl, the
/// tiggy's whiskers and cream).
fn colours_of(theme: usize) -> (Colours, [[u8; 3]; 2]) {
    match kind::of(habitat::current().creature) {
        Some(kind) if !kind.variants.is_empty() => {
            let variant = &kind.variants[theme.min(kind.variants.len() - 1)];
            (variant.palette, variant.extra)
        }
        _ => (THEMES[theme.min(THEMES.len() - 1)].1, [[0; 3]; 2]),
    }
}

/// The dot that stands for colour `theme` of the kind on screen: the
/// jelly's body, the caillou's crystals (its stones are all grey), the
/// tiggy's coat; the melow's its theme's accent in `mode`, the swatch the
/// settings show for it (its rinds, two greens and a beige, would not tell
/// its themes apart there).
pub fn dot(theme: usize, mode: palette::Mode) -> Rgb {
    let (colours, _) = colours_of(theme);
    let c = match Figure::current() {
        Figure::Melow => {
            return palette::Palette::new(habitat::current(), theme, mode).rgb(Token::Accent);
        }
        Figure::Jelly | Figure::Tiggy | Figure::Sprig => colours.body,
        Figure::Caillou => colours.lining,
    };
    Rgb {
        r: c[0],
        g: c[1],
        b: c[2],
    }
}

/// 0 under `from`, 1 over `to`, smooth between.
fn fade(x: f64, from: f64, to: f64) -> f64 {
    let k = ((x - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A part of the hatch for a stone: it hops and tips, but its squash and
/// stretch are a fifth of the jelly's.
fn stone(part: Part) -> Part {
    Part {
        sx: 1.0 + (part.sx - 1.0) * 0.2,
        sy: 1.0 + (part.sy - 1.0) * 0.2,
        ..part
    }
}

/// A part of the hatch for a cub: it pounces out, half again as high,
/// leaning into its leap, with half the jelly's squash and stretch.
fn pounce(part: Part) -> Part {
    Part {
        dy: part.dy * 1.5,
        turn: part.turn - 0.004 * part.dy.max(0.0),
        sx: 1.0 + (part.sx - 1.0) * 0.5,
        sy: 1.0 + (part.sy - 1.0) * 0.5,
        ..part
    }
}

/// A part of the hatch for a melow: in no hurry, it rises out a little
/// lower than the jelly hops, leaning back as it goes, with half its
/// squash and stretch.
fn chill(part: Part) -> Part {
    Part {
        dy: part.dy * 0.65,
        turn: part.turn + 0.004 * part.dy.max(0.0),
        sx: 1.0 + (part.sx - 1.0) * 0.5,
        sy: 1.0 + (part.sy - 1.0) * 0.5,
        ..part
    }
}

/// A part of the hatch for a sprig: it sprouts up out of its seed rather
/// than hops, stretching taller than the jelly does and hardly squashing
/// (a stalk, not a jelly), a little lower.
fn sprout(part: Part) -> Part {
    Part {
        dy: part.dy * 0.7,
        sx: 1.0 + (part.sx - 1.0).min(0.0) * 0.6 + (part.sx - 1.0).max(0.0) * 0.25,
        sy: 1.0 + (part.sy - 1.0).max(0.0) * 1.3 + (part.sy - 1.0).min(0.0) * 0.3,
        ..part
    }
}

/// What the drawing shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// The egg, hatching (or hatched, once played).
    Hatch,
    /// The jelly alone.
    Jelly,
    /// The jelly under a pocket of this many cards (0 to [`CARDS`]): what
    /// each says is set apart ([`Art::set_samples`]). A cursor clicks the
    /// jelly first, and the pocket pops out of its head.
    Pocket(usize),
    /// A permission: its icon on a big pebble, the jelly beside it.
    Badge(Icon, Standing),
    /// The jelly with ripples round it: click me.
    Wave,
}

/// Where the jelly stands for a scene: its feet, in units, and its scale.
fn stance(scene: Scene) -> ((f64, f64), f64) {
    match scene {
        Scene::Hatch | Scene::Jelly | Scene::Wave => ((80.0, 22.0), 1.0),
        Scene::Pocket(_) => ((80.0, POCKET_FEET), POCKET_WIBBLE),
        Scene::Badge(..) => ((130.0, 8.0), 0.42),
    }
}

/// A path built in units, scaled to points about an origin, y up.
struct Pen {
    path: CFRetained<CGMutablePath>,
    k: f64,
}

impl Pen {
    fn new(k: f64) -> Pen {
        Pen {
            path: CGMutablePath::new(),
            k,
        }
    }

    fn m(&self, x: f64, y: f64) -> &Pen {
        // SAFETY: a null transform is the identity; the path is live.
        unsafe {
            CGMutablePath::move_to_point(Some(&self.path), std::ptr::null(), x * self.k, y * self.k)
        };
        self
    }

    fn l(&self, x: f64, y: f64) -> &Pen {
        // SAFETY: as `m`.
        unsafe {
            CGMutablePath::add_line_to_point(
                Some(&self.path),
                std::ptr::null(),
                x * self.k,
                y * self.k,
            )
        };
        self
    }

    fn q(&self, cx: f64, cy: f64, x: f64, y: f64) -> &Pen {
        let k = self.k;
        // SAFETY: as `m`.
        unsafe {
            CGMutablePath::add_quad_curve_to_point(
                Some(&self.path),
                std::ptr::null(),
                cx * k,
                cy * k,
                x * k,
                y * k,
            )
        };
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn c(&self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) -> &Pen {
        let k = self.k;
        // SAFETY: as `m`.
        unsafe {
            CGMutablePath::add_curve_to_point(
                Some(&self.path),
                std::ptr::null(),
                c1x * k,
                c1y * k,
                c2x * k,
                c2y * k,
                x * k,
                y * k,
            )
        };
        self
    }

    fn z(&self) -> &Pen {
        CGMutablePath::close_subpath(Some(&self.path));
        self
    }

    fn ellipse(&self, cx: f64, cy: f64, w: f64, h: f64) -> &Pen {
        let k = self.k;
        let rect = CGRect::new(
            CGPoint::new((cx - w / 2.0) * k, (cy - h / 2.0) * k),
            CGSize::new(w * k, h * k),
        );
        // SAFETY: as `m`.
        unsafe { CGMutablePath::add_ellipse_in_rect(Some(&self.path), std::ptr::null(), rect) };
        self
    }

    fn poly(&self, points: &[(f64, f64)], closed: bool) -> &Pen {
        for (i, &(x, y)) in points.iter().enumerate() {
            if i == 0 {
                self.m(x, y);
            } else {
                self.l(x, y);
            }
        }
        if closed {
            self.z();
        }
        self
    }

    /// The mouse pointer, its tip at the origin, pointing up and left.
    fn arrow(&self) -> &Pen {
        let points = [
            (0.0, 0.0),
            (0.0, -12.0),
            (2.8, -9.2),
            (5.0, -14.0),
            (7.2, -13.0),
            (5.0, -8.4),
            (8.6, -8.4),
        ];
        self.poly(&points, true)
    }

    fn done(&self) -> CFRetained<CGPath> {
        CFRetained::from(&*self.path as &CGPath)
    }
}

/// What a card of the pocket says in the drawing: its module's icon, its
/// title, and a made-up reading.
struct CardLabel {
    icon: Option<Retained<CALayer>>,
    title: Line,
    reading: Line,
}

impl CardLabel {
    fn new() -> CardLabel {
        CardLabel {
            icon: None,
            title: Line::new(Role::Small.style()),
            reading: Line::new(Role::BodyStrong.style()),
        }
    }
}

/// `role`'s style, `scale` times its size.
fn scaled(role: Role, scale: f64) -> TextStyle {
    let style = role.style();
    TextStyle {
        size: style.size * scale,
        line_height: style.line_height * scale,
        ..style
    }
}

/// A layer that only places what it holds: zero-sized, at its anchor.
fn group() -> Retained<CALayer> {
    let layer = CALayer::new();
    layer.setBounds(CGRect::ZERO);
    layer
}

fn shape() -> Retained<CAShapeLayer> {
    let layer = CAShapeLayer::new();
    layer.setLineCap(unsafe { kCALineCapRound });
    layer.setLineJoin(unsafe { kCALineJoinRound });
    layer
}

/// A part's place as a transform about its anchor, `k` points a unit and
/// `scale` more on both axes.
fn transform(part: &Part, k: f64, scale: f64) -> CATransform3D {
    let (sin, cos) = part.turn.sin_cos();
    let (sx, sy) = (part.sx * scale, part.sy * scale);
    CATransform3D {
        m11: (sx * cos) as CGFloat,
        m12: (sx * sin) as CGFloat,
        m13: 0.0,
        m14: 0.0,
        m21: (-sy * sin) as CGFloat,
        m22: (sy * cos) as CGFloat,
        m23: 0.0,
        m24: 0.0,
        m31: 0.0,
        m32: 0.0,
        m33: 1.0,
        m34: 0.0,
        m41: (part.dx * k) as CGFloat,
        m42: (part.dy * k) as CGFloat,
        m43: 0.0,
        m44: 1.0,
    }
}

/// The jelly's layers, drawn about its feet.
struct Jelly {
    root: Retained<CALayer>,
    cast: Retained<CAShapeLayer>,
    /// The tiggy's only, behind its body: its tail and the tail's stripes,
    /// its ears and their insides.
    tail: Retained<CAShapeLayer>,
    tail_stripes: Retained<CAShapeLayer>,
    ears: Retained<CAShapeLayer>,
    ears_inner: Retained<CAShapeLayer>,
    feet: Retained<CAShapeLayer>,
    nubs: Retained<CAShapeLayer>,
    body: Retained<CAShapeLayer>,
    lining: Retained<CAShapeLayer>,
    hole: Retained<CAShapeLayer>,
    freckles: Retained<CAShapeLayer>,
    cheeks: Retained<CAShapeLayer>,
    mouth: Retained<CAShapeLayer>,
    stem: Retained<CAShapeLayer>,
    loop_: Retained<CAShapeLayer>,
    /// The tiggy's only, in front: its nose and whiskers.
    nose: Retained<CAShapeLayer>,
    whiskers: Retained<CAShapeLayer>,
    /// Each eye about its middle (it blinks): white, iris, pupil, shine.
    eyes: [Retained<CALayer>; 2],
    whites: [Retained<CAShapeLayer>; 2],
    irises: [Retained<CAShapeLayer>; 2],
    pupils: [Retained<CAShapeLayer>; 2],
    shines: [Retained<CAShapeLayer>; 2],
}

/// The jelly's eyes, in units about its feet.
const EYES: [(f64, f64); 2] = [(-14.0, 60.0), (14.0, 60.0)];
/// The caillou's, lower on its stone and a little apart.
const STONE_EYES: [(f64, f64); 2] = [(-13.0, 46.0), (15.0, 46.0)];
/// The tiggy's, over its muzzle.
const CUB_EYES: [(f64, f64); 2] = [(-14.0, 54.0), (14.0, 54.0)];
/// The sprig's, on its pot's front.
const SPRIG_EYES: [(f64, f64); 2] = [(-13.0, 33.0), (13.0, 33.0)];
/// The melow's sunglasses' lenses, where its eyes would be (the eyes'
/// layers draw them: a lens, the sunset in it, its horizon and two bars
/// of light).
const LENSES: [(f64, f64); 2] = [(-16.5, 49.0), (16.5, 49.0)];

impl Jelly {
    fn new() -> Jelly {
        let root = group();
        let make = |parent: &CALayer| {
            let layer = shape();
            parent.addSublayer(&layer);
            layer
        };
        let cast = make(&root);
        let tail = make(&root);
        let tail_stripes = make(&root);
        let ears = make(&root);
        let ears_inner = make(&root);
        let feet = make(&root);
        let nubs = make(&root);
        let body = make(&root);
        let lining = make(&root);
        let hole = make(&root);
        let freckles = make(&root);
        let cheeks = make(&root);
        let mouth = make(&root);
        let stem = make(&root);
        let loop_ = make(&root);
        let nose = make(&root);
        let whiskers = make(&root);
        let eye = || {
            let eye = group();
            root.addSublayer(&eye);
            eye
        };
        let eyes = [eye(), eye()];
        let whites = [make(&eyes[0]), make(&eyes[1])];
        let irises = [make(&eyes[0]), make(&eyes[1])];
        let pupils = [make(&eyes[0]), make(&eyes[1])];
        let shines = [make(&eyes[0]), make(&eyes[1])];
        Jelly {
            root,
            cast,
            tail,
            tail_stripes,
            ears,
            ears_inner,
            feet,
            nubs,
            body,
            lining,
            hole,
            freckles,
            cheeks,
            mouth,
            stem,
            loop_,
            nose,
            whiskers,
            eyes,
            whites,
            irises,
            pupils,
            shines,
        }
    }

    /// The paths of `figure`, `k` points a unit, about its feet (x from
    /// -50 to 50).
    fn shape(&self, k: f64, figure: Figure) {
        // The tiggy's own parts are none of the others'; the melow draws
        // its arms, frame and brows in some of them.
        skin::quietly(|| {
            self.tail_stripes.setHidden(figure != Figure::Tiggy);
            for layer in [&self.ears, &self.ears_inner] {
                layer.setHidden(!matches!(figure, Figure::Tiggy | Figure::Sprig));
            }
            for layer in [&self.tail, &self.nose, &self.whiskers] {
                layer.setHidden(!matches!(
                    figure,
                    Figure::Tiggy | Figure::Melow | Figure::Sprig
                ));
            }
            self.hole
                .setHidden(matches!(figure, Figure::Tiggy | Figure::Melow));
            // Only the tiggy's coat is ever edged.
            for layer in [&self.body, &self.ears, &self.nubs, &self.feet] {
                layer.setStrokeColor(None);
            }
        });
        match figure {
            Figure::Caillou => return self.shape_stone(k),
            Figure::Tiggy => return self.shape_cub(k),
            Figure::Melow => return self.shape_melon(k),
            Figure::Sprig => return self.shape_sprig(k),
            Figure::Jelly => {}
        }
        let body = |dy: f64| {
            let pen = Pen::new(k);
            pen.m(-36.0, 10.0 + dy)
                .l(36.0, 10.0 + dy)
                .q(42.0, 10.0 + dy, 42.0, 18.0 + dy)
                .c(42.0, 52.0 + dy, 26.0, 84.0 + dy, 0.0, 84.0 + dy)
                .c(-26.0, 84.0 + dy, -42.0, 52.0 + dy, -42.0, 18.0 + dy)
                .q(-42.0, 10.0 + dy, -36.0, 10.0 + dy)
                .z();
            pen.done()
        };
        skin::quietly(|| {
            self.cast.setPath(Some(&body(-3.0)));
            self.body.setPath(Some(&body(0.0)));
            let feet = Pen::new(k);
            feet.ellipse(-20.0, 8.0, 22.0, 12.0)
                .ellipse(20.0, 8.0, 22.0, 12.0);
            self.feet.setPath(Some(&feet.done()));
            let nubs = Pen::new(k);
            nubs.ellipse(-44.0, 36.0, 10.0, 15.0)
                .ellipse(44.0, 36.0, 10.0, 15.0);
            self.nubs.setPath(Some(&nubs.done()));
            let lining = Pen::new(k);
            lining.ellipse(0.0, 36.0, 26.0, 26.0);
            self.lining.setPath(Some(&lining.done()));
            let hole = Pen::new(k);
            hole.ellipse(0.0, 36.0, 15.0, 15.0);
            self.hole.setPath(Some(&hole.done()));
            let freckles = Pen::new(k);
            for degrees in [200.0f64, 232.0, 270.0, 308.0, 340.0] {
                let (s, c) = degrees.to_radians().sin_cos();
                freckles.ellipse(21.0 * c, 36.0 + 21.0 * s, 3.4, 3.4);
            }
            self.freckles.setPath(Some(&freckles.done()));
            let cheeks = Pen::new(k);
            cheeks
                .ellipse(-26.0, 50.0, 12.0, 7.0)
                .ellipse(26.0, 50.0, 12.0, 7.0);
            self.cheeks.setPath(Some(&cheeks.done()));
            let mouth = Pen::new(k);
            mouth.m(-5.0, 53.0).q(0.0, 47.0, 5.0, 53.0);
            self.mouth.setPath(Some(&mouth.done()));
            self.mouth.setLineWidth(2.2 * k);
            let stem = Pen::new(k);
            stem.m(0.0, 83.0).c(1.0, 92.0, 6.0, 96.0, 7.0, 100.0);
            self.stem.setPath(Some(&stem.done()));
            self.stem.setLineWidth(3.6 * k);
            let ring = Pen::new(k);
            ring.ellipse(8.5, 105.5, 11.0, 11.0);
            self.loop_.setPath(Some(&ring.done()));
            self.loop_.setLineWidth(3.4 * k);
            for (i, &(x, y)) in EYES.iter().enumerate() {
                self.eyes[i].setPosition(CGPoint::new(x * k, y * k));
                let white = Pen::new(k);
                white.ellipse(0.0, 0.0, 15.0, 18.0);
                self.whites[i].setPath(Some(&white.done()));
                let iris = Pen::new(k);
                iris.ellipse(0.8, -1.2, 11.0, 11.0);
                self.irises[i].setPath(Some(&iris.done()));
                let pupil = Pen::new(k);
                pupil.ellipse(0.8, -1.2, 6.0, 6.0);
                self.pupils[i].setPath(Some(&pupil.done()));
                let shine = Pen::new(k);
                shine.ellipse(3.2, 2.6, 3.6, 3.6);
                self.shines[i].setPath(Some(&shine.done()));
            }
        });
    }

    /// The caillou's paths: a rounded stone a little wider on its left,
    /// the geode on its top (the rim, the bowl, three crystals rising out
    /// of it, their lit faces apart), speckles, eyes lower than the
    /// jelly's, a small smile, blush, two little arms and two stubby legs.
    fn shape_stone(&self, k: f64) {
        let body = |dy: f64| {
            let pen = Pen::new(k);
            pen.m(-32.0, 10.0 + dy)
                .l(30.0, 10.0 + dy)
                .q(44.0, 10.0 + dy, 44.0, 28.0 + dy)
                .c(44.0, 58.0 + dy, 28.0, 74.0 + dy, 2.0, 74.0 + dy)
                .c(-26.0, 74.0 + dy, -46.0, 60.0 + dy, -46.0, 30.0 + dy)
                .q(-46.0, 10.0 + dy, -32.0, 10.0 + dy)
                .z();
            pen.done()
        };
        // The crystals: (foot x, width, height, lean in units).
        let crystals = [
            (-8.0, 9.0, 20.0, -5.0),
            (3.0, 11.0, 28.0, 1.5),
            (13.0, 8.0, 17.0, 5.5),
        ];
        let foot = 69.0;
        skin::quietly(|| {
            self.cast.setPath(Some(&body(-3.0)));
            self.body.setPath(Some(&body(0.0)));
            let feet = Pen::new(k);
            feet.ellipse(-17.0, 8.0, 15.0, 12.0)
                .ellipse(17.0, 8.0, 15.0, 12.0);
            self.feet.setPath(Some(&feet.done()));
            let arms = Pen::new(k);
            arms.ellipse(-48.0, 30.0, 9.0, 14.0)
                .ellipse(46.0, 30.0, 9.0, 14.0);
            self.nubs.setPath(Some(&arms.done()));
            let rim = Pen::new(k);
            rim.ellipse(2.0, 70.0, 38.0, 11.0);
            self.lining.setPath(Some(&rim.done()));
            let bowl = Pen::new(k);
            bowl.ellipse(2.0, 70.5, 29.0, 6.5);
            self.hole.setPath(Some(&bowl.done()));
            let (fronts, lit) = (Pen::new(k), Pen::new(k));
            for (x, w, h, lean) in crystals {
                let tip = (x + lean, foot + h);
                let shoulder = foot + h * 0.68;
                fronts.poly(
                    &[
                        (x - w / 2.0, foot),
                        (x + w / 2.0, foot),
                        (x + w / 2.0 + lean * 0.68, shoulder),
                        tip,
                        (x - w / 2.0 + lean * 0.68, shoulder),
                    ],
                    true,
                );
                let ridge = x - w * 0.08;
                lit.poly(
                    &[
                        (x - w / 2.0, foot),
                        (ridge, foot),
                        (ridge + lean * 0.7, shoulder + h * 0.04),
                        tip,
                        (x - w / 2.0 + lean * 0.68, shoulder),
                    ],
                    true,
                );
            }
            // The fronts under their lit faces (the stem's layer is the
            // loop's below).
            self.stem.setPath(Some(&fronts.done()));
            self.stem.setLineWidth(0.0);
            self.loop_.setPath(Some(&lit.done()));
            self.loop_.setLineWidth(0.0);
            let speckles = Pen::new(k);
            for (x, y, d) in [
                (-30.0, 22.0, 3.0),
                (-22.0, 16.0, 2.2),
                (28.0, 20.0, 2.6),
                (34.0, 34.0, 2.0),
                (-36.0, 40.0, 2.2),
                (8.0, 18.0, 2.4),
                (24.0, 58.0, 2.0),
                (-20.0, 60.0, 2.4),
            ] {
                speckles.ellipse(x, y, d, d);
            }
            self.freckles.setPath(Some(&speckles.done()));
            let cheeks = Pen::new(k);
            cheeks
                .ellipse(-25.0, 37.0, 11.0, 6.0)
                .ellipse(28.0, 37.0, 11.0, 6.0);
            self.cheeks.setPath(Some(&cheeks.done()));
            let mouth = Pen::new(k);
            mouth.m(-2.0, 38.0).q(2.0, 34.5, 6.0, 38.0);
            self.mouth.setPath(Some(&mouth.done()));
            self.mouth.setLineWidth(2.0 * k);
            for (i, &(x, y)) in STONE_EYES.iter().enumerate() {
                self.eyes[i].setPosition(CGPoint::new(x * k, y * k));
                let white = Pen::new(k);
                white.ellipse(0.0, 0.0, 13.0, 14.5);
                self.whites[i].setPath(Some(&white.done()));
                let iris = Pen::new(k);
                iris.ellipse(0.6, -0.8, 10.0, 10.0);
                self.irises[i].setPath(Some(&iris.done()));
                let pupil = Pen::new(k);
                pupil.ellipse(0.6, -0.8, 5.4, 5.4);
                self.pupils[i].setPath(Some(&pupil.done()));
                let shine = Pen::new(k);
                shine.ellipse(2.8, 2.2, 3.2, 3.2);
                self.shines[i].setPath(Some(&shine.done()));
            }
        });
    }

    fn paint(
        &self,
        colours: &Colours,
        extra: [[u8; 3]; 2],
        paper: &objc2_core_graphics::CGColor,
        page: Rgb,
        figure: Figure,
    ) {
        match figure {
            Figure::Caillou => return self.paint_stone(colours, extra),
            Figure::Tiggy => return self.paint_cub(colours, extra, page),
            Figure::Melow => return self.paint_melon(colours, extra, page),
            Figure::Sprig => return self.paint_sprig(colours, extra, page),
            Figure::Jelly => {}
        }
        let rgb = |c: [u8; 3]| Rgb {
            r: c[0],
            g: c[1],
            b: c[2],
        };
        let body = rgb(colours.body);
        let feet = rgb(colours.feet);
        skin::quietly(|| {
            self.cast.setFillColor(Some(&feet.cg_alpha(0.3)));
            self.feet.setFillColor(Some(&feet.cg()));
            self.nubs.setFillColor(Some(&body.mix(feet, 0.18).cg()));
            self.body.setFillColor(Some(&body.cg()));
            self.lining.setFillColor(Some(&rgb(colours.lining).cg()));
            self.hole.setFillColor(Some(paper));
            self.freckles.setFillColor(Some(&rgb(colours.freckle).cg()));
            self.cheeks
                .setFillColor(Some(&rgb(colours.cheek).cg_alpha(0.85)));
            self.mouth.setFillColor(None);
            self.mouth.setStrokeColor(Some(&feet.cg()));
            self.stem.setFillColor(None);
            self.stem.setStrokeColor(Some(&body.mix(feet, 0.25).cg()));
            self.loop_.setFillColor(None);
            self.loop_.setStrokeColor(Some(&rgb(colours.loop_).cg()));
            for i in 0..2 {
                let iris = if i == 0 {
                    colours.iris_left
                } else {
                    colours.iris_right
                };
                self.whites[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
                self.irises[i].setFillColor(Some(&rgb(iris).cg()));
                self.pupils[i].setFillColor(Some(&feet.mix(Rgb::hex(0x000000), 0.4).cg()));
                self.shines[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
            }
        });
    }

    /// The caillou's colours: the stone and its speckles, the rim and the
    /// bowl, the crystals and their light, the arms and legs in their own
    /// colour, the smile and pupils in a deep shade of the stone.
    fn paint_stone(&self, colours: &Colours, extra: [[u8; 3]; 2]) {
        let rgb = |c: [u8; 3]| Rgb {
            r: c[0],
            g: c[1],
            b: c[2],
        };
        let body = rgb(colours.body);
        let limbs = rgb(colours.feet);
        let deep = rgb(colours.freckle).mix(Rgb::hex(0x000000), 0.45);
        skin::quietly(|| {
            self.cast.setFillColor(Some(&deep.cg_alpha(0.3)));
            self.feet.setFillColor(Some(&limbs.cg()));
            self.nubs.setFillColor(Some(&limbs.cg()));
            self.body.setFillColor(Some(&body.cg()));
            self.lining.setFillColor(Some(&rgb(extra[0]).cg()));
            self.hole.setFillColor(Some(&rgb(extra[1]).cg()));
            self.freckles.setFillColor(Some(&rgb(colours.freckle).cg()));
            self.cheeks
                .setFillColor(Some(&rgb(colours.cheek).cg_alpha(0.85)));
            self.mouth.setFillColor(None);
            self.mouth.setStrokeColor(Some(&deep.cg()));
            self.stem.setStrokeColor(None);
            self.stem.setFillColor(Some(&rgb(colours.lining).cg()));
            self.loop_.setStrokeColor(None);
            self.loop_.setFillColor(Some(&rgb(colours.loop_).cg()));
            for i in 0..2 {
                let iris = if i == 0 {
                    colours.iris_left
                } else {
                    colours.iris_right
                };
                self.whites[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
                self.irises[i].setFillColor(Some(&rgb(iris).cg()));
                self.pupils[i].setFillColor(Some(&deep.mix(Rgb::hex(0x000000), 0.4).cg()));
                self.shines[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
            }
        });
    }

    /// The tiggy's paths: one round mass of head and body, a little wider
    /// at its cheek ruffs, round ears, stripes on its brow and its sides,
    /// a cream muzzle of two puffs and a cream belly, a nose, a smirk
    /// (one corner up), whiskers, cat's eyes, blush, two little paws on
    /// its hips, two feet and a striped tail curling up behind it.
    fn shape_cub(&self, k: f64) {
        let body = |dy: f64| {
            let pen = Pen::new(k);
            pen.m(-22.0, 8.0 + dy)
                .l(22.0, 8.0 + dy)
                .c(37.0, 8.0 + dy, 45.0, 18.0 + dy, 45.0, 32.0 + dy)
                .c(45.0, 44.0 + dy, 47.0, 52.0 + dy, 41.0, 62.0 + dy)
                .c(35.0, 75.0 + dy, 20.0, 81.0 + dy, 0.0, 81.0 + dy)
                .c(-20.0, 81.0 + dy, -35.0, 75.0 + dy, -41.0, 62.0 + dy)
                .c(-47.0, 52.0 + dy, -45.0, 44.0 + dy, -45.0, 32.0 + dy)
                .c(-45.0, 18.0 + dy, -37.0, 8.0 + dy, -22.0, 8.0 + dy)
                .z();
            pen.done()
        };
        // A stripe: a wedge from (x0, y0) on an edge to its point at
        // (x1, y1), `w` wide at its root, its sides gently curved.
        let stripe = |pen: &Pen, (x0, y0): (f64, f64), (x1, y1): (f64, f64), w: f64| {
            let (dx, dy) = (x1 - x0, y1 - y0);
            let len = (dx * dx + dy * dy).sqrt().max(1e-6);
            let (nx, ny) = (-dy / len * w / 2.0, dx / len * w / 2.0);
            let mid = (x0 + dx * 0.5, y0 + dy * 0.5);
            pen.m(x0 + nx, y0 + ny)
                .q(mid.0 + nx * 0.8, mid.1 + ny * 0.8, x1, y1)
                .q(mid.0 - nx * 0.8, mid.1 - ny * 0.8, x0 - nx, y0 - ny)
                .z();
        };
        skin::quietly(|| {
            self.cast.setPath(Some(&body(-3.0)));
            self.body.setPath(Some(&body(0.0)));
            for layer in [&self.body, &self.ears, &self.nubs, &self.feet] {
                layer.setLineWidth(1.6 * k);
            }
            let tail = Pen::new(k);
            tail.m(30.0, 14.0)
                .c(50.0, 10.0, 60.0, 28.0, 55.0, 44.0)
                .c(52.0, 54.0, 43.0, 56.0, 43.0, 49.0);
            self.tail.setPath(Some(&tail.done()));
            self.tail.setLineWidth(7.5 * k);
            self.tail.setFillColor(None);
            self.tail_stripes.setPath(Some(&tail.done()));
            self.tail_stripes.setLineWidth(7.5 * k);
            self.tail_stripes.setFillColor(None);
            self.tail_stripes
                .setLineCap(unsafe { objc2_quartz_core::kCALineCapButt });
            let dashes: Vec<_> = [7.0, 5.5, 4.0, 5.0]
                .iter()
                .map(|d| NSNumber::new_f64(d * k))
                .collect();
            self.tail_stripes
                .setLineDashPattern(Some(&NSArray::from_retained_slice(&dashes)));
            self.tail_stripes.setLineDashPhase(-12.0 * k);
            let ears = Pen::new(k);
            ears.ellipse(-27.0, 75.0, 22.0, 21.0)
                .ellipse(27.0, 75.0, 22.0, 21.0);
            self.ears.setPath(Some(&ears.done()));
            let inner = Pen::new(k);
            inner
                .ellipse(-27.5, 77.0, 11.0, 10.0)
                .ellipse(27.5, 77.0, 11.0, 10.0);
            self.ears_inner.setPath(Some(&inner.done()));
            let feet = Pen::new(k);
            feet.ellipse(-17.0, 8.0, 19.0, 12.0)
                .ellipse(17.0, 8.0, 19.0, 12.0);
            self.feet.setPath(Some(&feet.done()));
            let paws = Pen::new(k);
            paws.ellipse(-44.0, 25.0, 13.0, 15.0)
                .ellipse(44.0, 25.0, 13.0, 15.0);
            self.nubs.setPath(Some(&paws.done()));
            // The cream: the belly, the muzzle's two puffs.
            let cream = Pen::new(k);
            cream
                .ellipse(0.0, 19.0, 36.0, 21.0)
                .ellipse(-7.0, 38.5, 17.0, 12.5)
                .ellipse(7.0, 38.5, 17.0, 12.5);
            self.lining.setPath(Some(&cream.done()));
            self.hole.setPath(None);
            let stripes = Pen::new(k);
            stripe(&stripes, (0.0, 81.5), (0.0, 69.0), 6.0);
            stripe(&stripes, (-10.0, 80.0), (-7.0, 70.5), 5.0);
            stripe(&stripes, (10.0, 80.0), (7.0, 70.5), 5.0);
            for side in [-1.0, 1.0] {
                stripe(&stripes, (side * 45.4, 30.0), (side * 33.0, 32.5), 5.0);
                stripe(&stripes, (side * 45.6, 45.0), (side * 33.5, 47.5), 5.0);
                stripe(&stripes, (side * 42.0, 17.0), (side * 33.0, 19.0), 4.0);
            }
            self.freckles.setPath(Some(&stripes.done()));
            let cheeks = Pen::new(k);
            cheeks
                .ellipse(-25.0, 43.0, 10.0, 5.5)
                .ellipse(25.0, 43.0, 10.0, 5.5);
            self.cheeks.setPath(Some(&cheeks.done()));
            let nose = Pen::new(k);
            nose.m(-4.2, 45.0)
                .q(0.0, 46.4, 4.2, 45.0)
                .q(4.4, 44.0, 0.9, 41.0)
                .q(0.0, 40.4, -0.9, 41.0)
                .q(-4.4, 44.0, -4.2, 45.0)
                .z();
            self.nose.setPath(Some(&nose.done()));
            // A smirk: the left corner level, the right one up.
            let mouth = Pen::new(k);
            mouth
                .m(0.0, 40.8)
                .l(0.0, 37.6)
                .m(-6.0, 36.0)
                .q(-3.0, 33.2, 0.0, 36.8)
                .q(4.0, 33.0, 8.5, 38.2);
            self.mouth.setPath(Some(&mouth.done()));
            self.mouth.setLineWidth(1.9 * k);
            let whiskers = Pen::new(k);
            for side in [-1.0, 1.0] {
                for (from, to) in [
                    ((13.0, 40.0), (33.0, 43.5)),
                    ((14.0, 37.5), (34.0, 37.5)),
                    ((13.0, 35.0), (31.0, 31.5)),
                ] {
                    whiskers.m(side * from.0, from.1).l(side * to.0, to.1);
                }
            }
            self.whiskers.setPath(Some(&whiskers.done()));
            self.whiskers.setLineWidth(1.3 * k);
            self.whiskers.setFillColor(None);
            self.stem.setPath(None);
            self.loop_.setPath(None);
            for (i, &(x, y)) in CUB_EYES.iter().enumerate() {
                self.eyes[i].setPosition(CGPoint::new(x * k, y * k));
                let white = Pen::new(k);
                white.ellipse(0.0, 0.0, 14.0, 15.0);
                self.whites[i].setPath(Some(&white.done()));
                let iris = Pen::new(k);
                iris.ellipse(0.6, -0.6, 11.0, 11.5);
                self.irises[i].setPath(Some(&iris.done()));
                // A cat's pupil: a tall oval.
                let pupil = Pen::new(k);
                pupil.ellipse(0.6, -0.6, 4.0, 8.0);
                self.pupils[i].setPath(Some(&pupil.done()));
                let shine = Pen::new(k);
                shine.ellipse(3.0, 2.6, 3.4, 3.4);
                self.shines[i].setPath(Some(&shine.done()));
            }
        });
    }

    /// The tiggy's colours: its coat, its stripes on it and on its tail,
    /// the cream muzzle and belly, the ears' insides in its skin, its
    /// nose, its whiskers, its blush and its eyes.
    /// A coat that melts into the page (midnight on a dark one) is edged
    /// with a lighter line of itself.
    fn paint_cub(&self, colours: &Colours, extra: [[u8; 3]; 2], page: Rgb) {
        let rgb = |c: [u8; 3]| Rgb {
            r: c[0],
            g: c[1],
            b: c[2],
        };
        let coat = rgb(colours.body);
        let stripe = rgb(colours.freckle);
        let deep = stripe.mix(Rgb::hex(0x000000), 0.35);
        let edge = (coat.contrast(page) < 1.6).then(|| coat.mix(Rgb::hex(0xFFFFFF), 0.2).cg());
        skin::quietly(|| {
            for layer in [&self.body, &self.ears, &self.nubs, &self.feet] {
                layer.setStrokeColor(edge.as_deref());
            }
            self.cast.setFillColor(Some(&deep.cg_alpha(0.25)));
            self.tail.setStrokeColor(Some(&coat.cg()));
            self.tail_stripes.setStrokeColor(Some(&stripe.cg()));
            self.ears.setFillColor(Some(&coat.cg()));
            self.ears_inner.setFillColor(Some(&rgb(colours.feet).cg()));
            self.feet.setFillColor(Some(&coat.mix(stripe, 0.12).cg()));
            self.nubs.setFillColor(Some(&coat.mix(stripe, 0.12).cg()));
            self.body.setFillColor(Some(&coat.cg()));
            self.lining.setFillColor(Some(&rgb(extra[1]).cg()));
            self.freckles.setFillColor(Some(&stripe.cg()));
            self.cheeks
                .setFillColor(Some(&rgb(colours.cheek).cg_alpha(0.7)));
            self.nose.setFillColor(Some(&rgb(colours.loop_).cg()));
            self.mouth.setFillColor(None);
            self.mouth.setStrokeColor(Some(&deep.cg()));
            self.whiskers
                .setStrokeColor(Some(&rgb(extra[0]).mix(deep, 0.25).cg()));
            for i in 0..2 {
                self.whites[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
                self.irises[i].setFillColor(Some(&rgb(colours.iris_left).cg()));
                self.pupils[i].setFillColor(Some(&deep.mix(Rgb::hex(0x000000), 0.5).cg()));
                self.shines[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
            }
        });
    }

    /// The melow's paths: a round melon a little wider than tall, its
    /// stripes running pole to pole and its netting (seen only where the
    /// rind has one), big flat-top wayfarer sunglasses (the frame and its
    /// bridge, the lenses with a sunset in each), brows over the frame, a
    /// relaxed smile a little higher on one side, blush, the curly stem
    /// and its leaf on top, its arms bent up behind its head (the elbows
    /// out) and its two flat little feet.
    fn shape_melon(&self, k: f64) {
        let (cy, rx, ry) = (42.0, 43.0, 37.0);
        let body = |dy: f64| {
            let pen = Pen::new(k);
            pen.ellipse(0.0, cy + dy, 2.0 * rx, 2.0 * ry);
            pen.done()
        };
        // The rind's edge at height y, from its middle.
        let half = |y: f64| rx * (1.0 - ((y - cy) / ry).powi(2)).max(0.0).sqrt();
        skin::quietly(|| {
            self.cast.setPath(Some(&body(-3.0)));
            self.body.setPath(Some(&body(0.0)));
            for layer in [&self.body, &self.ears, &self.nubs, &self.feet] {
                layer.setLineWidth(1.6 * k);
            }
            // Its arms, behind it: up from its sides, bent at the elbow
            // out past its head, the hands out of sight behind it.
            let arms = Pen::new(k);
            for side in [-1.0, 1.0] {
                arms.m(side * 38.0, 46.0)
                    .q(side * 47.0, 55.0, side * 52.0, 68.0)
                    .q(side * 41.0, 76.0, side * 27.0, 77.0);
            }
            self.tail.setPath(Some(&arms.done()));
            self.tail.setLineWidth(5.2 * k);
            self.tail.setFillColor(None);
            self.tail_stripes.setPath(None);
            self.ears.setPath(None);
            self.ears_inner.setPath(None);
            let feet = Pen::new(k);
            feet.ellipse(-16.0, 5.5, 22.0, 9.0)
                .ellipse(16.0, 5.5, 22.0, 9.0);
            self.feet.setPath(Some(&feet.done()));
            self.nubs.setPath(None);
            // The stripes: lenses pole to pole, bowing out with the rind.
            let stripes = Pen::new(k);
            for (x, w) in [
                (-31.0, 4.5),
                (-15.0, 5.0),
                (0.0, 5.0),
                (15.0, 5.0),
                (31.0, 4.5),
            ] {
                let bow = x * 0.32;
                stripes
                    .m(0.0 + x * 0.12, cy + ry - 0.5)
                    .c(
                        x + bow - w,
                        cy + ry * 0.55,
                        x + bow - w,
                        cy - ry * 0.55,
                        x * 0.12,
                        cy - ry + 0.5,
                    )
                    .c(
                        x + bow + w,
                        cy - ry * 0.55,
                        x + bow + w,
                        cy + ry * 0.55,
                        x * 0.12,
                        cy + ry - 0.5,
                    )
                    .z();
            }
            self.freckles.setPath(Some(&stripes.done()));
            // The netting: a few crossing threads over the rind.
            let net = Pen::new(k);
            for i in 0..6 {
                let y = cy - 26.0 + 10.4 * i as f64;
                let w = half(y) - 3.0;
                net.m(-w, y - 4.0).q(0.0, y + 4.0, w, y - 4.0);
            }
            for x in [-24.0, -8.0, 8.0, 24.0] {
                let top = cy + ry * (1.0 - (x / rx).powi(2)).max(0.0).sqrt() - 4.0;
                net.m(x, cy - (top - cy)).q(x * 1.35, cy, x, top);
            }
            self.lining.setPath(Some(&net.done()));
            self.lining.setLineWidth(1.3 * k);
            self.hole.setPath(None);
            let cheeks = Pen::new(k);
            cheeks
                .ellipse(-30.0, 31.5, 11.0, 6.0)
                .ellipse(30.0, 31.5, 11.0, 6.0);
            self.cheeks.setPath(Some(&cheeks.done()));
            // A relaxed smile, its right corner a little higher.
            let mouth = Pen::new(k);
            mouth.m(-7.0, 30.0).q(-1.0, 24.0, 8.0, 31.0);
            self.mouth.setPath(Some(&mouth.done()));
            self.mouth.setLineWidth(2.0 * k);
            // The stem curling out of its top, the leaf beside it.
            let stem = Pen::new(k);
            stem.m(0.0, cy + ry - 1.0)
                .c(0.0, 86.0, 4.0, 90.0, 8.0, 88.0)
                .c(12.0, 86.0, 9.0, 81.5, 6.0, 83.5);
            self.stem.setPath(Some(&stem.done()));
            self.stem.setLineWidth(3.4 * k);
            self.stem.setFillColor(None);
            let leaf = Pen::new(k);
            leaf.m(-1.0, cy + ry + 1.0)
                .c(-8.0, 86.0, -20.0, 88.0, -24.0, 84.0)
                .c(-18.0, 78.0, -7.0, 77.0, -1.0, cy + ry + 1.0)
                .z();
            self.loop_.setPath(Some(&leaf.done()));
            self.loop_.setLineWidth(0.0);
            // The frame: two big flat-top wayfarer rims, a thick brow bar
            // swept up at the outer corners, and the bridge. `out` is the
            // side away from the middle (-1 the left lens, 1 the right).
            let rim = |pen: &Pen, x: f64, y: f64, w: f64, h: f64, out: f64| {
                let (l, r, t, b) = (x - w / 2.0, x + w / 2.0, y + h / 2.0, y - h / 2.0);
                // The outer top corner a little higher than the inner.
                let (tl, tr) = if out < 0.0 {
                    (t + 1.2, t)
                } else {
                    (t, t + 1.2)
                };
                pen.m(l + 3.0, tl)
                    .l(r - 3.0, tr)
                    .q(r, tr, r, tr - 3.0)
                    .c(r, b + 5.0, r - 4.0, b, x, b)
                    .c(l + 4.0, b, l, b + 5.0, l, tl - 3.0)
                    .q(l, tl, l + 3.0, tl)
                    .z();
            };
            let frame = Pen::new(k);
            for &(x, y) in &LENSES {
                rim(&frame, x, y, 31.0, 21.0, x.signum());
            }
            frame
                .m(-4.0, 56.5)
                .l(4.0, 56.5)
                .l(4.0, 52.5)
                .l(-4.0, 52.5)
                .z();
            self.nose.setPath(Some(&frame.done()));
            self.nose.setLineWidth(0.0);
            // Brows over the frame, one a touch raised.
            let brows = Pen::new(k);
            brows
                .m(-24.0, 65.0)
                .q(-16.5, 68.5, -9.0, 65.5)
                .m(9.0, 66.0)
                .q(16.5, 70.0, 24.0, 66.5);
            self.whiskers.setPath(Some(&brows.done()));
            self.whiskers.setLineWidth(2.4 * k);
            self.whiskers.setFillColor(None);
            for (i, &(x, y)) in LENSES.iter().enumerate() {
                self.eyes[i].setPosition(CGPoint::new(x * k, y * k));
                let out = x.signum();
                // The lens, under the brow bar: the deep glass (the sea).
                let lens = Pen::new(k);
                rim(&lens, 0.0, -1.0, 24.5, 14.0, out);
                self.whites[i].setPath(Some(&lens.done()));
                // The sunset: a band over the horizon, the deep glass over
                // it up to the brow bar.
                let (l, r, h) = (-12.25, 12.25, -1.5);
                let sky = Pen::new(k);
                sky.m(l, h + 5.5).l(r, h + 5.5).l(r, h).l(l, h).z();
                self.irises[i].setPath(Some(&sky.done()));
                // The horizon, a line of gold, and a ripple of the sun
                // under it.
                let gold = Pen::new(k);
                gold.m(l + 0.6, h)
                    .l(r - 0.6, h)
                    .l(r - 0.8, h - 1.1)
                    .l(l + 0.8, h - 1.1)
                    .z();
                gold.m(-5.5, h - 3.2)
                    .l(5.5, h - 3.2)
                    .l(5.0, h - 4.0)
                    .l(-5.0, h - 4.0)
                    .z();
                self.pupils[i].setPath(Some(&gold.done()));
                // Two crisp bars of light across its upper corner.
                let bars = Pen::new(k);
                bars.m(-9.5, 0.5)
                    .l(-4.0, 6.0)
                    .l(-1.0, 6.0)
                    .l(-9.5, -2.5)
                    .z();
                bars.m(1.5, 6.0).l(3.2, 6.0).l(-6.0, -3.5).l(-7.7, -3.5).z();
                self.shines[i].setPath(Some(&bars.done()));
            }
            self.stem.setHidden(false);
        });
    }

    /// The melow's colours: its rind, stripes and netting, its blush, its
    /// limbs, its stem and brows, its leaf, its frame, mirror lenses with
    /// a sunset in them (flat bands: the deep glass, the sunset, a line of
    /// gold, bars of light). A rind that melts into the page (a honeydew on a
    /// light one, a watermelon on a dark one) is edged with a line of
    /// itself, darker or lighter than the page.
    fn paint_melon(&self, colours: &Colours, extra: [[u8; 3]; 2], page: Rgb) {
        let rgb = |c: [u8; 3]| Rgb {
            r: c[0],
            g: c[1],
            b: c[2],
        };
        let rind = rgb(colours.body);
        let limbs = rgb(colours.feet);
        let stem = rgb(colours.loop_);
        let deep = rgb(colours.freckle).mix(Rgb::hex(0x000000), 0.45);
        // Darker on a light page, lighter on a dark one.
        let edge = (rind.contrast(page) < 1.6).then(|| {
            if page.luminance() > 0.5 {
                rind.mix(deep, 0.3).cg()
            } else {
                rind.mix(Rgb::hex(0xFFFFFF), 0.25).cg()
            }
        });
        let lens = Rgb::hex(0x221A3E);
        skin::quietly(|| {
            self.body.setStrokeColor(edge.as_deref());
            self.feet.setStrokeColor(None);
            self.cast.setFillColor(Some(&deep.cg_alpha(0.25)));
            self.tail.setStrokeColor(Some(&limbs.cg()));
            self.feet.setFillColor(Some(&limbs.cg()));
            self.body.setFillColor(Some(&rind.cg()));
            self.freckles.setFillColor(Some(&rgb(colours.freckle).cg()));
            self.lining.setFillColor(None);
            self.lining
                .setStrokeColor(Some(&rgb(colours.lining).cg_alpha(0.9)));
            self.cheeks
                .setFillColor(Some(&rgb(colours.cheek).cg_alpha(0.75)));
            self.mouth.setFillColor(None);
            self.mouth.setStrokeColor(Some(&deep.cg()));
            self.stem.setStrokeColor(Some(&stem.cg()));
            self.loop_.setStrokeColor(None);
            self.loop_.setFillColor(Some(&rgb(extra[0]).cg()));
            self.nose.setFillColor(Some(&rgb(extra[1]).cg()));
            self.whiskers
                .setStrokeColor(Some(&stem.mix(Rgb::hex(0x000000), 0.2).cg()));
            for i in 0..2 {
                self.whites[i].setFillColor(Some(&lens.cg()));
                self.irises[i].setFillColor(Some(&Rgb::hex(0xF07A52).cg()));
                self.pupils[i].setFillColor(Some(&Rgb::hex(0xFFC85A).cg()));
                self.shines[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg_alpha(0.8)));
            }
        });
    }

    /// The sprig's paths: a round-bellied clay pot (its belly widest a
    /// little under its middle, its neck, its rolled rim with the soil
    /// in it, a painted band under the rim), a sweet face on its front
    /// (big eyes with their shine, blush, a small smile), stubby arms
    /// hanging at its sides, short legs and round feet; out of its soil
    /// three big round leaves with their veins (behind the rim: they grow
    /// in it) and a stem with a closed bud at its tip, its sepals cupping
    /// it.
    fn shape_sprig(&self, k: f64) {
        // The belly and neck, about the feet; the rim's back as an oval.
        let pot = |dy: f64| {
            let pen = Pen::new(k);
            pen.m(-24.0, 9.0 + dy)
                .c(-40.0, 11.0 + dy, -46.0, 26.0 + dy, -44.0, 38.0 + dy)
                .c(-42.0, 50.0 + dy, -36.0, 57.0 + dy, -32.0, 60.0 + dy)
                .l(32.0, 60.0 + dy)
                .c(36.0, 57.0 + dy, 42.0, 50.0 + dy, 44.0, 38.0 + dy)
                .c(46.0, 26.0 + dy, 40.0, 11.0 + dy, 24.0, 9.0 + dy)
                .z();
            pen.done()
        };
        skin::quietly(|| {
            self.cast.setPath(Some(&pot(-3.0)));
            let body = Pen::new(k);
            body.m(-24.0, 9.0)
                .c(-40.0, 11.0, -46.0, 26.0, -44.0, 38.0)
                .c(-42.0, 50.0, -36.0, 57.0, -32.0, 60.0)
                .l(32.0, 60.0)
                .c(36.0, 57.0, 42.0, 50.0, 44.0, 38.0)
                .c(46.0, 26.0, 40.0, 11.0, 24.0, 9.0)
                .z();
            body.ellipse(0.0, 69.5, 78.0, 13.0);
            self.body.setPath(Some(&body.done()));
            for layer in [&self.body, &self.ears, &self.nubs, &self.feet] {
                layer.setLineWidth(1.6 * k);
            }
            // The soil in the rim's mouth.
            let soil = Pen::new(k);
            soil.ellipse(0.0, 70.0, 66.0, 8.5);
            self.lining.setPath(Some(&soil.done()));
            self.lining.setLineWidth(0.0);
            // The rolled rim's front: a band bowing down with the mouth.
            let rim = Pen::new(k);
            rim.m(-39.0, 69.5)
                .q(0.0, 61.5, 39.0, 69.5)
                .q(41.5, 64.0, 37.0, 59.0)
                .q(0.0, 51.0, -37.0, 59.0)
                .q(-41.5, 64.0, -39.0, 69.5)
                .z();
            self.hole.setPath(Some(&rim.done()));
            // The painted band under the rim, following the belly.
            let band = Pen::new(k);
            band.m(-38.5, 50.0)
                .q(0.0, 41.0, 38.5, 50.0)
                .l(39.8, 45.6)
                .q(0.0, 36.6, -39.8, 45.6)
                .z();
            self.freckles.setPath(Some(&band.done()));
            // Its arms, behind it: out of its sides, hanging, a little
            // bent, the mittens round.
            let arms = Pen::new(k);
            for side in [-1.0, 1.0] {
                arms.m(side * 38.0, 36.0)
                    .q(side * 49.0, 32.0, side * 49.5, 19.0);
            }
            self.tail.setPath(Some(&arms.done()));
            self.tail.setLineWidth(6.4 * k);
            self.tail.setFillColor(None);
            self.tail_stripes.setPath(None);
            // Short legs and round feet. Each leg is wound the same way
            // as its foot, left to right, so where they overlap they fill
            // rather than cancel out.
            let feet = Pen::new(k);
            for side in [-1.0, 1.0] {
                let x = side * 15.0;
                feet.m(x - 4.5, 11.0)
                    .l(x - 4.5, 5.0)
                    .l(x + 4.5, 5.0)
                    .l(x + 4.5, 11.0)
                    .z();
                feet.ellipse(side * 16.0, 4.2, 19.0, 8.4);
            }
            self.feet.setPath(Some(&feet.done()));
            self.nubs.setPath(None);
            // Three big round leaves from the soil: left, right, then the
            // middle one in front of them; each from its foot round to its
            // tip and back.
            let leaves = Pen::new(k);
            let veins = Pen::new(k);
            for (foot, tip, wide) in [
                ((-3.0, 70.0), (-38.0, 93.0), 12.5),
                ((3.0, 70.0), (38.0, 91.0), 12.5),
                ((-1.0, 70.0), (-7.0, 104.5), 11.5),
            ] {
                let (fx, fy): (f64, f64) = foot;
                let (tx, ty): (f64, f64) = tip;
                let (dx, dy) = (tx - fx, ty - fy);
                let len = (dx * dx + dy * dy).sqrt();
                let (nx, ny) = (-dy / len * wide, dx / len * wide);
                leaves
                    .m(fx, fy)
                    .c(
                        fx + dx * 0.35 + nx * 1.25,
                        fy + dy * 0.35 + ny * 1.25,
                        fx + dx * 1.02 + nx * 0.85,
                        fy + dy * 1.02 + ny * 0.85,
                        tx,
                        ty,
                    )
                    .c(
                        fx + dx * 1.02 - nx * 0.85,
                        fy + dy * 1.02 - ny * 0.85,
                        fx + dx * 0.35 - nx * 1.25,
                        fy + dy * 0.35 - ny * 1.25,
                        fx,
                        fy,
                    )
                    .z();
                // Its midrib, and a vein off each side.
                veins.m(fx + dx * 0.25, fy + dy * 0.25).q(
                    fx + dx * 0.6 + nx * 0.08,
                    fy + dy * 0.6 + ny * 0.08,
                    fx + dx * 0.86,
                    fy + dy * 0.86,
                );
                for side in [-1.0, 1.0] {
                    veins.m(fx + dx * 0.5, fy + dy * 0.5).l(
                        fx + dx * 0.68 + side * nx * 0.48,
                        fy + dy * 0.68 + side * ny * 0.48,
                    );
                }
            }
            self.ears.setPath(Some(&leaves.done()));
            self.ears_inner.setPath(Some(&veins.done()));
            self.ears_inner.setLineWidth(1.4 * k);
            self.ears_inner.setFillColor(None);
            // The stem, up out of the soil between the leaves, to the bud.
            let stem = Pen::new(k);
            stem.m(1.0, 70.0).c(2.0, 84.0, 6.5, 94.0, 5.0, 102.0);
            self.stem.setPath(Some(&stem.done()));
            self.stem.setLineWidth(3.0 * k);
            self.stem.setFillColor(None);
            // The bud: a closed drop, its tip up, and its sepals.
            let bud = Pen::new(k);
            bud.m(5.0, 101.0)
                .c(-2.0, 102.5, -1.0, 110.5, 5.5, 115.5)
                .c(11.5, 110.5, 11.5, 102.5, 5.0, 101.0)
                .z();
            self.nose.setPath(Some(&bud.done()));
            self.nose.setLineWidth(0.0);
            let sepals = Pen::new(k);
            sepals
                .m(5.0, 100.0)
                .q(-0.5, 101.0, 0.0, 106.5)
                .q(2.8, 104.0, 5.0, 103.5)
                .q(7.4, 104.0, 10.2, 106.5)
                .q(10.6, 101.0, 5.0, 100.0)
                .z();
            self.loop_.setPath(Some(&sepals.done()));
            self.loop_.setLineWidth(0.0);
            self.whiskers.setPath(None);
            let cheeks = Pen::new(k);
            cheeks
                .ellipse(-25.0, 24.0, 11.0, 6.5)
                .ellipse(25.0, 24.0, 11.0, 6.5);
            self.cheeks.setPath(Some(&cheeks.done()));
            let mouth = Pen::new(k);
            mouth.m(-5.0, 23.0).q(0.0, 18.0, 5.0, 23.0);
            self.mouth.setPath(Some(&mouth.done()));
            self.mouth.setLineWidth(2.2 * k);
            for (i, &(x, y)) in SPRIG_EYES.iter().enumerate() {
                self.eyes[i].setPosition(CGPoint::new(x * k, y * k));
                let white = Pen::new(k);
                white.ellipse(0.0, 0.0, 13.0, 15.0);
                self.whites[i].setPath(Some(&white.done()));
                let iris = Pen::new(k);
                iris.ellipse(0.4, -0.8, 9.5, 10.5);
                self.irises[i].setPath(Some(&iris.done()));
                self.pupils[i].setPath(None);
                let shine = Pen::new(k);
                shine.ellipse(2.4, 2.0, 3.4, 3.4);
                self.shines[i].setPath(Some(&shine.done()));
            }
            self.stem.setHidden(false);
        });
    }

    /// The sprig's colours: its pot and its rim a shade lighter, the
    /// painted band, the soil, its limbs, its leaves with their veins a
    /// shade deeper, its stem and sepals, its bud in its flower's colour,
    /// eyes in its iris colour. A pot that melts into the page (dusk's
    /// charcoal on a dark one) is edged with a lighter line of itself.
    fn paint_sprig(&self, colours: &Colours, extra: [[u8; 3]; 2], page: Rgb) {
        let rgb = |c: [u8; 3]| Rgb {
            r: c[0],
            g: c[1],
            b: c[2],
        };
        let pot = rgb(colours.body);
        let limbs = rgb(colours.feet);
        let stem = rgb(colours.loop_);
        let leaf = rgb(extra[0]);
        let petal = rgb(extra[1]);
        let deep = pot.mix(Rgb::hex(0x000000), 0.5);
        let edge_of = |c: Rgb| {
            (c.contrast(page) < 1.6).then(|| {
                if page.luminance() > 0.5 {
                    c.mix(Rgb::hex(0x000000), 0.3).cg()
                } else {
                    c.mix(Rgb::hex(0xFFFFFF), 0.3).cg()
                }
            })
        };
        // A white flower on a light page, a dark pot on a dark one.
        let petal_edge = edge_of(petal);
        let pot_edge = edge_of(pot);
        skin::quietly(|| {
            self.cast.setFillColor(Some(&deep.cg_alpha(0.25)));
            self.body.setFillColor(Some(&pot.cg()));
            self.body.setStrokeColor(pot_edge.as_deref());
            self.hole
                .setFillColor(Some(&pot.mix(Rgb::hex(0xFFFFFF), 0.14).cg()));
            self.hole.setStrokeColor(pot_edge.as_deref());
            self.hole
                .setLineWidth(if pot_edge.is_some() { 1.2 } else { 0.0 });
            self.lining.setFillColor(Some(&rgb(colours.lining).cg()));
            self.freckles.setFillColor(Some(&rgb(colours.freckle).cg()));
            self.tail.setStrokeColor(Some(&limbs.cg()));
            self.feet.setFillColor(Some(&limbs.cg()));
            self.feet.setStrokeColor(None);
            self.ears.setFillColor(Some(&leaf.cg()));
            self.ears
                .setStrokeColor(Some(&leaf.mix(Rgb::hex(0x000000), 0.22).cg()));
            self.ears_inner
                .setStrokeColor(Some(&leaf.mix(Rgb::hex(0x000000), 0.22).cg()));
            self.stem.setStrokeColor(Some(&stem.cg()));
            self.loop_.setFillColor(Some(&stem.cg()));
            self.loop_.setStrokeColor(None);
            self.nose.setFillColor(Some(&petal.cg()));
            self.nose.setStrokeColor(petal_edge.as_deref());
            self.nose
                .setLineWidth(if petal_edge.is_some() { 1.2 } else { 0.0 });
            self.cheeks
                .setFillColor(Some(&rgb(colours.cheek).cg_alpha(0.8)));
            self.mouth.setFillColor(None);
            self.mouth.setStrokeColor(Some(&deep.cg()));
            for i in 0..2 {
                self.whites[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
                self.irises[i].setFillColor(Some(&rgb(colours.iris_left).cg()));
                self.shines[i].setFillColor(Some(&Rgb::hex(0xFFFFFF).cg()));
            }
        });
    }

    /// The eyes `blink` closed (0 open, 1 shut).
    fn blink(&self, blink: f64) {
        // Sunglasses do not blink.
        let blink = if Figure::current() == Figure::Melow {
            0.0
        } else {
            blink
        };
        let sy = (1.0 - 0.92 * blink).max(0.04);
        skin::quietly(|| {
            for eye in &self.eyes {
                eye.setTransform(transform(&Part { sy, ..Part::STILL }, 1.0, 1.0));
            }
        });
    }
}

/// The egg's layers, about its bottom.
struct Egg {
    /// Behind the jelly: the whole egg, its top and the crack.
    root: Retained<CALayer>,
    whole: Retained<CALayer>,
    whole_cast: Retained<CAShapeLayer>,
    whole_shell: Retained<CAShapeLayer>,
    whole_spots: Retained<CAShapeLayer>,
    /// In front of the jelly: the bottom it climbs out of.
    front: Retained<CALayer>,
    bottom: Retained<CALayer>,
    bottom_cast: Retained<CAShapeLayer>,
    bottom_shell: Retained<CAShapeLayer>,
    bottom_spots: Retained<CAShapeLayer>,
    /// About the crack's middle.
    top: Retained<CALayer>,
    top_cast: Retained<CAShapeLayer>,
    top_shell: Retained<CAShapeLayer>,
    top_spots: Retained<CAShapeLayer>,
    crack: Retained<CAShapeLayer>,
    /// The caillou's nodule only: the geode inside each half, seen as it
    /// splits (its agate rim, its dark bowl, its crystals).
    bottom_rim: Retained<CAShapeLayer>,
    bottom_bowl: Retained<CAShapeLayer>,
    bottom_crystals: Retained<CAShapeLayer>,
    top_rim: Retained<CAShapeLayer>,
    top_bowl: Retained<CAShapeLayer>,
    top_crystals: Retained<CAShapeLayer>,
}

/// The caillou's nodule: rounder than the egg, a little lumpy.
const NODULE: (f64, f64) = (80.0, 74.0);
/// The tiggy's egg: a little plumper than the jelly's.
const CUB_EGG: (f64, f64) = (74.0, 86.0);
/// The melow's egg, with a retro sunset on it: rounder, a melon's.
const SUN_EGG: (f64, f64) = (76.0, 86.0);
/// The sprig's seed: a sunflower seed, narrower than an egg, its top a point.
const SEED: (f64, f64) = (60.0, 92.0);
/// The geode's cut, seen a little from above: how tall its ellipse is.
const GEODE_CUT: f64 = 16.0;

impl Egg {
    fn new() -> Egg {
        let root = group();
        let whole = group();
        let front = group();
        let bottom = group();
        let top = group();
        root.addSublayer(&whole);
        front.addSublayer(&bottom);
        root.addSublayer(&top);
        let add = |parent: &CALayer| {
            let layer = shape();
            parent.addSublayer(&layer);
            layer
        };
        let whole_cast = add(&whole);
        let whole_shell = add(&whole);
        let whole_spots = add(&whole);
        let bottom_cast = add(&bottom);
        let bottom_shell = add(&bottom);
        let bottom_spots = add(&bottom);
        let top_cast = add(&top);
        let top_shell = add(&top);
        let top_spots = add(&top);
        let bottom_rim = add(&bottom);
        let bottom_bowl = add(&bottom);
        let bottom_crystals = add(&bottom);
        let top_rim = add(&top);
        let top_bowl = add(&top);
        let top_crystals = add(&top);
        let crack = add(&root);
        Egg {
            root,
            whole,
            whole_cast,
            whole_shell,
            whole_spots,
            front,
            bottom,
            bottom_cast,
            bottom_shell,
            bottom_spots,
            top,
            top_cast,
            top_shell,
            top_spots,
            crack,
            bottom_rim,
            bottom_bowl,
            bottom_crystals,
            top_rim,
            top_bowl,
            top_crystals,
        }
    }

    fn shape(&self, k: f64, figure: Figure) {
        let nodule = figure == Figure::Caillou;
        let cub = figure == Figure::Tiggy;
        let sunset = figure == Figure::Melow;
        let seed = figure == Figure::Sprig;
        let size = match figure {
            Figure::Caillou => NODULE,
            Figure::Tiggy => CUB_EGG,
            Figure::Melow => SUN_EGG,
            Figure::Sprig => SEED,
            Figure::Jelly => EGG,
        };
        let middle = size.1 / 2.0;
        let outline = if nodule {
            // A round nodule, a little lumpy: a stone, not an egg.
            hatch::outline(size.0, size.1, 72)
                .into_iter()
                .enumerate()
                .map(|(i, (x, y))| {
                    let a = i as f64 / 72.0 * std::f64::consts::TAU;
                    let lump = 1.0 + 0.035 * (3.0 * a).sin() + 0.02 * (5.0 * a + 1.0).sin();
                    (x * lump, y * lump)
                })
                .collect()
        } else if seed {
            seed_outline(size.0, size.1, 72)
        } else {
            hatch::outline(size.0, size.1, 72)
        };
        let line = if nodule {
            hatch::crack(&outline, CRACK_AT, 6, 5.0)
        } else if cub {
            hatch::crack(&outline, CRACK_AT, 5, 7.0)
        } else if seed {
            // Its seam: one gentle bow across, the coat parting.
            let ends = hatch::crack(&outline, CRACK_AT, 1, 0.0);
            let (left, right) = (ends[0].0, ends[ends.len() - 1].0);
            (0..=16)
                .map(|i| {
                    let f = i as f64 / 16.0;
                    let bow = (std::f64::consts::PI * f).sin();
                    (left + (right - left) * f, CRACK_AT + 3.5 * bow)
                })
                .collect()
        } else if sunset {
            // A lazy wave across, not a zigzag.
            let ends = hatch::crack(&outline, CRACK_AT, 1, 0.0);
            let (left, right) = (ends[0].0, ends[ends.len() - 1].0);
            (0..=24)
                .map(|i| {
                    let f = i as f64 / 24.0;
                    let wave =
                        (f * std::f64::consts::TAU * 2.0).sin() * (std::f64::consts::PI * f).sin();
                    (left + (right - left) * f, CRACK_AT + 2.6 * wave)
                })
                .collect()
        } else {
            hatch::crack(&outline, CRACK_AT, 4, 8.0)
        };
        let (top, bottom) = hatch::halves(&outline, &line);
        let crack_y = middle + CRACK_AT;
        // The bottom about the egg's bottom, the top about the crack's middle.
        let at_bottom = |points: &[(f64, f64)], dy: f64| -> Vec<(f64, f64)> {
            points.iter().map(|&(x, y)| (x, y + middle + dy)).collect()
        };
        let at_crack = |points: &[(f64, f64)], dy: f64| -> Vec<(f64, f64)> {
            points
                .iter()
                .map(|&(x, y)| (x, y - CRACK_AT + dy))
                .collect()
        };
        let path = |points: Vec<(f64, f64)>| {
            let pen = Pen::new(k);
            pen.poly(&points, true);
            pen.done()
        };
        // The egg's spots; the nodule's are faint speckles, smaller.
        let speck = if nodule { 0.5 } else { 1.0 };
        let lower = [
            (-14.0, 20.0, 9.0 * speck, 7.0 * speck),
            (12.0, 30.0, 6.0 * speck, 6.0 * speck),
            (18.0, 12.0, 5.0 * speck, 4.0 * speck),
        ];
        let upper = [
            (-6.0, 24.0, 10.0 * speck, 8.0 * speck),
            (14.0, 12.0, 6.0 * speck, 5.0 * speck),
            (-18.0, 8.0, 5.0 * speck, 5.0 * speck),
        ];
        // The geode inside, as wide as the stone where it splits.
        let width = {
            let xs: Vec<f64> = line.iter().map(|p| p.0).collect();
            xs.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                - xs.iter().copied().fold(f64::INFINITY, f64::min)
        };
        let geode = |cy: f64, down: bool| {
            let (w, h) = (width * 0.86, GEODE_CUT);
            let rim = Pen::new(k);
            rim.ellipse(0.0, cy, w, h);
            let bowl = Pen::new(k);
            bowl.ellipse(0.0, cy + if down { 1.0 } else { -1.0 }, w * 0.74, h * 0.62);
            // Crystals standing up out of the bowl (hanging down from the
            // lid's): flat-topped hexagonal points.
            let crystals = Pen::new(k);
            let sign = if down { -1.0 } else { 1.0 };
            let points: &[(f64, f64, f64)] = if down {
                &[
                    (-12.0, 7.0, 4.0),
                    (-3.0, 9.0, 5.0),
                    (7.0, 8.0, 4.5),
                    (15.0, 5.0, 3.5),
                ]
            } else {
                &[
                    (-17.0, 7.0, 3.5),
                    (-9.0, 12.0, 4.5),
                    (0.0, 16.0, 5.5),
                    (8.0, 11.0, 4.5),
                    (16.0, 8.0, 3.5),
                ]
            };
            for &(x, tall, half) in points {
                let foot = cy - sign * 1.5;
                crystals.poly(
                    &[
                        (x - half, foot),
                        (x - half, foot + sign * tall * 0.7),
                        (x, foot + sign * tall),
                        (x + half, foot + sign * tall * 0.7),
                        (x + half, foot),
                    ],
                    true,
                );
            }
            (rim.done(), bowl.done(), crystals.done())
        };
        skin::quietly(|| {
            self.whole_cast
                .setPath(Some(&path(at_bottom(&outline, -3.0))));
            self.whole_shell
                .setPath(Some(&path(at_bottom(&outline, 0.0))));
            let spots = Pen::new(k);
            if seed {
                seed_stripes(&spots, size, 0.0, 0.0, f64::INFINITY);
            } else if sunset {
                sunset_bands(&spots, size, 0.0);
                spots.ellipse(0.0, crack_y + SUN_AT, 2.0 * SUN_R, 2.0 * SUN_R);
            } else if cub {
                egg_stripes(&spots, size, 0.0, &CUB_EGG_LOW);
                egg_stripes(&spots, size, 0.0, &CUB_EGG_HIGH);
            } else {
                for (x, y, w, h) in lower {
                    spots.ellipse(x, y, w, h);
                }
                for (x, y, w, h) in upper {
                    spots.ellipse(x, y + crack_y, w, h);
                }
            }
            self.whole_spots.setPath(Some(&spots.done()));
            self.top.setPosition(CGPoint::new(0.0, crack_y * k));
            self.bottom_cast
                .setPath(Some(&path(at_bottom(&bottom, -3.0))));
            self.bottom_shell
                .setPath(Some(&path(at_bottom(&bottom, 0.0))));
            self.top_cast.setPath(Some(&path(at_crack(&top, -3.0))));
            self.top_shell.setPath(Some(&path(at_crack(&top, 0.0))));
            let spots = Pen::new(k);
            if seed {
                seed_stripes(&spots, size, 0.0, 0.0, crack_y - 1.0);
            } else if sunset {
                sunset_bands(&spots, size, 0.0);
            } else if cub {
                egg_stripes(&spots, size, 0.0, &CUB_EGG_LOW);
            } else {
                for (x, y, w, h) in lower {
                    spots.ellipse(x, y, w, h);
                }
            }
            self.bottom_spots.setPath(Some(&spots.done()));
            let spots = Pen::new(k);
            if seed {
                seed_stripes(&spots, size, -crack_y, crack_y + 4.0, f64::INFINITY);
            } else if sunset {
                spots.ellipse(0.0, SUN_AT, 2.0 * SUN_R, 2.0 * SUN_R);
            } else if cub {
                egg_stripes(&spots, size, -crack_y, &CUB_EGG_HIGH);
            } else {
                for (x, y, w, h) in upper {
                    spots.ellipse(x, y, w, h);
                }
            }
            self.top_spots.setPath(Some(&spots.done()));
            let crack = Pen::new(k);
            if cub {
                // Three claw marks across its top, scratched from inside
                // before it cracks.
                for i in 0..3 {
                    let x = 4.0 + 7.0 * i as f64;
                    crack
                        .m(x, crack_y + 26.0 - i as f64 * 1.5)
                        .l(x - 9.0, crack_y + 10.0);
                }
            }
            crack.poly(&at_bottom(&line, 0.0), false);
            self.crack.setPath(Some(&crack.done()));
            self.crack.setLineWidth(if nodule { 1.8 } else { 2.2 } * k);
            // The bottom's geode at the crack, the lid's at its own edge.
            let (rim, bowl, crystals) = geode(crack_y, false);
            self.bottom_rim.setPath(Some(&rim));
            self.bottom_bowl.setPath(Some(&bowl));
            self.bottom_crystals.setPath(Some(&crystals));
            let (rim, bowl, crystals) = geode(0.0, true);
            self.top_rim.setPath(Some(&rim));
            self.top_bowl.setPath(Some(&bowl));
            self.top_crystals.setPath(Some(&crystals));
            for layer in [
                &self.bottom_rim,
                &self.bottom_bowl,
                &self.bottom_crystals,
                &self.top_rim,
                &self.top_bowl,
                &self.top_crystals,
            ] {
                layer.setHidden(!nodule);
            }
        });
    }

    /// A cream shell with spots of the loop's colour for the jelly; for
    /// the caillou a nodule of its stone, a shade paler, speckled.
    fn paint(&self, colours: &Colours, extra: [[u8; 3]; 2], figure: Figure) {
        let rgb = |c: [u8; 3]| Rgb {
            r: c[0],
            g: c[1],
            b: c[2],
        };
        let (shell, shell_cast, spots) = match figure {
            Figure::Jelly => (SHELL, SHELL_CAST, rgb(colours.loop_).mix(SHELL, 0.25)),
            Figure::Melow => (
                SHELL,
                SHELL_CAST,
                rgb(colours.cheek).mix(Rgb::hex(0xE8603C), 0.4),
            ),
            Figure::Sprig => {
                // A seed's coat, cream to tan, its stripes the soil's.
                let coat = SEED_COAT.mix(rgb(colours.body), 0.08);
                (
                    coat,
                    coat.mix(rgb(colours.lining), 0.35),
                    rgb(colours.lining).mix(coat, 0.55),
                )
            }
            Figure::Tiggy => {
                let shell = rgb(extra[1]).mix(rgb(colours.body), 0.3);
                (
                    shell,
                    rgb(colours.body).mix(rgb(colours.freckle), 0.35),
                    rgb(colours.freckle).mix(shell, 0.15),
                )
            }
            Figure::Caillou => {
                let stone = rgb(colours.body).mix(Rgb::hex(0xFFFFFF), 0.18);
                (
                    stone,
                    rgb(colours.body).mix(rgb(colours.freckle), 0.6),
                    rgb(colours.freckle),
                )
            }
        };
        let spots_rgb = spots;
        let spots = spots.cg();
        skin::quietly(|| {
            for cast in [&self.whole_cast, &self.top_cast, &self.bottom_cast] {
                cast.setFillColor(Some(&shell_cast.cg()));
            }
            for shell_layer in [&self.whole_shell, &self.top_shell, &self.bottom_shell] {
                shell_layer.setFillColor(Some(&shell.cg()));
            }
            for spot in [&self.whole_spots, &self.top_spots, &self.bottom_spots] {
                spot.setFillColor(Some(&spots));
            }
            self.crack.setFillColor(None);
            let crack = match figure {
                Figure::Tiggy => rgb(colours.freckle).mix(Rgb::hex(0x000000), 0.3),
                // A seed's seam: a deeper tone of its own stripes.
                Figure::Sprig => spots_rgb.mix(Rgb::hex(0x000000), 0.35),
                _ => rgb(colours.feet).mix(shell_cast, 0.3),
            };
            self.crack.setStrokeColor(Some(&crack.cg()));
            // The geode: its agate rim, its bowl, its crystals.
            for rim in [&self.bottom_rim, &self.top_rim] {
                rim.setFillColor(Some(&rgb(extra[0]).cg()));
            }
            for bowl in [&self.bottom_bowl, &self.top_bowl] {
                bowl.setFillColor(Some(&rgb(extra[1]).cg()));
            }
            for crystals in [&self.bottom_crystals, &self.top_crystals] {
                crystals.setFillColor(Some(&rgb(colours.lining).cg()));
                crystals.setStrokeColor(Some(&rgb(colours.loop_).cg()));
                crystals.setLineWidth(0.8);
            }
        });
    }
}

/// The sprig's seed's coat.
const SEED_COAT: Rgb = Rgb::hex(0xEEDDBB);

/// How much a seed's sides close in toward its tip: its top comes to a
/// point, a sunflower seed's teardrop, not an egg's dome.
const SEED_TIP: f64 = 0.8;

/// A seed `w` by `h` about its middle: the egg's outline (`hatch::outline`)
/// drawn to a point at its top.
fn seed_outline(w: f64, h: f64, count: usize) -> Vec<(f64, f64)> {
    (0..count)
        .map(|i| {
            let theta = 2.0 * std::f64::consts::PI * i as f64 / count as f64;
            let (s, c) = theta.sin_cos();
            let sharp = 1.0 + SEED_TIP * s.max(0.0);
            let x = c.signum() * c.abs().powf(sharp);
            (w / 2.0 * x * (1.0 - 0.13 * s), h / 2.0 * s)
        })
        .collect()
}

/// Its half width at height `y` over its bottom (`seed_outline`).
fn seed_edge(y: f64, w: f64, h: f64) -> f64 {
    let s = ((y - h / 2.0) / (h / 2.0)).clamp(-1.0, 1.0);
    let sharp = 1.0 + SEED_TIP * s.max(0.0);
    w / 2.0 * (1.0 - s * s).max(0.0).sqrt().powf(sharp) * (1.0 - 0.13 * s)
}

/// A sunflower seed's stripes on a seed `size` big, `dy` off (a half's
/// own anchor), only between heights `from` and `to` over its bottom:
/// narrow lenses from near its foot to near its tip, bowing out with its
/// sides.
fn seed_stripes(pen: &Pen, size: (f64, f64), dy: f64, from: f64, to: f64) {
    let (w, h) = size;
    // The outline's edge at that height (`seed_outline`).
    let edge = |y: f64| seed_edge(y, w, h);
    let (low, high) = (from.max(6.0), to.min(h - 9.0));
    if high <= low {
        return;
    }
    for (share, half) in [(-0.6, 1.5), (-0.2, 1.8), (0.2, 1.8), (0.6, 1.5)] {
        let steps = 14;
        let ys: Vec<f64> = (0..=steps)
            .map(|i| low + (high - low) * i as f64 / steps as f64)
            .collect();
        // Each stripe thins toward the seed's ends.
        let at = |y: f64, side: f64| {
            let s = ((y - h / 2.0) / (h / 2.0)).clamp(-1.0, 1.0);
            let thin = (1.0 - s * s).max(0.0).sqrt();
            share * edge(y) + side * half * thin
        };
        let mut points: Vec<(f64, f64)> = ys.iter().map(|&y| (at(y, -1.0), y + dy)).collect();
        points.extend(ys.iter().rev().map(|&y| (at(y, 1.0), y + dy)));
        pen.poly(&points, true);
    }
}

/// The tiggy egg's stripes, each (its height over the egg's bottom, its
/// side, how far in it reaches, how wide its root): under the crack, and
/// over it (with one down from its top, its side 0).
const CUB_EGG_LOW: [(f64, f64, f64, f64); 3] = [
    (14.0, -1.0, 15.0, 6.0),
    (26.0, 1.0, 17.0, 6.5),
    (40.0, -1.0, 14.0, 5.5),
];
const CUB_EGG_HIGH: [(f64, f64, f64, f64); 3] = [
    (58.0, 1.0, 15.0, 6.0),
    (68.0, -1.0, 14.0, 5.5),
    (86.0, 0.0, 12.0, 7.0),
];

/// The melow egg's sun, over its crack: how far its middle stands over the
/// crack's, and its radius.
const SUN_AT: f64 = 16.0;
const SUN_R: f64 = 11.5;

/// The melow egg's retro sunset under its crack: three bands across it,
/// the lowest the thickest, each (its bottom, its top) over the egg's
/// bottom.
const SUNSET: [(f64, f64); 3] = [(11.0, 18.5), (22.5, 28.5), (32.0, 36.5)];

/// The sunset's bands across an egg `size` big, from edge to edge, `dy`
/// off (a half's own anchor).
fn sunset_bands(pen: &Pen, size: (f64, f64), dy: f64) {
    let (w, h) = size;
    // The outline's edge at that height (`hatch::outline`), a hair in.
    let edge = |y: f64| {
        let s = ((y - h / 2.0) / (h / 2.0)).clamp(-1.0, 1.0);
        w / 2.0 * (1.0 - s * s).sqrt() * (1.0 - 0.13 * s) - 0.4
    };
    for (low, high) in SUNSET {
        let steps = 6;
        let ys: Vec<f64> = (0..=steps)
            .map(|i| low + (high - low) * i as f64 / steps as f64)
            .collect();
        let mut points: Vec<(f64, f64)> = ys.iter().map(|&y| (edge(y), y + dy)).collect();
        points.extend(ys.iter().rev().map(|&y| (-edge(y), y + dy)));
        pen.poly(&points, true);
    }
}

/// Wedges of stripe from the edge of an egg `size` big inward, `dy` off
/// (a half's own anchor).
fn egg_stripes(pen: &Pen, size: (f64, f64), dy: f64, stripes: &[(f64, f64, f64, f64)]) {
    let (w, h) = size;
    for &(y, side, reach, root) in stripes {
        let (x0, y0, x1, y1) = if side == 0.0 {
            // Down from the top.
            (0.0, y - 0.5, 0.0, y - reach)
        } else {
            // The outline's edge at that height (`hatch::outline`).
            let s = ((y - h / 2.0) / (h / 2.0)).clamp(-1.0, 1.0);
            let edge = w / 2.0 * (1.0 - s * s).sqrt() * (1.0 - 0.13 * s) - 0.5;
            (side * edge, y, side * (edge - reach), y + 2.5)
        };
        let (dx, dyy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dyy * dyy).sqrt().max(1e-6);
        let (nx, ny) = (-dyy / len * root / 2.0, dx / len * root / 2.0);
        let (mx, my) = (x0 + dx * 0.5, y0 + dyy * 0.5);
        pen.m(x0 + nx, y0 + ny + dy)
            .q(mx + nx * 0.8, my + ny * 0.8 + dy, x1, y1 + dy)
            .q(mx - nx * 0.8, my - ny * 0.8 + dy, x0 - nx, y0 - ny + dy)
            .z();
    }
}

/// What shows, and what was built for which size.
struct State {
    scene: Scene,
    theme: usize,
    /// Points a unit, and where the box's origin sits in the view.
    k: f64,
    origin: (f64, f64),
    /// The hatch has played to its end (or was skipped).
    hatched: bool,
    /// The wibble drawn.
    figure: Figure,
    /// What the pocket's cards say, and its columns (none said: blank
    /// cards, two columns up to four).
    samples: Vec<Sample>,
    columns: usize,
}

/// The drawing; [`Art::view`] goes in the page.
pub struct Art {
    view: Retained<NSView>,
    /// The box, scaled and centered.
    stage: Retained<CALayer>,
    shadow: Retained<CAShapeLayer>,
    egg: Egg,
    jelly: Jelly,
    bits: Vec<Retained<CAShapeLayer>>,
    cards: Vec<(Retained<CALayer>, Vec<Retained<CAShapeLayer>>)>,
    /// Each card's icon, title and reading, once it says something.
    labels: Vec<RefCell<CardLabel>>,
    /// The pointer that clicks the jelly before its pocket comes out.
    cursor: Retained<CAShapeLayer>,
    badge: Retained<CALayer>,
    badge_cast: Retained<CAShapeLayer>,
    badge_face: Retained<CAShapeLayer>,
    badge_icon: RefCell<Option<Retained<CALayer>>>,
    badge_mark: Retained<CAShapeLayer>,
    badge_check: RefCell<Option<Retained<CALayer>>>,
    ripples: [Retained<CAShapeLayer>; 2],
    state: RefCell<State>,
    /// Counts the hatches played: a later one ends what an earlier left.
    played: Cell<u64>,
    /// The real wibble stands where the drawing is (the last step): the
    /// drawing is faded out, its ripples still.
    live: Cell<bool>,
}

impl Art {
    pub fn new(mtm: MainThreadMarker) -> Art {
        let view = NSView::initWithFrame(NSView::alloc(mtm), NSRect::ZERO);
        view.setWantsLayer(true);
        let stage = group();
        stage.setAnchorPoint(CGPoint::ZERO);
        if let Some(layer) = view.layer() {
            layer.addSublayer(&stage);
        }
        let shadow = shape();
        stage.addSublayer(&shadow);
        let ripples = [shape(), shape()];
        for ripple in &ripples {
            stage.addSublayer(ripple);
        }
        let cards: Vec<_> = (0..CARDS)
            .map(|_| {
                let card = group();
                let parts: Vec<_> = (0..4)
                    .map(|_| {
                        let part = shape();
                        card.addSublayer(&part);
                        part
                    })
                    .collect();
                stage.addSublayer(&card);
                (card, parts)
            })
            .collect();
        let labels: Vec<_> = cards
            .iter()
            .map(|(card, _)| {
                let label = CardLabel::new();
                card.addSublayer(&label.title.layer);
                card.addSublayer(&label.reading.layer);
                RefCell::new(label)
            })
            .collect();
        let cursor = shape();
        cursor.setOpacity(0.0);
        let badge = group();
        let badge_cast = shape();
        let badge_face = shape();
        let badge_mark = shape();
        badge.addSublayer(&badge_cast);
        badge.addSublayer(&badge_face);
        stage.addSublayer(&badge);
        // The hatching's confetti behind the egg and the jelly: it bursts
        // around them, never over the face.
        let bits: Vec<_> = (0..hatch::BITS)
            .map(|_| {
                let bit = shape();
                stage.addSublayer(&bit);
                bit
            })
            .collect();
        let egg = Egg::new();
        stage.addSublayer(&egg.root);
        let jelly = Jelly::new();
        stage.addSublayer(&jelly.root);
        stage.addSublayer(&egg.front);
        badge.addSublayer(&badge_mark);
        stage.addSublayer(&cursor);
        let art = Art {
            view,
            stage,
            shadow,
            egg,
            jelly,
            bits,
            cards,
            labels,
            cursor,
            badge,
            badge_cast,
            badge_face,
            badge_icon: RefCell::new(None),
            badge_mark,
            badge_check: RefCell::new(None),
            ripples,
            state: RefCell::new(State {
                scene: Scene::Jelly,
                theme: 0,
                k: 0.0,
                origin: (0.0, 0.0),
                hatched: false,
                figure: Figure::current(),
                samples: Vec::new(),
                columns: 2,
            }),
            played: Cell::new(0),
            live: Cell::new(false),
        };
        art.view.setAccessibilityElement(false);
        art
    }

    pub fn view(&self) -> &NSView {
        &self.view
    }

    /// Lays the drawing out in `frame` (in its superview).
    pub fn set_frame(&self, frame: NSRect) {
        self.view.setFrame(frame);
        let (w, h) = (frame.size.width, frame.size.height);
        let k = (w / BOX.0).min(h / BOX.1).max(0.01);
        let origin = ((w - BOX.0 * k) / 2.0, (h - BOX.1 * k) / 2.0);
        let changed = {
            let state = self.state.borrow();
            (state.k - k).abs() > 1e-6 || state.origin != origin
        };
        if !changed {
            return;
        }
        {
            let mut state = self.state.borrow_mut();
            state.k = k;
            state.origin = origin;
        }
        skin::quietly(|| self.stage.setPosition(CGPoint::new(origin.0, origin.1)));
        self.shape(k);
        let (scene, theme) = {
            let state = self.state.borrow();
            (state.scene, state.theme)
        };
        self.paint(theme);
        self.label_cards();
        self.place(scene, false);
        self.rescale();
    }

    fn rescale(&self) {
        let scale = skin::backing_scale(&self.view);
        skin::set_scale(&self.stage, scale);
    }

    fn shape(&self, k: f64) {
        let figure = Figure::current();
        self.state.borrow_mut().figure = figure;
        self.jelly.shape(k, figure);
        self.egg.shape(k, figure);
        skin::quietly(|| {
            let shadow = Pen::new(k);
            shadow.ellipse(0.0, 0.0, 74.0, 9.0);
            self.shadow.setPath(Some(&shadow.done()));
            for bit in &self.bits {
                let pen = Pen::new(k);
                pen.ellipse(0.0, 0.0, 6.0, 5.0);
                bit.setPath(Some(&pen.done()));
            }
            for ripple in &self.ripples {
                let pen = Pen::new(k);
                pen.ellipse(0.0, 0.0, 120.0, 104.0);
                ripple.setPath(Some(&pen.done()));
                ripple.setLineWidth(2.0 * k);
                ripple.setFillColor(None);
            }
            for (card, parts) in &self.cards {
                let (w, h) = CARD;
                let rect = |x: f64, y: f64, w: f64, h: f64| {
                    CGRect::new(CGPoint::new(x * k, y * k), CGSize::new(w * k, h * k))
                };
                let radii = Radii::of(PebbleSize::S, Variant::A);
                let corners = Radii::uniform(radii.0[0].0 * 0.5 * k);
                parts[0].setPath(Some(&pebble::path(
                    rect(-w / 2.0, -h / 2.0 - 2.0, w, h),
                    corners,
                )));
                parts[1].setPath(Some(&pebble::path(rect(-w / 2.0, -h / 2.0, w, h), corners)));
                parts[2].setPath(Some(&pebble::path(
                    rect(-w / 2.0 + 5.0, 2.0, w * 0.5, 3.0),
                    Radii::uniform(1.5 * k),
                )));
                parts[3].setPath(Some(&pebble::path(
                    rect(-w / 2.0 + 5.0, -6.0, w * 0.32, 5.0),
                    Radii::uniform(2.0 * k),
                )));
                card.setBounds(CGRect::ZERO);
            }
            // The pointer: an arrow, its tip at the layer's origin.
            let arrow = Pen::new(k);
            arrow.arrow();
            self.cursor.setPath(Some(&arrow.done()));
            self.cursor.setLineWidth(1.2 * k);
            let size = 92.0;
            let face = CGRect::new(
                CGPoint::new(-size / 2.0 * k, -size / 2.0 * k),
                CGSize::new(size * k, size * k),
            );
            let radii = Radii::uniform(26.0 * k);
            let mut under = face;
            under.origin.y -= 4.0 * k;
            self.badge_cast.setPath(Some(&pebble::path(under, radii)));
            self.badge_face.setPath(Some(&pebble::path(face, radii)));
            let mark = Pen::new(k);
            mark.ellipse(34.0, 34.0, 26.0, 26.0);
            self.badge_mark.setPath(Some(&mark.done()));
        });
        self.badge_glyphs(k);
    }

    /// The badge's icon and its check, drawn again for `k`.
    fn badge_glyphs(&self, k: f64) {
        let palette = palette::for_view(&self.view);
        let scene = self.state.borrow().scene;
        if let Some(old) = self.badge_icon.take() {
            old.removeFromSuperlayer();
        }
        if let Some(old) = self.badge_check.take() {
            old.removeFromSuperlayer();
        }
        let Scene::Badge(icon, standing) = scene else {
            return;
        };
        let size = 44.0 * k;
        let layer = icon.layer(size, palette.rgb(Token::Accent));
        skin::quietly(|| {
            layer.setFrame(CGRect::new(
                CGPoint::new(-size / 2.0, -size / 2.0),
                CGSize::new(size, size),
            ))
        });
        self.badge
            .insertSublayer_below(&layer, Some(&self.badge_mark));
        self.badge_icon.replace(Some(layer));
        if standing == Standing::Granted {
            let size = 16.0 * k;
            let check = Icon::Check.layer(size, palette.rgb(Token::OnAccent));
            skin::quietly(|| {
                check.setFrame(CGRect::new(
                    CGPoint::new(34.0 * k - size / 2.0, 34.0 * k - size / 2.0),
                    CGSize::new(size, size),
                ))
            });
            self.badge.addSublayer(&check);
            self.badge_check.replace(Some(check));
        }
    }

    /// Paints everything in the creature's theme `theme` and the
    /// window's palette.
    pub fn paint(&self, theme: usize) {
        let (k, drawn) = {
            let mut state = self.state.borrow_mut();
            state.theme = theme;
            (state.k, state.figure)
        };
        // Another kind came on screen: its figure is drawn instead.
        let figure = Figure::current();
        if figure != drawn && k > 0.0 {
            self.shape(k);
        }
        let (colours, extra) = colours_of(theme);
        let palette = palette::for_view(&self.view);
        let paper = palette.cg(Token::Paper);
        self.jelly
            .paint(&colours, extra, &paper, palette.rgb(Token::Paper), figure);
        self.egg.paint(&colours, extra, figure);
        let rgb = |c: [u8; 3]| Rgb {
            r: c[0],
            g: c[1],
            b: c[2],
        };
        let bits = [
            colours.loop_,
            colours.cheek,
            colours.freckle,
            colours.lining,
        ];
        skin::quietly(|| {
            self.shadow
                .setFillColor(Some(&palette.rgb(Token::Ink).cg_alpha(0.1)));
            for (i, bit) in self.bits.iter().enumerate() {
                bit.setFillColor(Some(&rgb(bits[i % bits.len()]).cg()));
            }
            for ripple in &self.ripples {
                ripple.setStrokeColor(Some(&palette.cg(Token::Loop)));
            }
            for (i, (_, parts)) in self.cards.iter().enumerate() {
                parts[0].setFillColor(Some(&palette.cg(Token::Cast)));
                parts[1].setFillColor(Some(&palette.cg(Token::Paper2)));
                parts[2].setFillColor(Some(&palette.rgb(Token::Ink2).cg_alpha(0.55)));
                let figure = [Token::Accent, Token::Loop, Token::Moss][i % 3];
                parts[3].setFillColor(Some(&palette.cg(figure)));
            }
            self.badge_cast.setFillColor(Some(&palette.cg(Token::Cast)));
            self.badge_face
                .setFillColor(Some(&palette.cg(Token::Paper2)));
            self.badge_mark
                .setFillColor(Some(&palette.cg(Token::Accent)));
        });
        let k = self.state.borrow().k;
        if k > 0.0 {
            self.badge_glyphs(k);
            self.label_cards();
        }
    }

    /// What the pocket's cards say (row by row) and its columns: drawn
    /// at once, the cards moving to their places.
    pub fn set_samples(&self, samples: &[Sample], columns: usize) {
        let changed = {
            let mut state = self.state.borrow_mut();
            let changed = state.samples != samples || state.columns != columns;
            state.samples = samples.to_vec();
            state.columns = columns.clamp(2, 5);
            changed
        };
        if !changed {
            return;
        }
        self.label_cards();
        let scene = self.state.borrow().scene;
        if matches!(scene, Scene::Pocket(_)) {
            self.place(scene, true);
        }
    }

    /// Each card's words, icon and colours, as the samples say, at the
    /// size the drawing is: blank cards when none is said, or the card
    /// too small to read.
    fn label_cards(&self) {
        let (k, samples, columns) = {
            let state = self.state.borrow();
            (state.k, state.samples.clone(), state.columns)
        };
        let palette = palette::for_view(&self.view);
        let (w, h) = (CARD.0 * k, CARD.1 * k);
        // Small, a card says nothing: its blank lines show instead. A
        // crowded pocket draws its cards smaller (`pocket_fit`).
        let readable = w * pocket_fit(samples.len(), columns) >= 58.0;
        let scale = (k / 1.9).clamp(0.62, 1.0);
        let pad = 3.5 * k;
        for (i, ((_, parts), label)) in self.cards.iter().zip(&self.labels).enumerate() {
            let mut label = label.borrow_mut();
            if let Some(old) = label.icon.take() {
                skin::quietly(|| old.removeFromSuperlayer());
            }
            let sample = samples.get(i).filter(|_| readable);
            skin::quietly(|| {
                parts[2].setHidden(sample.is_some());
                parts[3].setHidden(sample.is_some());
                label.title.layer.setHidden(sample.is_none());
                label.reading.layer.setHidden(sample.is_none());
                // The tile for what matters now: an accent edge under it.
                let under = match sample {
                    Some(sample) if sample.urgent => palette.cg(Token::Accent),
                    _ => palette.cg(Token::Cast),
                };
                parts[0].setFillColor(Some(&under));
            });
            let Some(sample) = sample else {
                continue;
            };
            let ink = if sample.urgent {
                palette.rgb(Token::Accent)
            } else {
                palette.rgb(Token::Ink2)
            };
            label.title.style = scaled(Role::Small, scale);
            label.reading.style = scaled(Role::BodyStrong, scale);
            let side = (11.0 * scale).round();
            let icon = sample.icon.layer(side, ink);
            let left = -w / 2.0 + pad;
            let top = h / 2.0 - pad;
            skin::quietly(|| {
                icon.setFrame(CGRect::new(
                    CGPoint::new(left, top - side),
                    CGSize::new(side, side),
                ));
            });
            if let Some((card, _)) = self.cards.get(i) {
                skin::quietly(|| card.addSublayer(&icon));
            }
            label.icon = Some(icon);
            let room = w - 2.0 * pad;
            label.title.set_rgb(&sample.title, ink);
            label.title.limit(room - side - 3.0);
            label.title.place(left + side + 3.0, top - side / 2.0);
            let reading_ink = if sample.urgent {
                palette.rgb(Token::Accent)
            } else {
                palette.rgb(Token::Ink)
            };
            label.reading.set_rgb(&sample.reading, reading_ink);
            label.reading.limit(room);
            label
                .reading
                .place(left, -h / 2.0 + pad + label.reading.style.line_height / 2.0);
        }
    }

    /// The pointer clicking the jelly's head: in from the side, a press,
    /// gone; `then` seconds before the pocket pops out.
    fn click_jelly(&self, k: f64, head: CGPoint) {
        let cursor = &self.cursor;
        cursor.removeAllAnimations();
        let from = CGPoint::new(head.x + 46.0 * k, head.y - 30.0 * k);
        let to = CGPoint::new(head.x + 3.0 * k, head.y - 2.0 * k);
        skin::quietly(|| {
            cursor.setPosition(to);
            cursor.setOpacity(0.0);
        });
        let now = cursor.convertTime_fromLayer(objc2_quartz_core::CACurrentMediaTime(), None);
        let point = |p: CGPoint| {
            // SAFETY: a plain point boxed for a point key path.
            unsafe { NSValue::valueWithPoint(objc2_foundation::NSPoint::new(p.x, p.y)) }
        };
        let moving = objc2_quartz_core::CAKeyframeAnimation::animationWithKeyPath(Some(
            &NSString::from_str("position"),
        ));
        let positions = NSArray::from_retained_slice(&[point(from), point(to), point(to)]);
        let times = NSArray::from_retained_slice(&[
            NSNumber::new_f64(0.0),
            NSNumber::new_f64(0.55),
            NSNumber::new_f64(1.0),
        ]);
        // SAFETY: point values for a point key path, and as many times.
        unsafe {
            moving.setValues(Some(&crate::ui::terrarium::scenery::any(positions)));
            moving.setKeyTimes(Some(&times));
        }
        moving.setDuration(1.1);
        moving.setBeginTime(now);
        cursor.addAnimation_forKey(&moving, Some(&NSString::from_str("cursor-move")));
        let fading = objc2_quartz_core::CAKeyframeAnimation::animationWithKeyPath(Some(
            &NSString::from_str("opacity"),
        ));
        let values = NSArray::from_retained_slice(&[
            NSNumber::new_f64(0.0),
            NSNumber::new_f64(1.0),
            NSNumber::new_f64(1.0),
            NSNumber::new_f64(0.0),
        ]);
        let times = NSArray::from_retained_slice(&[
            NSNumber::new_f64(0.0),
            NSNumber::new_f64(0.15),
            NSNumber::new_f64(0.75),
            NSNumber::new_f64(1.0),
        ]);
        // SAFETY: NSNumber values for a scalar key path, and as many times.
        unsafe {
            fading.setValues(Some(&crate::ui::terrarium::scenery::any(values)));
            fading.setKeyTimes(Some(&times));
        }
        fading.setDuration(1.1);
        fading.setBeginTime(now);
        cursor.addAnimation_forKey(&fading, Some(&NSString::from_str("cursor-fade")));
        let press =
            CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("transform.scale")));
        // SAFETY: NSNumber values for a scalar key path.
        unsafe {
            press.setFromValue(Some(&NSNumber::new_f64(1.0)));
            press.setToValue(Some(&NSNumber::new_f64(0.8)));
        }
        press.setAutoreverses(true);
        press.setDuration(0.09);
        press.setBeginTime(now + CLICK_AT);
        cursor.addAnimation_forKey(&press, Some(&NSString::from_str("cursor-press")));
    }

    /// Shows `scene`, moving there on springs when `animated` (a fade
    /// with Reduce Motion).
    pub fn show(&self, scene: Scene, animated: bool) {
        let old = {
            let mut state = self.state.borrow_mut();
            std::mem::replace(&mut state.scene, scene)
        };
        if old == scene {
            return;
        }
        let k = self.state.borrow().k;
        if k > 0.0 {
            self.badge_glyphs(k);
        }
        self.place(scene, animated && old != Scene::Hatch);
    }

    /// Puts every part where `scene` has it.
    fn place(&self, scene: Scene, animated: bool) {
        let (k, hatched, columns_said) = {
            let state = self.state.borrow();
            (state.k, state.hatched, state.columns)
        };
        let ((x, y), scale) = stance(scene);
        let feet = CGPoint::new(x * k, y * k);
        let pocket = match scene {
            Scene::Pocket(n) => n.min(CARDS),
            _ => 0,
        };
        // The pocket over its head, row by row from the top, in the
        // columns said; a crowded one shrinks, the wibble under it too.
        let columns = columns_said.clamp(2, 5);
        let fit = if matches!(scene, Scene::Pocket(_)) {
            pocket_fit(pocket, columns)
        } else {
            1.0
        };
        let scale = scale * fit;
        let badge = matches!(scene, Scene::Badge(..));
        let egg_shows = scene == Scene::Hatch && !hatched;
        let animate = animated && !motion::reduced();
        CATransaction::begin();
        CATransaction::setDisableActions(!animated);
        if animated && motion::reduced() {
            skin::quietly(|| ());
        }
        let move_to = |layer: &CALayer, at: CGPoint, scale_to: f64| {
            if animate {
                crate::ui::design::spring::animate(layer, "position.x", at.x, Spring::SETTLE);
                crate::ui::design::spring::animate(layer, "position.y", at.y, Spring::SETTLE);
                crate::ui::design::spring::animate(
                    layer,
                    "transform.scale",
                    scale_to,
                    Spring::SETTLE,
                );
            } else {
                layer.removeAllAnimations();
                layer.setPosition(at);
                layer.setTransform(transform(&Part::STILL, k, scale_to));
            }
        };
        move_to(&self.jelly.root, feet, scale);
        move_to(&self.shadow, feet, scale);
        self.jelly
            .root
            .setOpacity(if egg_shows { 0.0 } else { 1.0 });
        self.jelly.blink(0.0);
        for root in [&self.egg.root, &self.egg.front] {
            root.setPosition(CGPoint::new(80.0 * k, 22.0 * k));
            root.setOpacity(if egg_shows { 1.0 } else { 0.0 });
        }
        if !egg_shows {
            for bit in &self.bits {
                bit.setOpacity(0.0);
            }
        }
        // Coming in, a pointer clicks the jelly first.
        let opening =
            pocket > 0 && animate && !self.cards.iter().any(|(card, _)| card.opacity() > 0.5);
        if opening {
            let head = POCKET_FEET + 26.0 * fit;
            self.click_jelly(k, CGPoint::new(80.0 * k, head * k));
        }
        let first_pop = if opening { CLICK_AT + 0.08 } else { 0.0 };
        let rows = pocket.div_ceil(columns);
        let (card_w, card_h, gap) = (CARD.0 * fit, CARD.1 * fit, CARD_GAP * fit);
        let width = columns as f64 * card_w + (columns - 1) as f64 * gap;
        let bottom = POCKET_FEET + POCKET_OVER * fit;
        let top = bottom + rows as f64 * (card_h + gap) - gap;
        for (i, (card, _)) in self.cards.iter().enumerate() {
            let shown = i < pocket;
            let (column, row) = (i % columns, i / columns);
            let cx = 80.0 - width / 2.0 + card_w / 2.0 + column as f64 * (card_w + gap);
            let cy = top - card_h / 2.0 - row as f64 * (card_h + gap);
            let at = CGPoint::new(cx * k, cy * k);
            let was = card.opacity() > 0.5;
            if shown && animate {
                if was {
                    // Already out: it slides and grows or shrinks to its
                    // new place as cards come and go.
                    crate::ui::design::spring::animate(card, "position.x", at.x, Spring::SETTLE);
                    crate::ui::design::spring::animate(card, "position.y", at.y, Spring::SETTLE);
                    crate::ui::design::spring::animate(
                        card,
                        "transform.scale",
                        fit,
                        Spring::SETTLE,
                    );
                } else {
                    card.setPosition(at);
                    card.setTransform(transform(&Part::STILL, k, fit));
                    // Each pops out of the jelly's head in turn.
                    let delay = first_pop + 0.04 * i.min(12) as f64;
                    pop(card, delay, fit);
                }
                card.setOpacity(1.0);
            } else {
                card.removeAllAnimations();
                card.setPosition(at);
                card.setTransform(transform(&Part::STILL, k, fit));
                card.setOpacity(if shown { 1.0 } else { 0.0 });
            }
        }
        self.badge.setPosition(CGPoint::new(66.0 * k, 86.0 * k));
        if badge && animate && self.badge.opacity() < 0.5 {
            pop(&self.badge, 0.0, 1.0);
        }
        self.badge.setOpacity(if badge { 1.0 } else { 0.0 });
        let granted = matches!(scene, Scene::Badge(_, Standing::Granted));
        self.badge_mark.setHidden(!granted);
        if granted && animate {
            pop(&self.badge_mark, 0.05, 1.0);
        }
        let waving = scene == Scene::Wave && !self.live.get();
        for (i, ripple) in self.ripples.iter().enumerate() {
            ripple.setPosition(CGPoint::new(80.0 * k, 64.0 * k));
            ripple.removeAllAnimations();
            ripple.setOpacity(0.0);
            if waving && !motion::reduced() {
                ripples(ripple, i as f64 * 0.9);
            }
        }
        CATransaction::commit();
    }

    /// Plays the egg hatching from its start, unless it already did.
    pub fn hatch(&self) {
        if self.state.borrow().hatched {
            return;
        }
        let generation = self.played.get() + 1;
        self.played.set(generation);
        if motion::reduced() {
            self.finish_hatch();
            return;
        }
        let k = self.state.borrow().k;
        let frames: Vec<Pose> = (0..=(hatch::LENGTH * 60.0) as usize)
            .map(|i| hatch::pose(i as f64 / 60.0))
            .collect();
        let duration = hatch::LENGTH;
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.apply(&hatch::pose(hatch::LENGTH));
        let parts: [(&CALayer, PartOf); 4] = [
            (&self.egg.root, |p| p.egg),
            (&self.egg.top, |p| Figure::current().shell(p).0),
            (&self.egg.bottom, |p| Figure::current().shell(p).1),
            (
                &self.jelly.root,
                match Figure::current() {
                    Figure::Jelly => |p| p.jelly,
                    Figure::Caillou => |p| stone(p.jelly),
                    Figure::Tiggy => |p| pounce(p.jelly),
                    Figure::Melow => |p| chill(p.jelly),
                    Figure::Sprig => |p| sprout(p.jelly),
                },
            ),
        ];
        for (layer, part) in parts {
            keyframes(
                layer,
                "transform",
                frames
                    .iter()
                    .map(|p| transform_value(&part(p), k))
                    .collect(),
                duration,
            );
            keyframes(
                layer,
                "opacity",
                frames.iter().map(|p| number(part(p).alpha)).collect(),
                duration,
            );
        }
        keyframes(
            &self.egg.crack,
            "strokeEnd",
            frames.iter().map(|p| number(p.crack)).collect(),
            duration,
        );
        for layer in [&**self.egg.crack as &CALayer, &self.egg.whole] {
            keyframes(
                layer,
                "opacity",
                frames.iter().map(|p| number(p.whole)).collect(),
                duration,
            );
        }
        // Sunglasses do not blink.
        let blinks = Figure::current() != Figure::Melow;
        for eye in self.jelly.eyes.iter().filter(|_| blinks) {
            keyframes(
                eye,
                "transform.scale.y",
                frames
                    .iter()
                    .map(|p| number((1.0 - 0.92 * p.blink).max(0.04)))
                    .collect(),
                duration,
            );
        }
        let crack = self.crack_middle(k);
        for (i, bit) in self.bits.iter().enumerate() {
            keyframes(
                bit,
                "position",
                frames
                    .iter()
                    .map(|p| point(crack.0 + p.bits[i].0 * k, crack.1 + p.bits[i].1 * k))
                    .collect(),
                duration,
            );
            keyframes(
                bit,
                "opacity",
                frames.iter().map(|p| number(p.bits[i].2)).collect(),
                duration,
            );
        }
        CATransaction::commit();
        self.state.borrow_mut().hatched = true;
    }

    /// The egg hatches again from its start, as the kind on screen's
    /// (another one chosen): a hatching under way is cut, never doubled.
    pub fn replay(&self) {
        self.stop_hatch();
        self.state.borrow_mut().hatched = false;
        let scene = self.state.borrow().scene;
        self.place(scene, false);
        self.apply(&hatch::pose(0.0));
        self.hatch();
    }

    /// Every animation of the hatching taken off, where it is.
    fn stop_hatch(&self) {
        for layer in [
            &*self.egg.root,
            &self.egg.whole,
            &self.egg.top,
            &self.egg.bottom,
            &self.egg.crack,
            &self.jelly.root,
        ] {
            layer.removeAllAnimations();
        }
        for eye in &self.jelly.eyes {
            eye.removeAllAnimations();
        }
        for bit in &self.bits {
            bit.removeAllAnimations();
        }
    }

    /// Jumps to the end of the hatching (a click on it, Reduce Motion).
    pub fn finish_hatch(&self) {
        self.state.borrow_mut().hatched = true;
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for layer in [
            &*self.egg.root,
            &self.egg.whole,
            &self.egg.top,
            &self.egg.bottom,
            &self.egg.crack,
            &self.jelly.root,
        ] {
            layer.removeAllAnimations();
        }
        for eye in &self.jelly.eyes {
            eye.removeAllAnimations();
        }
        for bit in &self.bits {
            bit.removeAllAnimations();
        }
        self.apply(&hatch::pose(hatch::LENGTH));
        CATransaction::commit();
        if motion::reduced() {
            crate::ui::design::spring::fade(&self.stage);
        }
    }

    /// Every part where the scene has it, nothing moving: for snapshots.
    pub fn settle(&self) {
        let scene = self.state.borrow().scene;
        self.place(scene, false);
        for (card, _) in &self.cards {
            card.removeAllAnimations();
        }
        self.badge.removeAllAnimations();
        self.badge_mark.removeAllAnimations();
    }

    /// The real wibble takes the drawing's place (`live`), or gives it
    /// back: the drawing fades out (or in) on a spring, a crossfade with
    /// Reduce Motion, and its ripples stop (or start again).
    pub fn set_live(&self, live: bool) {
        if self.live.replace(live) == live {
            return;
        }
        let to = if live { 0.0 } else { 1.0 };
        crate::ui::design::spring::animate(&self.stage, "opacity", to, Spring::SETTLE);
        let scene = self.state.borrow().scene;
        self.place(scene, false);
    }

    /// Whether the real wibble stands where the drawing is.
    pub fn is_live(&self) -> bool {
        self.live.get()
    }

    /// Where the jelly's feet stand in the view now, points from its
    /// left and from its bottom (the view is y up).
    pub fn feet(&self) -> (f64, f64) {
        let state = self.state.borrow();
        let ((x, y), _) = stance(state.scene);
        (state.origin.0 + x * state.k, state.origin.1 + y * state.k)
    }

    /// How far down from the view's top the jelly's feet stand, for what
    /// goes under it.
    pub fn ground(&self) -> f64 {
        let state = self.state.borrow();
        let ((_, y), _) = stance(state.scene);
        self.view.frame().size.height - (state.origin.1 + y * state.k)
    }

    /// Whether the hatching played (or was skipped).
    pub fn hatched(&self) -> bool {
        self.state.borrow().hatched
    }

    /// Lets the egg hatch again (the welcome run once more).
    pub fn rewind(&self) {
        self.state.borrow_mut().hatched = false;
        let scene = self.state.borrow().scene;
        self.place(scene, false);
        self.apply(&hatch::pose(0.0));
    }

    /// The hatching held at `t` seconds: for snapshots.
    pub fn pose_at(&self, t: f64) {
        self.state.borrow_mut().hatched = t >= hatch::LENGTH;
        self.apply(&hatch::pose(t));
    }

    fn crack_middle(&self, k: f64) -> (f64, f64) {
        let tall = match self.state.borrow().figure {
            Figure::Caillou => NODULE.1,
            Figure::Tiggy => CUB_EGG.1,
            Figure::Melow => SUN_EGG.1,
            Figure::Sprig => SEED.1,
            Figure::Jelly => EGG.1,
        };
        (80.0 * k, (22.0 + tall / 2.0 + CRACK_AT) * k)
    }

    /// Sets every part of the hatching to `pose`, still. The jelly only
    /// while the egg is the scene: elsewhere it stands where its scene has it.
    fn apply(&self, pose: &Pose) {
        let (k, scene) = {
            let state = self.state.borrow();
            (state.k, state.scene)
        };
        let hatching = scene == Scene::Hatch;
        let crack = self.crack_middle(k);
        skin::quietly(|| {
            self.egg.root.setTransform(transform(&pose.egg, k, 1.0));
            self.egg.root.setOpacity(pose.egg.alpha as f32);
            let (top, bottom) = Figure::current().shell(pose);
            self.egg.top.setTransform(transform(&top, k, 1.0));
            self.egg.top.setOpacity(top.alpha as f32);
            self.egg.bottom.setTransform(transform(&bottom, k, 1.0));
            self.egg.bottom.setOpacity(bottom.alpha as f32);
            self.egg.crack.setStrokeEnd(pose.crack);
            self.egg.crack.setOpacity(pose.whole as f32);
            self.egg.whole.setOpacity(pose.whole as f32);
            self.egg.front.setOpacity(if hatching { 1.0 } else { 0.0 });
            if hatching {
                let figure = Figure::current().part(pose);
                self.jelly.root.setTransform(transform(&figure, k, 1.0));
                self.jelly.root.setOpacity(pose.jelly.alpha as f32);
            } else {
                self.egg.root.setOpacity(0.0);
            }
            for (i, bit) in self.bits.iter().enumerate() {
                let (dx, dy, alpha) = pose.bits[i];
                bit.setPosition(CGPoint::new(crack.0 + dx * k, crack.1 + dy * k));
                bit.setOpacity(alpha as f32);
            }
        });
        if hatching {
            self.jelly.blink(pose.blink);
        }
    }

    /// Redraws in the window's palette now (light or dark changed).
    pub fn restyle(&self) {
        let theme = self.state.borrow().theme;
        self.paint(theme);
        self.rescale();
    }
}

fn number(value: f64) -> Retained<objc2_foundation::NSObject> {
    Retained::into_super(Retained::into_super(NSNumber::new_f64(value)))
}

fn transform_value(part: &Part, k: f64) -> Retained<objc2_foundation::NSObject> {
    // SAFETY: a plain struct boxed in an NSValue.
    let value = unsafe { NSValue::valueWithCATransform3D(transform(part, k, 1.0)) };
    Retained::into_super(value)
}

fn point(x: f64, y: f64) -> Retained<objc2_foundation::NSObject> {
    // SAFETY: a plain struct boxed in an NSValue.
    let value = unsafe { NSValue::valueWithPoint(objc2_foundation::NSPoint::new(x, y)) };
    Retained::into_super(value)
}

/// Plays `values` on `layer`'s `key_path` over `duration`, evenly.
fn keyframes(
    layer: &CALayer,
    key_path: &str,
    values: Vec<Retained<objc2_foundation::NSObject>>,
    duration: f64,
) {
    let key = NSString::from_str(key_path);
    let animation = CAKeyframeAnimation::animationWithKeyPath(Some(&key));
    let values = crate::ui::terrarium::scenery::any(NSArray::from_retained_slice(&values));
    // SAFETY: values of the key path's type, in an array.
    unsafe { animation.setValues(Some(&values)) };
    animation.setDuration(duration);
    layer.addAnimation_forKey(&animation, Some(&key));
}

/// A part popping in: from 0.6 of its size and transparent, on a bouncy
/// spring, after `delay` seconds.
fn pop(layer: &CALayer, delay: f64, to: f64) {
    let scale =
        Spring::new(0.42, 0.5).animation(&NSString::from_str("transform.scale"), 0.6 * to, to);
    let now = layer.convertTime_fromLayer(objc2_quartz_core::CACurrentMediaTime(), None);
    scale.setBeginTime(now + delay);
    scale.setFillMode(unsafe { objc2_quartz_core::kCAFillModeBackwards });
    layer.addAnimation_forKey(&scale, Some(&NSString::from_str("pop")));
    let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    // SAFETY: NSNumber values for a scalar key path.
    unsafe {
        fade.setFromValue(Some(&NSNumber::new_f64(0.0)));
        fade.setToValue(Some(&NSNumber::new_f64(1.0)));
    }
    fade.setBeginTime(now + delay);
    fade.setDuration(0.16);
    fade.setFillMode(unsafe { objc2_quartz_core::kCAFillModeBackwards });
    layer.addAnimation_forKey(&fade, Some(&NSString::from_str("pop-fade")));
}

/// A ring growing out of the jelly and fading, again and again, starting
/// `delay` seconds late.
fn ripples(layer: &CALayer, delay: f64) {
    let grow = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("transform.scale")));
    let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    // SAFETY: NSNumber values for scalar key paths.
    unsafe {
        grow.setFromValue(Some(&NSNumber::new_f64(0.82)));
        grow.setToValue(Some(&NSNumber::new_f64(1.32)));
        fade.setFromValue(Some(&NSNumber::new_f64(0.7)));
        fade.setToValue(Some(&NSNumber::new_f64(0.0)));
    }
    for (animation, key) in [(&grow, "ripple-grow"), (&fade, "ripple-fade")] {
        animation.setDuration(1.8);
        animation.setRepeatCount(f32::INFINITY);
        animation.setBeginTime(
            layer.convertTime_fromLayer(objc2_quartz_core::CACurrentMediaTime(), None) + delay,
        );
        layer.addAnimation_forKey(animation, Some(&NSString::from_str(key)));
    }
}

#[cfg(test)]
mod tests {
    use super::{BOX, CARD, CARD_GAP, POCKET_FEET, POCKET_LEAST, POCKET_OVER, pocket_fit};

    #[test]
    fn a_pocket_shrinks_as_cards_come_and_always_fits_the_drawing() {
        // Up to six, full size: readable cards.
        assert!((pocket_fit(4, 2) - 1.0).abs() < 0.05);
        assert!((pocket_fit(6, 3) - 1.0).abs() < 0.05);
        let mut before = pocket_fit(6, 3);
        for (cards, columns) in [(9, 3), (12, 4), (16, 4), (20, 5)] {
            let fit = pocket_fit(cards, columns);
            assert!(fit < before, "{cards}: smaller as they come");
            assert!(fit >= POCKET_LEAST, "{cards}: never past the least");
            let rows = cards.div_ceil(columns) as f64;
            let columns = columns as f64;
            let width = fit * (columns * CARD.0 + (columns - 1.0) * CARD_GAP);
            let top = POCKET_FEET + fit * (POCKET_OVER + rows * CARD.1 + (rows - 1.0) * CARD_GAP);
            assert!(width <= BOX.0, "{cards}: {width}");
            assert!(top <= BOX.1, "{cards}: {top}");
            before = fit;
        }
        assert_eq!(pocket_fit(0, 2), 1.0);
    }
}
