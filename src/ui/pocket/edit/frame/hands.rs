//! The edit mode's hands: a tile dragged and its grip, the springs of
//! the tiles making room, the keys, the pockets' pills and the box their
//! name is written in. What they decide is in `gesture` and `drag`,
//! pure; this moves the views.

use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAttributedStringNSStringDrawing, NSEvent, NSEventModifierFlags, NSView, NSWindowOrderingMode,
};
use objc2_core_foundation::CGFloat;
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSTimer};
use objc2_quartz_core::{
    CACurrentMediaTime, CALayer, CAMediaTiming, CATransform3D, kCAFillModeBackwards,
};

use super::super::drag::{self, Dwell};
use super::super::gesture::{self, Act, Focus, Key};
use super::super::spot::{DragCall, Press, SpotLook};
use super::super::{EditPose, Target};
use super::{Drag, EditFrame, Gesture, Grip, Preview};
use crate::module::pocket::session::Session;
use crate::module::pocket::{At, CardId, Direction, GridMode, PocketEdit, Size, place};
use crate::ui::design::motion;
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::views::skin;
use crate::ui::settings_page::text_box::TextBox;
use crate::ui::terrarium::opening;

/// The others making room, on springs.
const MAKE_ROOM: Spring = Spring::new(0.34, 0.8);
/// The tiles making room set off one after the other, nearest first.
const ROOM_STAGGER: f64 = 0.04;
/// A tile let go squashes as it lands, from its lift (x, y): keyframes.
const SQUASH_X: [f64; 4] = [drag::LIFT_SCALE, 1.06, 0.985, 1.0];
const SQUASH_Y: [f64; 4] = [drag::LIFT_SCALE, 0.92, 1.02, 1.0];
const SQUASH: f64 = 0.42;
/// A tile lifted rises this much.
const RISE: f64 = 2.0;
/// Its lean settles straight in this long once the pointer stops.
const LEAN_SETTLE: f64 = 0.32;
/// A grip's span that cannot be taken shakes this much, this long.
const SHAKE: f64 = 6.0;
const SHAKE_TIME: f64 = 0.32;
/// The box a pocket's name is written in, at least this wide (it covers
/// its pill only: a longer name slides along under the caret).
const NAME_BOX: f64 = 96.0;

/// A tile moving to its new frame: its slot, its id, its view, how far
/// it was (x, y) and how far from the tile held.
type Moving<'a> = (usize, &'a CardId, &'a Retained<NSView>, (f64, f64), f64);

/// A tile a gesture holds, as laid out: where it lands.
pub(super) struct Held {
    landing: NSRect,
}

impl EditFrame {
    /// What a tile's shield (or its grip) hands the pointer to.
    pub(super) fn drag_call(&self, slot: usize, grip: bool) -> DragCall {
        let me = self.me.clone();
        Rc::new(move |press, point, time| {
            let Some(frame) = me.upgrade() else {
                return false;
            };
            let point = frame.over.convertPoint_fromView(point, None);
            if grip {
                frame.grip_press(slot, press, point, time)
            } else {
                frame.drag_press(slot, press, point, time)
            }
        })
    }

    /// The tile at `slot`'s frame as laid out last.
    fn tile_frame(&self, slot: usize) -> Option<NSRect> {
        self.tiles
            .borrow()
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, f)| *f)
    }

    /// The id of the tile at `slot`.
    fn key_of(&self, slot: usize) -> Option<CardId> {
        self.state
            .borrow()
            .data
            .profile()
            .slots
            .get(slot)
            .map(|s| s.card.clone())
    }

    /// The view of the tile whose id is `key`.
    fn view_of(&self, key: &CardId) -> Option<Retained<NSView>> {
        self.views
            .borrow()
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    fn say(&self, text: &str) {
        if !self.state.borrow().posing {
            crate::ui::speech::announce(&self.over, text);
        }
    }

    /// The name of the tile at `slot`, and its place.
    fn said(&self, slot: usize) -> (String, String) {
        let state = self.state.borrow();
        let data = &state.data;
        let tile = data.slot(slot);
        let name = tile
            .map(|t| data.title_of(&t.card, &self.words))
            .unwrap_or_default();
        let place = tile
            .and_then(|t| t.at)
            .map(|at| self.words.place_of(at))
            .unwrap_or_default();
        (name, place)
    }

    // The drag.

    fn drag_press(&self, slot: usize, press: Press, point: NSPoint, time: f64) -> bool {
        match press {
            Press::Down => {
                let busy = self.state.borrow().taken.is_some();
                if busy || !self.ready() {
                    return false;
                }
                let (Some(home), Some(key)) = (self.tile_frame(slot), self.key_of(slot)) else {
                    return false;
                };
                let (size, at) = {
                    let state = self.state.borrow();
                    let tile = state.data.slot(slot);
                    (
                        tile.map_or(Size::ONE, |t| t.size),
                        tile.and_then(|t| t.at).unwrap_or_default(),
                    )
                };
                self.state.borrow_mut().gesture = Some(Gesture::Drag(Drag {
                    slot,
                    key,
                    start: point,
                    grab: (point.x - home.origin.x, point.y - home.origin.y),
                    home,
                    size,
                    lifted: false,
                    landing: at,
                    landings: Vec::new(),
                    dwell: Dwell::default(),
                    pointer: point,
                    last: time,
                    speed: 0.0,
                    away: false,
                }));
                false
            }
            Press::Moved => {
                // The shield pressed keeps the pointer: its tile is the
                // gesture's, whatever the layout gave it since.
                let start = match self.state.borrow().gesture.as_ref() {
                    Some(Gesture::Drag(d)) => (d.start, d.lifted),
                    _ => return false,
                };
                if !start.1 {
                    let far = (point.x - start.0.x).hypot(point.y - start.0.y);
                    if far < drag::DRAG_FROM {
                        return false;
                    }
                    self.lift();
                }
                self.drag_to(point, time);
                true
            }
            Press::Up => {
                let lifted = match self.state.borrow().gesture.as_ref() {
                    Some(Gesture::Drag(d)) => d.lifted,
                    _ => return false,
                };
                if lifted {
                    self.drop_drag();
                } else {
                    self.state.borrow_mut().gesture = None;
                }
                lifted
            }
        }
    }

    /// The tile pressed lifts: its landings worked out from the grid as
    /// drawn, its view over the others, its marks hidden.
    fn lift(&self) {
        self.set_pop(None);
        let map = self.map.borrow().clone();
        let (key, name) = {
            let mut state = self.state.borrow_mut();
            let profile = state.data.profile().clone();
            let grid = profile.grid;
            let Some(Gesture::Drag(d)) = state.gesture.as_mut() else {
                return;
            };
            d.lifted = true;
            d.landings = gesture::landings(&profile, d.slot, d.size, grid)
                .into_iter()
                .filter_map(|at| map.span(at, d.size).map(|rect| (at, gesture::middle(rect))))
                .collect();
            let held = (d.key.clone(), d.slot);
            state.preview = Some(Preview::of(&profile));
            held
        };
        if let Some(view) = self.view_of(&key) {
            // SAFETY: the view's superview is only read, on the main thread.
            if let Some(case) = unsafe { view.superview() } {
                view.removeFromSuperview();
                case.addSubview_positioned_relativeTo(
                    &view,
                    NSWindowOrderingMode::Below,
                    Some(&self.over),
                );
            }
        }
        (self.relayout)();
        let (title, _) = self.said(name);
        self.say(&super::super::words::fill(
            &self.words.lifted,
            &[("card", &title)],
        ));
    }

    /// The tile dragged to `point` (in the case) at `time`: it follows,
    /// leaning with its speed; the landing nearest its middle, once it
    /// has been the nearest a moment, shows the others making room.
    fn drag_to(&self, point: NSPoint, time: f64) {
        let bounds = self.over.bounds().size;
        let changed = {
            let mut state = self.state.borrow_mut();
            let profile = state.data.profile().clone();
            let Some(Gesture::Drag(d)) = state.gesture.as_mut() else {
                return;
            };
            let dt = (time - d.last).max(1e-3);
            let across = (point.x - d.pointer.x) / dt;
            d.speed = d.speed * 0.6 + across * 0.4;
            d.pointer = point;
            d.last = time;
            d.away = drag::is_away((point.x, point.y), (bounds.width, bounds.height));
            let home = profile
                .slots
                .get(d.slot)
                .and_then(|s| s.at)
                .unwrap_or_default();
            let wanted = if d.away {
                d.dwell.clear();
                Some(home)
            } else {
                let middle = (
                    point.x - d.grab.0 + d.home.size.width / 2.0,
                    point.y - d.grab.1 + d.home.size.height / 2.0,
                );
                let spots: Vec<(usize, (f64, f64))> = d
                    .landings
                    .iter()
                    .enumerate()
                    .map(|(i, (_, m))| (i, *m))
                    .collect();
                let current = d.landings.iter().position(|(at, _)| *at == d.landing);
                let stick = d.home.size.width.min(d.home.size.height) / 4.0;
                drag::nearest_landing(&spots, middle, current, stick).and_then(|nearest| {
                    let current = current.unwrap_or(usize::MAX);
                    d.dwell
                        .see(nearest, current, time)
                        .and_then(|i| d.landings.get(i).map(|(at, _)| *at))
                })
            };
            match wanted {
                Some(at) if at != d.landing => {
                    d.landing = at;
                    let slots = place::push_place(&profile.slots, d.slot, at, d.size, profile.grid);
                    state.preview = Some(Preview {
                        slots: slots.unwrap_or_else(|| profile.slots.clone()),
                        grid: profile.grid,
                    });
                    true
                }
                _ => false,
            }
        };
        if changed {
            (self.relayout)();
        } else {
            self.follow_pointer();
        }
        self.wait_dwell();
    }

    /// The tile dragged drawn where the pointer holds it, without laying
    /// out the rest again.
    fn follow_pointer(&self) {
        let (key, frame) = {
            let state = self.state.borrow();
            let Some(Gesture::Drag(d)) = state.gesture.as_ref() else {
                return;
            };
            (d.key.clone(), floating(d))
        };
        if let Some(view) = self.view_of(&key) {
            view.setFrame(frame);
        }
        self.after_layout();
    }

    /// A landing waiting its dwell, the pointer resting: taken when it
    /// is due.
    fn wait_dwell(&self) {
        let waiting = matches!(
            self.state.borrow().gesture.as_ref(),
            Some(Gesture::Drag(d)) if d.dwell.waiting().is_some()
        );
        if !waiting || self.state.borrow().posing {
            return;
        }
        if let Some(timer) = self.due.take() {
            timer.invalidate();
        }
        let me = self.me.clone();
        let block = RcBlock::new(move |_: NonNull<NSTimer>| {
            if let Some(frame) = me.upgrade() {
                frame.dwell_due(CACurrentMediaTime());
            }
        });
        // SAFETY: the block reaches the frame only weakly, on the main thread.
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_repeats_block(drag::DWELL + 0.01, false, &block)
        };
        self.due.replace(Some(timer));
    }

    /// The landing waiting, taken now if its dwell is over.
    fn dwell_due(&self, time: f64) {
        let changed = {
            let mut state = self.state.borrow_mut();
            let profile = state.data.profile().clone();
            let Some(Gesture::Drag(d)) = state.gesture.as_mut() else {
                return;
            };
            match d
                .dwell
                .due(time)
                .and_then(|i| d.landings.get(i).map(|(at, _)| *at))
            {
                Some(at) if at != d.landing => {
                    d.landing = at;
                    let slots = place::push_place(&profile.slots, d.slot, at, d.size, profile.grid);
                    state.preview = Some(Preview {
                        slots: slots.unwrap_or_else(|| profile.slots.clone()),
                        grid: profile.grid,
                    });
                    true
                }
                _ => false,
            }
        };
        if changed {
            (self.relayout)();
        }
    }

    fn stop_due(&self) {
        if let Some(timer) = self.due.take() {
            timer.invalidate();
        }
    }

    /// The tile dragged let go: put where it lands (home when carried off
    /// the pocket), settling there.
    fn drop_drag(&self) {
        self.stop_due();
        let Some(Gesture::Drag(d)) = self.state.borrow_mut().gesture.take() else {
            return;
        };
        let (profile_index, home) = {
            let state = self.state.borrow();
            let data = &state.data;
            (
                data.profile,
                data.profile().slots.get(d.slot).and_then(|s| s.at),
            )
        };
        self.state.borrow_mut().settle = Some(d.key.clone());
        let (name, _) = self.said(d.slot);
        if d.away || home == Some(d.landing) {
            self.state.borrow_mut().preview = None;
            (self.relayout)();
            self.say(&super::super::words::fill(
                &self.words.put_back,
                &[("card", &name)],
            ));
            return;
        }
        self.send_held(
            PocketEdit::Place {
                profile: profile_index,
                slot: d.slot,
                at: d.landing,
                size: d.size,
            },
            true,
        );
        let place = self.words.place_of(d.landing);
        self.say(&super::super::words::fill(
            &self.words.put_down,
            &[("card", &name), ("place", &place)],
        ));
    }

    /// A gesture under way stops: the tile goes home, nothing sent.
    pub(super) fn cancel_gesture(&self) {
        self.stop_due();
        let gone = {
            let mut state = self.state.borrow_mut();
            let gesture = state.gesture.take();
            if let Some(gesture) = &gesture {
                state.settle = Some(match gesture {
                    Gesture::Drag(d) => d.key.clone(),
                    Gesture::Grip(g) => g.key.clone(),
                });
                state.preview = None;
            }
            gesture.is_some_and(|g| g.lifted())
        };
        if gone {
            (self.relayout)();
        }
    }

    /// Sends `edit` (recorded for Undo when `record` says so), the tiles
    /// drawn where it leaves them until the core draws them; whether it
    /// changed anything.
    fn send_held(&self, edit: PocketEdit, record: bool) -> bool {
        let sent = self.send_with(edit, record);
        if sent {
            let mut state = self.state.borrow_mut();
            state.preview = Some(Preview::of(state.data.profile()));
            drop(state);
            (self.relayout)();
        }
        sent
    }

    // The grip.

    fn grip_press(&self, slot: usize, press: Press, point: NSPoint, _time: f64) -> bool {
        match press {
            Press::Down => {
                let busy = self.state.borrow().taken.is_some();
                if busy || !self.ready() {
                    return false;
                }
                let (Some(home), Some(key)) = (self.tile_frame(slot), self.key_of(slot)) else {
                    return false;
                };
                let (size, at) = {
                    let state = self.state.borrow();
                    let tile = state.data.slot(slot);
                    (
                        tile.map_or(Size::ONE, |t| t.size),
                        tile.and_then(|t| t.at).unwrap_or_default(),
                    )
                };
                let map = self.map.borrow().clone();
                self.state.borrow_mut().gesture = Some(Gesture::Grip(Grip {
                    slot,
                    key,
                    start: point,
                    home,
                    at,
                    from: size,
                    size,
                    map,
                    lifted: false,
                    blocked: false,
                }));
                false
            }
            Press::Moved => {
                let start = match self.state.borrow().gesture.as_ref() {
                    Some(Gesture::Grip(g)) => (g.start, g.lifted),
                    _ => return false,
                };
                if !start.1 {
                    let far = (point.x - start.0.x).hypot(point.y - start.0.y);
                    if far < drag::DRAG_FROM {
                        return false;
                    }
                    self.set_pop(None);
                    let profile = self.state.borrow().data.profile().clone();
                    let mut state = self.state.borrow_mut();
                    if let Some(Gesture::Grip(g)) = state.gesture.as_mut() {
                        g.lifted = true;
                    }
                    state.preview = Some(Preview::of(&profile));
                }
                self.grip_to(point);
                true
            }
            Press::Up => {
                let lifted = matches!(
                    self.state.borrow().gesture.as_ref(),
                    Some(Gesture::Grip(g)) if g.lifted
                );
                if lifted {
                    self.let_go_grip();
                } else {
                    self.state.borrow_mut().gesture = None;
                }
                lifted
            }
        }
    }

    /// The grip at `point`: the span it asks for, snapped to the sizes
    /// the tile may take, shown with the others pushed; a span there is
    /// no room for shakes once and is said.
    fn grip_to(&self, point: NSPoint) {
        let outcome = {
            let mut state = self.state.borrow_mut();
            let profile = state.data.profile().clone();
            let room = state.data.room;
            let Some(Gesture::Grip(g)) = state.gesture.as_mut() else {
                return;
            };
            let free = profile.mode == GridMode::Free;
            let wanted = gesture::wanted_span(&g.map, g.at, point, free, room);
            let tile = profile
                .slots
                .get(g.slot)
                .map_or(crate::module::pocket::Tile::Card, |s| s.tile());
            let grid = crate::module::pocket::Grid::any(
                profile.grid.columns.max(g.at.column + wanted.columns),
                profile.grid.rows.max(g.at.row + wanted.rows),
            );
            let size = place::snap(tile, grid, wanted);
            if size == g.size {
                None
            } else {
                match place::resize(&profile, g.slot, size, room) {
                    Some((slots, grid)) => {
                        g.size = size;
                        g.blocked = false;
                        state.preview = Some(Preview { slots, grid });
                        Some(Ok(size))
                    }
                    None if !g.blocked => {
                        g.blocked = true;
                        Some(Err(()))
                    }
                    None => None,
                }
            }
        };
        match outcome {
            Some(Ok(size)) => {
                (self.relayout)();
                let grid = self
                    .state
                    .borrow()
                    .preview
                    .as_ref()
                    .map_or(crate::module::pocket::Grid::any(1, 1), |p| p.grid);
                self.say(&self.words.size_name(size, grid));
            }
            Some(Err(())) => {
                self.shake_hollow();
                self.say(&self.words.no_room);
            }
            None => {}
        }
    }

    /// The grip let go: the tile takes the span shown.
    fn let_go_grip(&self) {
        let Some(Gesture::Grip(g)) = self.state.borrow_mut().gesture.take() else {
            return;
        };
        let (profile, room) = {
            let state = self.state.borrow();
            (state.data.profile, state.data.room)
        };
        if g.size == g.from {
            self.state.borrow_mut().preview = None;
            (self.relayout)();
            return;
        }
        self.send_held(
            PocketEdit::SizeOf {
                profile,
                slot: g.slot,
                size: g.size,
                room,
            },
            true,
        );
    }

    /// The span a grip asks for, there is no room for: its outline shakes.
    fn shake_hollow(&self) {
        if motion::reduced() || self.state.borrow().posing {
            return;
        }
        if let Some(layer) = self.hollow.layer() {
            let values: Vec<f64> = crate::ui::design::keyframes::sample(SHAKE_TIME, |t| {
                let u = t / SHAKE_TIME;
                SHAKE * (u * std::f64::consts::PI * 4.0).sin() * (1.0 - u)
            });
            crate::ui::design::keyframes::play_numbers(
                &layer,
                "transform.translation.x",
                &values,
                SHAKE_TIME,
            );
        }
    }

    // What the layout asks.

    /// The tile a gesture holds: the hollow where it lands, and its own
    /// frame drawn where the pointer holds it (dragged) or as big as it
    /// was in the span asked for (its grip dragged). `slots` are the
    /// slots of what `frames` lays out.
    pub(super) fn held_frame(
        &self,
        slots: &[Option<usize>],
        frames: &mut [NSRect],
    ) -> Option<Held> {
        let state = self.state.borrow();
        let found = state.gesture.as_ref().filter(|g| g.lifted()).and_then(|g| {
            let index = slots.iter().position(|s| *s == Some(g.slot()))?;
            Some((g, index))
        });
        let Some((gesture, index)) = found else {
            self.hollow.setHidden(true);
            return None;
        };
        let landing = frames[index];
        let outline = match gesture {
            Gesture::Drag(d) => {
                frames[index] = floating(d);
                false
            }
            Gesture::Grip(g) => {
                let size = g.home.size;
                frames[index] = NSRect::new(
                    NSPoint::new(
                        landing.origin.x,
                        landing.origin.y + landing.size.height - size.height,
                    ),
                    size,
                );
                true
            }
        };
        let out = if outline { super::OUTLINE_OUT } else { 0.0 };
        self.hollow.set_look(SpotLook::Hollow { outline });
        self.hollow.setFrame(NSRect::new(
            NSPoint::new(landing.origin.x - out, landing.origin.y - out),
            NSSize::new(
                landing.size.width + 2.0 * out,
                landing.size.height + 2.0 * out,
            ),
        ));
        self.hollow.setHidden(false);
        Some(Held { landing })
    }

    /// Where the tile dragged is, to take the mouse there.
    pub(super) fn lifted_frame(&self) -> Option<NSRect> {
        match self.state.borrow().gesture.as_ref() {
            Some(Gesture::Drag(d)) if d.lifted => Some(floating(d)),
            _ => None,
        }
    }

    /// Whether a gesture is under way: the pocket takes the mouse
    /// wherever it goes until it is let go.
    pub fn in_gesture(&self) -> bool {
        self.state.borrow().gesture.is_some()
    }

    /// The tiles laid out at `views` (each its id, its view and its new
    /// frame): those that moved go there on springs from where they were,
    /// the nearest the tile held first; one let go settles with a squash.
    pub(super) fn spring_moves(
        &self,
        views: &[(usize, CardId, Retained<NSView>, NSRect)],
        held: Option<Held>,
    ) {
        let last = self
            .last
            .replace(views.iter().map(|(_, k, _, f)| (k.clone(), *f)).collect());
        self.views.replace(
            views
                .iter()
                .map(|(_, k, v, _)| (k.clone(), v.clone()))
                .collect(),
        );
        let (posing, settle, floating_key) = {
            let mut state = self.state.borrow_mut();
            let floating_key = match state.gesture.as_ref() {
                Some(Gesture::Drag(d)) if d.lifted => Some(d.key.clone()),
                _ => None,
            };
            (state.posing, state.settle.take(), floating_key)
        };
        if posing {
            if let Some(key) = &settle
                && let Some((_, _, view, _)) = views.iter().find(|(_, k, _, _)| k == key)
                && let Some(layer) = view.layer()
            {
                skin::quietly(|| layer.setTransform(identity()));
            }
            return;
        }
        let focus = held.as_ref().map(|h| gesture::middle(h.landing));
        let mut moving: Vec<Moving> = views
            .iter()
            .filter(|(_, key, _, _)| floating_key.as_ref() != Some(key))
            .filter_map(|(slot, key, view, frame)| {
                let (_, old) = last.iter().find(|(k, _)| k == key)?;
                let delta = (old.origin.x - frame.origin.x, old.origin.y - frame.origin.y);
                if delta.0.abs() + delta.1.abs() < 0.5 && Some(key) != settle.as_ref() {
                    return None;
                }
                let middle = gesture::middle(*frame);
                let far = focus.map_or(0.0, |f| (middle.0 - f.0).hypot(middle.1 - f.1));
                Some((*slot, key, view, delta, far))
            })
            .collect();
        moving.sort_by(|a, b| a.4.total_cmp(&b.4));
        let reduced = motion::reduced();
        let marks = self.marks.borrow();
        for (rank, (slot, key, view, delta, _)) in moving.iter().enumerate() {
            let settling = Some(*key) == settle.as_ref();
            let mut layers: Vec<Retained<CALayer>> = view.layer().into_iter().collect();
            if let Some(mark) = marks.iter().find(|m| m.slot == *slot) {
                layers.extend(mark.views().iter().filter_map(|v| v.layer()));
            }
            if reduced {
                for layer in &layers {
                    spring::fade(layer);
                }
                if settling && let Some(layer) = view.layer() {
                    skin::quietly(|| layer.setTransform(identity()));
                }
                continue;
            }
            if settling && let Some(layer) = view.layer() {
                let frame = views
                    .iter()
                    .find(|(_, k, _, _)| k == *key)
                    .map(|(_, _, _, f)| *f)
                    .unwrap_or_default();
                play_squash(&layer, frame);
            }
            let curve = if settling { Spring::SETTLE } else { MAKE_ROOM };
            let delay = if held.is_some() && !settling {
                rank as f64 * ROOM_STAGGER
            } else {
                0.0
            };
            for layer in &layers {
                for (path, from) in [
                    ("transform.translation.x", delta.0),
                    ("transform.translation.y", delta.1),
                ] {
                    if from.abs() < 0.25 {
                        continue;
                    }
                    let name = NSString::from_str(path);
                    let animation = curve.animation(&name, from, 0.0);
                    animation.setAdditive(true);
                    if delay > 0.0 {
                        animation.setBeginTime(CACurrentMediaTime() + delay);
                        // SAFETY: the fill mode constants are immutable statics.
                        animation.setFillMode(unsafe { kCAFillModeBackwards });
                    }
                    let key = NSString::from_str(&format!("edit-move-{path}"));
                    layer.addAnimation_forKey(&animation, Some(&key));
                }
            }
        }
    }

    /// After the pocket is laid out (which puts every tile's transform
    /// back): the tile dragged lifted again, leaning with its speed.
    pub fn after_layout(&self) {
        let (key, lean) = {
            let state = self.state.borrow();
            match (state.gesture.as_ref(), state.taken) {
                (Some(Gesture::Drag(d)), _) if d.lifted => {
                    let lean = if motion::reduced() {
                        0.0
                    } else {
                        drag::lean(d.speed)
                    };
                    (d.key.clone(), lean)
                }
                // The tile the keys took is lifted too, straight.
                (_, Some(slot)) => match state.data.slot(slot) {
                    Some(tile) => (tile.card.clone(), 0.0),
                    None => return,
                },
                _ => return,
            }
        };
        let posing = self.state.borrow().posing;
        let Some(layer) = self.view_of(&key).and_then(|v| v.layer()) else {
            return;
        };
        if posing || lean.abs() < 1e-4 {
            skin::quietly(|| layer.setTransform(lifted(&layer, lean)));
            return;
        }
        // Leaned now, straight again once the pointer rests.
        let frames: Vec<CATransform3D> =
            crate::ui::design::keyframes::sample_with(LEAN_SETTLE, |t| {
                let k = (t / LEAN_SETTLE).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - k) * (1.0 - k);
                lifted(&layer, lean * (1.0 - ease))
            });
        skin::quietly(|| layer.setTransform(lifted(&layer, 0.0)));
        crate::ui::design::keyframes::play_transforms(&layer, &frames, LEAN_SETTLE);
    }

    // The keys.

    /// A key no view took, while the pocket is edited: true when it used
    /// it. The arrows, Space and Delete are the grid's while the keys are
    /// on it (or nowhere yet); Tab in the grid goes to the bar, anywhere
    /// else it follows the window's loop (the bar, the pop open, the
    /// grid), as Shift and Tab does.
    pub fn key(&self, event: &NSEvent) -> bool {
        if self.state.borrow().renaming.is_some() {
            return false;
        }
        // The picker over the pocket keeps the keys its search let go:
        // the pocket under its veil takes none.
        if let Some(picker) = self.picker() {
            return picker.window_key(event);
        }
        let flags = event.modifierFlags();
        if flags.contains(NSEventModifierFlags::Command) {
            return false;
        }
        let shift = flags.contains(NSEventModifierFlags::Shift);
        let code = event.keyCode();
        if code == 120 {
            // F2: the pocket in use renamed.
            let index = self.state.borrow().data.profile;
            self.start_rename(index);
            return true;
        }
        let elsewhere = self.keys_elsewhere();
        if code == 48 {
            // Tab: from the grid to the bar.
            if shift || elsewhere {
                return false;
            }
            if let (Some(bar), Some(window)) = (self.bar.borrow().as_ref(), self.over.window()) {
                window.makeFirstResponder(Some(bar.first()));
            }
            return true;
        }
        if elsewhere {
            return false;
        }
        let key = match (code, shift) {
            (123, false) => Key::Arrow(Direction::Left),
            (124, false) => Key::Arrow(Direction::Right),
            (125, false) => Key::Arrow(Direction::Down),
            (126, false) => Key::Arrow(Direction::Up),
            (123, true) => Key::Grow(Direction::Left),
            (124, true) => Key::Grow(Direction::Right),
            (125, true) => Key::Grow(Direction::Down),
            (126, true) => Key::Grow(Direction::Up),
            (49, _) => Key::Space,
            (51 | 117, _) => Key::Delete,
            _ => return false,
        };
        self.press_key(key)
    }

    /// Whether the keys are on a view out of the grid: in the bar, in the
    /// pop open, in a name's box.
    fn keys_elsewhere(&self) -> bool {
        let Some(window) = self.over.window() else {
            return false;
        };
        let Some(responder) = window.firstResponder() else {
            return false;
        };
        let Ok(view) = responder.downcast::<NSView>() else {
            return false;
        };
        let within = |outer: &NSView| view.isDescendantOf(outer);
        let in_bar = self
            .bar
            .borrow()
            .as_ref()
            .is_some_and(|bar| within(&bar.pebble));
        let in_pop = self
            .open
            .borrow()
            .as_ref()
            .is_some_and(|open| within(open.view()));
        in_bar || in_pop
    }

    /// The keyboard back on the grid where it was (the "+" a picker the
    /// keys opened came out of), else nowhere.
    pub(super) fn keys_back(&self) {
        match self.focus.get().filter(|f| self.has_focus(*f)) {
            Some(focus) => self.focus_on(focus),
            None => {
                if let Some(window) = self.over.window() {
                    window.makeFirstResponder(None);
                }
            }
        }
    }

    /// The keys on the grid: where they were, else its first tile or "+"
    /// (in the picker, while it is open).
    pub fn focus_grid(&self) {
        if let Some(picker) = self.picker() {
            picker.focus();
            return;
        }
        let focus = self.focus.get().filter(|f| self.has_focus(*f));
        match focus {
            Some(focus) => self.focus_on(focus),
            None => {
                self.press_key(Key::Arrow(Direction::Right));
            }
        }
    }

    /// Whether `focus` is drawn now.
    fn has_focus(&self, focus: Focus) -> bool {
        match focus {
            Focus::Tile(slot) => self.tiles.borrow().iter().any(|(s, _)| *s == slot),
            Focus::Plus(target) => self.targets.borrow().iter().any(|(t, _)| *t == target),
        }
    }

    /// The "+" of the grid, each its cell, and the crown's (its row on
    /// top, its column on the right: the keys reach them past the edge).
    fn cell_targets(&self) -> Vec<(Target, At)> {
        self.targets
            .borrow()
            .iter()
            .map(|(target, _)| match target {
                Target::Cell(at) => (*target, *at),
                Target::Top(column) => (*target, At::new(*column, 0)),
                Target::Right(row) => (*target, At::new(0, *row)),
            })
            .collect()
    }

    /// Where the keys are: the view that has them, else where they were
    /// put last.
    fn focused(&self) -> Option<Focus> {
        let responder = self.over.window().and_then(|w| w.firstResponder());
        let is = |view: &NSView| {
            responder.as_ref().is_some_and(|r| {
                std::ptr::eq(
                    Retained::as_ptr(r).cast::<u8>(),
                    (view as *const NSView).cast::<u8>(),
                )
            })
        };
        for mark in self.marks.borrow().iter() {
            if is(&mark.shield) {
                return Some(Focus::Tile(mark.slot));
            }
        }
        for (slot, view) in self.ghosts.borrow().iter() {
            if is(view) {
                return Some(Focus::Tile(*slot));
            }
        }
        for (target, view) in self.plus.borrow().iter() {
            if is(view) {
                return Some(Focus::Plus(*target));
            }
        }
        self.focus.get()
    }

    /// The keys on `focus`.
    fn focus_on(&self, focus: Focus) {
        self.focus.set(Some(focus));
        let view: Option<Retained<NSView>> = match focus {
            Focus::Tile(slot) => {
                let shield = self
                    .marks
                    .borrow()
                    .iter()
                    .find(|m| m.slot == slot && !m.shield.isHidden())
                    .map(|m| Retained::into_super(m.shield.clone()));
                shield.or_else(|| {
                    self.ghosts
                        .borrow()
                        .iter()
                        .find(|(s, _)| *s == slot)
                        .map(|(_, v)| Retained::into_super(v.clone()))
                })
            }
            Focus::Plus(target) => self
                .plus
                .borrow()
                .iter()
                .find(|(t, _)| *t == target)
                .map(|(_, v)| Retained::into_super(v.clone())),
        };
        if let (Some(view), Some(window)) = (view, self.over.window()) {
            window.makeFirstResponder(Some(&view));
        }
    }

    /// What `key` does where the keys are.
    pub(super) fn press_key(&self, key: Key) -> bool {
        let (profile, grid, taken, index, room) = {
            let state = self.state.borrow();
            let profile = state.data.profile().clone();
            let grid = profile.grid;
            (
                profile,
                grid,
                state.taken,
                state.data.profile,
                state.data.room,
            )
        };
        let focus = self.focused();
        let act = gesture::act(key, focus, taken, &profile, grid, &self.cell_targets());
        match act {
            Act::Focus(focus) => self.focus_on(focus),
            Act::Take(slot) => {
                self.set_pop(None);
                {
                    let mut state = self.state.borrow_mut();
                    let pocket = state.data.pocket.clone();
                    state.session.record(&pocket);
                    state.taken = Some(slot);
                }
                (self.relayout)();
                self.focus_on(Focus::Tile(slot));
                let (name, _) = self.said(slot);
                self.say(&super::super::words::fill(
                    &self.words.taken,
                    &[("card", &name)],
                ));
            }
            Act::Move { slot, at } => {
                let size = profile.slots.get(slot).map_or(Size::ONE, |s| s.size);
                self.send_held(
                    PocketEdit::Place {
                        profile: index,
                        slot,
                        at,
                        size,
                    },
                    false,
                );
                self.focus_on(Focus::Tile(slot));
                let (name, place) = self.said(slot);
                self.say(&format!("{name}, {place}"));
            }
            Act::PutDown(slot) => {
                {
                    // Put down where it was taken: nothing to undo.
                    let mut state = self.state.borrow_mut();
                    state.taken = None;
                    let pocket = state.data.pocket.clone();
                    state.session.settle(&pocket);
                }
                self.refresh_bar();
                (self.relayout)();
                self.focus_on(Focus::Tile(slot));
                let (name, place) = self.said(slot);
                self.say(&super::super::words::fill(
                    &self.words.put_down,
                    &[("card", &name), ("place", &place)],
                ));
            }
            Act::Size { slot, size } => {
                let changed = self.send_held(
                    PocketEdit::SizeOf {
                        profile: index,
                        slot,
                        size,
                        room,
                    },
                    taken.is_none(),
                );
                self.focus_on(Focus::Tile(slot));
                if changed {
                    let (name, _) = self.said(slot);
                    let grid = self.state.borrow().data.profile().grid;
                    self.say(&format!("{name}, {}", self.words.size_name(size, grid)));
                } else {
                    self.say(&self.words.no_room);
                }
            }
            Act::Remove(slot) => {
                self.state.borrow_mut().taken = None;
                self.focus.set(None);
                self.remove_pressed(slot);
            }
            Act::Blocked(_) => self.say(&self.words.blocked),
            Act::Nothing => return false,
        }
        true
    }

    /// The tile the keys took put back where it was, as it was taken.
    pub(super) fn put_back(&self) {
        let (slot, snapshot) = {
            let mut state = self.state.borrow_mut();
            let Some(slot) = state.taken.take() else {
                return;
            };
            (slot, state.session.undo())
        };
        if let Some(snapshot) = snapshot {
            self.send_held(
                PocketEdit::Restore {
                    profiles: snapshot.profiles,
                    active: snapshot.active,
                },
                false,
            );
        }
        (self.relayout)();
        self.focus_on(Focus::Tile(slot));
        let (name, _) = self.said(slot);
        self.say(&super::super::words::fill(
            &self.words.put_back,
            &[("card", &name)],
        ));
    }

    // The pockets' pills.

    /// A pill pressed: that pocket in use, edited from now on.
    pub(super) fn pill_pressed(&self, index: usize) {
        if !self.ready() {
            return;
        }
        if self.state.borrow().data.profile == index {
            return;
        }
        self.set_pop(None);
        self.send(PocketEdit::Activate(index));
    }

    /// "+ New": a copy of the pocket in use, in use at once, its name
    /// ready to write.
    pub(super) fn new_pocket(&self) {
        if !self.ready() {
            return;
        }
        self.set_pop(None);
        self.send(PocketEdit::AddProfile(self.words.new_name.clone()));
        let last = self
            .state
            .borrow()
            .data
            .pocket
            .profiles
            .len()
            .saturating_sub(1);
        self.send_with(PocketEdit::Activate(last), false);
        self.start_rename(last);
    }

    /// The name of pocket `index` written in a box over its pill:
    /// Return or leaving saves it, Esc keeps it as it was.
    pub(super) fn start_rename(&self, index: usize) {
        if self.state.borrow().renaming.is_some() {
            self.end_rename(None);
        }
        let name = {
            let state = self.state.borrow();
            match state.data.names.get(index) {
                Some(name) => name.clone(),
                None => return,
            }
        };
        let Some(body) = self.bar.borrow().as_ref().map(|bar| bar.body.clone()) else {
            return;
        };
        let field = TextBox::one_line(self.mtm, NAME_BOX, &self.words.rename, "", &name);
        let me = self.me.clone();
        field.set_save(move |text| {
            if let Some(frame) = me.upgrade() {
                frame.end_rename(Some(text));
            }
        });
        let me = self.me.clone();
        field.set_left(move || {
            if let Some(frame) = me.upgrade() {
                frame.end_rename(None);
            }
        });
        // As wide as the name written, growing with it.
        let me = self.me.clone();
        field.set_edited(move || {
            if let Some(frame) = me.upgrade() {
                frame.place_rename();
            }
        });
        body.addSubview(&field);
        self.rename.replace(Some(field.clone()));
        self.state.borrow_mut().renaming = Some(index);
        self.place_rename();
        field.focus();
    }

    /// The box of a name being written gone, `text` saved as its name
    /// when given (and not empty).
    pub(super) fn end_rename(&self, text: Option<String>) {
        let Some(index) = self.state.borrow_mut().renaming.take() else {
            return;
        };
        if let Some(field) = self.rename.take() {
            field.setHidden(true);
            field.removeFromSuperview();
            self.retired.replace(Some(field));
        }
        if let Some(text) = text.map(|t| t.trim().to_string())
            && !text.is_empty()
            && self.state.borrow().data.names.get(index) != Some(&text)
        {
            self.send(PocketEdit::Rename(index, text));
        }
        if let (Some(window), true) = (self.over.window(), !self.state.borrow().posing) {
            window.makeFirstResponder(None);
        }
    }

    /// The box of a name being written over its pill.
    pub(super) fn place_rename(&self) {
        let Some(index) = self.state.borrow().renaming else {
            return;
        };
        let pill = self
            .bar
            .borrow()
            .as_ref()
            .and_then(|bar| bar.pill_frame(index));
        let (Some(field), Some(pill)) = (self.rename.borrow().clone(), pill) else {
            return;
        };
        let height = field.box_height();
        let style = crate::ui::design::typography::Role::Body.style();
        let color = objc2_app_kit::NSColor::blackColor();
        let text = field.text();
        let written = style.attributed(&text, &color).size().width.ceil();
        let most = self.bar.borrow().as_ref().map_or(f64::MAX, |bar| {
            bar.body.frame().size.width - pill.origin.x - 8.0
        });
        let width = (written + 2.0 * crate::ui::settings_page::text_box::TEXT_X + 12.0)
            .max(pill.size.width)
            .max(NAME_BOX)
            .min(most.max(NAME_BOX));
        field.setFrame(NSRect::new(
            NSPoint::new(
                pill.origin.x,
                pill.origin.y + ((pill.size.height - height) / 2.0).round(),
            ),
            NSSize::new(width, height),
        ));
    }

    // The snapshots.

    /// A gesture drawn for a snapshot, as the pointer or the keys would
    /// make it (from the pocket as the edit mode began, so it can be
    /// drawn again the same).
    pub(super) fn pose_hands(&self, pose: EditPose) {
        self.state.borrow_mut().posing = true;
        if pose != EditPose::Drop {
            self.cancel_gesture();
            let mut state = self.state.borrow_mut();
            let entry = state.session.entry().clone();
            state.data.pocket.profiles = entry.profiles;
            state.data.pocket.active = entry.active;
            state.session = Session::begin(&state.data.pocket);
            state.data.refit();
            state.taken = None;
            state.preview = None;
            state.settle = None;
            state.sent = None;
        }
        self.refresh_bar();
        (self.relayout)();
        let start = 0.0;
        match pose {
            EditPose::Lift(slot) => {
                if let Some(frame) = self.tile_frame(slot) {
                    let (x, y) = gesture::middle(frame);
                    self.drag_press(slot, Press::Down, NSPoint::new(x, y), start);
                    self.drag_press(slot, Press::Moved, NSPoint::new(x + 6.0, y + 4.0), 0.02);
                }
            }
            EditPose::DragTo { slot, at } => {
                let (Some(frame), Some(size)) = (
                    self.tile_frame(slot),
                    self.state.borrow().data.slot(slot).map(|s| s.size),
                ) else {
                    return;
                };
                let target = self.map.borrow().span(at, size);
                let Some(target) = target else {
                    return;
                };
                let from = gesture::middle(frame);
                let to = gesture::middle(target);
                self.drag_press(slot, Press::Down, NSPoint::new(from.0, from.1), start);
                // Carried there, a little past its middle, then resting
                // over it its dwell; still moving right (it leans).
                let steps = 8;
                for i in 1..=steps {
                    let k = f64::from(i) / f64::from(steps);
                    let point = NSPoint::new(
                        from.0 + (to.0 - from.0) * k + 10.0,
                        from.1 + (to.1 - from.1) * k - 6.0,
                    );
                    self.drag_press(slot, Press::Moved, point, 0.02 * f64::from(i));
                }
                self.dwell_due(1.0);
                self.drag_press(
                    slot,
                    Press::Moved,
                    NSPoint::new(to.0 + 14.0, to.1 - 6.0),
                    1.02,
                );
            }
            EditPose::Drop => {
                let pointer = match self.state.borrow().gesture.as_ref() {
                    Some(Gesture::Drag(d)) => (d.slot, d.pointer),
                    _ => return,
                };
                self.drag_press(pointer.0, Press::Up, pointer.1, 1.1);
            }
            EditPose::Grip { slot, size } => {
                let Some(frame) = self.tile_frame(slot) else {
                    return;
                };
                let at = self
                    .state
                    .borrow()
                    .data
                    .slot(slot)
                    .and_then(|s| s.at)
                    .unwrap_or_default();
                let corner = NSPoint::new(
                    frame.origin.x + frame.size.width - 4.0,
                    frame.origin.y + 4.0,
                );
                self.grip_press(slot, Press::Down, corner, start);
                let target = self.map.borrow().span(at, size);
                if let Some(target) = target {
                    let point = NSPoint::new(
                        target.origin.x + target.size.width - 8.0,
                        target.origin.y + 8.0,
                    );
                    self.grip_press(slot, Press::Moved, point, 0.1);
                }
            }
            EditPose::Keys(slot, keys) => {
                self.focus_on(Focus::Tile(slot));
                for key in keys {
                    self.press_key(*key);
                }
            }
            EditPose::Rename(index) => self.start_rename(index),
            _ => {}
        }
    }
}

/// Where a tile dragged is drawn: where the pointer holds it.
fn floating(d: &Drag) -> NSRect {
    NSRect::new(
        NSPoint::new(
            (d.pointer.x - d.grab.0).round(),
            (d.pointer.y - d.grab.1).round(),
        ),
        d.home.size,
    )
}

fn identity() -> CATransform3D {
    CATransform3D {
        m11: 1.0,
        m12: 0.0,
        m13: 0.0,
        m14: 0.0,
        m21: 0.0,
        m22: 1.0,
        m23: 0.0,
        m24: 0.0,
        m31: 0.0,
        m32: 0.0,
        m33: 1.0,
        m34: 0.0,
        m41: 0.0,
        m42: 0.0,
        m43: 0.0,
        m44: 1.0,
    }
}

/// A tile lifted: a little bigger about its middle, a little up, leaning
/// `lean` radians.
fn lifted(layer: &CALayer, lean: f64) -> CATransform3D {
    let size = layer.bounds().size;
    let anchor = layer.anchorPoint();
    let position = layer.position();
    let middle = NSPoint::new(
        position.x + (0.5 - anchor.x) * size.width,
        position.y + (0.5 - anchor.y) * size.height,
    );
    let mut transform = opening::turned(
        (drag::LIFT_SCALE, drag::LIFT_SCALE),
        lean,
        middle,
        NSPoint::new(position.x, position.y),
    );
    transform.m42 += RISE as CGFloat;
    transform
}

/// A tile let go at `frame` squashes as it lands, from its lift, about
/// its middle; its transform back to none.
fn play_squash(layer: &CALayer, frame: NSRect) {
    let anchor = layer.anchorPoint();
    let size = frame.size;
    let pivot = NSPoint::new(
        frame.origin.x + anchor.x * size.width,
        frame.origin.y + anchor.y * size.height,
    );
    let middle = NSPoint::new(
        frame.origin.x + size.width / 2.0,
        frame.origin.y + size.height / 2.0,
    );
    let at = |values: &[f64; 4], u: f64| {
        let times = [0.0, 0.35, 0.7, 1.0];
        for i in 1..4 {
            if u <= times[i] {
                let k = (u - times[i - 1]) / (times[i] - times[i - 1]);
                let k = k * k * (3.0 - 2.0 * k);
                return values[i - 1] + (values[i] - values[i - 1]) * k;
            }
        }
        values[3]
    };
    let frames: Vec<CATransform3D> = crate::ui::design::keyframes::sample_with(SQUASH, |t| {
        let u = (t / SQUASH).clamp(0.0, 1.0);
        opening::transform((at(&SQUASH_X, u), at(&SQUASH_Y, u)), middle, pivot)
    });
    skin::quietly(|| layer.setTransform(identity()));
    crate::ui::design::keyframes::play_transforms(layer, &frames, SQUASH);
}
