//! The last step's stage: on "How to care for me" the real wibble stands
//! where the drawing was, on the welcome's window, so that what the tips
//! say can be tried on it (a click opens its pocket over it, a right
//! click its menu, it can be carried off).
//!
//! It comes once it waits out of sight (a peek under way ducks first):
//! the drawing fades out and the wibble fades in on its feet with its
//! kind's flourish ([`Stage::On`]), its windows one level over the
//! welcome's. Meanwhile it stands on the drawing's floor, between its
//! sides, and moves with the window. Leaving the step (Back, the window
//! put aside, another app in front, the welcome over), it fades out
//! there ([`Stage::Going`]) and the drawing comes back; out of sight, the
//! welcome goes on as before (peeks, or its way in on the desktop once
//! the welcome is over). Carried off, it is on the desktop for good
//! ([`Stage::Out`]): it lands where it is let go, and burrows away as
//! ever if the user goes back a step.
//!
//! No drawing (a small screen): no stage, the step is as it was.

use crate::behavior::{Openings, World, arrival_of, peek_reach};
use crate::creature::footprint::Footprint;
use crate::ui::design::motion;
use crate::ui::detail::flow::Place;
use crate::ui::welcome::StageSpot;

use super::plan::Step;
use crate::app::core::Core;

/// Where the real wibble is on the last step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Stage {
    /// Out of sight, as on every other step.
    #[default]
    Off,
    /// On the drawing at this spot (coming in or standing there).
    On(StageSpot),
    /// Fading out on the drawing at this spot.
    Going(StageSpot),
    /// Carried off the drawing: on the desktop.
    Out,
}

/// What the core does for a change of [`Stage`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cue {
    Nothing,
    /// A peek under way ducks first: the stage waits for it.
    Duck,
    /// It comes on the drawing.
    Enter,
    /// The window moved: it moves along by this much.
    Follow(f64),
    /// It fades out on the drawing, the drawing comes back.
    Leave,
    /// Out of sight again: its windows back at their level.
    Settle,
    /// Carried off: the drawing's floor is no longer its.
    Release,
    /// On the desktop and the step left: it burrows out of sight.
    Burrow,
}

/// What it is now and what it sees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Seen {
    /// The step shown is the last one.
    pub tips: bool,
    /// Where the drawing is, while it shows and its window is over
    /// everything (not under another app).
    pub spot: Option<StageSpot>,
    /// All out of sight backstage.
    pub away: bool,
    /// A peek under way.
    pub peeking: bool,
    /// In the user's hand.
    pub carried: bool,
}

impl Stage {
    /// The next stage, and what to do for it.
    pub fn next(self, seen: Seen) -> (Stage, Cue) {
        match (self, seen.spot) {
            (Stage::Off, Some(spot)) if seen.tips && seen.away => (Stage::On(spot), Cue::Enter),
            (Stage::Off, Some(_)) if seen.tips && seen.peeking => (Stage::Off, Cue::Duck),
            (Stage::Off, _) => (Stage::Off, Cue::Nothing),
            (Stage::On(_), _) if seen.carried => (Stage::Out, Cue::Release),
            (Stage::On(was), Some(spot)) if seen.tips => {
                (Stage::On(spot), Cue::Follow(spot.feet.x - was.feet.x))
            }
            (Stage::On(was), _) => (Stage::Going(was), Cue::Leave),
            (Stage::Going(_), _) if seen.away => (Stage::Off, Cue::Settle),
            (going @ Stage::Going(_), _) => (going, Cue::Nothing),
            (Stage::Out, _) if !seen.tips => (Stage::Off, Cue::Burrow),
            (Stage::Out, _) => (Stage::Out, Cue::Nothing),
        }
    }

    /// The drawing it stands on, if it is there.
    pub fn spot(self) -> Option<StageSpot> {
        match self {
            Stage::On(spot) | Stage::Going(spot) => Some(spot),
            Stage::Off | Stage::Out => None,
        }
    }

    /// Its windows over the welcome's: on the drawing, or out on the
    /// desktop while the welcome shows.
    pub fn raised(self) -> bool {
        self != Stage::Off
    }
}

/// Its window origin's x with its body's middle on the drawing's feet.
pub(crate) fn spot_x(spot: &StageSpot, fp: &Footprint) -> f64 {
    spot.feet.x - fp.body.center_x()
}

/// The floor (screen y) and the room on the drawing: its sides walls,
/// the drawing's top its ceiling. A body wider than the drawing keeps
/// its middle on the feet.
pub(crate) fn room_on(spot: &StageSpot, fp: &Footprint) -> (f64, World) {
    let area = spot.area;
    let floor = spot.feet.y;
    let height = (area.origin.y + area.size.height - floor).max(0.0);
    let mut world = World::for_area(area.origin.x, area.origin.x + area.size.width, height, fp);
    if world.left > world.right {
        let x = spot_x(spot, fp);
        world.left = x;
        world.right = x;
    }
    (floor, world)
}

/// The room it comes into: every side open, so it comes from nowhere, a
/// fade on its feet and its flourish (`Creature::enter`).
pub(crate) fn entry_world(spot: &StageSpot, fp: &Footprint) -> World {
    let (_, world) = room_on(spot, fp);
    world.with_openings(Openings {
        left: true,
        right: true,
        top: true,
        bottom: true,
    })
}

impl Core {
    /// Every tick of the welcome: the real wibble on the last step's
    /// drawing, or out of sight again (`Stage::next`).
    pub(crate) fn tend_stage(&mut self) {
        let shown = self.detail.is_visible() && self.detail.place() == Place::Welcome;
        let Some(welcome) = self.welcome.as_ref() else {
            return;
        };
        let tips = shown && welcome.plan.step() == Step::Tips;
        let spot = (tips && !self.detail.is_lowered())
            .then(|| self.detail.welcome().stage_on_screen())
            .flatten();
        let seen = Seen {
            tips,
            spot,
            away: self.creature.is_away_backstage(),
            peeking: self.creature.is_peeking(),
            carried: self.creature.is_carried(),
        };
        let (stage, cue) = welcome.stage.next(seen);
        if let Some(welcome) = self.welcome.as_mut() {
            welcome.stage = stage;
        }
        match cue {
            Cue::Nothing => {}
            Cue::Duck => self.creature.duck(),
            Cue::Enter => {
                if let Stage::On(spot) = stage {
                    self.enter_stage(&spot);
                }
            }
            Cue::Follow(dx) => {
                if dx != 0.0 {
                    self.creature.shift_along(dx);
                }
            }
            Cue::Leave => self.leave_stage(),
            Cue::Settle => {}
            // Its floor is the desktop's from the next tick (`room`): it
            // lands where it is let go.
            Cue::Release => {}
            Cue::Burrow => self.go_backstage(true),
        }
        // Over the welcome's window while it is out; the drawing hidden
        // while it stands there or was carried off.
        self.raise_windows(stage.raised());
        self.detail
            .welcome()
            .set_live(matches!(stage, Stage::On(_) | Stage::Out));
    }

    /// Out of sight, it comes on the drawing at `spot`: the drawing fades
    /// out, it fades in on its feet with its kind's flourish.
    fn enter_stage(&mut self, spot: &StageSpot) {
        // A kind chosen and not in yet: in now, the one that comes is it.
        self.kind_backstage(true);
        let fp = *self.creature.footprint();
        let (floor, _) = room_on(spot, &fp);
        if floor != self.floor {
            self.creature.shift_ground(floor - self.floor);
            self.floor = floor;
        }
        self.raise_windows(true);
        self.detail.welcome().set_live(true);
        let world = entry_world(spot, &fp);
        self.creature.enter(
            spot_x(spot, &fp),
            arrival_of(self.kind.id),
            &world,
            motion::reduced(),
        );
    }

    /// It fades out where it stands on the drawing, and the drawing
    /// comes back: out of sight, waiting where it will arrive.
    pub(super) fn leave_stage(&mut self) {
        self.pocket.hide();
        self.detail.welcome().set_live(false);
        let home = self
            .backstage_area()
            .map_or(self.creature.position().x, |(spot, _, _)| spot);
        let reach = peek_reach(self.kind.id);
        self.creature.go_backstage(home, reach, true, true);
    }

    /// Its windows one level over the welcome's, or back at theirs.
    pub(super) fn raise_windows(&self, raised: bool) {
        for window in self.windows.all() {
            window.set_raised(raised);
        }
    }

    /// The floor and the room of the last step's drawing while it stands
    /// on it (or fades out there, the welcome over): `None` elsewhere.
    pub(crate) fn stage_room(&self) -> Option<(f64, World)> {
        let spot = self
            .welcome
            .as_ref()
            .and_then(|w| w.stage.spot())
            .or_else(|| self.arriving.as_ref().and_then(|a| a.from_stage))?;
        Some(room_on(&spot, self.creature.footprint()))
    }

    /// The real wibble is out during the last step (on the drawing, in,
    /// or carried off onto the desktop): a click on it opens its pocket
    /// as on any day, the welcome staying.
    pub(crate) fn out_in_welcome(&self) -> bool {
        let out = self
            .welcome
            .as_ref()
            .is_some_and(|w| matches!(w.stage, Stage::On(_) | Stage::Out));
        out && !self.creature.is_backstage() && !self.creature.is_arriving()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    fn spot(x: f64, y: f64) -> StageSpot {
        StageSpot {
            feet: NSPoint::new(x + 150.0, y + 40.0),
            area: NSRect::new(NSPoint::new(x, y), NSSize::new(300.0, 360.0)),
        }
    }

    fn seen(tips: bool, spot: Option<StageSpot>) -> Seen {
        Seen {
            tips,
            spot,
            ..Seen::default()
        }
    }

    #[test]
    fn it_comes_on_the_last_step_once_out_of_sight() {
        let here = spot(100.0, 200.0);
        // Peeking: it ducks first, the stage waits.
        let peeking = Seen {
            peeking: true,
            ..seen(true, Some(here))
        };
        assert_eq!(Stage::Off.next(peeking), (Stage::Off, Cue::Duck));
        // Burrowing away (neither away nor peeking): it waits.
        assert_eq!(
            Stage::Off.next(seen(true, Some(here))),
            (Stage::Off, Cue::Nothing)
        );
        let away = Seen {
            away: true,
            ..seen(true, Some(here))
        };
        assert_eq!(Stage::Off.next(away), (Stage::On(here), Cue::Enter));
        // Another step, or no drawing (a small screen): it stays away,
        // peeking as before.
        let other = Seen {
            away: true,
            ..seen(false, Some(here))
        };
        assert_eq!(Stage::Off.next(other), (Stage::Off, Cue::Nothing));
        let small = Seen {
            away: true,
            ..seen(true, None)
        };
        assert_eq!(Stage::Off.next(small), (Stage::Off, Cue::Nothing));
    }

    #[test]
    fn it_moves_with_the_window_and_leaves_with_the_step() {
        let here = spot(100.0, 200.0);
        let there = spot(160.0, 180.0);
        let on = Stage::On(here);
        assert_eq!(
            on.next(seen(true, Some(there))),
            (Stage::On(there), Cue::Follow(60.0))
        );
        // Back a step, or the window under another app: it fades out on
        // the drawing it stood on.
        assert_eq!(
            on.next(seen(false, Some(there))),
            (Stage::Going(here), Cue::Leave)
        );
        assert_eq!(on.next(seen(true, None)), (Stage::Going(here), Cue::Leave));
        // Out of sight: the welcome goes on as before.
        let going = Stage::Going(here);
        assert_eq!(going.next(seen(false, None)), (going, Cue::Nothing));
        let away = Seen {
            away: true,
            ..seen(false, None)
        };
        assert_eq!(going.next(away), (Stage::Off, Cue::Settle));
        // Back on the step while it fades: it comes again once away.
        let back = Seen {
            away: true,
            ..seen(true, Some(there))
        };
        assert_eq!(Stage::Off.next(back), (Stage::On(there), Cue::Enter));
    }

    #[test]
    fn carried_off_it_is_on_the_desktop_until_the_step_is_left() {
        let here = spot(100.0, 200.0);
        let carried = Seen {
            carried: true,
            ..seen(true, Some(here))
        };
        assert_eq!(Stage::On(here).next(carried), (Stage::Out, Cue::Release));
        assert_eq!(
            Stage::Out.next(seen(true, Some(here))),
            (Stage::Out, Cue::Nothing)
        );
        // Under another app it stays where it was let go.
        assert_eq!(
            Stage::Out.next(seen(true, None)),
            (Stage::Out, Cue::Nothing)
        );
        assert_eq!(
            Stage::Out.next(seen(false, None)),
            (Stage::Off, Cue::Burrow)
        );
        assert!(Stage::Out.raised() && Stage::On(here).raised());
        assert!(!Stage::Off.raised());
        assert_eq!(Stage::Out.spot(), None);
        assert_eq!(Stage::Going(here).spot(), Some(here));
    }

    #[test]
    fn it_stands_on_the_drawings_feet_between_its_sides() {
        let fp = Footprint::jelly(1.0);
        let here = spot(100.0, 200.0);
        let (floor, world) = room_on(&here, &fp);
        assert_eq!(floor, here.feet.y);
        let x = spot_x(&here, &fp);
        assert!((x + fp.body.center_x() - here.feet.x).abs() < 1e-9);
        assert!(world.left <= x && x <= world.right, "{world:?} {x}");
        assert_eq!(world.open, Openings::default(), "walls on the drawing");
        assert!(world.top > 0.0);
        // Coming in: from nowhere, every side open.
        let entry = entry_world(&here, &fp);
        assert!(entry.open.left && entry.open.right && entry.open.bottom);
        assert_eq!((entry.left, entry.right), (world.left, world.right));
        // A drawing narrower than the body: it keeps its middle there.
        let narrow = StageSpot {
            feet: NSPoint::new(120.0, 240.0),
            area: NSRect::new(NSPoint::new(110.0, 200.0), NSSize::new(20.0, 100.0)),
        };
        let (_, world) = room_on(&narrow, &fp);
        assert_eq!(world.left, world.right);
        assert!((world.left + fp.body.center_x() - 120.0).abs() < 1e-9);
    }
}
