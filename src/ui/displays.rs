//! The displays and how they meet: which one the creature is on, which
//! sides lead on to another, where a window fits. Everything but `current`
//! is plain geometry on AppKit's global screen space (y up, the primary
//! display's bottom-left corner at the origin).

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSScreen;
use objc2_foundation::{NSPoint, NSRect};

use crate::behavior::Openings;

/// How far apart two edges may be and still count as touching (points).
const SEAM: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    /// The whole display.
    pub frame: NSRect,
    /// Without the menu bar and the Dock.
    pub visible: NSRect,
    /// The most frames a second it shows (`maximumFramesPerSecond`: 60,
    /// 120 with ProMotion, 50 or fewer on some external displays), 0 when
    /// it does not say.
    pub hz: f64,
}

/// `NSScreen::screens`, the primary display first.
pub fn current(mtm: MainThreadMarker) -> Vec<Display> {
    NSScreen::screens(mtm)
        .iter()
        .map(|screen| Display {
            frame: screen.frame(),
            visible: screen.visibleFrame(),
            hz: screen.maximumFramesPerSecond().max(0) as f64,
        })
        .collect()
}

/// The screen `display` was read from, if it is still there.
pub fn screen_of(mtm: MainThreadMarker, display: &Display) -> Option<Retained<NSScreen>> {
    NSScreen::screens(mtm)
        .iter()
        .find(|screen| screen.frame() == display.frame)
}

/// The display containing `point`, else the nearest one.
pub fn home_of(point: NSPoint, displays: &[Display]) -> Option<Display> {
    if let Some(inside) = displays.iter().find(|d| contains(d.frame, point)) {
        return Some(*inside);
    }
    displays
        .iter()
        .min_by(|a, b| distance(a.frame, point).total_cmp(&distance(b.frame, point)))
        .copied()
}

/// The other display `canvas` overlaps most, if any.
pub fn neighbour_of(canvas: NSRect, home: &Display, displays: &[Display]) -> Option<Display> {
    displays
        .iter()
        .filter(|d| d.frame != home.frame)
        .map(|d| (shared_area(canvas, d.frame), d))
        .filter(|(area, _)| *area > 0.0)
        .max_by(|(one, _), (other, _)| one.total_cmp(other))
        .map(|(_, d)| *d)
}

/// Which sides of `home` continue onto another display, at the height of `body` (and above it for the top).
pub fn openings(home: &Display, body: NSRect, displays: &[Display]) -> Openings {
    let h = home.frame;
    let (body_low, body_high) = (body.origin.y, top(body));
    let (body_left, body_right) = (body.origin.x, right(body));
    let mut open = Openings::default();
    for other in displays.iter().filter(|d| d.frame != h).map(|d| d.frame) {
        let beside = spans_meet(other.origin.y, top(other), body_low, body_high);
        if beside && near(right(other), h.origin.x) {
            open.left = true;
        }
        if beside && near(other.origin.x, right(h)) {
            open.right = true;
        }
        let above = spans_meet(other.origin.x, right(other), body_left, body_right);
        if above && near(other.origin.y, top(h)) {
            open.top = true;
        }
        if above && near(top(other), h.origin.y) {
            open.bottom = true;
        }
    }
    open
}

/// The sides of `home` where another display meets it anywhere along
/// them with no bar in between (the menu bar, the Dock): something cut at
/// that side would show cut at the seam, in the middle of the desk.
pub fn bare_seams(home: &Display, displays: &[Display]) -> Openings {
    let (f, v) = (home.frame, home.visible);
    let open = openings(home, f, displays);
    Openings {
        left: open.left && near(v.origin.x, f.origin.x),
        right: open.right && near(right(v), right(f)),
        top: open.top && near(top(v), top(f)),
        bottom: open.bottom && near(v.origin.y, f.origin.y),
    }
}

/// `frame` moved fully inside `display.frame`, and the shift that keeps the drawing in place.
///
/// The shift is the old origin minus the new one: drawing everything
/// offset by it inside the moved window puts each pixel back where it was
/// on screen. A frame larger than the display keeps its left or bottom
/// edge on the display's.
pub fn fit(frame: NSRect, display: &Display) -> (NSRect, (f64, f64)) {
    let room = display.frame;
    let x = settle(
        frame.origin.x,
        frame.size.width,
        room.origin.x,
        room.size.width,
    );
    let y = settle(
        frame.origin.y,
        frame.size.height,
        room.origin.y,
        room.size.height,
    );
    let moved = NSRect::new(NSPoint::new(x, y), frame.size);
    (moved, (frame.origin.x - x, frame.origin.y - y))
}

/// The start of a span of `length` moved inside `start_room..start_room + room`.
fn settle(start: f64, length: f64, start_room: f64, room: f64) -> f64 {
    let latest = start_room + room - length;
    if latest < start_room {
        return start_room;
    }
    start.clamp(start_room, latest)
}

fn right(r: NSRect) -> f64 {
    r.origin.x + r.size.width
}

fn top(r: NSRect) -> f64 {
    r.origin.y + r.size.height
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= SEAM
}

/// Whether the spans `a0..a1` and `b0..b1` share more than a point.
fn spans_meet(a0: f64, a1: f64, b0: f64, b1: f64) -> bool {
    a0.max(b0) < a1.min(b1)
}

fn contains(r: NSRect, p: NSPoint) -> bool {
    p.x >= r.origin.x && p.x < right(r) && p.y >= r.origin.y && p.y < top(r)
}

fn distance(r: NSRect, p: NSPoint) -> f64 {
    let dx = (r.origin.x - p.x).max(p.x - right(r)).max(0.0);
    let dy = (r.origin.y - p.y).max(p.y - top(r)).max(0.0);
    dx.hypot(dy)
}

fn shared_area(one: NSRect, other: NSRect) -> f64 {
    let w = right(one).min(right(other)) - one.origin.x.max(other.origin.x);
    let h = top(one).min(top(other)) - one.origin.y.max(other.origin.y);
    if w <= 0.0 || h <= 0.0 { 0.0 } else { w * h }
}

#[cfg(test)]
mod tests {
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    use super::{Display, bare_seams, fit, home_of, neighbour_of, openings};
    use crate::behavior::Openings;

    /// A rectangle from its left, bottom, width and height.
    fn rect(left: f64, bottom: f64, width: f64, height: f64) -> NSRect {
        let corner = NSPoint::new(left, bottom);
        NSRect::new(corner, NSSize::new(width, height))
    }

    fn display(x: f64, y: f64, w: f64, h: f64) -> Display {
        // A 25 pt menu bar on top, no Dock.
        Display {
            frame: rect(x, y, w, h),
            visible: rect(x, y, w, h - 25.0),
            hz: 60.0,
        }
    }

    /// A laptop and an external display to its right, bottoms aligned.
    fn side_by_side() -> Vec<Display> {
        vec![
            display(0.0, 0.0, 1512.0, 982.0),
            display(1512.0, 0.0, 2560.0, 1440.0),
        ]
    }

    /// A laptop with a display centred above it.
    fn stacked() -> Vec<Display> {
        vec![
            display(0.0, 0.0, 1512.0, 982.0),
            display(-524.0, 982.0, 2560.0, 1440.0),
        ]
    }

    #[test]
    fn home_is_the_display_under_the_point() {
        let all = side_by_side();
        assert_eq!(home_of(NSPoint::new(100.0, 10.0), &all), Some(all[0]));
        assert_eq!(home_of(NSPoint::new(1512.0, 10.0), &all), Some(all[1]));
        assert_eq!(home_of(NSPoint::new(3000.0, 1200.0), &all), Some(all[1]));
    }

    #[test]
    fn a_point_off_every_display_goes_to_the_nearest() {
        let all = side_by_side();
        // Above the laptop's top edge, left of the big display.
        assert_eq!(home_of(NSPoint::new(700.0, 1100.0), &all), Some(all[0]));
        // Far right of everything.
        assert_eq!(home_of(NSPoint::new(5000.0, 100.0), &all), Some(all[1]));
        assert_eq!(home_of(NSPoint::new(0.0, 0.0), &[]), None);
    }

    #[test]
    fn the_neighbour_is_the_other_display_overlapped_most() {
        let all = side_by_side();
        let half_over = rect(1400.0, 0.0, 300.0, 200.0);
        assert_eq!(neighbour_of(half_over, &all[0], &all), Some(all[1]));
        let inside = rect(100.0, 0.0, 300.0, 200.0);
        assert_eq!(neighbour_of(inside, &all[0], &all), None);
    }

    #[test]
    fn side_by_side_displays_open_the_sides_they_share() {
        let all = side_by_side();
        let low_body = rect(700.0, 0.0, 200.0, 150.0);
        assert_eq!(
            openings(&all[0], low_body, &all),
            Openings {
                left: false,
                right: true,
                top: false,
                bottom: false
            }
        );
        assert_eq!(
            openings(&all[1], rect(2000.0, 0.0, 200.0, 150.0), &all),
            Openings {
                left: true,
                right: false,
                top: false,
                bottom: false
            }
        );
    }

    #[test]
    fn a_side_opens_only_where_the_other_display_reaches() {
        // The external display sits higher: its bottom is 600 pt up.
        let all = vec![
            display(0.0, 0.0, 1512.0, 982.0),
            display(1512.0, 600.0, 1920.0, 1080.0),
        ];
        let on_floor = rect(1300.0, 0.0, 200.0, 150.0);
        assert!(!openings(&all[0], on_floor, &all).right);
        let up_high = rect(1300.0, 700.0, 200.0, 150.0);
        assert!(openings(&all[0], up_high, &all).right);
    }

    #[test]
    fn a_display_above_opens_the_top_over_the_body() {
        let all = stacked();
        let body = rect(700.0, 0.0, 200.0, 150.0);
        assert_eq!(
            openings(&all[0], body, &all),
            Openings {
                left: false,
                right: false,
                top: true,
                bottom: false
            }
        );
        // A narrow display above only the left part of the laptop.
        let narrow = vec![all[0], display(0.0, 982.0, 400.0, 300.0)];
        assert!(!openings(&narrow[0], body, &narrow).top);
        assert!(openings(&narrow[0], rect(100.0, 0.0, 200.0, 150.0), &narrow).top);
        // Seen from the display above, the laptop is under its floor.
        let over = rect(700.0, 982.0, 200.0, 150.0);
        assert!(openings(&all[1], over, &all).bottom);
        assert!(!openings(&all[1], over, &all).top);
    }

    #[test]
    fn a_bare_seam_is_a_side_met_by_another_display_with_no_bar() {
        let mut all = side_by_side();
        // The laptop's menu bar on top, the Dock at its bottom.
        all[0].visible = rect(0.0, 70.0, 1512.0, 880.0);
        let seams = bare_seams(&all[0], &all);
        assert!(seams.right && !seams.left && !seams.top && !seams.bottom);
        // A Dock on the right covers that seam.
        all[0].visible = rect(0.0, 0.0, 1440.0, 950.0);
        assert!(!bare_seams(&all[0], &all).right);
        // Over another display with no Dock: the floor is a seam.
        let stacked = stacked();
        assert!(bare_seams(&stacked[1], &stacked).bottom);
        assert_eq!(bare_seams(&stacked[0], &stacked), Openings::default());
    }

    #[test]
    fn a_gap_between_displays_opens_nothing() {
        let all = vec![
            display(0.0, 0.0, 1512.0, 982.0),
            display(1600.0, 0.0, 1920.0, 1080.0),
        ];
        let body = rect(1300.0, 0.0, 200.0, 150.0);
        assert_eq!(openings(&all[0], body, &all), Openings::default());
    }

    #[test]
    fn fit_moves_a_frame_inside_and_shifts_the_drawing_back() {
        let laptop = display(0.0, 0.0, 1512.0, 982.0);
        let past_right = rect(1400.0, -20.0, 300.0, 200.0);
        let (moved, shift) = fit(past_right, &laptop);
        assert_eq!(moved, rect(1212.0, 0.0, 300.0, 200.0));
        assert_eq!(shift, (188.0, -20.0));
        // A point drawn at shift + p in the moved window lands where p was.
        assert_eq!(moved.origin.x + shift.0, past_right.origin.x);
        assert_eq!(moved.origin.y + shift.1, past_right.origin.y);
    }

    #[test]
    fn fit_leaves_a_frame_already_inside() {
        let laptop = display(0.0, 0.0, 1512.0, 982.0);
        let inside = rect(10.0, 10.0, 300.0, 200.0);
        assert_eq!(fit(inside, &laptop), (inside, (0.0, 0.0)));
    }

    #[test]
    fn fit_on_an_offset_display_and_a_frame_too_big() {
        let left_of_primary = display(-1920.0, 300.0, 1920.0, 1080.0);
        let (moved, shift) = fit(rect(-2000.0, 250.0, 300.0, 200.0), &left_of_primary);
        assert_eq!(moved.origin, NSPoint::new(-1920.0, 300.0));
        assert_eq!(shift, (-80.0, -50.0));
        let huge = rect(-1950.0, 300.0, 2500.0, 100.0);
        assert_eq!(fit(huge, &left_of_primary).0.origin.x, -1920.0);
    }
}
