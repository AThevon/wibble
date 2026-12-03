//! How a card opens into its sheet and closes back, pure: the card's
//! pebble grows on a spring from its frame to the sheet's (a little
//! bouncy), carrying the card's texts in its top corner until they fade
//! into the sheet's, while a veil dims the pocket under it, which stays
//! still; closing is the same way back, without the bounce. With Reduce
//! Motion the veil comes over the pocket, then the sheet fades in, in
//! place: never both at once. Where the sheet goes ([`sheet_frame`]): at
//! its own size, out of its card, away from the creature under the
//! pocket, within the screen. The edit mode's picker grows out of its "+"
//! the same way, with no texts to carry ([`pose_from_place`]).
//! Frames are y-up, stepped at 60 a second for the app and asked at any
//! time for the snapshots.

use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::ui::design::spring::{self, REDUCED_FADE, Spring, SpringState};

/// The card growing into its panel, and shrinking back.
pub const OPEN: Spring = Spring::new(0.42, 0.8);
pub const CLOSE: Spring = Spring::new(0.34, 1.0);
/// Frames a second the motion is stepped at.
pub const FRAME_RATE: f64 = 60.0;
/// How tall the pocket may be before the screen's room is known.
pub const TALLEST: f64 = 420.0;
/// How dark the veil over the pocket gets, its opacity once open: the
/// cards stay readable under it.
pub const VEIL: f64 = 0.32;
/// Around the sheet, the room its shadow takes, in points.
pub const SHADOW_ROOM: f64 = 28.0;

/// Where the motion stands: 0 the card, 1 the panel.
pub fn progress(opening: bool, t: f64) -> f64 {
    let (spring, from, to) = if opening {
        (OPEN, 0.0, 1.0)
    } else {
        (CLOSE, 1.0, 0.0)
    };
    let mut state = SpringState::new(spring, from, to);
    state.advance(t.max(0.0));
    state.value
}

/// Within this of its end, in points, the motion is over: the frames,
/// drawn on the screen's pixels ([`snap`]), are its end's already.
pub const LANDED: f64 = 0.1;

/// How long the motion lasts over a way of `reach` points ([`reach`]):
/// until its spring stays within [`LANDED`] of its end, so its last
/// frame and its end are one; or the fade.
pub fn length(opening: bool, reduced: bool, reach: f64) -> f64 {
    if reduced {
        return REDUCED_FADE;
    }
    let (spring, from, to) = if opening {
        (OPEN, 0.0, 1.0)
    } else {
        (CLOSE, 1.0, 0.0)
    };
    let tolerance = (LANDED / reach.max(1.0)).min(0.002);
    // The last moment it is still farther off, then one step on.
    spring::response(spring, from, to, tolerance).settle + spring::STEP
}

/// The farthest any edge of `card` goes on its way to `panel`, in points.
pub fn reach(card: NSRect, panel: NSRect) -> f64 {
    let edges = |r: NSRect| {
        [
            r.origin.x,
            r.origin.y,
            r.origin.x + r.size.width,
            r.origin.y + r.size.height,
        ]
    };
    edges(card)
        .iter()
        .zip(edges(panel))
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
}

/// `frame` on the pixels of a screen drawn at `scale`: each edge on the
/// nearest pixel, so a text in it never lands between two and is never
/// drawn again a hair off as the motion ends.
pub fn snap(frame: NSRect, scale: f64) -> NSRect {
    let scale = scale.max(1.0);
    let on = |v: f64| (v * scale).round() / scale;
    let (x0, y0) = (on(frame.origin.x), on(frame.origin.y));
    let x1 = on(frame.origin.x + frame.size.width);
    let y1 = on(frame.origin.y + frame.size.height);
    NSRect::new(
        NSPoint::new(x0, y0),
        NSSize::new((x1 - x0).max(1.0 / scale), (y1 - y0).max(1.0 / scale)),
    )
}

/// Everything the motion moves, at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The panel's pebble, in the case.
    pub frame: NSRect,
    /// The panel's header and blocks.
    pub content: f64,
    /// The card's texts, carried in the pebble's top corner as it grows.
    pub card: f64,
    /// The card itself, under the pebble: covered by it, but for the fades.
    pub own: f64,
    /// The panel as a whole: below 1 only while it fades in.
    pub sheet: f64,
    /// The veil over the pocket: 0 clear, 1 at its [`VEIL`].
    pub veil: f64,
}

/// `x` from 0 at `from` to 1 at `to`, eased, held outside.
fn ramp(x: f64, from: f64, to: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, p: f64) -> f64 {
    a + (b - a) * p
}

/// The pose `p` of the way from the card (`card`, its frame) to the panel
/// (`panel`, the pocket's area): the frame follows the spring past its
/// end and back, the fades do not.
pub fn pose(card: NSRect, panel: NSRect, p: f64) -> Pose {
    let frame = NSRect::new(
        NSPoint::new(
            lerp(card.origin.x, panel.origin.x, p),
            lerp(card.origin.y, panel.origin.y, p),
        ),
        NSSize::new(
            lerp(card.size.width, panel.size.width, p).max(1.0),
            lerp(card.size.height, panel.size.height, p).max(1.0),
        ),
    );
    Pose {
        frame,
        content: ramp(p, 0.4, 0.85),
        card: 1.0 - ramp(p, 0.15, 0.45),
        own: 1.0,
        sheet: 1.0,
        veil: ramp(p, 0.0, 0.6),
    }
}

/// The pose `p` of the way from an empty place (`place`, the edit mode's
/// "+": no texts to carry) to a sheet (`sheet`): its frame as [`pose`]
/// gives it, the pebble fading in over the first fifth of the way, so
/// the place shows under it as it leaves, and out over the last fifth of
/// the way back, so what is there then shows as it lands.
pub fn pose_from_place(place: NSRect, sheet: NSRect, p: f64) -> Pose {
    Pose {
        card: 0.0,
        sheet: ramp(p, 0.0, 0.2),
        ..pose(place, sheet, p)
    }
}

/// With Reduce Motion: the veil coming over the pocket over the first
/// half of `p` (0 to 1), then the sheet in place fading in over the
/// second, so no text is ever over another.
pub fn crossfade(panel: NSRect, p: f64) -> Pose {
    let p = p.clamp(0.0, 1.0);
    Pose {
        frame: panel,
        content: 1.0,
        card: 0.0,
        own: 1.0,
        sheet: (p * 2.0 - 1.0).max(0.0),
        veil: (p * 2.0).min(1.0),
    }
}

/// What a sheet may take in height: from the pocket's bottom (never
/// lower: the creature is under it) up to the top of `inner`, the screen
/// less its margin.
pub fn sheet_room(pocket: NSRect, inner: NSRect) -> f64 {
    let floor = pocket.origin.y.max(inner.origin.y);
    (inner.origin.y + inner.size.height - floor).max(0.0)
}

/// Where a sheet of `size` opens, all in screen points (y-up): centred
/// on the card it grows out of, from the card's bottom up (away from the
/// creature under the pocket), moved down to fit under the top of
/// `inner` but never below the pocket's bottom, and as wide and tall as
/// `inner` and [`sheet_room`] allow; a side cut short scrolls inside.
pub fn sheet_frame(card: NSRect, pocket: NSRect, inner: NSRect, size: NSSize) -> NSRect {
    let width = size.width.min(inner.size.width).max(1.0);
    let height = size.height.min(sheet_room(pocket, inner)).max(1.0);
    let left = inner.origin.x;
    let right = inner.origin.x + inner.size.width - width;
    let middle = card.origin.x + card.size.width / 2.0;
    let x = (middle - width / 2.0).min(right).max(left);
    let floor = pocket.origin.y.max(inner.origin.y);
    let top = inner.origin.y + inner.size.height;
    let mut y = card.origin.y.max(floor);
    if y + height > top {
        y = (top - height).max(floor);
    }
    NSRect::new(
        NSPoint::new(x.round(), y.round()),
        NSSize::new(width.round(), height.round()),
    )
}

/// The window that holds `pocket` (its frame) and a sheet at `sheet`
/// with its shadow, made once before the sheet grows: it never changes
/// while the motion runs. It stays within `visible` (the screen's
/// visible frame), for macOS would move a window past it, and the pocket
/// in it, but never cuts the pocket's own frame: what the shadow would
/// take past the screen's edge is left out.
pub fn holding(pocket: NSRect, sheet: NSRect, visible: NSRect) -> NSRect {
    let room = SHADOW_ROOM;
    let (px1, py1) = (
        pocket.origin.x + pocket.size.width,
        pocket.origin.y + pocket.size.height,
    );
    let (vx1, vy1) = (
        visible.origin.x + visible.size.width,
        visible.origin.y + visible.size.height,
    );
    let x0 = pocket
        .origin
        .x
        .min((sheet.origin.x - room).max(visible.origin.x));
    let y0 = pocket
        .origin
        .y
        .min((sheet.origin.y - room).max(visible.origin.y));
    let x1 = px1.max((sheet.origin.x + sheet.size.width + room).min(vx1));
    let y1 = py1.max((sheet.origin.y + sheet.size.height + room).min(vy1));
    NSRect::new(NSPoint::new(x0, y0), NSSize::new(x1 - x0, y1 - y0))
}

/// Whether `inner` lies wholly in `outer`.
pub fn contains(outer: NSRect, inner: NSRect) -> bool {
    inner.origin.x >= outer.origin.x
        && inner.origin.y >= outer.origin.y
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height
}

/// What a click lands on while a sheet is open (frames in one space):
/// the sheet, on top; the pocket under its veil, which closes the sheet;
/// else nothing of Wibble's, the click going through to what is under
/// it (another app takes the keyboard, and the pocket goes in with its
/// sheet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Sheet,
    Pocket,
    Outside,
}

pub fn hit(point: NSPoint, pocket: NSRect, sheet: NSRect) -> Hit {
    let inside = |r: NSRect| {
        point.x >= r.origin.x
            && point.x < r.origin.x + r.size.width
            && point.y >= r.origin.y
            && point.y < r.origin.y + r.size.height
    };
    if inside(sheet) {
        Hit::Sheet
    } else if inside(pocket) {
        Hit::Pocket
    } else {
        Hit::Outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
    }

    const CARD: NSRect = NSRect::new(NSPoint::new(206.0, 120.0), NSSize::new(196.0, 94.0));
    const PANEL: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(402.0, 250.0));

    #[test]
    fn it_starts_on_the_card_and_ends_on_the_whole_pocket() {
        let start = pose(CARD, PANEL, progress(true, 0.0));
        assert_eq!(start.frame, CARD);
        assert_eq!((start.card, start.content, start.veil), (1.0, 0.0, 0.0));
        let end = pose(
            CARD,
            PANEL,
            progress(true, length(true, false, reach(CARD, PANEL))),
        );
        assert!((end.frame.size.width - PANEL.size.width).abs() < 1.0);
        assert!((end.frame.size.height - PANEL.size.height).abs() < 1.0);
        assert_eq!((end.card, end.content, end.veil), (0.0, 1.0, 1.0));
    }

    #[test]
    fn opening_overshoots_a_little_and_closing_does_not() {
        let peak = (0..=60)
            .map(|i| progress(true, f64::from(i) / FRAME_RATE))
            .fold(0.0, f64::max);
        assert!(peak > 1.0 && peak < 1.06, "{peak}");
        for i in 0..=60 {
            let p = progress(false, f64::from(i) / FRAME_RATE);
            assert!((-0.001..=1.0).contains(&p), "{p}");
        }
        let way = reach(CARD, PANEL);
        assert!(progress(false, length(false, false, way)) * way < LANDED);
        assert!(length(true, false, way) < 1.0 && length(false, false, way) < 0.8);
    }

    #[test]
    fn the_cards_texts_ride_the_pebble_then_fade_into_the_panels() {
        // Still there as it starts to grow, gone before the panel is.
        let early = pose(CARD, PANEL, 0.12);
        assert!(early.card == 1.0 && early.content == 0.0);
        let middle = pose(CARD, PANEL, 0.42);
        assert!(middle.card > 0.0 && middle.card < 0.5 && middle.content < 0.1);
        let late = pose(CARD, PANEL, 0.85);
        assert!(late.card == 0.0 && late.content > 0.99);
        // The veil comes over the pocket as it grows, the card stays.
        assert!(late.veil > early.veil && late.veil > 0.8);
        assert_eq!((early.own, late.own), (1.0, 1.0));
    }

    #[test]
    fn a_sheet_out_of_a_place_fades_in_as_it_leaves_and_out_as_it_lands() {
        let place = rect(206.0, 120.0, 196.0, 94.0);
        // Over the place, not drawn yet: the "+" shows.
        let start = pose_from_place(place, PANEL, 0.0);
        assert_eq!(start.frame, place);
        assert_eq!((start.sheet, start.card, start.veil), (0.0, 0.0, 0.0));
        // Whole by a fifth of the way, on the frame a card's would have.
        let fifth = pose_from_place(place, PANEL, 0.2);
        assert_eq!(fifth.sheet, 1.0);
        assert_eq!(fifth.frame, pose(place, PANEL, 0.2).frame);
        let open = pose_from_place(place, PANEL, 1.0);
        assert_eq!((open.sheet, open.content, open.veil), (1.0, 1.0, 1.0));
        // Past its end on the spring, still whole; on the way back, gone
        // as it lands on its place.
        assert_eq!(pose_from_place(place, PANEL, 1.04).sheet, 1.0);
        assert!(pose_from_place(place, PANEL, 0.05).sheet < 0.2);
        let closed = pose_from_place(
            place,
            PANEL,
            progress(false, length(false, false, reach(place, PANEL))),
        );
        assert!(closed.sheet < 0.001, "{}", closed.sheet);
    }

    #[test]
    fn reduce_motion_brings_the_veil_then_the_sheet_in() {
        let quarter = crossfade(PANEL, 0.25);
        assert_eq!(quarter.frame, PANEL);
        assert_eq!((quarter.sheet, quarter.veil, quarter.own), (0.0, 0.5, 1.0));
        let three = crossfade(PANEL, 0.75);
        assert_eq!((three.sheet, three.veil, three.own), (0.5, 1.0, 1.0));
        assert_eq!(three.card, 0.0);
        assert_eq!(length(true, true, 300.0), REDUCED_FADE);
    }

    /// A 3x2 pocket (cards 600 by 230 from 400, 300 on a 1440 by 900
    /// screen less its margin), the creature under it.
    const POCKET: NSRect = NSRect::new(NSPoint::new(400.0, 300.0), NSSize::new(600.0, 230.0));
    const INNER: NSRect = NSRect::new(NSPoint::new(8.0, 8.0), NSSize::new(1424.0, 860.0));
    /// That screen's visible frame (the menu bar off its top).
    const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 876.0));

    #[test]
    fn a_sheet_grows_up_out_of_its_card_at_its_own_size() {
        let card = rect(604.0, 418.0, 196.0, 112.0);
        let sheet = sheet_frame(card, POCKET, INNER, NSSize::new(360.0, 280.0));
        assert_eq!(sheet.size, NSSize::new(360.0, 280.0));
        // Centred on the card, from its bottom up.
        assert_eq!(sheet.origin, NSPoint::new(522.0, 418.0));
        // Never below the pocket: the creature is under it.
        let low = rect(400.0, 300.0, 196.0, 112.0);
        let sheet = sheet_frame(low, POCKET, INNER, NSSize::new(300.0, 200.0));
        assert!(sheet.origin.y >= POCKET.origin.y);
    }

    #[test]
    fn a_sheet_stays_on_the_screen_moved_down_or_cut_short() {
        // Too tall for the room over the card: moved down, not below the
        // pocket, then cut to the room (its blocks scroll).
        let card = rect(604.0, 418.0, 196.0, 112.0);
        let tall = sheet_frame(card, POCKET, INNER, NSSize::new(360.0, 520.0));
        assert_eq!(tall.size.height, 520.0);
        assert_eq!(tall.origin.y + tall.size.height, 868.0);
        let taller = sheet_frame(card, POCKET, INNER, NSSize::new(360.0, 900.0));
        assert_eq!(taller.origin.y, POCKET.origin.y);
        assert_eq!(taller.size.height, sheet_room(POCKET, INNER));
        // Near a side of the screen: kept inside it.
        let edge = rect(8.0, 418.0, 196.0, 112.0);
        let sheet = sheet_frame(edge, POCKET, INNER, NSSize::new(360.0, 200.0));
        assert_eq!(sheet.origin.x, 8.0);
        let wide = sheet_frame(card, POCKET, INNER, NSSize::new(3000.0, 200.0));
        assert_eq!((wide.origin.x, wide.size.width), (8.0, 1424.0));
    }

    #[test]
    fn the_window_holds_the_pocket_and_the_sheet_and_its_shadow() {
        let window = rect(380.0, 280.0, 640.0, 280.0);
        let sheet = rect(522.0, 418.0, 360.0, 400.0);
        let held = holding(window, sheet, SCREEN);
        // The pocket's window inside it, unchanged: the cards stay put.
        assert!(held.origin.x <= window.origin.x && held.origin.y <= window.origin.y);
        assert_eq!(
            held.origin.y + held.size.height,
            418.0 + 400.0 + SHADOW_ROOM
        );
        assert_eq!(held.origin, window.origin);
        // A sheet inside the pocket's window: nothing to grow.
        assert_eq!(
            holding(window, rect(500.0, 320.0, 100.0, 100.0), SCREEN),
            window
        );
    }

    #[test]
    fn a_click_on_the_sheet_stays_on_the_pocket_closes_it_elsewhere_goes_through() {
        let sheet = rect(522.0, 418.0, 360.0, 280.0);
        let at = |x, y| hit(NSPoint::new(x, y), POCKET, sheet);
        assert_eq!(at(600.0, 600.0), Hit::Sheet, "the sheet is on top");
        assert_eq!(at(450.0, 350.0), Hit::Pocket, "the veiled pocket");
        assert_eq!(at(950.0, 650.0), Hit::Outside, "beside both");
        assert_eq!(at(200.0, 200.0), Hit::Outside);
    }

    #[test]
    fn the_sheet_and_its_window_do_not_move_as_it_grows() {
        // Made once from where the card and the pocket are: the motion
        // only reads them, so the window never changes mid-way.
        let card = rect(604.0, 418.0, 196.0, 112.0);
        let size = NSSize::new(360.0, 280.0);
        let sheet = sheet_frame(card, POCKET, INNER, size);
        let window = holding(POCKET, sheet, SCREEN);
        for i in 0..=30 {
            let p = progress(true, f64::from(i) / FRAME_RATE);
            let frame = pose(card, sheet, p).frame;
            assert!(frame.origin.x >= window.origin.x - 1.0);
            assert!(
                frame.origin.x + frame.size.width <= window.origin.x + window.size.width + 40.0,
                "{frame:?}"
            );
        }
        assert_eq!(sheet_frame(card, POCKET, INNER, size), sheet);
    }

    /// The frames the motion draws at 60 a second until it is over, on a
    /// screen drawn at `scale`, and the frame it rests at.
    fn drawn(opening: bool, card: NSRect, panel: NSRect, scale: f64) -> (Vec<NSRect>, NSRect) {
        let length = length(opening, false, reach(card, panel));
        let mut frames = Vec::new();
        let mut i = 0;
        loop {
            let t = f64::from(i) / FRAME_RATE;
            if t >= length {
                break;
            }
            frames.push(snap(pose(card, panel, progress(opening, t)).frame, scale));
            i += 1;
        }
        let rest = if opening { panel } else { card };
        (frames, snap(rest, scale))
    }

    #[test]
    fn the_motion_lands_on_its_end_without_a_jump() {
        // The cards and sheets of the views, from a card of a 3x2 pocket.
        let card = rect(604.0, 418.0, 196.0, 128.0);
        for size in [
            (380.0, 330.0),
            (300.0, 322.0),
            (360.0, 384.0),
            (452.0, 320.0),
        ] {
            let sheet = sheet_frame(card, POCKET, INNER, NSSize::new(size.0, size.1));
            for scale in [1.0, 2.0] {
                for opening in [true, false] {
                    let (from, to) = (card, sheet);
                    let (frames, rest) = drawn(opening, from, to, scale);
                    let last = *frames.last().expect("a motion");
                    // Its last frame is where it rests: nothing moves as
                    // it ends, not a pixel.
                    assert_eq!(last, rest, "{size:?} x{scale} opening {opening}");
                    // And it gets there smoothly: no frame leaps.
                    for pair in frames.windows(2) {
                        let step = reach(pair[0], pair[1]);
                        assert!(step < 40.0, "{step}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_springs_reach_their_ends() {
        let way = reach(CARD, PANEL);
        for opening in [true, false] {
            let end = if opening { 1.0 } else { 0.0 };
            let p = progress(opening, length(opening, false, way));
            assert!((p - end).abs() * way < LANDED, "{opening} {p}");
        }
    }

    #[test]
    fn frames_sit_on_the_screens_pixels() {
        let frame = rect(113.79, 0.26, 380.42, 330.46);
        assert_eq!(snap(frame, 2.0), rect(114.0, 0.5, 380.0, 330.0));
        assert_eq!(snap(frame, 1.0), rect(114.0, 0.0, 380.0, 331.0));
    }

    #[test]
    fn the_pocket_never_moves_for_a_sheet_anywhere() {
        // Pockets of 2x2, 3x2, 3x3 and 4x3 cards (196 by 128, 10 apart),
        // near each edge of the screen and in its middle; every card's
        // sheet at the tallest and widest a view takes.
        let screen = rect(0.0, 0.0, 1440.0, 876.0);
        let inner = rect(8.0, 8.0, 1424.0, 860.0);
        let shadowless = rect(
            screen.origin.x + SHADOW_ROOM,
            screen.origin.y + SHADOW_ROOM,
            screen.size.width - 2.0 * SHADOW_ROOM,
            screen.size.height - 2.0 * SHADOW_ROOM,
        );
        for (columns, rows) in [(2, 2), (3, 2), (3, 3), (4, 3)] {
            let size = NSSize::new(
                f64::from(columns) * 206.0 - 10.0,
                f64::from(rows) * 138.0 - 10.0,
            );
            let spots = [
                (inner.origin.x, inner.origin.y),
                (
                    inner.origin.x + inner.size.width - size.width,
                    inner.origin.y,
                ),
                (
                    inner.origin.x,
                    inner.origin.y + inner.size.height - size.height,
                ),
                (
                    inner.origin.x + inner.size.width - size.width,
                    inner.origin.y + inner.size.height - size.height,
                ),
                (520.0, 300.0),
            ];
            for (x, y) in spots {
                let pocket = rect(x, y, size.width, size.height);
                for column in 0..columns {
                    for row in 0..rows {
                        let card = rect(
                            x + f64::from(column) * 206.0,
                            y + f64::from(row) * 138.0,
                            196.0,
                            128.0,
                        );
                        for sheet in [NSSize::new(452.0, 420.0), NSSize::new(300.0, 720.0)] {
                            // The sheet with its shadow on the screen.
                            let sheet = sheet_frame(card, pocket, shadowless, sheet);
                            let window = holding(pocket, sheet, screen);
                            // macOS has no reason to move it: it is on the
                            // screen's visible frame.
                            assert!(contains(screen, window), "{window:?}");
                            // And the pocket is in it as it was: its cards
                            // stay where they are on the screen.
                            assert!(contains(window, pocket));
                            assert!(sheet.origin.y >= pocket.origin.y);
                        }
                    }
                }
            }
        }
    }
}
