//! The icon set, drawn in code on a 24 pt grid (docs/design.md): solid
//! shapes and 2.4 pt round strokes, in one ink color. Never emoji, never
//! pixel art. Coordinates are written y-down, as on the grid's sketches,
//! and flipped when made into a layer's path.

use std::f64::consts::PI;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{NSGraphicsContext, NSImage};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGContext, CGLineCap, CGLineJoin, CGMutablePath, CGPath};
use objc2_foundation::{NSRect, NSSize};
use objc2_quartz_core::{CALayer, CAShapeLayer, kCALineCapRound, kCALineJoinRound};

use super::color::Rgb;

/// The grid icons are drawn on.
pub const GRID: f64 = 24.0;
/// The stroke width on the grid.
pub const STROKE: f64 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Ci,
    Mail,
    Calendar,
    Todo,
    Music,
    Call,
    Settings,
    Day,
    Chat,
    Close,
    Send,
    Plus,
    Attach,
    Check,
    Chevron,
    Down,
    External,
    Battery,
    Bolt,
    Chip,
    Timer,
    Wifi,
    Disk,
    Cup,
    Minus,
    Back,
    Note,
    Clipboard,
    Globe,
    Checklist,
    Prompt,
    Braces,
    BatteryLow,
    BatteryFull,
    Thermo,
    Memory,
    Pocket,
    Shield,
    Plug,
    Bell,
    Wibble,
    Caillou,
    Tiggy,
    Melow,
    Sprig,
    Pencil,
}

/// One drawing step on the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cmd {
    M(f64, f64),
    L(f64, f64),
    Q(f64, f64, f64, f64),
    C(f64, f64, f64, f64, f64, f64),
    Z,
    /// Center and radius.
    Circle(f64, f64, f64),
    /// x, y, width, height, corner radius.
    Round(f64, f64, f64, f64, f64),
    /// Center, radius, and the start and end angles in degrees, clockwise
    /// on the y-down grid from the +x axis.
    Arc(f64, f64, f64, f64, f64),
}

use Cmd::*;

/// What an icon is made of: shapes to fill and lines to stroke.
#[derive(Clone, Debug, Default, PartialEq)]
struct Glyph {
    fill: Vec<Cmd>,
    stroke: Vec<Cmd>,
}

fn rays(center: (f64, f64), count: usize, from: f64, to: f64, turn: f64) -> Vec<Cmd> {
    (0..count)
        .flat_map(|i| {
            let angle = (turn + i as f64 * 360.0 / count as f64).to_radians();
            let (cos, sin) = (angle.cos(), angle.sin());
            [
                M(center.0 + from * cos, center.1 + from * sin),
                L(center.0 + to * cos, center.1 + to * sin),
            ]
        })
        .collect()
}

impl Icon {
    pub const ALL: [Icon; 46] = [
        Icon::Ci,
        Icon::Mail,
        Icon::Calendar,
        Icon::Todo,
        Icon::Music,
        Icon::Call,
        Icon::Settings,
        Icon::Day,
        Icon::Chat,
        Icon::Close,
        Icon::Send,
        Icon::Plus,
        Icon::Attach,
        Icon::Check,
        Icon::Chevron,
        Icon::Down,
        Icon::External,
        Icon::Battery,
        Icon::Bolt,
        Icon::Chip,
        Icon::Timer,
        Icon::Wifi,
        Icon::Disk,
        Icon::Cup,
        Icon::Minus,
        Icon::Back,
        Icon::Note,
        Icon::Clipboard,
        Icon::Globe,
        Icon::Checklist,
        Icon::Prompt,
        Icon::Braces,
        Icon::BatteryLow,
        Icon::BatteryFull,
        Icon::Thermo,
        Icon::Memory,
        Icon::Pocket,
        Icon::Shield,
        Icon::Plug,
        Icon::Bell,
        Icon::Wibble,
        Icon::Caillou,
        Icon::Tiggy,
        Icon::Melow,
        Icon::Sprig,
        Icon::Pencil,
    ];

    /// The silhouette of the kind of wibble `creature` ("jelly",
    /// "caillou"...): its own, or the jelly's for a kind without one.
    pub fn kind(creature: &str) -> Icon {
        match creature {
            "caillou" => Icon::Caillou,
            "tiggy" => Icon::Tiggy,
            "melow" => Icon::Melow,
            "sprig" => Icon::Sprig,
            _ => Icon::Wibble,
        }
    }

    /// What VoiceOver says for an icon shown on its own.
    pub fn label(self) -> &'static str {
        match self {
            Icon::Ci => "CI",
            Icon::Mail => "Mail",
            Icon::Calendar => "Calendar",
            Icon::Todo => "To-dos",
            Icon::Music => "Music",
            Icon::Call => "Call",
            Icon::Settings => "Settings",
            Icon::Day => "Your day",
            Icon::Chat => "Chat",
            Icon::Close => "Close",
            Icon::Send => "Send",
            Icon::Plus => "Add",
            Icon::Attach => "Attach",
            Icon::Check => "Done",
            Icon::Chevron => "More",
            Icon::Down => "More below",
            Icon::External => "Opens in another app",
            Icon::Battery => "Battery",
            Icon::Bolt => "Charging",
            Icon::Chip => "Processor",
            Icon::Timer => "Timer",
            Icon::Wifi => "Network",
            Icon::Disk => "Disk",
            Icon::Cup => "Keep awake",
            Icon::Minus => "Less",
            Icon::Back => "Back",
            Icon::Note => "Note",
            Icon::Clipboard => "Clipboard",
            Icon::Globe => "Internet",
            Icon::Checklist => "Reminders",
            Icon::Prompt => "Coding agent",
            Icon::Braces => "Code",
            Icon::BatteryLow => "Battery low",
            Icon::BatteryFull => "Battery full",
            Icon::Thermo => "Heat",
            Icon::Memory => "Memory",
            Icon::Pocket => "Pocket",
            Icon::Shield => "Privacy",
            Icon::Plug => "Services",
            Icon::Bell => "Watches",
            Icon::Wibble => "Wibble",
            Icon::Caillou => "Caillou",
            Icon::Tiggy => "Tiggy",
            Icon::Melow => "Melow",
            Icon::Sprig => "Sprig",
            Icon::Pencil => "Edit",
        }
    }

    fn glyph(self) -> Glyph {
        let (fill, stroke) = match self {
            // A run going round, with its arrowhead, around a solid core.
            Icon::Ci => (
                vec![
                    Circle(12.0, 12.0, 2.6),
                    M(12.6, 3.1),
                    L(7.7, 1.6),
                    L(10.0, 7.4),
                    Z,
                ],
                vec![Arc(12.0, 12.0, 8.2, -20.0, 248.0)],
            ),
            Icon::Mail => (
                vec![],
                vec![
                    Round(3.2, 5.2, 17.6, 13.6, 4.0),
                    M(7.0, 9.4),
                    L(12.0, 13.0),
                    L(17.0, 9.4),
                ],
            ),
            // A page with a solid header, two rings and today.
            Icon::Calendar => (
                vec![Round(3.2, 5.2, 17.6, 5.8, 2.9), Circle(15.6, 15.8, 1.9)],
                vec![
                    Round(3.2, 5.2, 17.6, 15.6, 4.0),
                    M(8.0, 2.8),
                    L(8.0, 6.4),
                    M(16.0, 2.8),
                    L(16.0, 6.4),
                ],
            ),
            Icon::Todo => (
                vec![],
                vec![
                    Circle(12.0, 12.0, 8.8),
                    M(8.0, 12.4),
                    L(11.0, 15.4),
                    L(16.2, 9.2),
                ],
            ),
            Icon::Music => (
                vec![Circle(6.8, 18.0, 3.0), Circle(17.0, 16.0, 3.0)],
                vec![M(9.0, 18.0), L(9.0, 6.0), L(19.0, 4.0), L(19.0, 16.0)],
            ),
            // A handset, symmetric about the line x + y = 24.
            Icon::Call => (
                vec![
                    M(4.8, 3.2),
                    L(7.9, 3.2),
                    Q(9.2, 3.2, 9.5, 4.5),
                    L(10.3, 7.9),
                    Q(10.6, 9.1, 9.6, 9.8),
                    L(8.0, 11.0),
                    C(9.3, 13.6, 10.4, 14.7, 13.0, 16.0),
                    L(14.2, 14.4),
                    Q(14.9, 13.4, 16.1, 13.7),
                    L(19.5, 14.5),
                    Q(20.8, 14.8, 20.8, 16.1),
                    L(20.8, 19.2),
                    Q(20.8, 20.8, 19.2, 20.8),
                    C(10.4, 20.8, 3.2, 13.6, 3.2, 4.8),
                    Q(3.2, 3.2, 4.8, 3.2),
                    Z,
                ],
                vec![],
            ),
            // Two sliders.
            Icon::Settings => (
                vec![Circle(9.0, 8.0, 3.0), Circle(15.0, 16.0, 3.0)],
                vec![M(4.0, 8.0), L(20.0, 8.0), M(4.0, 16.0), L(20.0, 16.0)],
            ),
            // The sun.
            Icon::Day => (
                vec![Circle(12.0, 12.0, 4.4)],
                rays((12.0, 12.0), 8, 7.4, 9.8, -90.0),
            ),
            // A speech bubble with two dots.
            Icon::Chat => (
                vec![Circle(9.0, 10.6, 1.5), Circle(15.0, 10.6, 1.5)],
                vec![
                    M(6.4, 4.6),
                    L(17.6, 4.6),
                    Q(20.8, 4.6, 20.8, 7.8),
                    L(20.8, 13.4),
                    Q(20.8, 16.6, 17.6, 16.6),
                    L(11.6, 16.6),
                    L(7.0, 20.2),
                    L(7.0, 16.6),
                    L(6.4, 16.6),
                    Q(3.2, 16.6, 3.2, 13.4),
                    L(3.2, 7.8),
                    Q(3.2, 4.6, 6.4, 4.6),
                    Z,
                ],
            ),
            Icon::Close => (
                vec![],
                vec![M(6.5, 6.5), L(17.5, 17.5), M(17.5, 6.5), L(6.5, 17.5)],
            ),
            Icon::Send => (
                vec![],
                vec![
                    M(12.0, 19.4),
                    L(12.0, 5.4),
                    M(6.2, 11.0),
                    L(12.0, 5.2),
                    L(17.8, 11.0),
                ],
            ),
            Icon::Plus => (
                vec![],
                vec![M(12.0, 5.0), L(12.0, 19.0), M(5.0, 12.0), L(19.0, 12.0)],
            ),
            // The plus without its upright.
            Icon::Minus => (vec![], vec![M(5.0, 12.0), L(19.0, 12.0)]),
            // The chevron turned back.
            Icon::Back => (vec![], vec![M(14.6, 6.0), L(8.6, 12.0), L(14.6, 18.0)]),
            // A paperclip.
            Icon::Attach => (
                vec![],
                vec![
                    M(15.6, 8.4),
                    L(9.6, 14.4),
                    Q(8.4, 15.6, 9.6, 16.8),
                    Q(10.8, 18.0, 12.0, 16.8),
                    L(18.0, 10.8),
                    Q(20.4, 8.4, 18.0, 6.0),
                    Q(15.6, 3.6, 13.2, 6.0),
                    L(6.6, 12.6),
                    Q(3.0, 16.2, 6.6, 19.6),
                    Q(10.0, 22.4, 13.4, 19.0),
                    L(18.8, 13.6),
                ],
            ),
            // A tick.
            Icon::Check => (vec![], vec![M(5.4, 12.6), L(10.0, 17.2), L(18.6, 7.4)]),
            // Pointing right; turned a quarter down when what it folds is open.
            Icon::Chevron => (vec![], vec![M(9.4, 6.0), L(15.4, 12.0), L(9.4, 18.0)]),
            // Pointing down: more below.
            Icon::Down => (vec![], vec![M(6.0, 9.4), L(12.0, 15.4), L(18.0, 9.4)]),
            // Up and to the right, out of the window: it opens elsewhere.
            Icon::External => (
                vec![],
                vec![
                    M(6.4, 17.6),
                    L(17.2, 6.8),
                    M(8.8, 6.4),
                    L(17.6, 6.4),
                    L(17.6, 15.2),
                ],
            ),
            // A battery half full, its nub on the right.
            Icon::Battery => (
                vec![
                    Round(5.6, 9.8, 6.4, 4.4, 1.2),
                    Round(20.0, 10.0, 2.2, 4.0, 1.1),
                ],
                vec![Round(2.8, 7.0, 16.0, 10.0, 3.0)],
            ),
            // A lightning bolt.
            Icon::Bolt => (
                vec![
                    M(13.6, 2.6),
                    L(5.4, 13.8),
                    L(11.2, 13.8),
                    L(10.2, 21.4),
                    L(18.6, 10.0),
                    L(12.6, 10.0),
                    Z,
                ],
                vec![],
            ),
            // A chip with its pins and a solid core.
            Icon::Chip => (
                vec![Round(9.6, 9.6, 4.8, 4.8, 1.4)],
                vec![
                    Round(6.0, 6.0, 12.0, 12.0, 3.0),
                    M(9.6, 2.6),
                    L(9.6, 5.4),
                    M(14.4, 2.6),
                    L(14.4, 5.4),
                    M(9.6, 18.6),
                    L(9.6, 21.4),
                    M(14.4, 18.6),
                    L(14.4, 21.4),
                    M(2.6, 9.6),
                    L(5.4, 9.6),
                    M(2.6, 14.4),
                    L(5.4, 14.4),
                    M(18.6, 9.6),
                    L(21.4, 9.6),
                    M(18.6, 14.4),
                    L(21.4, 14.4),
                ],
            ),
            // A stopwatch: its face, its hand and its button.
            Icon::Timer => (
                vec![Circle(12.0, 13.6, 1.6)],
                vec![
                    Circle(12.0, 13.6, 7.6),
                    M(12.0, 13.6),
                    L(12.0, 9.2),
                    M(9.8, 2.8),
                    L(14.2, 2.8),
                    M(12.0, 2.8),
                    L(12.0, 6.0),
                ],
            ),
            // Two waves over a dot.
            Icon::Wifi => (
                vec![Circle(12.0, 18.4, 1.9)],
                vec![
                    Arc(12.0, 19.0, 12.6, 225.0, 315.0),
                    Arc(12.0, 19.0, 7.2, 225.0, 315.0),
                ],
            ),
            // A drive, its light on.
            Icon::Disk => (
                vec![Circle(16.6, 14.8, 1.6)],
                vec![
                    Round(3.2, 5.6, 17.6, 12.8, 3.6),
                    M(6.8, 10.0),
                    L(12.4, 10.0),
                ],
            ),
            // A warm cup, steam rising.
            Icon::Cup => (
                vec![],
                vec![
                    M(4.6, 10.0),
                    L(5.2, 16.6),
                    Q(5.6, 20.0, 9.0, 20.0),
                    L(12.0, 20.0),
                    Q(15.4, 20.0, 15.8, 16.6),
                    L(16.4, 10.0),
                    Z,
                    Arc(16.6, 14.0, 2.8, -80.0, 90.0),
                    M(8.4, 3.0),
                    L(8.4, 6.2),
                    M(12.6, 3.0),
                    L(12.6, 6.2),
                ],
            ),
            // A page with its lines.
            Icon::Note => (
                vec![],
                vec![
                    Round(4.8, 3.2, 14.4, 17.6, 3.4),
                    M(8.6, 9.0),
                    L(15.4, 9.0),
                    M(8.6, 12.8),
                    L(15.4, 12.8),
                    M(8.6, 16.6),
                    L(12.4, 16.6),
                ],
            ),
            // A board, its clip solid, two lines on it.
            Icon::Clipboard => (
                vec![Round(8.4, 2.2, 7.2, 4.6, 1.8)],
                vec![
                    Round(4.8, 4.6, 14.4, 16.6, 3.2),
                    M(8.6, 11.6),
                    L(15.4, 11.6),
                    M(8.6, 15.6),
                    L(13.2, 15.6),
                ],
            ),
            // A globe: its rim, a meridian and the equator.
            Icon::Globe => (
                vec![],
                vec![
                    Circle(12.0, 12.0, 8.8),
                    M(12.0, 3.2),
                    Q(6.4, 12.0, 12.0, 20.8),
                    M(12.0, 3.2),
                    Q(17.6, 12.0, 12.0, 20.8),
                    M(3.6, 12.0),
                    L(20.4, 12.0),
                ],
            ),
            // A list: one thing ticked, one still to do.
            Icon::Checklist => (
                vec![Circle(6.2, 16.8, 1.9)],
                vec![
                    M(3.4, 7.6),
                    L(5.6, 9.8),
                    L(9.2, 5.6),
                    M(12.6, 7.8),
                    L(20.6, 7.8),
                    M(12.6, 16.8),
                    L(20.6, 16.8),
                ],
            ),
            // A terminal's window, its prompt and caret.
            Icon::Prompt => (
                vec![],
                vec![
                    Round(2.8, 4.4, 18.4, 15.2, 3.6),
                    M(7.2, 9.4),
                    L(10.0, 12.0),
                    L(7.2, 14.6),
                    M(12.6, 15.0),
                    L(16.8, 15.0),
                ],
            ),
            // Two braces.
            Icon::Braces => (
                vec![],
                vec![
                    M(9.2, 4.0),
                    Q(6.4, 4.0, 6.4, 6.8),
                    L(6.4, 9.6),
                    Q(6.4, 12.0, 4.0, 12.0),
                    Q(6.4, 12.0, 6.4, 14.4),
                    L(6.4, 17.2),
                    Q(6.4, 20.0, 9.2, 20.0),
                    M(14.8, 4.0),
                    Q(17.6, 4.0, 17.6, 6.8),
                    L(17.6, 9.6),
                    Q(17.6, 12.0, 20.0, 12.0),
                    Q(17.6, 12.0, 17.6, 14.4),
                    L(17.6, 17.2),
                    Q(17.6, 20.0, 14.8, 20.0),
                ],
            ),
            // The battery nearly out, then full.
            Icon::BatteryLow => (
                vec![
                    Round(5.6, 9.8, 2.6, 4.4, 1.2),
                    Round(20.0, 10.0, 2.2, 4.0, 1.1),
                ],
                vec![Round(2.8, 7.0, 16.0, 10.0, 3.0)],
            ),
            Icon::BatteryFull => (
                vec![
                    Round(5.6, 9.8, 10.4, 4.4, 1.2),
                    Round(20.0, 10.0, 2.2, 4.0, 1.1),
                ],
                vec![Round(2.8, 7.0, 16.0, 10.0, 3.0)],
            ),
            // A thermometer: its tube, its bulb and what rose in it.
            Icon::Thermo => (
                vec![Circle(12.0, 17.4, 3.8), Round(10.8, 9.0, 2.4, 8.0, 1.2)],
                vec![Round(9.4, 2.8, 5.2, 12.4, 2.6)],
            ),
            // A memory stick: its chips and its pins.
            Icon::Memory => (
                vec![
                    Round(6.0, 9.6, 3.4, 3.8, 0.8),
                    Round(10.3, 9.6, 3.4, 3.8, 0.8),
                    Round(14.6, 9.6, 3.4, 3.8, 0.8),
                ],
                vec![
                    Round(2.8, 6.8, 18.4, 9.4, 2.4),
                    M(6.4, 16.4),
                    L(6.4, 19.6),
                    M(10.1, 16.4),
                    L(10.1, 19.6),
                    M(13.9, 16.4),
                    L(13.9, 19.6),
                    M(17.6, 16.4),
                    L(17.6, 19.6),
                ],
            ),
            // A pocket: its rounded bottom, its seam and a button.
            Icon::Pocket => (
                vec![Circle(12.0, 13.4, 1.7)],
                vec![
                    M(4.0, 4.2),
                    L(20.0, 4.2),
                    L(20.0, 11.6),
                    Q(20.0, 20.4, 12.0, 20.4),
                    Q(4.0, 20.4, 4.0, 11.6),
                    Z,
                    M(4.0, 8.4),
                    Q(12.0, 11.0, 20.0, 8.4),
                ],
            ),
            // A shield with a tick.
            Icon::Shield => (
                vec![],
                vec![
                    M(12.0, 2.8),
                    L(19.4, 5.6),
                    L(19.4, 11.0),
                    C(19.4, 15.8, 16.4, 19.2, 12.0, 21.2),
                    C(7.6, 19.2, 4.6, 15.8, 4.6, 11.0),
                    L(4.6, 5.6),
                    Z,
                    M(8.6, 11.8),
                    L(11.0, 14.2),
                    L(15.6, 9.2),
                ],
            ),
            // A plug: its two prongs, its body and its cord.
            Icon::Plug => (
                vec![],
                vec![
                    M(9.0, 2.8),
                    L(9.0, 6.8),
                    M(15.0, 2.8),
                    L(15.0, 6.8),
                    M(5.6, 7.2),
                    L(18.4, 7.2),
                    L(18.4, 10.4),
                    Q(18.4, 16.0, 12.0, 16.0),
                    Q(5.6, 16.0, 5.6, 10.4),
                    Z,
                    M(12.0, 16.0),
                    L(12.0, 21.2),
                ],
            ),
            // A bell: its dome on its rim, its knob and its clapper.
            Icon::Bell => (
                vec![Circle(12.0, 19.8, 1.7)],
                vec![
                    M(6.6, 16.4),
                    L(6.6, 11.2),
                    C(6.6, 7.6, 8.8, 5.4, 12.0, 5.4),
                    C(15.2, 5.4, 17.4, 7.6, 17.4, 11.2),
                    L(17.4, 16.4),
                    M(4.2, 16.4),
                    L(19.8, 16.4),
                    M(12.0, 2.8),
                    L(12.0, 5.4),
                ],
            ),
            // A jelly: its gumdrop, its eyes and its antenna's loop.
            Icon::Wibble => (
                vec![
                    Circle(9.6, 13.0, 1.4),
                    Circle(14.4, 13.0, 1.4),
                    Circle(15.4, 2.6, 1.7),
                ],
                vec![
                    M(5.0, 17.6),
                    L(5.0, 12.6),
                    C(5.0, 8.4, 8.2, 5.6, 12.0, 5.6),
                    C(15.8, 5.6, 19.0, 8.4, 19.0, 12.6),
                    L(19.0, 17.6),
                    Q(19.0, 20.4, 16.2, 20.4),
                    L(7.8, 20.4),
                    Q(5.0, 20.4, 5.0, 17.6),
                    Z,
                    M(12.0, 5.6),
                    Q(12.4, 3.6, 14.0, 3.0),
                ],
            ),
            // A caillou: a round stone, wider on its left, two crystals of
            // its geode on top, its eyes.
            Icon::Caillou => (
                vec![
                    M(9.4, 8.0),
                    L(11.0, 3.0),
                    L(12.6, 8.0),
                    Z,
                    M(12.4, 8.0),
                    L(14.6, 4.4),
                    L(16.2, 8.0),
                    Z,
                    Circle(9.8, 14.4, 1.3),
                    Circle(15.0, 14.4, 1.3),
                ],
                vec![
                    M(3.6, 15.0),
                    C(3.6, 10.2, 7.6, 8.0, 12.4, 8.0),
                    C(17.6, 8.0, 20.6, 10.8, 20.6, 15.0),
                    C(20.6, 18.8, 17.6, 20.6, 12.4, 20.6),
                    C(6.6, 20.6, 3.6, 19.0, 3.6, 15.0),
                    Z,
                ],
            ),
            // A tiggy: a round cub's head, its ears, a stripe on its brow,
            // its eyes and its nose.
            Icon::Tiggy => (
                vec![
                    Circle(6.0, 6.4, 2.6),
                    Circle(18.0, 6.4, 2.6),
                    Circle(9.2, 13.2, 1.3),
                    Circle(14.8, 13.2, 1.3),
                    M(10.6, 15.8),
                    L(13.4, 15.8),
                    L(12.0, 17.4),
                    Z,
                ],
                vec![Circle(12.0, 13.2, 7.8), M(12.0, 5.4), L(12.0, 8.2)],
            ),
            // A melow: a melon a little wider than tall, its stem and leaf,
            // its sunglasses.
            Icon::Melow => (
                vec![
                    M(13.4, 5.0),
                    Q(16.8, 2.4, 19.4, 4.2),
                    Q(16.6, 6.6, 13.4, 5.0),
                    Z,
                    Round(6.2, 11.4, 5.0, 3.4, 1.4),
                    Round(12.8, 11.4, 5.0, 3.4, 1.4),
                ],
                vec![
                    M(3.2, 13.6),
                    C(3.2, 9.0, 7.2, 6.4, 12.0, 6.4),
                    C(16.8, 6.4, 20.8, 9.0, 20.8, 13.6),
                    C(20.8, 18.2, 16.8, 20.8, 12.0, 20.8),
                    C(7.2, 20.8, 3.2, 18.2, 3.2, 13.6),
                    Z,
                    M(12.0, 6.4),
                    Q(12.0, 4.4, 13.4, 3.2),
                ],
            ),
            // A sprig: a pot a little narrower at its foot, its two leaves
            // on a short stem, its eyes on the pot.
            Icon::Sprig => (
                vec![
                    M(12.0, 8.0),
                    C(10.2, 4.0, 6.6, 3.4, 4.2, 4.8),
                    C(5.4, 8.0, 8.8, 9.2, 12.0, 8.0),
                    Z,
                    M(12.0, 7.0),
                    C(13.6, 3.2, 17.4, 2.2, 19.8, 3.4),
                    C(18.8, 6.6, 15.4, 8.0, 12.0, 7.0),
                    Z,
                    Circle(9.6, 15.6, 1.3),
                    Circle(14.4, 15.6, 1.3),
                ],
                vec![
                    M(4.6, 11.6),
                    L(19.4, 11.6),
                    L(17.4, 20.6),
                    L(6.6, 20.6),
                    Z,
                    M(12.0, 11.6),
                    L(12.0, 7.0),
                ],
            ),
            // A pencil leaning to the right, its tip at the bottom left,
            // the band behind the tip.
            Icon::Pencil => (
                vec![],
                vec![
                    M(15.2, 4.6),
                    L(19.4, 8.8),
                    L(9.0, 19.2),
                    L(4.6, 19.4),
                    L(4.8, 15.0),
                    Z,
                    M(12.8, 7.0),
                    L(17.0, 11.2),
                ],
            ),
        };
        Glyph { fill, stroke }
    }

    /// The filled shapes and the stroked lines, scaled to `size` points and
    /// flipped y-up for a layer.
    pub fn paths(self, size: f64) -> (CFRetained<CGPath>, CFRetained<CGPath>) {
        let glyph = self.glyph();
        (build(&glyph.fill, size), build(&glyph.stroke, size))
    }

    /// A layer `size` points square drawing the icon in `color`.
    pub fn layer(self, size: f64, color: Rgb) -> Retained<CALayer> {
        let layer = CALayer::new();
        layer.setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(size, size)));
        let (fill, stroke) = self.paths(size);
        let filled = CAShapeLayer::new();
        filled.setPath(Some(&fill));
        let stroked = CAShapeLayer::new();
        stroked.setPath(Some(&stroke));
        stroked.setFillColor(None);
        stroked.setLineWidth(STROKE * size / GRID);
        // SAFETY: Core Animation's line cap and join constants are immutable statics.
        unsafe {
            stroked.setLineCap(kCALineCapRound);
            stroked.setLineJoin(kCALineJoinRound);
        }
        layer.addSublayer(&filled);
        layer.addSublayer(&stroked);
        recolor(&layer, color);
        layer
    }
}

impl Icon {
    /// An image `size` points square drawing the icon in `color`, for text
    /// (an attachment after a link).
    pub fn image(self, size: f64, color: Rgb) -> Retained<NSImage> {
        let (fill, stroke) = self.paths(size);
        let color = color.cg();
        let draw = RcBlock::new(move |_rect: NSRect| -> Bool {
            let Some(context) = NSGraphicsContext::currentContext() else {
                return Bool::NO;
            };
            let context = context.CGContext();
            let c = Some(&*context);
            CGContext::set_fill_color_with_color(c, Some(&color));
            CGContext::add_path(c, Some(&fill));
            CGContext::fill_path(c);
            CGContext::set_stroke_color_with_color(c, Some(&color));
            CGContext::set_line_width(c, STROKE * size / GRID);
            CGContext::set_line_cap(c, CGLineCap::Round);
            CGContext::set_line_join(c, CGLineJoin::Round);
            CGContext::add_path(c, Some(&stroke));
            CGContext::stroke_path(c);
            Bool::YES
        });
        NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(size, size), false, &draw)
    }
}

/// Paints an icon layer made by [`Icon::layer`] in `color`.
pub fn recolor(layer: &CALayer, color: Rgb) {
    // SAFETY: the sublayers are read, not mutated while iterated.
    let Some(parts) = (unsafe { layer.sublayers() }) else {
        return;
    };
    let cg = color.cg();
    for (index, part) in parts.iter().enumerate() {
        let Ok(shape) = part.downcast::<CAShapeLayer>() else {
            continue;
        };
        if index == 0 {
            shape.setFillColor(Some(&cg));
        } else {
            shape.setStrokeColor(Some(&cg));
        }
    }
}

/// Splits an arc into cubic curves of a quarter turn at most, y-down.
fn arc(cx: f64, cy: f64, r: f64, from: f64, to: f64, out: &mut Vec<Cmd>) {
    let (from, to) = (from.to_radians(), to.to_radians());
    let pieces = ((to - from).abs() / (PI / 2.0)).ceil().max(1.0) as usize;
    let step = (to - from) / pieces as f64;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |a: f64| (cx + r * a.cos(), cy + r * a.sin());
    let start = at(from);
    out.push(M(start.0, start.1));
    for i in 0..pieces {
        let (a0, a1) = (from + step * i as f64, from + step * (i + 1) as f64);
        let (p0, p1) = (at(a0), at(a1));
        out.push(C(
            p0.0 - k * r * a0.sin(),
            p0.1 + k * r * a0.cos(),
            p1.0 + k * r * a1.sin(),
            p1.1 - k * r * a1.cos(),
            p1.0,
            p1.1,
        ));
    }
}

/// The commands with arcs, circles and rounded rects spelled out as curves.
fn expand(cmds: &[Cmd]) -> Vec<Cmd> {
    let mut out = Vec::with_capacity(cmds.len() * 2);
    for &cmd in cmds {
        match cmd {
            Arc(cx, cy, r, from, to) => arc(cx, cy, r, from, to, &mut out),
            Circle(cx, cy, r) => {
                arc(cx, cy, r, 0.0, 360.0, &mut out);
                out.push(Z);
            }
            Round(x, y, w, h, r) => {
                let r = r.min(w / 2.0).min(h / 2.0);
                out.extend([
                    M(x + r, y),
                    L(x + w - r, y),
                    Q(x + w, y, x + w, y + r),
                    L(x + w, y + h - r),
                    Q(x + w, y + h, x + w - r, y + h),
                    L(x + r, y + h),
                    Q(x, y + h, x, y + h - r),
                    L(x, y + r),
                    Q(x, y, x + r, y),
                    Z,
                ]);
            }
            other => out.push(other),
        }
    }
    out
}

fn build(cmds: &[Cmd], size: f64) -> CFRetained<CGPath> {
    let scale = size / GRID;
    let (x, y) = (|x: f64| x * scale, |y: f64| (GRID - y) * scale);
    let path = CGMutablePath::new();
    let p = Some(&*path);
    let null = std::ptr::null();
    for cmd in expand(cmds) {
        // SAFETY: a null transform is the identity; the path is a live mutable path.
        unsafe {
            match cmd {
                M(a, b) => CGMutablePath::move_to_point(p, null, x(a), y(b)),
                L(a, b) => CGMutablePath::add_line_to_point(p, null, x(a), y(b)),
                Q(c, d, a, b) => {
                    CGMutablePath::add_quad_curve_to_point(p, null, x(c), y(d), x(a), y(b))
                }
                C(c1, d1, c2, d2, a, b) => CGMutablePath::add_curve_to_point(
                    p,
                    null,
                    x(c1),
                    y(d1),
                    x(c2),
                    y(d2),
                    x(a),
                    y(b),
                ),
                Z => CGMutablePath::close_subpath(p),
                Arc(..) | Circle(..) | Round(..) => unreachable!("expanded above"),
            }
        }
    }
    CFRetained::from(&*path as &CGPath)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(cmds: &[Cmd]) -> Vec<(f64, f64)> {
        expand(cmds)
            .into_iter()
            .flat_map(|cmd| match cmd {
                M(a, b) | L(a, b) => vec![(a, b)],
                Q(c, d, a, b) => vec![(c, d), (a, b)],
                C(c1, d1, c2, d2, a, b) => vec![(c1, d1), (c2, d2), (a, b)],
                _ => vec![],
            })
            .collect()
    }

    #[test]
    fn every_icon_draws_inside_the_grid() {
        for icon in Icon::ALL {
            let glyph = icon.glyph();
            assert!(
                !glyph.fill.is_empty() || !glyph.stroke.is_empty(),
                "{icon:?} draws nothing"
            );
            // A stroke's round cap reaches half its width past its points.
            let reach = STROKE / 2.0;
            for (x, y) in points(&glyph.stroke) {
                assert!(
                    (reach..=GRID - reach).contains(&x) && (reach..=GRID - reach).contains(&y),
                    "{icon:?} strokes off the grid at ({x:.1}, {y:.1})"
                );
            }
            for (x, y) in points(&glyph.fill) {
                assert!(
                    (0.5..=GRID - 0.5).contains(&x) && (0.5..=GRID - 0.5).contains(&y),
                    "{icon:?} fills off the grid at ({x:.1}, {y:.1})"
                );
            }
        }
    }

    #[test]
    fn paths_scale_to_the_size_asked() {
        let (fill, stroke) = Icon::Todo.paths(15.0);
        assert!(CGPath::is_empty(Some(&fill)));
        let bounds = CGPath::bounding_box(Some(&stroke));
        assert!(
            bounds.size.width <= 15.0 && bounds.size.width > 10.0,
            "{bounds:?}"
        );
        // y-up: the check's low point (y 15.4 on the grid) sits above the bottom.
        assert!(bounds.origin.y >= 0.0);
        let labels: std::collections::HashSet<_> = Icon::ALL.iter().map(|i| i.label()).collect();
        assert_eq!(labels.len(), Icon::ALL.len());
    }

    #[test]
    fn arcs_stay_on_their_circle() {
        let mut out = Vec::new();
        arc(12.0, 12.0, 8.0, -20.0, 248.0, &mut out);
        for cmd in out {
            if let C(_, _, _, _, x, y) = cmd {
                let r = ((x - 12.0).powi(2) + (y - 12.0).powi(2)).sqrt();
                assert!((r - 8.0).abs() < 1e-9);
            }
        }
    }
}
