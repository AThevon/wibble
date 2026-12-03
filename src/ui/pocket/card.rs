//! One card of the pocket, drawn from a module's `Card`: a floating `paper`
//! pebble (as the creature's menu), its title in a label, the reading in
//! a title, one more line if the module gave one, its tone as a mark
//! before the title. Every text wraps to the card's width, never cut.
//!
//! A card whose action is a switch is the switch itself: no toggle on it,
//! a click anywhere, Space or Return turns it ([`CardSwitch`]). Off, it
//! looks like any other card (no mark, the same shadow); on, the card is
//! `chosen` with its texts and a full dot at the end of its title line in
//! `onchosen`, on `chosen`'s shadow. The `chosen` side is a copy of the
//! card's face in a circle that grows from the click until it covers the
//! card ([`flip`]); the new texts are crisp in it at once and only fade in
//! outside it. A press shrinks the whole card (its shadow too) evenly,
//! and the pop of a turn plays on the whole card as well, apart from
//! what hover moves. A turn shows at once and is sent to the module; if
//! the module has not said so by the end of the motion, the card turns
//! back.
//!
//! A card's buttons (a timer's "Start", its − and +) go under the text,
//! the titled ones from the left, the icons at the right end (on a row of
//! their own when they do not fit beside); VoiceOver reads the card as
//! one group (title, reading, detail), each button as its own control.
//!
//! A card shows as its [`Look`] says, the pocket's profile choosing it:
//! comfortable (as it always was) or compact (less padding, its figure in
//! body type); its figure first (the title small over the reading) or
//! its words first (the title big, the reading small under it); its
//! module's icon before its title; its own colour, from the theme's
//! roles, on a dot before its title, its figure and its icon, where it
//! reads (never a fill: the card stays its `paper`).
//!
//! A card whose module has a panel opens it in place in the pocket: a
//! click anywhere but on its buttons, Space or Return, through the same
//! clear view as a switch's ([`CardSwitch`] as a [`Kind::Button`]); it
//! lifts on hover and shrinks while pressed as a switch card does, and
//! VoiceOver reads it as a button with its words and a hint. Any other
//! card does nothing on a click.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CACurrentMediaTime, CALayer, CAShapeLayer, CATextLayer, CATransaction};

use super::flip::{self, FRAME_RATE, Frame, Ink, Turn};
use super::gauge::{self, GaugeLayers, Inks};
use super::more::{self, MoreView};
use super::switch::{CardSwitch, Kind};
use super::text::{Text, measure, wrap};
use crate::module::pocket::{Lead, Tint};
use crate::module::{Block, Card, CardAction, ControlKey, Gauge, Input, MenuKind, Tone, Value};
use crate::ui::design::color::Rgb;
use crate::ui::design::elevation::{Elevation, HOVER_LIFT};
use crate::ui::design::flourish;
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::keyframes::{self, play_numbers, play_rects};
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Mode, Palette, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::skin::{self, Flags, Motion, State};
use crate::ui::design::views::{ButtonContent, ButtonKind, Pebble, PebbleButton, Surface};
use crate::ui::settings_page::SendInput;

/// Inside the card, from its edge to what it holds.
pub const PAD: f64 = space::CARD_PADDING;
/// A line of each text (its role's line height) and the gap under the title.
const TITLE: f64 = 14.0;
const TITLE_GAP: f64 = space::XS;
const READING: f64 = 23.0;
const DETAIL: f64 = 17.0;
/// Above the buttons, their pebbles' height, between two of them and
/// between their rows.
const ACTION_GAP: f64 = space::M;
const PRESS: f64 = space::HEIGHT_S;
const BUTTON_GAP: f64 = space::XS;
/// Between the reading and the icons at the end of its line.
const GROUP_GAP: f64 = space::S;
/// An icon button's width (a compact small pebble), to keep room for it
/// on the reading's line.
const ICON_BUTTON: f64 = 30.0;
/// A stand-in's dashed edge: its width, its `ink2`'s strength, its
/// dashes (drawn, then left), as the edit mode's ghosts have it.
const STAND_IN_EDGE: f64 = 2.0;
const STAND_IN_EDGE_ALPHA: f64 = 0.55;
const STAND_IN_DASH: (f64, f64) = (5.0, 4.0);
/// Between the reading and the icons after it, on its line.
const BESIDE_GAP: f64 = space::M;
/// The row of a button that sits on the reading's line, after it.
pub const BESIDE: usize = usize::MAX;
/// The tone's mark before the title, and the room after it.
const MARK: f64 = space::DOT;
const MARK_GAP: f64 = 6.0;
const MARK_RIM: f64 = 1.5;
/// A switch card lifts on hover and does not tilt: the row stays level.
const SWITCH_MOTION: Motion = Motion {
    lift: HOVER_LIFT,
    tilt: 0.0,
    squash: false,
};
/// How long after a turn a changed text still lifts in.
const LIFT_AFTER: f64 = 1.0;
/// Room the fill keeps for a card that grows while it spreads (a reading
/// that takes a second line).
const GROWTH: f64 = READING;

/// Inside a compact card, and under its title.
const COMPACT_PAD: f64 = space::M;
const COMPACT_GAP: f64 = space::XXS;
/// Between the module's icon and the title.
const ICON_GAP: f64 = 6.0;
/// The least contrast a tinted text keeps on the card: a big figure's,
/// and a small one's.
const BIG_CONTRAST: f64 = 3.0;
const SMALL_CONTRAST: f64 = 4.5;

/// How a card shows (the slot's options and the profile's density).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub compact: bool,
    pub lead: Lead,
    /// Its module's icon, before its title.
    pub icon: Option<Icon>,
    pub tint: Tint,
    /// The cells it covers across and down (none said: one): more than
    /// one, its figure bigger and in a card taller than its texts, the
    /// texts in the middle of its height; two by two and more, or across
    /// three columns and more, its module's blocks beside its reading
    /// (`more`).
    pub span: (u8, u8),
    /// Its module's own colour, for its gauge while the card has no tint
    /// of its own (`Plain`: the accent).
    pub hue: Tint,
    /// Its gauge left out (the user turned it off for this card).
    pub no_gauge: bool,
    /// A stand-in for a card its module does not offer now: quieter, on
    /// `paper2` within a dashed edge, flat, its texts in `ink2`; its one
    /// button is what fixes it.
    pub stand_in: bool,
}

impl Look {
    /// More than one cell: the figure a size up.
    pub fn roomy(self) -> bool {
        self.span.0 > 1 || self.span.1 > 1
    }

    /// Big enough for its module's blocks besides its reading: two by
    /// two and more, or one row across three columns and more.
    pub fn holds_more(self) -> bool {
        (self.span.0 >= 2 && self.span.1 >= 2) || self.across()
    }

    /// One row across three columns and more: its texts in its first
    /// cell, its blocks beside them.
    pub fn across(self) -> bool {
        self.span.1 <= 1 && self.span.0 >= 3
    }

    /// The width its texts take in a card `width` wide: across the grid
    /// with blocks beside them, one cell; else the card's.
    pub fn text_width(self, width: f64, blocks: bool) -> f64 {
        if blocks && self.across() {
            super::layout::Cells::of(self.compact).column.min(width)
        } else {
            width
        }
    }

    /// The gauge of `card` as this look shows it, if any.
    pub fn gauge_of(self, card: &Card) -> Option<&Gauge> {
        card.art.gauge.as_ref().filter(|_| !self.no_gauge)
    }
}

impl Look {
    /// Inside the card, from its edge.
    pub fn pad(self) -> f64 {
        if self.compact { COMPACT_PAD } else { PAD }
    }

    /// Under the title.
    fn gap(self) -> f64 {
        if self.compact { COMPACT_GAP } else { TITLE_GAP }
    }

    /// The figure's role: a title, body type when compact; a size up in
    /// a card of two cells.
    fn big(self) -> Role {
        match (self.compact, self.roomy()) {
            (true, false) => Role::BodyStrong,
            (true, true) | (false, false) => Role::Title,
            (false, true) => Role::Display,
        }
    }

    /// The title's role: small over the figure, or big with the words
    /// first (never past a title: words are read, not glanced at).
    pub fn title_role(self) -> Role {
        match self.lead {
            Lead::Figure => Role::Label,
            Lead::Words => Look {
                span: (1, 1),
                ..self
            }
            .big(),
        }
    }

    /// The reading's role: big with the figure first, else a small figure.
    pub fn reading_role(self) -> Role {
        match self.lead {
            Lead::Figure => self.big(),
            Lead::Words => Role::Figure,
        }
    }

    fn title_line(self) -> f64 {
        self.title_role().style().line_height
    }

    fn reading_line(self) -> f64 {
        self.reading_role().style().line_height
    }

    /// The icon's size, as tall as the title's line about.
    fn icon_size(self) -> f64 {
        match self.lead {
            Lead::Figure => space::ICON_S,
            Lead::Words if self.compact => space::ICON_S,
            Lead::Words => space::ICON_M,
        }
    }

    /// What goes before the title on its line: the mark, the icon.
    fn prefix(self, at: MarkAt) -> f64 {
        let mark = if at == MarkAt::Before {
            MARK + MARK_GAP
        } else {
            0.0
        };
        let icon = if self.icon.is_some() {
            self.icon_size() + ICON_GAP
        } else {
            0.0
        };
        mark + icon
    }
}

/// The theme's role a tint names, if any.
pub fn tint_token(tint: Tint) -> Option<Token> {
    match tint {
        Tint::Plain => None,
        Tint::Accent => Some(Token::Accent),
        Tint::Loop => Some(Token::Loop),
        Tint::Moss => Some(Token::Moss),
        Tint::Soil => Some(Token::Soil),
    }
}

/// The inks of a card's title, reading and detail on its `paper`: the
/// lead's, the reading in the card's tint, moved toward `ink` as much as
/// it needs to keep its contrast.
fn inks(look: Look, palette: &Palette) -> [Rgb; 3] {
    if look.stand_in {
        // Quieter than a card, still read at a glance: its title and its
        // reason in `ink2`.
        let quiet = palette.rgb(Token::Ink2);
        return [quiet, quiet, quiet];
    }
    let [title, reading] = match look.lead {
        Lead::Figure => [Token::Ink2, Token::Ink],
        Lead::Words => [Token::Ink, Token::Ink2],
    };
    let least = match look.lead {
        Lead::Figure => BIG_CONTRAST,
        Lead::Words => SMALL_CONTRAST,
    };
    let reading = tint_ink(look.tint, palette, least).unwrap_or(palette.rgb(reading));
    [palette.rgb(title), reading, palette.rgb(Token::Ink2)]
}

/// The inks of a card's gauge: its tint where it stands out (else moved
/// toward `ink` until it does), else its module's own colour, else the
/// accent; on its `paper`, the words inside it in `ink2`.
fn gauge_inks(look: Look, palette: &Palette) -> Inks {
    let fill = tint_ink(look.tint, palette, BIG_CONTRAST)
        .or_else(|| tint_ink(look.hue, palette, BIG_CONTRAST))
        .or_else(|| tint_ink(Tint::Accent, palette, BIG_CONTRAST))
        .unwrap_or(palette.rgb(Token::Accent));
    Inks::new(
        fill,
        palette.rgb(Token::Paper),
        palette.rgb(Token::Ink),
        palette.rgb(Token::Ink2),
    )
}

/// The icon's ink: the tint (where it stands out, else moved toward
/// `ink` until it does), else `ink2`.
fn icon_ink(look: Look, palette: &Palette) -> Rgb {
    tint_ink(look.tint, palette, BIG_CONTRAST).unwrap_or(palette.rgb(Token::Ink2))
}

/// The card's own colour as it reads on its `paper` with `least`
/// contrast: the tint's role as it is where it does (the accent), else
/// mixed toward `ink` a step at a time until it does (a pale moss or loop
/// in light, the dark soil in dark), so the colour the user chose always
/// shows, and in the same hue. `None` without a tint.
pub fn tint_ink(tint: Tint, palette: &Palette, least: f64) -> Option<Rgb> {
    let token = tint_token(tint)?;
    let (color, ink, paper) = (
        palette.rgb(token),
        palette.rgb(Token::Ink),
        palette.rgb(Token::Paper),
    );
    (0..=20)
        .map(|step| color.mix(ink, f64::from(step) * 0.05))
        .find(|each| each.contrast(paper) >= least)
        .or(Some(ink))
}

/// What decides a card's views: a new render of the same shape updates
/// them in place, so a card just turned keeps moving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub module: &'static str,
    pub key: ControlKey,
    /// Its buttons, or the switch it is.
    pub actions: [Option<ActionKind>; Card::MAX_ACTIONS],
    /// A click opens its module's panel.
    pub opens: bool,
    /// How it shows.
    pub look: Look,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Press,
    Switch,
}

impl Shape {
    /// `card` of `module`, which opens a panel when `panel` (unless it is
    /// a switch).
    pub fn of(module: &'static str, card: &Card, panel: bool) -> Shape {
        let mut actions = [None; Card::MAX_ACTIONS];
        if switch_of(card).is_some() {
            actions[0] = Some(ActionKind::Switch);
        } else {
            for (slot, _) in actions.iter_mut().zip(buttons(card)) {
                *slot = Some(ActionKind::Press);
            }
        }
        Shape {
            module,
            key: card.key,
            actions,
            opens: opens_panel(card, panel),
            look: Look::default(),
        }
    }
}

/// Whether the card is a switch, and whether it is on: its first switch
/// is the whole card.
pub fn switch_of(card: &Card) -> Option<bool> {
    card.actions.iter().find_map(|action| match action.kind {
        MenuKind::Switch(on) => Some(on),
        _ => None,
    })
}

/// The card's buttons, in order, [`Card::MAX_ACTIONS`] at most: none on
/// a switch.
pub fn buttons(card: &Card) -> Vec<&CardAction> {
    if switch_of(card).is_some() {
        return Vec::new();
    }
    card.actions
        .iter()
        .filter(|action| action.kind == MenuKind::Do)
        .take(Card::MAX_ACTIONS)
        .collect()
}

/// What a button shows: its title, or its icon alone.
pub fn content(action: &CardAction) -> ButtonContent {
    ButtonContent {
        label: if action.icon.is_some() {
            String::new()
        } else {
            action.title.clone()
        },
        icon: action.icon,
        count: None,
    }
}

/// Whether a click on the card opens its module's panel: a module with
/// one, and a card that is not a switch (a switch turns).
pub fn opens_panel(card: &Card, panel: bool) -> bool {
    panel && switch_of(card).is_none()
}

/// What a card that opens a panel calls when clicked: its module, its
/// key, and whether the keyboard (or VoiceOver) pressed it.
pub type Open = Rc<dyn Fn(&'static str, ControlKey, bool)>;

/// Where a card's mark goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MarkAt {
    /// None: a calm card, a switch that is off.
    Nowhere,
    /// Before the title: a tone that says something.
    Before,
    /// At the end of the title's line: a switch's dot once on, so its
    /// title stays where it is as it turns.
    End,
}

fn mark_at(card: &Card, look: Look) -> MarkAt {
    if switch_of(card).is_some() {
        MarkAt::End
    } else if card.tone != Tone::Calm || look.tint != Tint::Plain {
        MarkAt::Before
    } else {
        MarkAt::Nowhere
    }
}

/// Where buttons `widths` wide (and whether each is an icon) go in a card
/// `inner` wide: each one's x from the padding and its row, and how many
/// rows they take under the texts. The titled ones on a row from the
/// left; the icons (the timer's − and +) at the end of the reading's line
/// ([`BESIDE`]), next to what they change. Pure.
pub fn button_places(widths: &[(f64, bool)], inner: f64) -> (Vec<(f64, usize)>, usize) {
    button_places_in(widths, inner, true)
}

/// As [`button_places`], the icons beside the reading only when `beside`;
/// else at the end of the first row (the titled ones from its left), or
/// on a row of their own when both do not fit. Pure.
pub fn button_places_in(
    widths: &[(f64, bool)],
    inner: f64,
    beside: bool,
) -> (Vec<(f64, usize)>, usize) {
    if !beside {
        return row_places(widths, inner);
    }
    let icons: Vec<f64> = widths
        .iter()
        .filter(|(_, icon)| *icon)
        .map(|(width, _)| *width)
        .collect();
    let icons = icons.iter().sum::<f64>() + icons.len().saturating_sub(1) as f64 * BUTTON_GAP;
    let mut places = Vec::with_capacity(widths.len());
    let (mut left, mut right) = (0.0, (inner - icons).max(0.0));
    let mut titled = false;
    for (width, icon) in widths {
        if *icon {
            places.push((right, BESIDE));
            right += width + BUTTON_GAP;
        } else {
            places.push((left, 0));
            left += width + BUTTON_GAP;
            titled = true;
        }
    }
    (places, usize::from(titled))
}

/// The buttons on rows under the texts: the titled ones from the left,
/// the icons at the right end of the same row when they fit, else of a
/// row of their own.
fn row_places(widths: &[(f64, bool)], inner: f64) -> (Vec<(f64, usize)>, usize) {
    let sum = |icon: bool| {
        let each: Vec<f64> = widths
            .iter()
            .filter(|(_, is)| *is == icon)
            .map(|(w, _)| *w)
            .collect();
        each.iter().sum::<f64>() + each.len().saturating_sub(1) as f64 * BUTTON_GAP
    };
    let (titled, icons) = (sum(false), sum(true));
    let has_titled = widths.iter().any(|(_, icon)| !icon);
    let has_icons = widths.iter().any(|(_, icon)| *icon);
    let together = !has_titled || !has_icons || titled + GROUP_GAP + icons <= inner;
    let icon_row = usize::from(!together);
    let mut places = Vec::with_capacity(widths.len());
    let (mut left, mut right) = (0.0, (inner - icons).max(0.0));
    for (width, icon) in widths {
        if *icon {
            places.push((right, icon_row));
            right += width + BUTTON_GAP;
        } else {
            places.push((left, 0));
            left += width + BUTTON_GAP;
        }
    }
    let rows = match (has_titled || has_icons, together) {
        (false, _) => 0,
        (true, true) => 1,
        (true, false) => 2,
    };
    (places, rows)
}

/// `line` with its figures at their widest: every digit a 0, the first
/// number three digits long at least ("4:12" reads "000:00", "25 min"
/// "000 min"). Pure.
pub fn steady(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 2);
    let mut run = 0;
    let mut first = true;
    for c in line.chars() {
        if c.is_ascii_digit() {
            run += 1;
            out.push('0');
            continue;
        }
        if first && run > 0 {
            out.extend(std::iter::repeat_n('0', 3usize.saturating_sub(run)));
            first = false;
        }
        run = 0;
        out.push(c);
    }
    if first && run > 0 {
        out.extend(std::iter::repeat_n('0', 3usize.saturating_sub(run)));
    }
    out
}

/// Whether `card` has a gauge in its corner: its icon buttons then go
/// at the end of its row of buttons, not beside its reading.
fn has_corner(card: &Card, look: Look) -> bool {
    look.gauge_of(card).is_some_and(Gauge::in_corner)
}

/// The room the icons of `card` keep at the end of the reading's line.
fn beside(card: &Card, look: Look) -> f64 {
    if has_corner(card, look) {
        return 0.0;
    }
    let icons = buttons(card)
        .iter()
        .filter(|action| action.icon.is_some())
        .count();
    if icons == 0 {
        return 0.0;
    }
    GROUP_GAP + icons as f64 * ICON_BUTTON + (icons - 1) as f64 * BUTTON_GAP
}

/// `style` with tabular figures: a reading or a detail that counts (a
/// rate, a countdown, a percentage) keeps its width as its digits change.
fn figures(style: TextStyle) -> TextStyle {
    TextStyle {
        tabular: true,
        ..style
    }
}

/// `measure` for a line that may count: every digit measured as a zero
/// (tabular figures are all as wide), so a reading that changes from
/// "1,1" to "8,8" breaks its lines at the same places and the card never
/// jumps from one line to two at the next tick.
fn steady_measure(style: TextStyle) -> impl Fn(&str) -> f64 {
    let measure = measure(style);
    move |text: &str| {
        let zeros: String = text
            .chars()
            .map(|c| if c.is_ascii_digit() { '0' } else { c })
            .collect();
        measure(&zeros)
    }
}

/// `look`, its figure a size down when a word of `reading` would not fit
/// `width` in the bigger size of a card of two cells (beside a ring, a
/// long word as "rapproche"): words are wrapped whole, never cut in two.
fn whole_words(reading: &str, width: f64, look: Look) -> Look {
    if !look.roomy() || look.lead != Lead::Figure {
        return look;
    }
    let big = steady_measure(figures(look.reading_role().style()));
    let widest = reading.split(' ').map(&big).fold(0.0, f64::max);
    if widest <= width {
        look
    } else {
        Look {
            span: (1, 1),
            ..look
        }
    }
}

/// A card's texts in lines, for a card `width` wide.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    pub title: Vec<String>,
    pub reading: Vec<String>,
    pub detail: Vec<String>,
    /// The room kept at the end of the reading's line for icons, if any:
    /// that line is then as tall as they are.
    pub beside: f64,
    /// How the card shows, which sets the lines' roles: a card of two
    /// cells may show its figure a size down, to keep its words whole
    /// (then its span reads one cell: for the roles only).
    pub look: Look,
    /// Its gauge's room at the end of the reading (width, height), if it
    /// has one there: the reading wraps before it, and its line is as
    /// tall as the gauge.
    pub corner: Option<(f64, f64)>,
    /// The height of its gauge across the card, under the reading (0
    /// without one).
    pub strip: f64,
}

impl Rows {
    pub fn of(card: &Card, width: f64) -> Rows {
        Rows::with(card, width, Look::default())
    }

    /// The lines of `card` in a card `width` wide that shows as `look` says.
    pub fn with(card: &Card, width: f64, look: Look) -> Rows {
        let inner = (width - 2.0 * look.pad()).max(0.0);
        let gauge = look.gauge_of(card);
        let corner = gauge.and_then(|gauge| gauge::corner(gauge, look.compact));
        let room = corner.map_or(0.0, |(w, _)| w + gauge::CORNER_GAP);
        let title_width = inner - look.prefix(mark_at(card, look));
        let beside = beside(card, look);
        let look = whole_words(&card.reading, inner - beside - room, look);
        Rows {
            title: wrap(&card.title, title_width, measure(look.title_role().style())),
            reading: wrap(
                &card.reading,
                inner - beside - room,
                steady_measure(figures(look.reading_role().style())),
            ),
            detail: card.detail.as_deref().map_or_else(Vec::new, |detail| {
                wrap(detail, inner, steady_measure(figures(Role::Small.style())))
            }),
            beside,
            look,
            corner,
            strip: gauge.map_or(0.0, gauge::strip),
        }
    }

    /// How much taller than a line of reading the reading's line is: as
    /// tall as the icons at its end.
    fn reading_extra(&self) -> f64 {
        if self.beside > 0.0 {
            (PRESS - self.look.reading_line()).max(0.0)
        } else {
            0.0
        }
    }

    /// The card's height with these lines, and `buttons` rows of buttons
    /// under them.
    pub fn height(&self, buttons: usize) -> f64 {
        let look = self.look;
        let mut height = 2.0 * look.pad()
            + self.title.len().max(1) as f64 * look.title_line()
            + look.gap()
            + self.row()
            + self.detail.len() as f64 * DETAIL;
        if buttons > 0 {
            height += ACTION_GAP + buttons as f64 * PRESS + (buttons - 1) as f64 * BUTTON_GAP;
        }
        height + self.strip
    }

    /// The reading's lines, the first as tall as icons at its end.
    fn reading_block(&self) -> f64 {
        self.reading.len().max(1) as f64 * self.look.reading_line() + self.reading_extra()
    }

    /// The reading's row: its lines, or the gauge beside them when it is
    /// taller.
    fn row(&self) -> f64 {
        let gauge = self.corner.map_or(0.0, |(_, h)| h);
        self.reading_block().max(gauge)
    }
}

/// The most a card's blocks ask for: past it, what does not fit is left
/// out (a long list never makes the pocket taller than this).
const MORE_MOST: f64 = 300.0;

/// The height a card `width` wide shown as `look`, its texts and buttons
/// `texts` tall, asks for with its module's blocks (`wanted`: how tall
/// they are whole in one column, `inner` wide; see `more::wanted`): two
/// by two, the texts, then the blocks under them; across the grid, the
/// blocks in columns beside the texts, about evenly shared. Never less
/// than `texts`.
pub fn with_more(texts: f64, look: Look, width: f64, wanted: impl Fn(f64, usize) -> f64) -> f64 {
    if !look.holds_more() {
        return texts;
    }
    let pad = look.pad();
    if look.across() {
        let beside = (width - look.text_width(width, true) - pad).max(0.0);
        let columns = super::more::columns_in(beside, usize::from(look.span.0.saturating_sub(1)));
        let column = ((beside - super::more::GAP * (columns - 1) as f64) / columns as f64).floor();
        let tall = wanted(column, columns);
        if tall <= 0.0 {
            return texts;
        }
        return texts.max(2.0 * pad + tall.min(MORE_MOST));
    }
    let whole = wanted((width - 2.0 * pad).max(0.0), 1);
    if whole <= 0.0 {
        return texts;
    }
    texts + super::more::GAP + whole.min(MORE_MOST)
}

/// The height of `card` in a card `width` wide shown as `look`, as its
/// view will fit it: its lines and its rows of buttons (before a view is
/// made, to tell how many rows the pocket holds). Its module's blocks
/// add what [`with_more`] says, when it holds them (`wanted`).
pub fn height_with(card: &Card, width: f64, look: Look, wanted: impl Fn(f64, usize) -> f64) -> f64 {
    with_more(height_of(card, width, look), look, width, wanted)
}

/// [`height_with`] without its blocks.
pub fn height_of(card: &Card, width: f64, look: Look) -> f64 {
    let widths: Vec<(f64, bool)> = buttons(card)
        .iter()
        .map(|action| match action.icon {
            Some(_) => (ICON_BUTTON, true),
            None => (ButtonKind::Tab.fitting_width_of(&action.title), false),
        })
        .collect();
    // Measured as if its blocks went beside its texts across the grid:
    // never shorter than it will be drawn.
    let width = look.text_width(width, true);
    let inner = (width - 2.0 * look.pad()).max(0.0);
    let (_, rows) = button_places_in(&widths, inner, !has_corner(card, look));
    Rows::with(card, width, look).height(rows)
}

/// A card's height for its lines of title, reading and detail, and
/// `buttons` rows of buttons under them: the title and the reading take a
/// line even empty.
pub fn height((title, reading, detail): (usize, usize, usize), buttons: usize) -> f64 {
    let mut height = PAD
        + title.max(1) as f64 * TITLE
        + TITLE_GAP
        + reading.max(1) as f64 * READING
        + detail as f64 * DETAIL
        + PAD;
    if buttons > 0 {
        height += ACTION_GAP + buttons as f64 * PRESS + (buttons - 1) as f64 * BUTTON_GAP;
    }
    height
}

/// What VoiceOver reads for the card.
pub fn spoken(card: &Card) -> String {
    let mut parts = vec![card.title.as_str(), card.reading.as_str()];
    parts.extend(card.detail.as_deref());
    parts.retain(|part| !part.trim().is_empty());
    parts.join(", ")
}

/// Where the mark goes in a card of `size` (y-up), before the title or
/// at the end of its line.
fn mark_rect(size: (f64, f64), at: MarkAt, look: Look) -> CGRect {
    let pad = look.pad();
    let mid = size.1 - pad - look.title_line() / 2.0;
    let x = match at {
        MarkAt::End => size.0 - pad - MARK,
        _ => pad,
    };
    CGRect::new(
        CGPoint::new(x.round(), (mid - MARK / 2.0).round()),
        CGSize::new(MARK, MARK),
    )
}

/// The texts, the mark and the icon, in one set of colors.
struct Face {
    root: Retained<CALayer>,
    mark: Retained<CAShapeLayer>,
    /// The module's icon, made once it is first painted.
    icon: Option<Retained<CALayer>>,
    look: Look,
    title: Text,
    reading: Text,
    /// The figure a roll takes away: copies of the reading's lines as
    /// they were, shown only while they go.
    leaving: Retained<CALayer>,
    detail: Text,
    /// The card's gauge, made once it is first painted.
    gauge: Option<GaugeLayers>,
}

/// How a mark is drawn: a dot, with a rim of another color if given.
#[derive(Clone, Copy)]
enum Mark {
    None,
    /// Its fill, and the rim around it, if any.
    Dot(Rgb, Option<Rgb>),
}

/// The mark of a card on its `paper` side: its tone's, else its tint's.
fn base_mark(card: &Card, look: Look, palette: &Palette) -> Mark {
    let rim = (palette.mode == Mode::Light).then(|| palette.rgb(Token::LoopInk));
    match (switch_of(card).is_some(), card.tone) {
        // Off, a switch looks like any other card.
        (true, _) => Mark::None,
        (false, Tone::Notice) => Mark::Dot(palette.rgb(Token::Loop), rim),
        (false, Tone::Active) => Mark::Dot(palette.rgb(Token::Accent), None),
        // The card's own colour, as it reads on its paper.
        (false, Tone::Calm) => match tint_ink(look.tint, palette, BIG_CONTRAST) {
            Some(color) => Mark::Dot(color, None),
            None => Mark::None,
        },
    }
}

impl Face {
    fn new(look: Look) -> Face {
        let face = Face {
            root: CALayer::new(),
            mark: CAShapeLayer::new(),
            icon: None,
            look,
            title: Text::new(look.title_role().style()),
            reading: Text::new(figures(look.reading_role().style())),
            leaving: CALayer::new(),
            detail: Text::new(figures(Role::Small.style())),
            gauge: None,
        };
        face.leaving.setOpacity(0.0);
        face.root.addSublayer(&face.leaving);
        face.root.addSublayer(&face.mark);
        face.root.addSublayer(&face.title.layer);
        face.root.addSublayer(&face.reading.layer);
        face.root.addSublayer(&face.detail.layer);
        face
    }

    fn paint(
        &mut self,
        rows: &Rows,
        inks: [Rgb; 3],
        mark: Mark,
        icon: Rgb,
        gauge: Option<(&Gauge, Inks)>,
    ) {
        match gauge {
            Some((gauge, inks)) => {
                if !self.gauge.as_ref().is_some_and(|g| g.same_kind(gauge)) {
                    if let Some(old) = self.gauge.take() {
                        skin::quietly(|| old.root.removeFromSuperlayer());
                    }
                    let made = GaugeLayers::new(gauge, self.look.compact);
                    skin::quietly(|| self.root.addSublayer(&made.root));
                    self.gauge = Some(made);
                }
                if let Some(layers) = &mut self.gauge {
                    layers.paint(gauge, inks);
                }
            }
            None => {
                if let Some(old) = self.gauge.take() {
                    skin::quietly(|| old.root.removeFromSuperlayer());
                }
            }
        }
        self.title.show(&rows.title, inks[0]);
        self.reading
            .set_style(figures(rows.look.reading_role().style()));
        self.reading.show(&rows.reading, inks[1]);
        self.detail.show(&rows.detail, inks[2]);
        if let Some(kind) = self.look.icon {
            let rgb = icon;
            match &self.icon {
                Some(layer) => icons::recolor(layer, rgb),
                None => {
                    let layer = kind.layer(self.look.icon_size(), rgb);
                    self.root.addSublayer(&layer);
                    self.icon = Some(layer);
                }
            }
        }
        skin::quietly(|| {
            let (fill, rim) = match mark {
                Mark::None => (None, None),
                Mark::Dot(fill, rim) => (Some(fill), rim),
            };
            self.mark.setHidden(matches!(mark, Mark::None));
            self.mark
                .setFillColor(fill.map(|fill| fill.cg()).as_deref());
            match rim {
                Some(rim) => {
                    self.mark.setStrokeColor(Some(&rim.cg()));
                    self.mark.setLineWidth(MARK_RIM);
                }
                None => self.mark.setLineWidth(0.0),
            }
            let inset = MARK_RIM / 2.0;
            let ring = CGRect::new(
                CGPoint::new(inset, inset),
                CGSize::new(MARK - 2.0 * inset, MARK - 2.0 * inset),
            );
            self.mark.setPath(Some(&pebble::path(
                ring,
                Radii::uniform((MARK - 2.0 * inset) / 2.0),
            )));
        });
    }

    /// Lays the face out on a card of `size`, its texts `shift` points
    /// down from the top padding.
    fn place(&mut self, size: CGSize, at: MarkAt, rows: &Rows, shift: f64) {
        let h = size.height - shift;
        let look = self.look;
        let pad = look.pad();
        skin::quietly(|| {
            self.root.setFrame(CGRect::new(CGPoint::ZERO, size));
            let dot = mark_rect((size.width, h), at, look);
            self.mark.setBounds(CGRect::new(CGPoint::ZERO, dot.size));
            self.mark.setPosition(CGPoint::new(
                dot.origin.x + MARK / 2.0,
                dot.origin.y + MARK / 2.0,
            ));
            if let Some(icon) = &self.icon {
                let side = look.icon_size();
                let x = pad
                    + if at == MarkAt::Before {
                        MARK + MARK_GAP
                    } else {
                        0.0
                    };
                let mid = h - pad - look.title_line() / 2.0;
                icon.setFrame(CGRect::new(
                    CGPoint::new(x.round(), (mid - side / 2.0).round()),
                    CGSize::new(side, side),
                ));
            }
        });
        let title_x = pad + look.prefix(at);
        let title_top = h - pad;
        self.title.place(title_x, title_top, size);
        let reading_top =
            title_top - rows.title.len().max(1) as f64 * look.title_line() - look.gap();
        // Its first line as tall as icons at its end, the text in its
        // middle; the lines in the middle of a gauge taller than them.
        let extra = rows.reading_extra();
        let row = rows.row();
        let lower = ((row - rows.reading_block()) / 2.0).round();
        self.reading
            .place(pad, reading_top - lower - (extra / 2.0).round(), size);
        let reading_bottom = reading_top - row;
        let detail_top = reading_bottom - rows.strip;
        self.detail.place(pad, detail_top, size);
        if let Some(gauge) = &mut self.gauge {
            let frame = match rows.corner {
                // At the end of the reading's row, in its middle.
                Some((w, h)) => CGRect::new(
                    CGPoint::new(
                        (size.width - pad - w).round(),
                        (reading_top - row / 2.0 - h / 2.0).round(),
                    ),
                    CGSize::new(w, h),
                ),
                None => {
                    // Under the reading, most of the gap above it.
                    let h = rows.strip - gauge::STRIP_GAP;
                    let top = reading_bottom - (gauge::STRIP_GAP * 0.75).round();
                    CGRect::new(
                        CGPoint::new(pad, (top - h).round()),
                        CGSize::new((size.width - 2.0 * pad).max(0.0), h),
                    )
                }
            };
            gauge.place(frame);
        }
    }

    /// Keeps the reading as it is now in `leaving`, at the offset and
    /// opacity it shows (a roll cut short goes on from there): what a roll
    /// takes away.
    fn keep_leaving(&self) -> (f64, f64) {
        let reading = &self.reading.layer;
        let shown = (
            spring::current(reading, "transform.translation.y").unwrap_or(0.0),
            spring::current(reading, "opacity").unwrap_or(1.0),
        );
        skin::quietly(|| {
            // SAFETY: the copies' layers were only ever ours.
            if let Some(old) = unsafe { self.leaving.sublayers() } {
                for layer in old.iter() {
                    layer.removeFromSuperlayer();
                }
            }
            self.leaving.setBounds(reading.bounds());
            self.leaving.setPosition(reading.position());
            for line in self.reading.line_layers() {
                let copy = CATextLayer::new();
                copy.setWrapped(false);
                // SAFETY: the line's own attributed string, read and shared.
                unsafe { copy.setString(line.string().as_deref()) };
                copy.setContentsScale(line.contentsScale());
                copy.setBounds(line.bounds());
                copy.setPosition(line.position());
                self.leaving.addSublayer(&copy);
            }
        });
        shown
    }

    /// No figure going any more.
    fn drop_leaving(&self) {
        skin::quietly(|| {
            // SAFETY: the copies' layers were only ever ours.
            if let Some(old) = unsafe { self.leaving.sublayers() } {
                for layer in old.iter() {
                    layer.removeFromSuperlayer();
                }
            }
        });
        spring::set(&self.leaving, "opacity", 0.0);
    }

    /// The texts a turn changes.
    fn changing(&self) -> [&CALayer; 2] {
        [&self.reading.layer, &self.detail.layer]
    }
}

/// The `chosen` side of a switch card: its face in `onchosen` on the
/// card's shape in `chosen`, seen through a circle.
struct Flood {
    circle: Retained<CALayer>,
    fill: Retained<CAShapeLayer>,
    face: Face,
}

impl Flood {
    fn new(look: Look) -> Flood {
        let flood = Flood {
            circle: CALayer::new(),
            fill: CAShapeLayer::new(),
            face: Face::new(look),
        };
        flood.circle.setMasksToBounds(true);
        flood.circle.addSublayer(&flood.fill);
        flood.circle.addSublayer(&flood.face.root);
        flood
    }

    /// The circle `radius` around `origin` (in the card's points); what
    /// it shows stays where it is on the card.
    fn spread(&self, origin: CGPoint, radius: f64) {
        skin::quietly(|| {
            self.circle.setPosition(origin);
            self.circle.setBounds(circle(origin, radius));
            self.circle.setCornerRadius(radius.max(0.0));
        });
    }
}

/// The circle's bounds: in the card's own coordinates, so its sublayers
/// keep their places on the card as it grows.
fn circle(origin: CGPoint, radius: f64) -> CGRect {
    let r = radius.max(0.0);
    CGRect::new(
        CGPoint::new(origin.x - r, origin.y - r),
        CGSize::new(2.0 * r, 2.0 * r),
    )
}

/// Where a switch card stands.
#[derive(Clone, Copy, Debug, Default)]
struct Turning {
    /// As drawn.
    shown: bool,
    /// As the module last said.
    told: bool,
    /// Shown but not said yet: turned back if the module does not say so.
    pending: bool,
    /// Counts the turns: a turn's end only acts if no turn came since.
    generation: u64,
    /// When the last turn started (media time).
    at: f64,
    /// Where its circle grows from, and the radius that covers the card.
    origin: (f64, f64),
    reach: f64,
}

struct Inner {
    module: &'static str,
    look: Look,
    pebble: Retained<Pebble>,
    body: Retained<CALayer>,
    /// The shadow and the body: what a press and a turn's pop scale.
    whole: Retained<CALayer>,
    card: RefCell<Card>,
    rows: RefCell<Rows>,
    base: RefCell<Face>,
    /// A switch card's `chosen` side.
    flood: Option<RefCell<Flood>>,
    /// The clear view that takes the clicks of a switch card, or of a card
    /// that opens its panel.
    hit: Option<Retained<CardSwitch>>,
    /// What a card that opens its panel calls.
    open: Option<Open>,
    turning: Cell<Turning>,
    flags: Cell<Flags>,
    send: RefCell<Option<SendInput>>,
    /// The last press of its buttons (when, and whether it should send
    /// its figure up), until a new figure rolls in for it.
    pressed: Cell<Option<(f64, bool)>>,
    /// The pocket is edited: its buttons and its switch take nothing.
    inert: Cell<bool>,
    /// A stand-in's dashed edge.
    dashed: Option<Retained<CAShapeLayer>>,
}

pub struct CardView {
    pub shape: Shape,
    pub pebble: Retained<Pebble>,
    inner: Rc<Inner>,
    buttons: Vec<Retained<PebbleButton>>,
    /// How many rows the buttons take, as last laid out.
    button_rows: Cell<usize>,
    /// Its module's blocks besides its reading, placed big or across.
    more: RefCell<Option<MoreView>>,
}

impl CardView {
    /// Which card it is: its module and its key, the same from one
    /// drawing to the next.
    pub fn ident(&self) -> (&'static str, ControlKey) {
        (self.inner.module, self.inner.card.borrow().key)
    }

    /// The card `card` of `module`, the `index`th of the pocket (its shape
    /// differs from its neighbours'); its buttons send through `send`, and
    /// when its module has a `panel` a click calls `open` (`hint` says so
    /// to VoiceOver).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        mtm: MainThreadMarker,
        module: &'static str,
        card: &Card,
        panel: bool,
        look: Look,
        index: usize,
        send: &SendInput,
        open: &Open,
        hint: &str,
    ) -> CardView {
        let shape = Shape {
            look,
            ..Shape::of(module, card, panel)
        };
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // A stand-in lies flat on `paper2`, within a dashed edge.
        let (fill, elevation) = if look.stand_in {
            (Token::Paper2, Elevation::Flat)
        } else {
            (Token::Paper, Elevation::Floating)
        };
        let pebble = Pebble::new(
            mtm,
            frame,
            PebbleSize::L,
            Variant::nth(index),
            fill,
            elevation,
        );
        let body = pebble.body().expect("a pebble has a body");
        let whole = pebble.whole().expect("a pebble has a skin");
        let base = Face::new(look);
        // Over the fill, under the edge and the focus ring.
        body.insertSublayer_atIndex(&base.root, 1);
        let dashed = look.stand_in.then(|| {
            let edge = CAShapeLayer::new();
            edge.setFillColor(None);
            edge.setLineWidth(STAND_IN_EDGE);
            edge.setLineDashPattern(Some(&NSArray::from_retained_slice(&[
                NSNumber::new_f64(STAND_IN_DASH.0),
                NSNumber::new_f64(STAND_IN_DASH.1),
            ])));
            body.addSublayer(&edge);
            edge
        });
        let on = switch_of(card);
        let flood = on.map(|_| {
            let flood = Flood::new(look);
            body.insertSublayer_atIndex(&flood.circle, 2);
            RefCell::new(flood)
        });
        let opens = shape.opens;
        let kind = match on {
            Some(_) => Some(Kind::Switch),
            None if opens => Some(Kind::Button),
            None => None,
        };
        let hit = kind.map(|kind| {
            let hit = CardSwitch::new(mtm, kind);
            if kind == Kind::Button {
                hit.set_hint(hint);
            }
            pebble.addSubview(&hit);
            hit
        });
        // Over the clear view: a click on a button is the button's.
        let buttons: Vec<Retained<PebbleButton>> = buttons(card)
            .into_iter()
            .enumerate()
            .map(|(i, action)| {
                let button = match action.icon {
                    Some(icon) => PebbleButton::icon_only(mtm, icon, &action.title),
                    None => PebbleButton::small(mtm, &action.title, None, &action.title),
                };
                button.set_index(index + i);
                button.set_enabled(action.enabled);
                button.setFrameSize(NSSize::new(
                    button.fitting_width(),
                    ButtonKind::Tab.view_height(),
                ));
                pebble.addSubview(&button);
                button
            })
            .collect();
        let on = on.unwrap_or(false);
        let inner = Rc::new(Inner {
            module,
            look,
            pebble: pebble.clone(),
            body,
            whole,
            card: RefCell::new(card.clone()),
            rows: RefCell::new(Rows::default()),
            base: RefCell::new(base),
            flood,
            hit,
            open: opens.then(|| Rc::clone(open)),
            turning: Cell::new(Turning {
                shown: on,
                told: on,
                ..Turning::default()
            }),
            flags: Cell::new(Flags::default()),
            pressed: Cell::new(None),
            send: RefCell::new(Some(send.clone())),
            inert: Cell::new(false),
            dashed,
        });
        Inner::wire(&inner);
        let view = CardView {
            shape,
            pebble,
            inner,
            buttons,
            button_rows: Cell::new(0),
            more: RefCell::new(None),
        };
        view.wire_buttons();
        view.restyle();
        view
    }

    /// The same card again with what it reads now (of the same [`Shape`]).
    /// True when its lines changed, so the pocket lays it out again.
    pub fn update(&self, card: &Card, send: &SendInput) -> bool {
        self.inner.send.replace(Some(send.clone()));
        let changed = *self.inner.card.borrow() != *card;
        let texts_changed = {
            let old = self.inner.card.borrow();
            old.reading != card.reading || old.detail != card.detail
        };
        let mut resized = false;
        for (button, action) in self.buttons.iter().zip(buttons(card)) {
            let width = button.frame().size.width;
            // The timer's Start turned Stop, a new language: shown and spoken.
            button.set_content(content(action));
            button.set_spoken(Some(&action.title));
            button.setToolTip(
                action
                    .icon
                    .is_some()
                    .then(|| NSString::from_str(&action.title))
                    .as_deref(),
            );
            button.set_enabled(action.enabled);
            let fitted = button.fitting_width();
            if fitted != width {
                button.setFrameSize(NSSize::new(fitted, ButtonKind::Tab.view_height()));
                resized = true;
            }
        }
        self.inner.card.replace(card.clone());
        self.wire_buttons();
        if let Some(on) = switch_of(card) {
            Inner::told(&self.inner, on);
        }
        if !changed {
            return false;
        }
        let width = self.text_width(self.pebble.frame().size.width);
        let rows = Rows::with(card, width, self.inner.look);
        let relaid = rows != *self.inner.rows.borrow()
            || (resized && self.rows_for(width) != self.button_rows.get());
        self.inner.rows.replace(rows);
        // The figure as it was, for a roll to take away.
        let leaving = (texts_changed && self.inner.may_roll())
            .then(|| self.inner.base.borrow().keep_leaving());
        self.restyle();
        self.place();
        if texts_changed && !self.inner.lift_changed() {
            self.inner.roll_changed(leaving);
        }
        relaid
    }

    /// While the pocket is edited: its buttons, its switch and its panel
    /// take nothing (it stays live, its figure moving on), and VoiceOver
    /// passes over them; a clear view over it takes the click.
    pub fn set_inert(&self, inert: bool) {
        if self.inner.inert.replace(inert) == inert {
            return;
        }
        if let Some(hit) = &self.inner.hit {
            hit.setHidden(inert);
        }
        for button in &self.buttons {
            let view: &NSView = button;
            objc2_app_kit::NSAccessibility::setAccessibilityElement(view, !inert);
        }
    }

    /// What a press on a card that opens its panel does, to VoiceOver
    /// and in the pointer's tooltip.
    pub fn set_hint(&self, hint: &str) {
        if self.inner.open.is_some()
            && let Some(hit) = &self.inner.hit
        {
            hit.set_hint(hint);
        }
    }

    /// The buttons' closures: each sends its press, while it can be used.
    fn wire_buttons(&self) {
        let card = self.inner.card.borrow();
        for (button, action) in self.buttons.iter().zip(buttons(&card)) {
            let (module, key, enabled) = (self.inner.module, action.key, action.enabled);
            let send = self.inner.send.borrow().clone();
            // `-` sends the figure down, any other press up.
            let up = action.icon != Some(Icon::Minus);
            let inner = Rc::downgrade(&self.inner);
            button.set_action(move || {
                let inert = inner.upgrade().is_some_and(|inner| inner.inert.get());
                if let Some(send) = send.as_ref().filter(|_| enabled && !inert) {
                    if let Some(inner) = inner.upgrade() {
                        inner.pressed.set(Some((now(), up)));
                    }
                    send(
                        module,
                        Input {
                            key,
                            value: Value::Press,
                        },
                    );
                }
            });
        }
    }

    /// The buttons' places in a card `width` wide.
    fn button_places(&self, width: f64) -> (Vec<(f64, usize)>, usize) {
        let card = self.inner.card.borrow();
        let widths: Vec<(f64, bool)> = self
            .buttons
            .iter()
            .zip(buttons(&card))
            .map(|(button, action)| (button.fitting_width(), action.icon.is_some()))
            .collect();
        button_places_in(
            &widths,
            (self.text_width(width) - 2.0 * self.inner.look.pad()).max(0.0),
            !has_corner(&card, self.inner.look),
        )
    }

    fn rows_for(&self, width: f64) -> usize {
        self.button_places(width).1
    }

    /// Wraps its texts for a card `width` wide; returns its height then.
    pub fn fit(&self, width: f64) -> f64 {
        let rows = Rows::with(
            &self.inner.card.borrow(),
            self.text_width(width),
            self.inner.look,
        );
        let button_rows = self.rows_for(width);
        self.button_rows.set(button_rows);
        let mut height = rows.height(button_rows);
        if rows != *self.inner.rows.borrow() {
            self.inner.rows.replace(rows);
            self.restyle();
        }
        // Placed big or across: as tall as its blocks ask (they fill it).
        if self.has_more()
            && let Some(more) = self.more.borrow().as_ref()
        {
            let mtm = objc2::MainThreadOnly::mtm(&*self.pebble);
            let blocks = more.given();
            height = with_more(height, self.inner.look, width, |inner, columns| {
                super::more::wanted(mtm, &blocks, inner, columns)
            });
        }
        height
    }

    /// The texts, the marks and the shadow in the palette now.
    pub fn restyle(&self) {
        self.inner.restyle();
        for button in &self.buttons {
            button.set_surface(Surface::Paper);
        }
    }

    /// How far down its texts go in a card `height` tall: a card of two
    /// cells with no row of buttons under its texts has them in the middle
    /// of its height, not over an empty bottom.
    fn shift(&self, height: f64, rows: &Rows) -> f64 {
        if !self.inner.look.roomy() || self.button_rows.get() > 0 || self.has_more() {
            return 0.0;
        }
        ((height - rows.height(0)) / 2.0).max(0.0).floor()
    }

    /// Lays its texts and its buttons out for its frame (y-up).
    pub fn place(&self) {
        let inner = &self.inner;
        let size = self.pebble.frame().size;
        let text_width = self.text_width(size.width);
        let card_size = CGSize::new(text_width, size.height);
        let card = inner.card.borrow().clone();
        let rows = inner.rows.borrow();
        let look = inner.look;
        let pad = look.pad();
        let at = mark_at(&card, look);
        let shift = self.shift(size.height, &rows);
        inner.base.borrow_mut().place(card_size, at, &rows, shift);
        if let Some(flood) = &inner.flood {
            let mut flood = flood.borrow_mut();
            flood.face.place(card_size, at, &rows, shift);
            let bounds = CGRect::new(CGPoint::ZERO, CGSize::new(size.width, size.height));
            skin::quietly(|| {
                flood.fill.setFrame(bounds);
                flood
                    .fill
                    .setPath(Some(&pebble::path(bounds, self.pebble.radii())));
            });
        }
        if let Some(hit) = &inner.hit {
            hit.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        }
        if let Some(edge) = &inner.dashed {
            let bounds = CGRect::new(CGPoint::ZERO, CGSize::new(size.width, size.height));
            let path = pebble::path(
                pebble::inset(bounds, STAND_IN_EDGE / 2.0),
                self.pebble.radii(),
            );
            skin::quietly(|| {
                edge.setFrame(bounds);
                edge.setPath(Some(&path));
            });
        }
        if !inner.moving() {
            inner.rest();
        }
        let (places, count) = self.button_places(size.width);
        let view = ButtonKind::Tab.view_height();
        // The reading's first line, its middle (y-up).
        let reading_middle = size.height
            - shift
            - pad
            - rows.title.len().max(1) as f64 * look.title_line()
            - look.gap()
            - (rows.look.reading_line() + rows.reading_extra()) / 2.0;
        // The icons close after the reading (a wide card), not at its far end.
        // Measured with room for its widest figures, so the icons stay
        // put as it counts down or as they change it.
        let reading_end = rows.reading.first().map_or(0.0, |line| {
            measure(rows.look.reading_role().style())(&steady(line))
        });
        let first_icon = places
            .iter()
            .filter(|(_, row)| *row == BESIDE)
            .map(|(x, _)| *x)
            .fold(f64::INFINITY, f64::min);
        let pull = (first_icon - reading_end - BESIDE_GAP).max(0.0);
        for (button, (x, row)) in self.buttons.iter().zip(places) {
            let x = if row == BESIDE { x - pull } else { x };
            // Rows from the top one down, the last on the padding; the
            // icons in the middle of the reading's line.
            let y = if row == BESIDE {
                (reading_middle - view / 2.0).round()
            } else {
                let from_bottom = (count - 1 - row) as f64;
                pad + from_bottom * (PRESS + BUTTON_GAP) - (view - PRESS) / 2.0
            };
            let width = button.fitting_width().min(text_width - 2.0 * pad);
            button.setFrame(NSRect::new(
                NSPoint::new(pad + x, y),
                NSSize::new(width, view),
            ));
        }
        self.place_more(size, &rows, count);
        skin::set_scale(&inner.body, skin::backing_scale(&self.pebble));
    }

    /// Its module's blocks besides its reading (`more`), shown only while
    /// it is placed big or across the grid; laid out at the next
    /// [`CardView::place`], after the pocket fits it again.
    pub fn set_more(&self, blocks: &[Block]) {
        if !self.inner.look.holds_more() || blocks.is_empty() {
            if let Some(more) = self.more.take() {
                more.ns_view().removeFromSuperview();
            }
            return;
        }
        let mut more = self.more.borrow_mut();
        let view = more.get_or_insert_with(|| {
            let made = MoreView::new(objc2::MainThreadOnly::mtm(&*self.pebble));
            // Under the clear view that takes the clicks: they open the
            // panel as anywhere else on the card.
            match &self.inner.hit {
                Some(hit) => self.pebble.addSubview_positioned_relativeTo(
                    made.ns_view(),
                    objc2_app_kit::NSWindowOrderingMode::Below,
                    Some(hit),
                ),
                None => self.pebble.addSubview(made.ns_view()),
            }
            made
        });
        view.set_blocks(blocks);
    }

    /// It shows its module's blocks.
    fn has_more(&self) -> bool {
        self.inner.look.holds_more()
            && self
                .more
                .borrow()
                .as_ref()
                .is_some_and(|more| !more.is_empty())
    }

    /// The width its texts take in a card `width` wide.
    fn text_width(&self, width: f64) -> f64 {
        self.inner.look.text_width(width, self.has_more())
    }

    /// The blocks in the room the texts leave: under them (and over the
    /// buttons) in a card two by two, beside them across the grid.
    fn place_more(&self, size: NSSize, rows: &Rows, buttons: usize) {
        if !self.has_more() {
            return;
        }
        let more = self.more.borrow();
        let Some(more) = more.as_ref() else {
            return;
        };
        let look = self.inner.look;
        let pad = look.pad();
        let frame = if look.across() {
            let x = self.text_width(size.width);
            NSRect::new(
                NSPoint::new(x, pad),
                NSSize::new(
                    (size.width - pad - x).max(0.0),
                    (size.height - 2.0 * pad).max(0.0),
                ),
            )
        } else {
            let texts = rows.height(0) - pad;
            let under = if buttons > 0 {
                ACTION_GAP + buttons as f64 * PRESS + (buttons - 1) as f64 * BUTTON_GAP
            } else {
                0.0
            };
            let top = size.height - texts - more::GAP;
            let bottom = pad + under;
            NSRect::new(
                NSPoint::new(pad, bottom),
                NSSize::new((size.width - 2.0 * pad).max(0.0), (top - bottom).max(0.0)),
            )
        };
        let columns = if look.across() {
            usize::from(look.span.0.saturating_sub(1)).max(1)
        } else {
            1
        };
        more.place(frame, columns);
    }

    /// The card's texts and mark as they are drawn now, on a clear layer
    /// of their own, the card's size (y-up): what its panel carries in
    /// its corner as it grows out of the card.
    pub fn ghost(&self) -> Retained<CALayer> {
        let inner = &self.inner;
        let size = self.pebble.frame().size;
        let card = inner.card.borrow();
        let rows = inner.rows.borrow();
        let palette = palette::for_view(&self.pebble);
        let look = inner.look;
        let mut face = Face::new(look);
        // Painted first: placing it places the lines painting makes.
        face.paint(
            &rows,
            inks(look, &palette),
            base_mark(&card, look, &palette),
            icon_ink(look, &palette),
            look.gauge_of(&card)
                .map(|g| (g, gauge_inks(look, &palette))),
        );
        face.place(
            CGSize::new(size.width, size.height),
            mark_at(&card, look),
            &rows,
            self.shift(size.height, &rows),
        );
        skin::set_scale(&face.root, skin::backing_scale(&self.pebble));
        face.root
    }

    /// The card's views, to scale as it comes out of the creature.
    pub fn view(&self) -> &NSView {
        &self.pebble
    }

    /// The clear view that opens the panel or turns the switch: where the
    /// keyboard comes back to when the panel closes.
    pub fn hit(&self) -> Option<&NSView> {
        self.inner.hit.as_deref().map(|hit| &**hit)
    }

    /// Snapshots: a switch card `t` seconds into its last turn (as if
    /// pressed near its right, then let go), or at rest with `None`.
    pub fn pose(&self, t: Option<f64>) {
        self.inner.pose(t);
    }

    /// Snapshots: its figure `t` seconds into a roll after a press of
    /// `+` (`up`) or `-`, or at rest with `None`.
    pub fn pose_roll(&self, up: bool, t: Option<f64>) {
        self.inner.pose_roll(up, t);
    }

    /// Snapshots: a switch card, or one that opens its panel, shown in
    /// `state` (hover, pressed, focus).
    pub fn show_state(&self, state: State) {
        if self.inner.hit.is_some() {
            self.inner.flags.set(Flags::showing(state));
            self.inner.show_flags(false);
        }
    }

    /// The card's hover and press let go (it opened its panel).
    pub fn settle(&self) {
        if self.inner.hit.is_some() {
            self.inner.flags.set(Flags::default());
            self.inner.show_flags(false);
        }
    }
}

impl Inner {
    /// The clear view's closures: they hold the card weakly. A switch card
    /// turns; a card that opens its settings opens them.
    fn wire(this: &Rc<Inner>) {
        let Some(hit) = &this.hit else {
            return;
        };
        let told: Weak<Inner> = Rc::downgrade(this);
        let turned = Rc::downgrade(this);
        hit.set_handlers(
            move |flags| {
                if let Some(inner) = told.upgrade() {
                    inner.flags.set(flags);
                    inner.show_flags(true);
                }
            },
            move |point: Option<NSPoint>| {
                let Some(inner) = turned.upgrade() else {
                    return;
                };
                match &inner.open {
                    Some(open) => {
                        let key = inner.card.borrow().key;
                        open(inner.module, key, point.is_none());
                    }
                    None => Inner::flip(&inner, point),
                }
            },
        );
    }

    fn restyle(&self) {
        let palette = palette::for_view(&self.pebble);
        let card = self.card.borrow();
        let rows = self.rows.borrow();
        let turning = self.turning.get();
        let switch = switch_of(&card).is_some();
        let look = self.look;
        self.base.borrow_mut().paint(
            &rows,
            inks(look, &palette),
            base_mark(&card, look, &palette),
            icon_ink(look, &palette),
            look.gauge_of(&card)
                .map(|g| (g, gauge_inks(look, &palette))),
        );
        if let Some(flood) = &self.flood {
            let mut flood = flood.borrow_mut();
            let on = palette.rgb(Token::OnChosen);
            flood
                .face
                .paint(&rows, [on; 3], Mark::Dot(on, None), on, None);
            skin::quietly(|| flood.fill.setFillColor(Some(&palette.cg(Token::Chosen))));
        }
        self.pebble.set_cast(cast(switch, turning.shown, card.tone));
        if let Some(edge) = &self.dashed {
            let color = palette.rgb(Token::Ink2).cg_alpha(STAND_IN_EDGE_ALPHA);
            skin::quietly(|| edge.setStrokeColor(Some(&color)));
        }
        match &self.hit {
            Some(view) => view.set_spoken(&spoken(&card), turning.shown),
            None => self.pebble.set_label(&spoken(&card)),
        }
        skin::set_scale(&self.body, skin::backing_scale(&self.pebble));
    }

    /// The shadow's color now.
    fn cast(&self) -> Token {
        let card = self.card.borrow();
        cast(
            switch_of(&card).is_some(),
            self.turning.get().shown,
            card.tone,
        )
    }

    /// The card's size as laid out.
    fn size(&self) -> (f64, f64) {
        let size = self.pebble.frame().size;
        (size.width, size.height)
    }

    /// Where a turn starts when nothing was clicked: the mark.
    fn mark_point(&self) -> (f64, f64) {
        let dot = mark_rect(
            self.size(),
            mark_at(&self.card.borrow(), self.look),
            self.look,
        );
        (dot.origin.x + MARK / 2.0, dot.origin.y + MARK / 2.0)
    }

    /// A turn is still moving.
    fn moving(&self) -> bool {
        let turning = self.turning.get();
        turning.generation > 0 && now() - turning.at < flip_length()
    }

    /// The card still, as it stands: its fill covering it or gone.
    fn rest(&self) {
        let Some(flood) = &self.flood else {
            return;
        };
        let (w, h) = self.size();
        let origin = (w / 2.0, h / 2.0);
        let reach = flip::reach((w, h), origin);
        let flood = flood.borrow();
        let radius = if self.turning.get().shown { reach } else { 0.0 };
        flood.spread(CGPoint::new(origin.0, origin.1), radius);
        spring::set(&flood.circle, "opacity", 1.0);
        spring::set(&flood.face.mark, "transform.scale", 1.0);
    }

    /// Hover lift and the focus ring, and the whole card smaller while
    /// pressed. A turn's pop plays on the same layer and is left alone: a
    /// let go that turns the card starts the turn right after.
    fn show_flags(&self, animated: bool) {
        let flags = self.flags.get();
        self.pebble.show(flags, SWITCH_MOTION, animated);
        let height = if flags.pressed { flip::PRESSED } else { 1.0 };
        let (x, y) = flip::scales(height);
        for (key, to) in [("transform.scale.x", x), ("transform.scale.y", y)] {
            if !animated {
                spring::set(&self.whole, key, to);
            } else if flags.pressed || !self.moving() {
                spring::animate(&self.whole, key, to, Spring::PRESS);
            }
        }
    }

    /// The user turned it: shown at once, then sent to the module.
    fn flip(this: &Rc<Inner>, point: Option<NSPoint>) {
        let on = !this.turning.get().shown;
        Inner::turn(this, on, point.map(|p| (p.x, p.y)), true);
        let card = this.card.borrow().clone();
        let Some(action) = card
            .actions
            .iter()
            .find(|action| matches!(action.kind, MenuKind::Switch(_)))
        else {
            return;
        };
        let send = this.send.borrow().clone();
        if let Some(send) = send {
            send(
                this.module,
                Input {
                    key: action.key,
                    value: Value::Set(on),
                },
            );
        }
    }

    /// The module says the card is `on`.
    fn told(this: &Rc<Inner>, on: bool) {
        let mut turning = this.turning.get();
        turning.told = on;
        if on == turning.shown {
            turning.pending = false;
            this.turning.set(turning);
        } else if this.on_screen() {
            this.turning.set(turning);
            // Turned elsewhere (the menu, its time is up), or refused.
            Inner::turn(this, on, None, false);
        } else {
            // Not seen turning: it simply is so when the pocket opens.
            turning.shown = on;
            turning.pending = false;
            this.turning.set(turning);
            this.restyle();
            this.rest();
        }
    }

    /// Its pocket is on screen.
    fn on_screen(&self) -> bool {
        self.pebble
            .window()
            .is_some_and(|window| window.isVisible())
    }

    /// Plays a turn to `on` from `click` (or the mark).
    fn turn(this: &Rc<Inner>, on: bool, click: Option<(f64, f64)>, pending: bool) {
        let Some(flood) = &this.flood else {
            return;
        };
        let was = this.turning.get();
        let (w, h) = this.size();
        // A turn back while the last one moves grows from the same place.
        let (origin, reach) = if this.moving() {
            (was.origin, was.reach)
        } else {
            let origin = click.unwrap_or_else(|| this.mark_point());
            (origin, flip::reach((w, h + GROWTH), origin))
        };
        let shown_radius = spring::current(&flood.borrow().circle, "cornerRadius").unwrap_or(0.0);
        let from_flood = if this.moving() {
            (shown_radius / reach).clamp(0.0, 1.0)
        } else if on {
            0.0
        } else {
            1.0
        };
        let from_height = spring::current(&this.whole, "transform.scale.y").unwrap_or(1.0);
        let from_cast = this.cast();
        let generation = was.generation + 1;
        this.turning.set(Turning {
            shown: on,
            told: was.told,
            pending,
            generation,
            at: now(),
            origin,
            reach,
        });
        this.restyle();
        let center = CGPoint::new(origin.0, origin.1);
        let weak = Rc::downgrade(this);
        let done: Box<dyn Fn()> = Box::new(move || {
            let Some(inner) = weak.upgrade() else {
                return;
            };
            let turning = inner.turning.get();
            if turning.generation != generation {
                return;
            }
            // Never said by the module: back as it stands.
            if turning.pending {
                let mut back = turning;
                back.pending = false;
                inner.turning.set(back);
                Inner::turn(&inner, turning.told, None, false);
            }
        });
        let block = RcBlock::new(done);
        let flood = flood.borrow();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        // SAFETY: the block runs once on the main thread, when the animations end.
        unsafe { CATransaction::setCompletionBlock(Some(&block)) };
        if motion::reduced() {
            spring::fade(&this.body);
            flood.spread(center, if on { reach } else { 0.0 });
            spring::set(&this.whole, "transform.scale.x", 1.0);
            spring::set(&this.whole, "transform.scale.y", 1.0);
            // The completion waits as long as a turn would move.
            play_numbers(&flood.circle, "opacity", &[1.0, 1.0], flip_length());
        } else {
            let frames = Turn {
                on,
                flood: from_flood,
                height: from_height,
            }
            .frames();
            let duration = (frames.len() - 1) as f64 / FRAME_RATE;
            flood.spread(center, if on { reach } else { 0.0 });
            let rects: Vec<CGRect> = frames
                .iter()
                .map(|frame| circle(center, frame.flood * reach))
                .collect();
            play_rects(&flood.circle, "bounds", &rects, duration);
            let radii: Vec<f64> = frames.iter().map(|f| f.flood * reach).collect();
            play_numbers(&flood.circle, "cornerRadius", &radii, duration);
            let alphas: Vec<f64> = frames.iter().map(|f| f.alpha).collect();
            play_numbers(&flood.circle, "opacity", &alphas, duration);
            let xs: Vec<f64> = frames.iter().map(|f| f.scale.0).collect();
            let ys: Vec<f64> = frames.iter().map(|f| f.scale.1).collect();
            play_numbers(&this.whole, "transform.scale.x", &xs, duration);
            play_numbers(&this.whole, "transform.scale.y", &ys, duration);
            if from_cast != this.cast() {
                let (start, end) = flip::cast_span(on, &frames);
                this.pebble.ease_cast(from_cast, start, end, duration);
            }
            if on {
                let dots: Vec<f64> = frames.iter().map(|f| f.dot).collect();
                play_numbers(&flood.face.mark, "transform.scale", &dots, duration);
            }
        }
        CATransaction::commit();
    }

    /// The reading and the detail lift in after a turn changed them.
    /// The changed texts lift in after a turn; whether they did.
    fn lift_changed(&self) -> bool {
        let turning = self.turning.get();
        if self.flood.is_none() || turning.generation == 0 || now() - turning.at > LIFT_AFTER {
            return false;
        }
        if motion::reduced() {
            return true;
        }
        let frames = flip::ink_frames(turning.shown);
        let duration = (frames.len() - 1) as f64 / FRAME_RATE;
        let dys: Vec<f64> = frames.iter().map(|ink| ink.dy).collect();
        let alphas: Vec<f64> = frames.iter().map(|ink| ink.alpha).collect();
        let base = self.base.borrow();
        let flood = self.flood.as_ref().map(|flood| flood.borrow());
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        // Faded in on the paper; crisp at once in the fill, which brings it.
        for layer in base.changing() {
            play_numbers(layer, "transform.translation.y", &dys, duration);
            play_numbers(layer, "opacity", &alphas, duration);
        }
        if let Some(flood) = &flood {
            for layer in flood.face.changing() {
                play_numbers(layer, "transform.translation.y", &dys, duration);
            }
        }
        CATransaction::commit();
        true
    }

    /// A figure a press of its buttons changed rolls in, from below when
    /// it went up, from above when it went down (`flourish::roll_at`).
    /// The old one, kept in `leaving` from where it was shown, goes the
    /// other way at the same time.
    fn roll_changed(&self, leaving: Option<(f64, f64)>) {
        let Some((at, up)) = self.pressed.take() else {
            return;
        };
        if now() - at > flourish::ROLL_AFTER || motion::reduced() {
            return;
        }
        let length = flourish::roll_length();
        let mut dys = keyframes::sample(length, |t| flourish::roll_at(up, t).0);
        let mut alphas = keyframes::sample(length, |t| flourish::roll_at(up, t).1);
        if let (Some(dy), Some(alpha)) = (dys.last_mut(), alphas.last_mut()) {
            (*dy, *alpha) = (0.0, 1.0);
        }
        let base = self.base.borrow();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        play_numbers(&base.reading.layer, "transform.translation.y", &dys, length);
        play_numbers(&base.reading.layer, "opacity", &alphas, length);
        if let Some(from) = leaving {
            let out = flourish::ROLL_OUT;
            let mut dys = keyframes::sample(out, |t| flourish::leave_at(up, from, t).0);
            let alphas = keyframes::sample(out, |t| flourish::leave_at(up, from, t).1);
            if let Some(dy) = dys.last_mut() {
                // Back in place once gone, for the next.
                *dy = 0.0;
            }
            play_numbers(&base.leaving, "transform.translation.y", &dys, out);
            play_numbers(&base.leaving, "opacity", &alphas, out);
        }
        CATransaction::commit();
    }

    /// Whether a figure changing now would roll: a press of its buttons
    /// just before.
    fn may_roll(&self) -> bool {
        self.pressed
            .get()
            .is_some_and(|(at, _)| now() - at <= flourish::ROLL_AFTER)
            && !motion::reduced()
    }

    /// Snapshots: the figure `t` seconds into a roll (`up` or down), or
    /// at rest with `None`.
    /// The figure it shows now goes as the old one, on its first pose.
    fn pose_roll(&self, up: bool, t: Option<f64>) {
        let (dy, alpha) = t.map_or((0.0, 1.0), |t| flourish::roll_at(up, t));
        let base = self.base.borrow();
        match t {
            Some(t) => {
                // SAFETY: only counted.
                let kept = unsafe { base.leaving.sublayers() }.is_some_and(|l| l.count() > 0);
                if !kept {
                    base.keep_leaving();
                }
                let (gone, faded) = flourish::leave_at(up, (0.0, 1.0), t);
                spring::set(&base.leaving, "transform.translation.y", gone);
                spring::set(&base.leaving, "opacity", faded);
            }
            None => base.drop_leaving(),
        }
        spring::set(&base.reading.layer, "transform.translation.y", dy);
        spring::set(&base.reading.layer, "opacity", alpha);
    }

    /// Snapshots: everything as it is `t` seconds into the last turn.
    fn pose(&self, t: Option<f64>) {
        let Some(flood) = &self.flood else {
            return;
        };
        let on = self.turning.get().shown;
        let (frame, ink) = match t {
            Some(t) => (Turn::pressed(on).at(t), flip::ink_at(on, t)),
            None => (
                Frame::rest(on),
                Ink {
                    dy: 0.0,
                    alpha: 1.0,
                },
            ),
        };
        let (w, h) = self.size();
        // A click on the right of the reading.
        let origin = (w * 0.72, h * 0.45);
        let reach = flip::reach((w, h), origin);
        let flood = flood.borrow();
        flood.spread(CGPoint::new(origin.0, origin.1), frame.flood * reach);
        spring::set(&flood.circle, "opacity", frame.alpha);
        spring::set(&self.whole, "transform.scale.x", frame.scale.0);
        spring::set(&self.whole, "transform.scale.y", frame.scale.1);
        spring::set(&flood.face.mark, "transform.scale", frame.dot);
        let base = self.base.borrow();
        for layer in base.changing() {
            spring::set(layer, "transform.translation.y", ink.dy);
            spring::set(layer, "opacity", ink.alpha);
        }
        for layer in flood.face.changing() {
            spring::set(layer, "transform.translation.y", ink.dy);
            spring::set(layer, "opacity", 1.0);
        }
        // The shadow on its way from the other side's color.
        let card = self.card.borrow();
        let from = cast(true, !on, card.tone);
        let mix = flip::cast_mix(on, frame.flood);
        let passing = t.is_some() && from != self.cast();
        self.pebble.set_cast_from(passing.then_some((from, mix)));
    }
}

/// The shadow's color: `chosen`'s under a switch that is on, the accent's
/// under an active card, the plain one under the others (a switch that is
/// off among them: it draws no eye of its own).
fn cast(switch: bool, on: bool, tone: Tone) -> Token {
    match (switch, on, tone) {
        (true, true, _) => Token::ChosenCast,
        (false, _, Tone::Active) => Token::AccentCast,
        _ => Token::Cast,
    }
}

/// How long a turn moves at most.
fn flip_length() -> f64 {
    static LENGTH: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *LENGTH.get_or_init(|| Turn::pressed(true).frames().len() as f64 / FRAME_RATE + 0.1)
}

fn now() -> f64 {
    CACurrentMediaTime()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::ControlKey;
    use crate::ui::design::Icon;

    fn timer_card(main: CardAction) -> Card {
        Card {
            art: Default::default(),
            key: ControlKey::new("timer"),
            title: "Timer".to_string(),
            reading: "25 min".to_string(),
            detail: None,
            tone: Tone::Calm,
            urgency: 0,
            actions: vec![
                main,
                CardAction::press(ControlKey::new("less"), "Less").icon(Icon::Minus),
                CardAction::press(ControlKey::new("more"), "More").icon(Icon::Plus),
            ],
        }
    }

    #[test]
    fn a_card_updated_in_place_keeps_its_buttons_and_takes_their_new_titles() {
        let start = timer_card(CardAction::press(ControlKey::new("start"), "Start"));
        let stop = timer_card(CardAction::press(ControlKey::new("stop"), "Stop"));
        // The same shape, so the views are kept: the titles follow.
        assert_eq!(
            Shape::of("timer", &start, true),
            Shape::of("timer", &stop, true)
        );
        let shape = Shape::of("timer", &start, true);
        assert_eq!(shape.actions, [Some(ActionKind::Press); 3]);
        assert!(shape.opens);
        assert_eq!(content(buttons(&stop)[0]).label, "Stop");
        // An icon shows alone: its title is only spoken.
        let less = content(buttons(&stop)[1]);
        assert_eq!((less.label.as_str(), less.icon), ("", Some(Icon::Minus)));
        // Three at most.
        let mut many = stop.clone();
        many.actions
            .push(CardAction::press(ControlKey::new("x"), "Four"));
        assert_eq!(buttons(&many).len(), Card::MAX_ACTIONS);
    }

    fn card(detail: Option<&str>, action: Option<MenuKind>) -> Card {
        Card {
            art: Default::default(),
            key: ControlKey::new("battery"),
            title: "Battery".to_string(),
            reading: "42 %".to_string(),
            detail: detail.map(str::to_string),
            tone: Tone::Calm,
            urgency: 0,
            actions: action
                .map(|kind| CardAction {
                    kind,
                    ..CardAction::press(ControlKey::new("act"), "Act")
                })
                .into_iter()
                .collect(),
        }
    }

    #[test]
    fn the_line_heights_are_the_roles() {
        assert_eq!(TITLE, Role::Label.style().line_height);
        assert_eq!(READING, Role::Title.style().line_height);
        assert_eq!(DETAIL, Role::Small.style().line_height);
    }

    #[test]
    fn a_card_is_as_tall_as_its_lines() {
        let plain = height((1, 1, 0), 0);
        assert_eq!(plain, 2.0 * PAD + TITLE + TITLE_GAP + READING);
        assert_eq!(height((1, 1, 1), 0), plain + DETAIL);
        assert_eq!(height((1, 2, 2), 0), plain + READING + 2.0 * DETAIL);
        assert_eq!(height((2, 1, 0), 0), plain + TITLE);
        // An empty title or reading still takes its line.
        assert_eq!(height((0, 0, 0), 0), plain);
        // Buttons go under the text, a row or two.
        assert_eq!(height((1, 1, 1), 1), plain + DETAIL + ACTION_GAP + PRESS);
        assert_eq!(
            height((1, 1, 1), 2),
            plain + DETAIL + ACTION_GAP + 2.0 * PRESS + BUTTON_GAP
        );
        // Two lines of reading and of detail, a card at a glance.
        assert!(height((1, 2, 2), 1) < 180.0);
    }

    #[test]
    fn the_reading_is_measured_at_its_widest_figures() {
        assert_eq!(steady("4:12"), "000:00");
        assert_eq!(steady("19:13"), "000:00");
        assert_eq!(steady("120:00"), "000:00");
        assert_eq!(steady("25\u{a0}min"), "000\u{a0}min");
        assert_eq!(steady("5"), "000");
        assert_eq!(steady("All done!"), "All done!");
    }

    #[test]
    fn titled_buttons_go_left_and_icons_beside_the_reading() {
        // A Start on its row, − and + at the end of the reading's line,
        // ending on the padding.
        let (places, rows) = button_places(&[(55.0, false), (30.0, true), (30.0, true)], 164.0);
        assert_eq!(rows, 1);
        assert_eq!(places[0], (0.0, 0));
        assert_eq!(places[1], (164.0 - 30.0 - BUTTON_GAP - 30.0, BESIDE));
        assert_eq!(places[2], (164.0 - 30.0, BESIDE));
        // Icons alone take no row under the texts.
        let (_, rows) = button_places(&[(30.0, true), (30.0, true)], 164.0);
        assert_eq!(rows, 0);
        // Titled ones alone stay on one row from the left.
        let (places, rows) = button_places(&[(60.0, false), (50.0, false)], 164.0);
        assert_eq!((rows, places[1]), (1, (60.0 + BUTTON_GAP, 0)));
        assert_eq!(button_places(&[], 164.0), (Vec::new(), 0));
    }

    #[test]
    fn the_shape_ignores_what_the_card_reads_and_whether_it_is_on() {
        let on = Shape::of(
            "keep_awake",
            &card(None, Some(MenuKind::Switch(true))),
            false,
        );
        let mut other = card(Some("x"), Some(MenuKind::Switch(false)));
        other.reading = "Off".to_string();
        other.tone = Tone::Active;
        assert_eq!(on, Shape::of("keep_awake", &other, false));
        assert_ne!(on, Shape::of("system", &other, false));
        assert_ne!(
            on,
            Shape::of("keep_awake", &card(None, Some(MenuKind::Do)), false)
        );
        assert_ne!(on, Shape::of("keep_awake", &card(None, None), false));
        // A switch turns: it never opens a panel.
        assert!(!Shape::of("keep_awake", &other, true).opens);
    }

    #[test]
    fn voiceover_reads_the_title_the_reading_and_the_detail() {
        assert_eq!(
            spoken(&card(Some("3 h left"), None)),
            "Battery, 42 %, 3 h left"
        );
        assert_eq!(spoken(&card(None, None)), "Battery, 42 %");
        let mut blank = card(Some(" "), None);
        blank.reading.clear();
        assert_eq!(spoken(&blank), "Battery");
    }

    #[test]
    fn only_a_card_whose_module_has_a_panel_opens_one() {
        assert!(opens_panel(&card(None, None), true));
        assert!(opens_panel(&card(None, Some(MenuKind::Do)), true));
        assert!(!opens_panel(&card(None, None), false));
        assert!(!opens_panel(
            &card(None, Some(MenuKind::Switch(false))),
            true
        ));
        // It reads calm: no mark, no button under its text.
        assert_eq!(mark_at(&card(None, None), Look::default()), MarkAt::Nowhere);
        assert_eq!(
            Rows::of(&card(None, None), 200.0).height(0),
            height((1, 1, 0), 0)
        );
    }

    #[test]
    fn a_switch_that_is_off_looks_like_any_card() {
        let off = card(None, Some(MenuKind::Switch(false)));
        assert_eq!(switch_of(&off), Some(false));
        assert_eq!(
            switch_of(&card(None, Some(MenuKind::Switch(true)))),
            Some(true)
        );
        assert_eq!(switch_of(&card(None, Some(MenuKind::Do))), None);
        assert_eq!(switch_of(&card(None, None)), None);
        // No mark before its title, and the plain shadow while off.
        assert_ne!(mark_at(&off, Look::default()), MarkAt::Before);
        assert_eq!(cast(true, false, Tone::Calm), Token::Cast);
        assert_eq!(cast(false, false, Tone::Calm), Token::Cast);
        // On: chosen's shadow, a dot at the end of its title's line.
        assert_eq!(cast(true, true, Tone::Active), Token::ChosenCast);
        assert_eq!(mark_at(&off, Look::default()), MarkAt::End);
        let dot = mark_rect((196.0, 90.0), MarkAt::End, Look::default());
        assert_eq!(dot.origin.x, 196.0 - PAD - MARK);
        // Its buttons: none, the card is the switch.
        assert!(buttons(&off).is_empty());
    }

    /// The real texts, in a column and across both.
    fn rows(title: &str, reading: &str, detail: Option<&str>, switch: bool, width: f64) -> Rows {
        let mut card = card(detail, switch.then_some(MenuKind::Switch(false)));
        card.title = title.to_string();
        card.reading = reading.to_string();
        Rows::of(&card, width)
    }

    const COLUMN: f64 = super::super::layout::COLUMN;

    #[test]
    fn a_long_app_name_wraps_on_two_lines_never_cut() {
        for detail in [
            "Microsoft Teams (work or school) is the busiest",
            "Microsoft Teams (work or school) s’active le plus",
        ] {
            let rows = rows(
                "Your Mac",
                "Working hard, 100%",
                Some(detail),
                false,
                COLUMN,
            );
            assert_eq!(rows.detail.len(), 2, "{:?}", rows.detail);
            assert_eq!(rows.detail.join(" "), detail);
            assert!(rows.reading.len() <= 2, "{:?}", rows.reading);
        }
    }

    #[test]
    fn the_keep_awake_card_fits_in_french_and_english() {
        for (title, reading, detail) in [
            ("Keep awake", "Sleeps as usual", "One click keeps it awake"),
            ("Keep awake", "Wide awake", "Until you turn it off"),
            (
                "Rester éveillé",
                "Peut s’endormir",
                "Un clic et il reste éveillé",
            ),
            ("Rester éveillé", "Bien réveillé", "Jusqu’à nouvel ordre"),
            ("Rester éveillé", "Bien réveillé", "Encore 2\u{a0}h\u{a0}05"),
            // Longer than the module says it, still whole.
            (
                "Rester éveillé",
                "Bien réveillé",
                "Jusqu’à ce que vous l’arrêtiez",
            ),
            (
                "Rester éveillé",
                "Dort comme d’habitude",
                "Un clic et il reste éveillé",
            ),
        ] {
            let rows = rows(title, reading, Some(detail), true, COLUMN);
            assert_eq!(rows.title, [title]);
            assert!(rows.reading.len() <= 2, "{:?}", rows.reading);
            assert!(rows.detail.len() <= 2, "{:?}", rows.detail);
            assert_eq!(rows.detail.join(" "), detail);
            assert_eq!(rows.reading.join(" "), reading);
        }
    }

    #[test]
    fn the_keep_awake_card_keeps_its_height_as_it_turns() {
        for [off, on] in [
            [
                ("Keep awake", "Sleeps as usual", "One click keeps it awake"),
                ("Keep awake", "Wide awake", "Until you turn it off"),
            ],
            [
                (
                    "Rester éveillé",
                    "Peut s’endormir",
                    "Un clic et il reste éveillé",
                ),
                ("Rester éveillé", "Bien réveillé", "Jusqu’à nouvel ordre"),
            ],
        ] {
            let height = |(title, reading, detail)| {
                rows(title, reading, Some(detail), true, COLUMN).height(0)
            };
            assert_eq!(height(off), height(on), "{off:?}");
            assert_eq!(height(on), super::height((1, 1, 1), 0));
        }
    }

    #[test]
    fn a_compact_card_is_smaller_and_words_first_swaps_the_roles() {
        let card = card(Some("Charging"), None);
        let comfortable = Rows::of(&card, COLUMN).height(0);
        let compact = Look {
            compact: true,
            ..Look::default()
        };
        let small = Rows::with(&card, super::super::layout::COMPACT_COLUMN, compact).height(0);
        assert!(small < comfortable, "{small} >= {comfortable}");
        assert_eq!(compact.pad(), COMPACT_PAD);
        assert_eq!(compact.reading_role(), Role::BodyStrong);
        let words = Look {
            lead: Lead::Words,
            ..Look::default()
        };
        assert_eq!(
            (words.title_role(), words.reading_role()),
            (Role::Title, Role::Figure)
        );
        let figure = Look::default();
        assert_eq!(
            (figure.title_role(), figure.reading_role()),
            (Role::Label, Role::Title)
        );
        // Its height follows the roles' lines.
        assert_eq!(
            Rows::with(&card, COLUMN, words).height(0),
            2.0 * PAD + READING + TITLE_GAP + Role::Figure.style().line_height + DETAIL
        );
    }

    #[test]
    fn a_tint_marks_a_calm_card_and_colours_its_figure_only_where_it_reads() {
        let calm = card(None, None);
        let moss = Look {
            tint: Tint::Moss,
            ..Look::default()
        };
        assert_eq!(mark_at(&calm, moss), MarkAt::Before);
        // An icon and a dot push the title along its line.
        let both = Look {
            icon: Some(Icon::Battery),
            ..moss
        };
        assert_eq!(
            both.prefix(MarkAt::Before),
            MARK + MARK_GAP + space::ICON_S + ICON_GAP
        );
        assert_eq!(tint_token(Tint::Plain), None);
        assert_eq!(tint_token(Tint::Accent), Some(Token::Accent));
        let habitat = crate::ui::design::habitat::current();
        for theme in 0..habitat.themes.len() {
            for mode in Mode::ALL {
                let palette = Palette::new(habitat, theme, mode);
                for tint in Tint::ALL {
                    for lead in Lead::ALL {
                        let look = Look {
                            tint: *tint,
                            lead: *lead,
                            ..Look::default()
                        };
                        let reading = inks(look, &palette)[1];
                        let least = if *lead == Lead::Figure { 3.0 } else { 4.5 };
                        let paper = palette.rgb(Token::Paper);
                        let contrast = reading.contrast(paper);
                        assert!(contrast >= least, "{tint:?} {lead:?} {mode:?}: {contrast}");
                        // The colour chosen always shows: on the figure,
                        // and on a dot and an icon that stand out.
                        if *tint != Tint::Plain {
                            let ink = palette.rgb(Token::Ink);
                            assert_ne!(reading, ink, "{tint:?} {lead:?} {theme} {mode:?}");
                            let dot = tint_ink(*tint, &palette, BIG_CONTRAST).unwrap();
                            assert!(dot.contrast(paper) >= BIG_CONTRAST);
                            assert_ne!(dot, ink, "{tint:?} {theme} {mode:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_gauge_beside_the_reading_makes_room_and_one_across_adds_a_line() {
        use crate::module::{Art, Gauge};
        let plain = card(Some("Ready when you are"), None);
        let ring = Card {
            art: Art::gauge(Gauge::Ring {
                fill: 0.4,
                label: "5 h".into(),
            }),
            ..plain.clone()
        };
        let bar = Card {
            art: Art::gauge(Gauge::Bar { fill: 0.4 }),
            ..plain.clone()
        };
        let look = Look::default();
        let rows = |card: &Card, look: Look| Rows::with(card, 196.0, look);
        // Beside the reading: the reading's line as tall as the ring, the
        // title as wide as ever.
        let with_ring = rows(&ring, look);
        assert!(with_ring.corner.is_some() && with_ring.strip == 0.0);
        assert_eq!(with_ring.title, rows(&plain, look).title);
        assert!(with_ring.height(0) > rows(&plain, look).height(0));
        // Across the card: a line of its own.
        let with_bar = rows(&bar, look);
        assert!(with_bar.corner.is_none() && with_bar.strip > 0.0);
        assert!(with_bar.height(0) > rows(&plain, look).height(0));
        // Turned off for this card: as if it had none.
        let off = Look {
            no_gauge: true,
            ..look
        };
        assert_eq!(rows(&ring, off).height(0), rows(&plain, off).height(0));
        assert_eq!(off.gauge_of(&ring), None);
        // With a ring beside the reading, the icons go on the row of buttons.
        let (places, count) = button_places_in(&[(60.0, false), (30.0, true)], 164.0, false);
        assert_eq!(count, 1);
        assert_eq!(places[0], (0.0, 0));
        assert_eq!(places[1].1, 0, "on the same row, at its end");
        assert_eq!(places[1].0, 164.0 - 30.0);
        // Too many to share a row: the icons on one of their own.
        let (places, count) =
            button_places_in(&[(120.0, false), (30.0, true), (30.0, true)], 164.0, false);
        assert_eq!((count, places[1].1), (2, 1));
    }

    #[test]
    fn a_card_big_or_across_holds_its_blocks_and_across_keeps_its_texts_in_a_cell() {
        let look = |span| Look {
            span,
            ..Look::default()
        };
        assert!(!look((1, 1)).holds_more() && !look((2, 1)).holds_more());
        assert!(!look((1, 2)).holds_more());
        assert!(look((2, 2)).holds_more() && look((3, 2)).holds_more());
        assert!(look((3, 1)).holds_more() && look((4, 1)).across());
        let wide = 4.0 * COLUMN + 3.0 * space::PEBBLE_GAP;
        assert_eq!(look((4, 1)).text_width(wide, true), COLUMN);
        assert_eq!(look((4, 1)).text_width(wide, false), wide);
        assert_eq!(look((2, 2)).text_width(400.0, true), 400.0);
        let compact = Look {
            compact: true,
            ..look((3, 1))
        };
        assert_eq!(
            compact.text_width(600.0, true),
            super::super::layout::COMPACT_COLUMN
        );
    }

    #[test]
    fn a_card_of_two_cells_keeps_its_words_whole_beside_its_ring() {
        use crate::module::{Art, Gauge};
        // The atlas's tall Claude Code card: "rapproch / e" in the bigger
        // figure beside its ring.
        let ring = Card {
            art: Art::gauge(Gauge::Ring {
                fill: 0.84,
                label: "5 h".into(),
            }),
            title: "Claude Code".into(),
            reading: "Ça se rapproche".into(),
            detail: Some("84 % de cette fenêtre de 5 h, repart à 21 h 39".into()),
            ..card(None, None)
        };
        let roomy = Look {
            span: (2, 1),
            icon: Some(Icon::Prompt),
            ..Look::default()
        };
        for reading in [
            "Ça se rapproche",
            "Getting close",
            "Presque au bout",
            "84\u{a0}%",
        ] {
            let card = Card {
                reading: reading.into(),
                ..ring.clone()
            };
            // Wide, and tall as the atlas's Claude Code card was.
            for (compact, span) in [false, true]
                .into_iter()
                .flat_map(|compact| [(compact, (2, 1)), (compact, (1, 2))])
            {
                let look = Look {
                    compact,
                    span,
                    ..roomy
                };
                let width = if compact {
                    super::super::layout::COMPACT_COLUMN
                } else {
                    COLUMN
                };
                let rows = Rows::with(&card, width, look);
                let words: Vec<&str> = reading.split(' ').collect();
                for line in &rows.reading {
                    for word in line.split(' ') {
                        assert!(words.contains(&word), "{reading:?} {compact}: {line:?}");
                    }
                }
                assert_eq!(rows.reading.join(" "), reading);
            }
        }
        // A word too long for the bigger figure: a size down, as in one cell.
        let rows = Rows::with(&ring, COLUMN, roomy);
        assert!(!rows.look.roomy());
        assert_eq!(rows.look.reading_role(), Look::default().reading_role());
        // A figure that fits keeps its bigger size.
        let short = Card {
            reading: "84\u{a0}%".into(),
            ..ring.clone()
        };
        let rows = Rows::with(&short, COLUMN, roomy);
        assert!(rows.look.roomy());
        assert_eq!(rows.look.reading_role(), Role::Display);
    }

    #[test]
    fn a_card_is_measured_with_its_buttons_before_its_view_is_made() {
        use crate::module::CardAction;
        use Icon as ActionIcon;
        let plain = card(Some("Ready when you are"), None);
        let timer = Card {
            actions: vec![
                CardAction::press(ControlKey::new("start"), "Start"),
                CardAction {
                    icon: Some(ActionIcon::Minus),
                    ..CardAction::press(ControlKey::new("less"), "Less")
                },
                CardAction {
                    icon: Some(ActionIcon::Plus),
                    ..CardAction::press(ControlKey::new("more"), "More")
                },
            ],
            ..plain.clone()
        };
        let look = Look::default();
        assert_eq!(
            height_of(&plain, COLUMN, look),
            Rows::with(&plain, COLUMN, look).height(0)
        );
        // Start on the left, the icons at the end of the same row.
        assert_eq!(
            height_of(&timer, COLUMN, look),
            Rows::with(&timer, COLUMN, look).height(1)
        );
        // Taller than the shortest card the room counts a row by.
        assert!(height_of(&timer, COLUMN, look) > 88.0);
        // The width a titled button takes, as a made one: its padding and
        // its words.
        let start = ButtonKind::Tab.fitting_width_of("Start");
        assert!(start > ButtonKind::Tab.fitting_width_of("Go"));
        assert_eq!(
            ButtonKind::Tab.fitting_width_of(""),
            ButtonKind::Tab.height()
        );
    }

    #[test]
    fn a_wide_card_keeps_its_texts_on_one_line() {
        let rows = rows(
            "Your Mac",
            "Working hard, 100%",
            Some("Microsoft Teams (work or school) is the busiest"),
            false,
            super::super::layout::WIDE,
        );
        assert_eq!(
            (rows.title.len(), rows.reading.len(), rows.detail.len()),
            (1, 1, 1)
        );
    }
}
