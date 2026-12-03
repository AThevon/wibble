//! Where everything goes in the case, top-left origin, y down
//! (docs/design.md): the top band on the sky, the sheet across the case
//! with the nav column on its left (with the settings) and the page
//! beside it, the ground with its decor. Pure geometry, so it is tested.

use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::ui::design::space;

/// From the case's top to the top band's pebbles.
pub const TOP: f64 = 14.0;
/// The top band's row: its pebbles' hit height.
pub const BAND: f64 = space::MIN_HIT;
/// Between the top band and the nav and sheet.
pub const BODY_GAP: f64 = 22.0;
/// The hairline between the nav column and the page, on the sheet.
pub const HAIRLINE: f64 = 1.0;
/// Between the sheet and the ground's edge, just clear of its hill.
pub const GROUND_GAP: f64 = 14.0;
/// How far the ground's rounded edge rises above its straight top: the
/// habitat's ground line (`habitat::Ground::hill`).
pub fn hill() -> f64 {
    crate::ui::design::habitat::current().forms.ground.hill
}
/// The ground's height under its straight top: a thin bank for the decor
/// to stand on, the room left to the sheet (`habitat::Ground::height`).
pub fn ground_height() -> f64 {
    crate::ui::design::habitat::current().forms.ground.height
}
/// The sky's bands: where the second and third start.
pub const BAND_TOPS: [f64; 2] = [44.0, 78.0];
/// The case's smallest size.
pub const MIN_SIZE: NSSize = NSSize::new(560.0, 420.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub size: NSSize,
    /// The top band's row, across the case inside its padding.
    pub band: NSRect,
    pub sheet: NSRect,
    /// The nav column, in the sheet's coordinates; zero wide when the nav
    /// is hidden.
    pub nav: NSRect,
    /// The page beside it, in the sheet's coordinates: the whole sheet
    /// without the nav.
    pub page: NSRect,
    /// The ground, from its straight top edge to the case's bottom; its
    /// hill rises [`hill`] above.
    pub ground: NSRect,
}

/// The case `size` big, the nav column on the sheet's left when `nav`
/// (the page takes the whole sheet otherwise).
pub fn layout(size: NSSize, nav: bool) -> Layout {
    let (w, h) = (size.width, size.height);
    let pad = space::WINDOW_PADDING;
    let band = rect(pad, TOP, w - 2.0 * pad, BAND);
    let body_top = TOP + BAND + BODY_GAP;
    let ground_top = (h - ground_height()).max(body_top + 2.0 * GROUND_GAP);
    let ground = rect(0.0, ground_top, w, h - ground_top);
    let body_height = (ground_top - GROUND_GAP - body_top).max(0.0);
    let sheet = rect(pad, body_top, (w - 2.0 * pad).max(0.0), body_height);
    let column = if nav {
        nav_width(sheet.size.width)
    } else {
        0.0
    };
    let nav = rect(0.0, 0.0, column, body_height);
    let page_left = if column > 0.0 { column + HAIRLINE } else { 0.0 };
    let page = rect(
        page_left,
        0.0,
        (sheet.size.width - page_left).max(0.0),
        body_height,
    );
    Layout {
        size,
        band,
        sheet,
        nav,
        page,
        ground,
    }
}

/// The narrowest the nav gets on a narrow sheet: a group's icon and its
/// name whole ("Confidentialité", strong, with the habitat's mark).
pub const NAV_NARROWEST: f64 = 180.0;
/// The room the page keeps before the nav narrows.
const PAGE_ROOM: f64 = 420.0;

/// The nav's width on a sheet `sheet` wide: its own while the page keeps
/// [`PAGE_ROOM`] beside it; on a narrower sheet, what is left, down to
/// [`NAV_NARROWEST`], so the page keeps its room on a small screen; never
/// more than a third.
pub fn nav_width(sheet: f64) -> f64 {
    let room = (sheet - HAIRLINE).max(0.0);
    super::nav::WIDTH
        .min((room - PAGE_ROOM).floor().max(NAV_NARROWEST))
        .min((room / 3.0).floor())
}

pub fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect {
        origin: NSPoint::new(x, y),
        size: NSSize::new(w, h),
    }
}

/// `frame` (y down in a box `height` high) in y-up coordinates.
pub fn flip(frame: NSRect, height: f64) -> NSRect {
    rect(
        frame.origin.x,
        height - frame.origin.y - frame.size.height,
        frame.size.width,
        frame.size.height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bottom(r: NSRect) -> f64 {
        r.origin.y + r.size.height
    }

    fn right(r: NSRect) -> f64 {
        r.origin.x + r.size.width
    }

    #[test]
    fn the_case_stacks_band_body_and_ground_inside_its_padding() {
        let l = layout(NSSize::new(860.0, 640.0), true);
        assert_eq!(l.band.origin, NSPoint::new(18.0, 14.0));
        // The body 22 below the band, the sheet across the case, the nav
        // on its left, the page after the hairline.
        assert_eq!(l.sheet.origin, NSPoint::new(18.0, 64.0));
        assert_eq!(right(l.sheet), 860.0 - 18.0);
        assert_eq!(l.nav.origin, NSPoint::new(0.0, 0.0));
        assert_eq!(l.nav.size.width, crate::ui::terrarium::nav::WIDTH);
        assert_eq!(l.page.origin.x, l.nav.size.width + HAIRLINE);
        assert_eq!(right(l.page), l.sheet.size.width);
        assert_eq!(l.nav.size.height, l.sheet.size.height);
        // The ground ends the case at its decor's height.
        assert_eq!(bottom(l.ground), 640.0);
        assert_eq!(l.ground.size.height, ground_height());
        // The sheet stops 14 above the ground's straight edge, clear of
        // its hill.
        assert_eq!(l.ground.origin.y - bottom(l.sheet), GROUND_GAP);
        assert!(l.ground.origin.y - hill() > bottom(l.sheet));
    }

    #[test]
    fn without_the_nav_the_page_takes_the_whole_sheet() {
        let with = layout(NSSize::new(860.0, 540.0), true);
        let without = layout(NSSize::new(860.0, 540.0), false);
        assert_eq!(without.nav.size.width, 0.0);
        assert_eq!(without.page.origin.x, 0.0);
        assert_eq!(without.page.size.width, without.sheet.size.width);
        // The sheet and the ground stay as they are.
        assert_eq!(without.sheet, with.sheet);
        assert_eq!(without.ground, with.ground);
        // A narrow case keeps two thirds of its sheet for the page.
        let narrow = layout(MIN_SIZE, true);
        assert!(narrow.page.size.width >= 2.0 * narrow.nav.size.width - 1.0);
    }

    #[test]
    fn a_narrow_sheet_gives_the_nav_less_never_under_its_narrowest() {
        assert_eq!(nav_width(1000.0), crate::ui::terrarium::nav::WIDTH);
        assert_eq!(nav_width(824.0), crate::ui::terrarium::nav::WIDTH);
        // The small screen's case: the page keeps its room.
        assert_eq!(nav_width(604.0), 183.0);
        assert_eq!(nav_width(580.0), NAV_NARROWEST);
        // The smallest case: a third at most.
        assert_eq!(nav_width(524.0), 174.0);
    }

    #[test]
    fn nothing_turns_negative_in_the_smallest_case() {
        for nav in [true, false] {
            let l = layout(MIN_SIZE, nav);
            for r in [l.band, l.nav, l.page, l.sheet, l.ground] {
                assert!(r.size.width >= 0.0 && r.size.height >= 0.0, "{r:?}");
            }
            assert!(l.sheet.size.height > 0.0);
        }
    }

    #[test]
    fn flipping_keeps_the_size() {
        let r = flip(rect(10.0, 20.0, 30.0, 40.0), 100.0);
        assert_eq!(r, rect(10.0, 40.0, 30.0, 40.0));
    }
}
