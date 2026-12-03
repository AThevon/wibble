//! What the user does to a creature window, told apart from raw mouse
//! events: a tap, a lift and a carry, a rub, the suds wiped or tapped.
//!
//! Pure: points in, touches out. The window feeds it screen points (y up)
//! and its own hit test; nothing here knows AppKit.

/// What the user does to a creature window, in screen points (y up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    /// Pressed and released on the body without moving past `LIFT_SLOP`.
    Tap,
    /// The press moved past `LIFT_SLOP`: the creature is picked up.
    Lift,
    /// Carried: where the window's origin should be so the point grabbed
    /// stays under the pointer (press origin + pointer moved since the press).
    /// The same coordinates as `Creature::position` and `carry_origin`.
    CarryTo {
        x: f64,
        y: f64,
    },
    Drop,
    /// The pointer moved over the body this far (points), no button down.
    Rub(f64),
    /// Dragged over the suds pile this far (points).
    Wipe(f64),
    /// Clicked the suds pile.
    TapSuds,
    /// Pressed and released on what the creature holds, without moving.
    TapHeld,
    /// A press on what the creature holds moved past `LIFT_SLOP`: it is
    /// pulled out of its arms (a drag of files begins), the creature
    /// stays where it is. The press ends there: the drag has the mouse.
    Pull,
}

/// Points the press may wander before it lifts the creature.
pub const LIFT_SLOP: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Body,
    Suds,
}

/// A button held down on the creature.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Contact {
    /// Where the press began, and the window's origin then.
    start: (f64, f64),
    origin: (f64, f64),
    /// The latest point the press was seen at.
    last: (f64, f64),
    /// Moved past the slop: a lift on the body, a wipe on the suds.
    moved: bool,
    /// It began on what the creature holds (or anywhere on it with
    /// Command): moving pulls that out.
    held: bool,
    /// It began right on what it holds: unmoved, it is a click on that.
    on_lot: bool,
}

#[derive(Default)]
pub struct TouchTracker {
    contact: Option<Contact>,
    /// The last point seen over the body with no button down.
    hover: Option<(f64, f64)>,
}

fn gap(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl TouchTracker {
    /// A press at `at` while the window's origin is `origin`; `on_target`
    /// from the footprint hit test. Returns whether it was taken.
    pub fn press(&mut self, at: (f64, f64), origin: (f64, f64), on_target: bool) -> bool {
        if !on_target {
            return false;
        }
        self.contact = Some(Contact {
            start: at,
            origin,
            last: at,
            moved: false,
            held: false,
            on_lot: false,
        });
        self.hover = None;
        true
    }

    /// A press at `at` on what the creature holds (`on_lot`), or anywhere
    /// on it with Command down: moving it pulls that out instead of
    /// lifting the creature. Unmoved, it is a click on what it holds only
    /// when it began there; elsewhere it is the creature's own tap.
    pub fn press_held(&mut self, at: (f64, f64), origin: (f64, f64), on_lot: bool) {
        self.press(at, origin, true);
        if let Some(contact) = self.contact.as_mut() {
            contact.held = true;
            contact.on_lot = on_lot;
        }
    }

    /// Forgets the press under way: a drag session took the mouse, and no
    /// release will come.
    pub fn cancel(&mut self) {
        self.contact = None;
    }

    /// `[Lift, CarryTo]` once past the slop, then `[CarryTo]`; Suds: `[Wipe(d)]`.
    /// A press on what it holds: `[Pull]` once past the slop, and the
    /// press is over.
    pub fn drag(&mut self, at: (f64, f64), surface: Surface) -> Vec<Touch> {
        let Some(contact) = self.contact.as_mut() else {
            return Vec::new();
        };
        let step = gap(contact.last, at);
        contact.last = at;
        let first_move = !contact.moved && gap(contact.start, at) > LIFT_SLOP;
        if first_move {
            contact.moved = true;
        }
        match surface {
            Surface::Suds if step > 0.0 => vec![Touch::Wipe(step)],
            Surface::Suds => Vec::new(),
            Surface::Body if !contact.moved => Vec::new(),
            Surface::Body if contact.held => {
                self.contact = None;
                vec![Touch::Pull]
            }
            Surface::Body => {
                let (x, y) = carried(contact, at);
                let carry = Touch::CarryTo { x, y };
                if first_move {
                    vec![Touch::Lift, carry]
                } else {
                    vec![carry]
                }
            }
        }
    }

    /// Tap, Drop or TapSuds.
    pub fn release(&mut self, at: (f64, f64), surface: Surface) -> Option<Touch> {
        let contact = self.contact.take()?;
        let moved = contact.moved || gap(contact.start, at) > LIFT_SLOP;
        if contact.held && surface == Surface::Body {
            return Some(if contact.on_lot {
                Touch::TapHeld
            } else {
                Touch::Tap
            });
        }
        match (surface, contact.moved, moved) {
            // Lifted: it falls from wherever it was carried to.
            (Surface::Body, true, _) => Some(Touch::Drop),
            // A flick between two drags never lifted it: still a tap.
            (Surface::Body, false, _) => Some(Touch::Tap),
            (Surface::Suds, _, false) => Some(Touch::TapSuds),
            (Surface::Suds, _, true) => None,
        }
    }

    /// `Rub(d)` while on target, nothing while a press is under way.
    pub fn hover(&mut self, at: (f64, f64), on_target: bool) -> Option<Touch> {
        if self.contact.is_some() || !on_target {
            self.hover = None;
            return None;
        }
        let before = self.hover.replace(at)?;
        let d = gap(before, at);
        (d > 0.0).then_some(Touch::Rub(d))
    }

    /// While lifted: the window origin that keeps the grabbed point under
    /// the pointer at `at`.
    pub fn carry_origin(&self, at: (f64, f64)) -> Option<(f64, f64)> {
        let contact = self.contact.as_ref().filter(|c| c.moved)?;
        Some(carried(contact, at))
    }

    pub fn pressing(&self) -> bool {
        self.contact.is_some()
    }

    pub fn lifted(&self) -> bool {
        self.contact.is_some_and(|c| c.moved)
    }
}

/// The window origin for the pointer at `at` during `contact`.
fn carried(contact: &Contact, at: (f64, f64)) -> (f64, f64) {
    (
        contact.origin.0 + (at.0 - contact.start.0),
        contact.origin.1 + (at.1 - contact.start.1),
    )
}

#[cfg(test)]
mod tests {
    use super::{LIFT_SLOP, Surface, Touch, TouchTracker};

    const ORIGIN: (f64, f64) = (500.0, 40.0);

    fn pressed_at(at: (f64, f64)) -> TouchTracker {
        let mut tracker = TouchTracker::default();
        assert!(tracker.press(at, ORIGIN, true));
        tracker
    }

    #[test]
    fn a_press_off_the_creature_is_not_taken() {
        let mut tracker = TouchTracker::default();
        assert!(!tracker.press((10.0, 10.0), ORIGIN, false));
        assert!(!tracker.pressing());
        assert!(tracker.drag((40.0, 10.0), Surface::Body).is_empty());
        assert_eq!(tracker.release((40.0, 10.0), Surface::Body), None);
    }

    #[test]
    fn a_wobble_inside_the_slop_is_still_a_tap() {
        let mut tracker = pressed_at((600.0, 100.0));
        assert!(
            tracker
                .drag((600.0 + LIFT_SLOP, 100.0), Surface::Body)
                .is_empty()
        );
        assert!(tracker.drag((603.0, 102.0), Surface::Body).is_empty());
        assert!(!tracker.lifted());
        assert_eq!(
            tracker.release((602.0, 101.0), Surface::Body),
            Some(Touch::Tap)
        );
        assert!(!tracker.pressing());
    }

    #[test]
    fn past_the_slop_it_lifts_once_then_carries() {
        let mut tracker = pressed_at((600.0, 100.0));
        let first = tracker.drag((605.0, 100.0), Surface::Body);
        assert_eq!(
            first,
            vec![Touch::Lift, Touch::CarryTo { x: 505.0, y: 40.0 }]
        );
        assert!(tracker.lifted());
        let next = tracker.drag((650.0, 180.0), Surface::Body);
        assert_eq!(next, vec![Touch::CarryTo { x: 550.0, y: 120.0 }]);
        assert_eq!(tracker.carry_origin((640.0, 90.0)), Some((540.0, 30.0)));
        assert_eq!(
            tracker.release((650.0, 180.0), Surface::Body),
            Some(Touch::Drop)
        );
        assert!(!tracker.lifted());
        assert_eq!(tracker.carry_origin((640.0, 90.0)), None);
    }

    #[test]
    fn carrying_back_to_the_start_keeps_it_lifted() {
        let mut tracker = pressed_at((600.0, 100.0));
        tracker.drag((620.0, 100.0), Surface::Body);
        let back = tracker.drag((600.0, 100.0), Surface::Body);
        assert_eq!(
            back,
            vec![Touch::CarryTo {
                x: ORIGIN.0,
                y: ORIGIN.1
            }]
        );
        assert_eq!(
            tracker.release((600.0, 100.0), Surface::Body),
            Some(Touch::Drop)
        );
    }

    #[test]
    fn rubbing_counts_only_over_the_body_with_no_button_down() {
        let mut tracker = TouchTracker::default();
        // The first point over it gives no distance yet.
        assert_eq!(tracker.hover((0.0, 0.0), true), None);
        assert_eq!(tracker.hover((3.0, 4.0), true), Some(Touch::Rub(5.0)));
        // Off the body: the next point over it starts afresh.
        assert_eq!(tracker.hover((50.0, 50.0), false), None);
        assert_eq!(tracker.hover((6.0, 8.0), true), None);
        assert_eq!(tracker.hover((6.0, 8.0), true), None);
        assert_eq!(tracker.hover((6.0, 10.0), true), Some(Touch::Rub(2.0)));
        // While pressing, moves are drags, not rubs.
        assert!(tracker.press((6.0, 10.0), ORIGIN, true));
        assert_eq!(tracker.hover((6.0, 20.0), true), None);
    }

    #[test]
    fn wiping_the_suds_adds_up_every_stroke() {
        let mut tracker = pressed_at((0.0, 0.0));
        let mut wiped = 0.0;
        for at in [(3.0, 4.0), (3.0, 10.0), (0.0, 10.0), (0.0, 10.0)] {
            for touch in tracker.drag(at, Surface::Suds) {
                match touch {
                    Touch::Wipe(d) => wiped += d,
                    other => panic!("a wipe, not {other:?}"),
                }
            }
        }
        assert_eq!(wiped, 14.0);
        // A wipe that ends is not a tap on the pile.
        assert_eq!(tracker.release((0.0, 10.0), Surface::Suds), None);
    }

    #[test]
    fn a_still_click_on_the_suds_taps_them() {
        let mut tracker = pressed_at((10.0, 10.0));
        assert_eq!(
            tracker.drag((11.0, 10.0), Surface::Suds),
            vec![Touch::Wipe(1.0)]
        );
        assert_eq!(
            tracker.release((11.0, 10.0), Surface::Suds),
            Some(Touch::TapSuds)
        );
    }

    #[test]
    fn a_press_on_what_it_holds_pulls_it_out_and_never_lifts() {
        let mut tracker = TouchTracker::default();
        tracker.press_held((600.0, 100.0), ORIGIN, true);
        assert!(tracker.pressing());
        assert!(tracker.drag((602.0, 101.0), Surface::Body).is_empty());
        assert_eq!(
            tracker.drag((606.0, 100.0), Surface::Body),
            vec![Touch::Pull]
        );
        // The drag session has the mouse now: the press is over, so the
        // window lets the mouse go, and nothing more is told.
        assert!(!tracker.pressing() && !tracker.lifted());
        assert!(tracker.drag((640.0, 100.0), Surface::Body).is_empty());
        assert_eq!(tracker.release((640.0, 100.0), Surface::Body), None);
    }

    #[test]
    fn a_click_with_command_off_what_it_holds_is_a_plain_tap() {
        // Command and a press anywhere on it pulls the files out once it
        // moves; unmoved, it is the tap it would have been.
        let mut tracker = TouchTracker::default();
        tracker.press_held((600.0, 100.0), ORIGIN, false);
        assert_eq!(
            tracker.release((601.0, 100.0), Surface::Body),
            Some(Touch::Tap)
        );
        tracker.press_held((600.0, 100.0), ORIGIN, false);
        assert_eq!(
            tracker.drag((610.0, 100.0), Surface::Body),
            vec![Touch::Pull]
        );
    }

    #[test]
    fn a_click_on_what_it_holds_is_told_apart_from_a_tap() {
        let mut tracker = TouchTracker::default();
        tracker.press_held((600.0, 100.0), ORIGIN, true);
        assert_eq!(
            tracker.release((601.0, 100.0), Surface::Body),
            Some(Touch::TapHeld)
        );
        // Elsewhere on the body, a press still lifts.
        let mut tracker = pressed_at((600.0, 100.0));
        assert_eq!(tracker.drag((606.0, 100.0), Surface::Body)[0], Touch::Lift);
    }

    #[test]
    fn a_cancelled_press_is_gone() {
        let mut tracker = pressed_at((600.0, 100.0));
        tracker.cancel();
        assert!(!tracker.pressing());
        assert_eq!(tracker.release((600.0, 100.0), Surface::Body), None);
    }
}
