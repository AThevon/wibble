//! When and where the wibble peeks while the welcome runs (docs/creature.md,
//! "Backstage and arrival"). Pure.
//!
//! At most one peek a step, a few seconds after the step shows, none on
//! the first step (the egg is still hatching there); never in the few
//! seconds after a key is typed, never while macOS asks its question; an
//! edge other than the last one's, never one that leads on to another
//! display (`World::open`: it would show cut at the seam); only where what
//! it shows keeps clear of the welcome's window, and none on the step when
//! nowhere does. A colour chosen brings the step's peek on soon, to show
//! it off.

use crate::behavior::{Dice, World, peek_box};
use crate::creature::footprint::{Footprint, Rect};
use crate::creature::scene::HideEdge;

/// Seconds after a step shows before its peek, drawn between these.
pub(crate) const AFTER_STEP: (f64, f64) = (2.5, 6.0);
/// Seconds after a key is typed before a peek may come.
pub(crate) const AFTER_TYPING: f64 = 2.5;
/// Seconds after a colour is chosen before the step's peek.
pub(crate) const AFTER_COLOUR: f64 = 0.5;
/// What a peek keeps clear of the welcome's window, points.
pub(crate) const CLEAR: f64 = 16.0;
/// The step it never peeks on.
const HELLO: &str = "hello";
/// How many places along an edge are tried.
const TRIES: usize = 10;

/// The edges, and how often each is picked among those that fit.
const EDGES: [(HideEdge, f64); 4] = [
    (HideEdge::Bottom, 1.0),
    (HideEdge::Left, 1.0),
    (HideEdge::Right, 1.0),
    (HideEdge::Top, 0.7),
];

pub(crate) struct Peeks {
    /// The step on screen, by id.
    step: Option<&'static str>,
    /// Its peek came (or could not).
    done: bool,
    /// When its peek is due, seconds.
    due: Option<f64>,
    last_edge: Option<HideEdge>,
    typed_at: Option<f64>,
    dice: Dice,
}

impl Peeks {
    pub fn new(seed: u64) -> Peeks {
        Peeks {
            step: None,
            done: false,
            due: None,
            last_edge: None,
            typed_at: None,
            dice: Dice::new(seed),
        }
    }

    /// The step `step` shows at `now` (nothing when it already did).
    pub fn on_step(&mut self, step: &'static str, now: f64) {
        if self.step == Some(step) {
            return;
        }
        self.step = Some(step);
        self.done = false;
        self.due = (step != HELLO).then(|| now + self.dice.between(AFTER_STEP.0, AFTER_STEP.1));
    }

    /// A key was typed at `now`.
    pub fn typed(&mut self, now: f64) {
        self.typed_at = Some(now);
    }

    /// A colour was chosen at `now`: the step's peek, if still to come,
    /// comes soon to show it.
    pub fn nudge(&mut self, now: f64) {
        if self.done || self.step.is_none_or(|step| step == HELLO) {
            return;
        }
        let soon = now + AFTER_COLOUR;
        self.due = Some(self.due.map_or(soon, |due| due.min(soon)));
    }

    /// The peek to make now, if one is due: its edge and where along it
    /// (`behavior::peek_at`), in `world`, for a body of `footprint`, the
    /// welcome's window at `window` (x on screen, y over the floor);
    /// `asking`: macOS is asking its question.
    pub fn next(
        &mut self,
        now: f64,
        world: &World,
        window: Rect,
        footprint: &Footprint,
        asking: bool,
    ) -> Option<(HideEdge, f64)> {
        let due = self.due?;
        if self.done || now < due || asking {
            return None;
        }
        if let Some(typed) = self.typed_at
            && now - typed < AFTER_TYPING
        {
            self.due = Some(typed + AFTER_TYPING);
            return None;
        }
        let clear = Rect::new(
            window.x - CLEAR,
            window.y - CLEAR,
            window.width + 2.0 * CLEAR,
            window.height + 2.0 * CLEAR,
        );
        let mut options = Vec::new();
        for (edge, weight) in EDGES {
            if Some(edge) == self.last_edge || leads_on(edge, world) {
                continue;
            }
            for _ in 0..TRIES {
                let along = self.along(edge, world);
                if !overlaps(&peek_box(edge, along, world, footprint), &clear) {
                    options.push(((edge, along), weight));
                    break;
                }
            }
        }
        self.done = true;
        self.due = None;
        let picked = self.dice.pick(&options).copied()?;
        self.last_edge = Some(picked.0);
        Some(picked)
    }

    /// A place along `edge`: its origin's x at the bottom and the top,
    /// its height at a side (not too near the floor nor the top).
    fn along(&mut self, edge: HideEdge, world: &World) -> f64 {
        match edge {
            HideEdge::Bottom | HideEdge::Top => self.dice.between(world.left, world.right),
            HideEdge::Left | HideEdge::Right => {
                self.dice.between(0.12 * world.top, 0.7 * world.top)
            }
        }
    }
}

/// `edge` leads on to another display.
fn leads_on(edge: HideEdge, world: &World) -> bool {
    let open = world.open;
    match edge {
        HideEdge::Bottom => open.bottom,
        HideEdge::Left => open.left,
        HideEdge::Right => open.right,
        HideEdge::Top => open.top,
    }
}

fn overlaps(a: &Rect, b: &Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.top() && b.y < a.top()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fp() -> Footprint {
        Footprint::jelly(1.0)
    }

    /// A 1440 x 811 room, the welcome's window in the middle as it opens.
    fn room() -> (World, Rect) {
        let world = World::for_area(0.0, 1440.0, 811.0, &fp());
        (world, Rect::new(290.0, 171.0, 860.0, 620.0))
    }

    fn peek_on(peeks: &mut Peeks, step: &'static str, from: f64) -> Option<(f64, (HideEdge, f64))> {
        let (world, window) = room();
        peeks.on_step(step, from);
        (0..300).find_map(|i| {
            let now = from + f64::from(i) * 0.1;
            peeks
                .next(now, &world, window, &fp(), false)
                .map(|peek| (now, peek))
        })
    }

    #[test]
    fn one_peek_a_step_a_few_seconds_in_and_none_on_hello() {
        let mut peeks = Peeks::new(1);
        assert!(peek_on(&mut peeks, "hello", 0.0).is_none());
        let (at, _) = peek_on(&mut peeks, "name", 10.0).expect("a peek");
        assert!((10.0 + AFTER_STEP.0 - 0.1..=10.0 + AFTER_STEP.1 + 0.1).contains(&at));
        // None more on that step.
        let (world, window) = room();
        assert!(peeks.next(40.0, &world, window, &fp(), false).is_none());
        // The same step shown again is not a new one.
        peeks.on_step("name", 41.0);
        assert!(peeks.next(60.0, &world, window, &fp(), false).is_none());
    }

    #[test]
    fn never_the_same_edge_twice_in_a_row() {
        let mut peeks = Peeks::new(3);
        let mut last = None;
        for (i, step) in ["name", "address", "colour", "mode", "tips", "name", "mode"]
            .iter()
            .enumerate()
        {
            let (_, (edge, _)) = peek_on(&mut peeks, step, i as f64 * 100.0).expect("a peek");
            assert_ne!(Some(edge), last);
            last = Some(edge);
        }
    }

    #[test]
    fn never_over_the_welcome_window() {
        let (world, window) = room();
        let clear = Rect::new(
            window.x - CLEAR,
            window.y - CLEAR,
            window.width + 2.0 * CLEAR,
            window.height + 2.0 * CLEAR,
        );
        for seed in 0..40 {
            let mut peeks = Peeks::new(seed);
            let (_, (edge, along)) = peek_on(&mut peeks, "mode", 0.0).expect("a peek");
            let shows = peek_box(edge, along, &world, &fp());
            assert!(!overlaps(&shows, &clear), "{edge:?} {along}: {shows:?}");
        }
        // A window over the whole screen: nowhere fits, no peek on the step.
        let mut peeks = Peeks::new(5);
        peeks.on_step("mode", 0.0);
        let everywhere = Rect::new(-50.0, -50.0, 1600.0, 950.0);
        assert!(peeks.next(10.0, &world, everywhere, &fp(), false).is_none());
    }

    #[test]
    fn never_at_an_edge_that_leads_on_to_another_display() {
        let (world, window) = room();
        let world = world.with_openings(crate::behavior::Openings {
            right: true,
            bottom: true,
            ..Default::default()
        });
        for seed in 0..40 {
            let mut peeks = Peeks::new(seed);
            peeks.on_step("mode", 0.0);
            let (edge, _) = peeks
                .next(10.0, &world, window, &fp(), false)
                .expect("a peek");
            assert!(matches!(edge, HideEdge::Left | HideEdge::Top), "{edge:?}");
        }
    }

    #[test]
    fn not_while_typing_nor_while_macos_asks() {
        let (world, window) = room();
        let mut peeks = Peeks::new(2);
        peeks.on_step("name", 0.0);
        peeks.typed(7.0);
        assert!(peeks.next(8.0, &world, window, &fp(), false).is_none());
        assert!(peeks.next(9.0, &world, window, &fp(), false).is_none());
        // Asked: it waits, and comes once macOS is done.
        assert!(peeks.next(9.6, &world, window, &fp(), true).is_none());
        assert!(peeks.next(9.7, &world, window, &fp(), false).is_some());
    }

    #[test]
    fn a_colour_chosen_brings_the_peek_on() {
        let (world, window) = room();
        let mut peeks = Peeks::new(4);
        peeks.on_step("colour", 0.0);
        peeks.nudge(0.2);
        assert!(peeks.next(0.6, &world, window, &fp(), false).is_none());
        assert!(peeks.next(0.75, &world, window, &fp(), false).is_some());
        // Once it peeked, another colour brings no other.
        peeks.nudge(3.0);
        assert!(peeks.next(10.0, &world, window, &fp(), false).is_none());
    }
}
