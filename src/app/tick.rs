//! The tick: signals, modules, the creature, the windows, the cadence.
//!
//! One tick, in order: find the room the creature has on its display;
//! handle what the user did since the last tick; poll the modules and apply
//! a new setup; tell the creature what the modules express; run the
//! behaviour over the time elapsed and show it in its windows; draw again
//! the menu, the Settings page and the pocket if a module changed them; then
//! pick the pace of the next tick.

use std::rc::Rc;
use std::time::{Duration, Instant};

use glam::DVec2;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::behavior::{Attention, Overhead, ToyView, World};
use crate::creature::scene::{CreatureScene, HidePhase, SceneActivity, ToyKind};
use crate::render::Quality;
use crate::ui::creature_view;
use crate::ui::creature_window::CreatureWindow;
use crate::ui::cursor;
use crate::ui::design::motion;
use crate::ui::displays::{self, Display};
use crate::ui::frame_link::Frame;
use crate::ui::touch::Touch;

use super::alert::{self, Tap};
use super::cadence::{self, Limits, Pace};
use super::core::Core;
use super::expression::Stage;
use super::signals::Signal;
use crate::creature::kind::ToyPlay;

/// How near the pointer keeps the tick on the display's frames, meters.
const POINTER_NEAR: f64 = 2.0;

/// How long the displays asked are taken as they are.
const DISPLAYS_EVERY: Duration = Duration::from_secs(1);

/// The creature's display this tick, and the room it has there.
struct Room {
    displays: Rc<[Display]>,
    home: Display,
    world: World,
}

impl Core {
    /// One tick, called by the timer or, with `frame`, for a frame the
    /// display is about to show.
    pub(crate) fn tick(&mut self, frame: Option<Frame>) {
        if self.quitting {
            return;
        }
        let this_tick = Instant::now();
        let on_clock = this_tick
            .saturating_duration_since(self.last_tick)
            .as_secs_f64();
        self.last_tick = this_tick;
        // From one frame to the next, the time between the moments they
        // show: exactly one period a picture, however late the call came.
        let shows = frame.map(|frame| frame.target);
        let elapsed = cadence::elapsed(on_clock, self.last_frame.zip(shows));
        self.last_frame = shows;

        let room = self.room();
        let signals: Vec<Signal> = self.inbox.take().collect();
        // The cards a page added this tick, one by one: only these turn
        // their module on (a new pocket copied, or one reset, adds none).
        let asked = super::pocket::cards_asked(signals.iter().filter_map(|signal| match signal {
            Signal::Module { input, .. } => Some(input),
            _ => None,
        }));
        for signal in signals {
            self.handle(signal, room.as_ref());
            if self.quitting {
                return;
            }
        }

        self.gather_survey();
        self.each_module(|module, host| module.poll(host, this_tick));
        if let Some(setup) = self.pending_setup.take() {
            let added: Vec<_> = setup
                .pocket
                .added_since(&self.setup.pocket)
                .into_iter()
                .filter(|card| asked.contains(card))
                .collect();
            super::setup::apply(self, setup);
            self.turn_on_modules_of(&added);
        }
        self.refresh_conversation();
        self.serve_requests();
        // A move to Applications that worked: the copy opens.
        if self.quitting {
            return;
        }
        self.serve_carry();
        self.express();
        self.refresh_glances();
        self.tend_welcome();

        let pace = match &room {
            Some(room) => self.animate(elapsed, room),
            None => Pace {
                calm: false,
                seen: false,
                busy: false,
                moving: false,
            },
        };
        self.redraw();
        self.detail.follow_pointer();
        self.pocket.follow_pointer();
        let home = room.as_ref().map(|room| &room.home);
        let limits = Limits {
            display_hz: home.map_or(0.0, |home| home.hz),
            spare: self.stage.sparing() || self.stage.quality() == Quality::Battery,
        };
        self.ticker
            .set(self.main_thread, cadence::cadence(pace, limits), home);
    }

    /// The display the creature's body is on and its room there; the
    /// ground moved when that display's floor is not the one it stood on.
    fn room(&mut self) -> Option<Room> {
        let displays = self.displays();
        let body = self.body_on_screen();
        let centre = NSPoint::new(
            body.origin.x + body.size.width / 2.0,
            body.origin.y + body.size.height / 2.0,
        );
        // Hidden, its display is the one whose edge it peeks at; out of
        // sight during the welcome or on its way in, its spot's.
        let away = self.creature.hiding().is_some()
            || self.creature.is_backstage()
            || self.creature.is_arriving();
        let centre = if away {
            let at = self.creature.home_point();
            NSPoint::new(at.x, self.floor + at.y)
        } else {
            centre
        };
        let home = displays::home_of(centre, &displays)?;
        // On the welcome's last step it stands on the drawing: its floor
        // and its room are the drawing's.
        let staged = self.stage_room();
        let floor = staged.map_or(home.visible.origin.y, |(floor, _)| floor);
        if floor != self.floor {
            self.creature.shift_ground(floor - self.floor);
            self.floor = floor;
        }
        let body = self.body_on_screen();
        let visible = home.visible;
        let world = match staged {
            Some((_, world)) => world,
            None => World::for_area(
                visible.origin.x,
                visible.origin.x + visible.size.width,
                visible.size.height,
                self.creature.footprint(),
            )
            .with_openings(displays::openings(&home, body, &displays)),
        };
        Some(Room {
            displays,
            home,
            world,
        })
    }

    /// The displays, asked again when the last answer is a second old: they
    /// rarely change, and a second late is unseen.
    pub(crate) fn displays(&mut self) -> Rc<[Display]> {
        let asked = Instant::now();
        match &self.displays {
            Some((at, known)) if asked.saturating_duration_since(*at) < DISPLAYS_EVERY => {
                Rc::clone(known)
            }
            _ => {
                let known: Rc<[Display]> = displays::current(self.main_thread).into();
                self.displays = Some((asked, Rc::clone(&known)));
                known
            }
        }
    }

    /// The creature's body box on screen, from the behaviour.
    fn body_on_screen(&self) -> NSRect {
        let footprint = self.creature.footprint();
        let at = self.creature.position();
        let body = footprint.body;
        NSRect::new(
            NSPoint::new(at.x + body.x, self.floor + at.y + body.y),
            NSSize::new(body.width, body.height),
        )
    }

    fn handle(&mut self, signal: Signal, room: Option<&Room>) {
        match signal {
            Signal::Touch(touch) => self.touched(touch),
            Signal::Drag(event) => self.dragged(event),
            Signal::Toy(toy) => {
                let Some(room) = room else {
                    return;
                };
                // Not while it is out of sight for the welcome, or coming in.
                if self.creature.is_backstage() || self.creature.is_arriving() {
                    return;
                }
                let _ = match toy.play {
                    ToyPlay::Dish => self.creature.serve_dish(&room.world),
                    ToyPlay::Marble => self.creature.roll_ball(&room.world, toy.look),
                    ToyPlay::Hiccup => self.creature.hiccup(),
                };
            }
            Signal::Module { module, input } => {
                let setup = module == super::host::SETUP_MODULE;
                // The pocket's edit mode: the core's, not the module's.
                if setup && input.key.id == crate::module::pocket::edit::key::EDIT_MODE {
                    self.edit_mode(&input.value);
                    return;
                }
                // A stand-in's button in the pocket: the core's, never
                // the module's.
                if super::pocket::fix::is_fix(input.key.id) {
                    self.fix_card(module, input.key);
                    return;
                }
                let again = setup && input.key == super::welcome::AGAIN;
                self.input(module, input);
                if again {
                    self.run_welcome();
                }
            }
            Signal::OpenDetail(place) => self.open_detail(place),
            Signal::OpenSettingsOf(module) => self.open_settings_of(module),
            Signal::CloseDetail => {
                self.pause_welcome();
                self.pocket.hide();
                self.detail.hide();
            }
            Signal::Escape => {
                if self.pocket.is_visible() {
                    // A card's panel first, then the pocket.
                    if !self.pocket.escape() {
                        self.pocket.hide();
                    }
                } else if !self.detail.escape() {
                    self.pause_welcome();
                    self.detail.hide();
                }
            }
            Signal::FocusLost => {
                if !self.pocket.is_key() && !self.menu.is_open() {
                    // Edited, it stays out until Done: a click elsewhere
                    // only nudges it (not macOS asking for the access of
                    // a card just put).
                    if self.pocket.is_editing() {
                        self.pocket.focus_lost();
                    } else {
                        self.pocket.hide();
                    }
                }
                if !self.detail.is_key() && !self.menu.is_open() && !self.welcome_keeps_window() {
                    self.detail.hide();
                }
            }
            Signal::Hush => self.hush(),
            Signal::Ask(text) => self.ask(text),
            Signal::Summon => self.summon(),
            Signal::TalkShortcut => self.talk_shortcut(),
            Signal::NewTalk => self.new_talk(),
            Signal::Reply(key) => self.reply(key),
            Signal::Welcome(act) => self.welcome_act(act),
            Signal::Hide(length) => {
                if let Some(room) = room {
                    self.hide_asked(length, &room.world);
                }
            }
            Signal::ComeBack => self.come_back(),
            Signal::Quit => self.quit(),
        }
    }

    /// The pocket's edit mode asked for (`Value::Press`: the creature's
    /// menu, the button of Settings › Pocket) or ended (`Value::Set(false)`,
    /// from the pocket: drawn as it shows again).
    fn edit_mode(&mut self, value: &crate::module::Value) {
        match value {
            crate::module::Value::Press => {
                if self.creature.is_hidden() {
                    self.come_back();
                }
                self.open_pocket(super::core::Opening::Edit);
            }
            crate::module::Value::Set(false) if self.pocket.is_visible() => {
                let _ = self.render_pocket();
            }
            _ => {}
        }
    }

    fn touched(&mut self, touch: Touch) {
        match touch {
            // A click opens the pocket, a second one (or one while the
            // detail view is open) closes what is open; an alert out over
            // its head is seen first (`alert::tap`).
            Touch::Tap => {
                if self.creature.is_hidden() {
                    // A click on its peek calls it back.
                    self.come_back();
                    return;
                }
                // Out on the welcome's last step: its pocket opens over it,
                // or closes, the welcome staying.
                if self.out_in_welcome() {
                    if self.pocket.is_visible() {
                        self.pocket.hide();
                    } else {
                        self.open_pocket(super::core::Opening::Cards);
                    }
                    return;
                }
                if self.welcome_tap() {
                    return;
                }
                match alert::tap(
                    self.expression.alert_out(),
                    self.pocket.is_editing(),
                    self.pocket.is_visible(),
                    self.detail.is_visible(),
                ) {
                    // The alert over its head is seen: the bubble goes,
                    // and the pocket stays shut this once.
                    Tap::Seen => self.alert_seen(),
                    // Edited: Done ends it, a click on the creature nudges.
                    Tap::NudgePocket => self.pocket.nudge(),
                    Tap::ClosePocket => self.pocket.hide(),
                    Tap::CloseDetail => self.detail.hide(),
                    Tap::OpenPocket => self.open_pocket(super::core::Opening::Cards),
                }
            }
            // Carried off, the jelly puts its cards back in its pocket;
            // while the pocket is edited it stays put and the pocket
            // nudges (Done ends the edit mode, nothing else).
            Touch::Lift => {
                if self.pocket.is_editing() {
                    self.pocket.nudge();
                    return;
                }
                self.pocket.hide();
                self.creature.lift();
            }
            Touch::CarryTo { x, y } => self.creature.carry_to(x, y - self.floor),
            Touch::Drop => self.creature.let_go(),
            Touch::Rub(distance) => self.creature.rub(distance),
            Touch::Wipe(distance) => self.creature.wipe_suds(distance),
            Touch::TapSuds => self.creature.tap_suds(),
            Touch::TapHeld => self.held_tapped(),
            // The window starts the drag itself and tells of it after.
            Touch::Pull => {}
        }
    }

    /// What the modules expressed since the last tick, told to the creature.
    fn express(&mut self) {
        for gesture in self.gestures.drain(..) {
            self.creature.react(gesture.reaction());
        }
        let change = self.stances.settle();
        for reaction in change.reactions {
            self.creature.react(reaction);
        }
        if let Some(away) = change.away {
            self.creature.set_away(away);
        }
    }

    /// The behaviour over `elapsed` seconds, shown in the windows; the pace
    /// the next tick should keep.
    fn animate(&mut self, elapsed: f64, room: &Room) -> Pace {
        let floor = self.floor;
        if self.creature.is_carried()
            && let Some(origin) = self.windows.body.carry_origin()
        {
            self.creature.carry_to(origin.x, origin.y - floor);
        }
        let pointer = cursor::location();
        // Out of sight for a game, it does not peek out at the pointer.
        let sees = !self.vanished();
        self.creature
            .see_pointer(sees.then(|| DVec2::new(pointer.x, pointer.y - floor)));
        let attention = Attention {
            // It stays put too while something is held out to it, or
            // taken from it.
            panel_open: self.detail.is_visible()
                || self.pocket.is_visible()
                || self.windows.body.is_drag_over()
                || self.windows.body.is_giving(),
            // Thinking over an answer: the dots over its head.
            working: self.talking.conversation().is_some_and(|c| c.thinking),
            waiting: false,
            // The sky's night (21 h to 6 h): a plant droops a little.
            night: crate::ui::design::SkyPhase::now() == crate::ui::design::SkyPhase::Night,
        };
        self.creature.set_reduced_motion(motion::reduced());
        self.creature.set_meeting_soon(self.meeting_soon());
        let (steps, each) = cadence::steps(elapsed);
        for _ in 0..steps {
            self.creature.tick(each, &room.world, attention);
        }
        self.tend_call(&room.world);
        self.tend_hiding();
        self.tend_swap();
        let hiding = self.creature.hiding();
        // Tucked away for a game: nothing of it on screen, nothing drawn.
        let vanished = self.vanished();
        // Out of sight for the welcome, or on its way in after it.
        let offstage = self.creature.is_backstage() || self.creature.is_arriving();
        let cut = self.creature.cut_edge();

        let footprint = *self.creature.footprint();
        let at = self.creature.position();
        let origin = NSPoint::new(at.x, floor + at.y);
        let canvas = footprint.canvas();
        let frame = NSRect::new(
            NSPoint::new(origin.x, origin.y - footprint.pad),
            NSSize::new(canvas.x, canvas.y),
        );

        let mut overhead = self.creature.overhead(attention);
        // The bubble shows the dots of the answer coming: not twice.
        if self.expression.is_typing() && matches!(overhead, Overhead::Working { .. }) {
            overhead = Overhead::Nothing;
        }
        if motion::reduced() {
            overhead = overhead.frozen();
        }
        let scene = self.creature.scene(attention);
        let ran = f64::from(steps) * each;
        let props = self.creature.props();
        // Its body moves or plays something, a toy rolls, comes or goes: 60
        // pictures a second, and for a moment after, while a landing's
        // squash and its springs settle. A toy lying there is rest.
        let moves = scene_moves(&scene)
            || self.creature.is_carried()
            || self.creature.is_peeking()
            || self.creature.is_arriving()
            || props_move(&self.last_props, &props)
            || self.cursor_hold.is_holding();
        self.last_props.clone_from(&props);
        self.still_for = if moves { 0.0 } else { self.still_for + ran };
        let moving = self.still_for < cadence::SETTLE;
        // In the user's hand, and as long after: every tick draws, even
        // when sparing the Mac.
        let held = in_hand(&scene) || self.creature.is_carried() || self.cursor_hold.is_holding();
        self.free_for = if held { 0.0 } else { self.free_for + ran };
        self.stage.set_tempo(creature_view::Tempo {
            tick: self.ticker.interval() as f32,
            hand: self.free_for < cadence::SETTLE,
            spare: self.stage.sparing(),
        });
        self.stage.update(ran, &scene);
        // Never over a call: the answer waits for its end.
        let can_answer = !self.creature.is_carried()
            && !self.stances.is_quiet()
            && hiding.is_none()
            && !offstage
            && !self.pocket.is_visible()
            && !self.detail.is_visible()
            && !self.menu.is_open();
        let stage = Stage {
            free: self.stage_free(scene.activity),
            // Hearts, z's, dots or a `!` over its head: the creature's own first.
            head_clear: overhead == Overhead::Nothing,
            head: self.head(),
            screen: room.home.visible,
            can_answer,
            // The same. Whether the user is there is its module's to
            // say (it lets go of the alert while they are away): a still
            // keyboard alone does not take a bubble back in.
            can_alert: can_answer,
        };
        // Offstage too, where nothing shows (`stage.free`): a pebble cut
        // short by going there was not seen.
        let badge = self.glance_badge(&stage).filter(|_| !offstage);

        let sparing = self.stage.sparing() || self.stage.quality() == Quality::Battery;
        let windows = &mut self.windows;
        let (fitted, _) = displays::fit(frame, &room.home);
        // Hiding, peeking or coming in past an edge, its window stops at
        // the edge: what is past it is cut.
        let fitted = match cut {
            Some(edge) => super::hiding::cut_at(fitted, edge, room.home.visible),
            None => fitted,
        };
        // Drawn on every tick, the picture also moves by the fraction of
        // a point its window cannot.
        let fine = moving && (!sparing || self.free_for < cadence::SETTLE);
        if vanished {
            // Clear: no peek at the edge, no click caught, no frame drawn;
            // unveiled afresh as it comes back. Its window stays ordered
            // in: one ordered out and in again stays on the space it came
            // back on, and no longer follows the user to the others.
            windows.body.set_touchable(false);
            windows.body.set_opacity(0.0);
        } else {
            windows.body.place(fitted, origin, fine);
            windows.body.set_opacity(self.creature.opacity());
            windows.body.set_touchable(!offstage);
            let body_fresh = !windows.body.is_shown();
            if body_fresh {
                windows.body.prime();
            }
            windows
                .body
                .show_creature(&mut self.stage, &scene, overhead, badge.as_ref());
            if body_fresh {
                windows.body.front();
            }
        }

        let spills = (hiding.is_none() && !offstage)
            .then(|| displays::neighbour_of(frame, &room.home, &room.displays))
            .flatten();
        match spills {
            Some(next) => {
                let (over, _) = displays::fit(frame, &next);
                windows.spill.place(over, origin, fine);
                let fresh = !windows.spill.is_shown();
                if fresh {
                    windows.spill.prime();
                }
                windows
                    .spill
                    .show_creature(&mut self.stage, &scene, overhead, badge.as_ref());
                if fresh {
                    windows.spill.front();
                }
            }
            None => {
                if windows.spill.is_shown() {
                    windows.spill.hide();
                }
            }
        }

        let free = |foam: bool| {
            props
                .iter()
                .find(|view| !view.held && matches!(view.kind, ToyKind::Foam { .. }) == foam)
                .copied()
        };
        // Nothing of it on screen for a game: its toys neither.
        let (toy, pile) = if vanished {
            (None, None)
        } else {
            (free(false), free(true))
        };
        if pile.is_some() && !windows.suds.is_shown() {
            windows.suds_floor = floor;
        }
        let size = footprint.size;
        let toy_fresh = show_toy(&windows.prop, &self.stage, toy, floor, size);
        let pile_fresh = show_toy(&windows.suds, &self.stage, pile, windows.suds_floor, size);
        // The jelly stays in front of its toys.
        if toy_fresh || pile_fresh {
            windows.body.front();
        }

        match self.creature.captured_pointer() {
            Some(held) => self
                .cursor_hold
                .keep_at(self.main_thread, NSPoint::new(held.x, held.y + floor)),
            None => {
                if self.cursor_hold.is_holding() {
                    self.cursor_hold.free();
                }
            }
        }

        let stage = Stage {
            head: self.head(),
            ..stage
        };
        self.speak(&stage);

        let middle = DVec2::new(
            origin.x + footprint.body.x + footprint.body.width / 2.0,
            origin.y + footprint.body.y + footprint.body.height / 2.0,
        );
        let near = DVec2::new(pointer.x, pointer.y).distance(middle)
            < POINTER_NEAR * footprint.points_per_meter;
        let windows = &self.windows;
        // Out of sight backstage, nothing of it shows.
        let seen = self.creature.opacity() > 0.0
            && [&windows.body, &windows.spill]
                .iter()
                .any(|window| window.is_shown() && !window.is_occluded());
        Pace {
            calm: vanished || creature_view::calm(&scene),
            seen,
            moving: moving && !vanished,
            busy: !vanished
                && (moving
                    || self.creature.is_carried()
                    || scene.activity == SceneActivity::Falling
                    || matches!(hiding, Some((_, phase)) if phase != HidePhase::Peeking)
                    || self.creature.is_peeking()
                    || self.creature.is_arriving()
                    || scene.reaction.is_some()
                    || !props.is_empty()
                    || near
                    || self.cursor_hold.is_holding()
                    || windows.body.held_busy()
                    || windows.body.is_drag_over()
                    || self.detail.is_visible()
                    || self.pocket.is_visible()
                    || self.menu.is_open()),
        }
    }

    /// The menu, the Settings page and the pocket, drawn again where a
    /// module changed them.
    fn redraw(&mut self) {
        if self.slots.iter().any(|slot| slot.dirty.menu) {
            self.refresh_menu();
        }
        self.tend_menu_bar();
        if self.slots.iter().any(|slot| slot.dirty.settings) {
            if !self.detail.is_visible() {
                // Opening it draws the page anew.
                for slot in &mut self.slots {
                    slot.dirty.settings = false;
                }
            } else if !self.detail.settings().is_editing() {
                self.render_settings();
            }
        }
        if self.slots.iter().any(|slot| slot.dirty.cards) {
            // The pocket's page shows the cards' readings in its miniature.
            let page = self.detail.settings();
            if self.detail.is_visible()
                && page
                    .core_pane()
                    .is_some_and(crate::module::CorePane::is_pocket)
                && !page.is_editing()
            {
                let sections: Vec<Vec<crate::module::Section>> = self
                    .slots
                    .iter()
                    .map(|slot| slot.module.settings(&self.tr))
                    .collect();
                self.render_pocket_editor(&sections);
            }
            if self.pocket.is_visible() {
                let _ = self.render_pocket();
            } else {
                // Opening it draws the cards anew.
                for slot in &mut self.slots {
                    slot.dirty.cards = false;
                }
            }
        }
    }
}

/// How petted it must show to count as moving under the hand.
const PETTED: f32 = 0.01;

/// Whether `scene` shows the creature's body moving or playing something:
/// anything but standing, sleeping or sitting tucked at an edge, and there
/// a reaction, an antic or a hand petting it.
fn scene_moves(scene: &CreatureScene) -> bool {
    let at_rest = match scene.activity {
        SceneActivity::Idle | SceneActivity::Sleeping => true,
        // Going to hide and coming back move; peeking, it sits.
        SceneActivity::Hiding => scene
            .hide
            .is_none_or(|hide| hide.phase == HidePhase::Peeking),
        _ => false,
    };
    !at_rest || scene.reaction.is_some() || scene.antic.is_some() || scene.petting > PETTED
}

/// Whether `scene` shows the creature in the user's hand or just out of
/// it: carried, in the air (thrown, dropped, a pounce at the pointer), or
/// petted. What it does on its own (a walk, a reaction, a toy) is not.
fn in_hand(scene: &CreatureScene) -> bool {
    matches!(scene.activity, SceneActivity::Held | SceneActivity::Falling) || scene.petting > PETTED
}

/// How long a suds pile wobbles after it landed, seconds.
const PILE_WOBBLE: f64 = 1.0;

/// Whether the toys out move: one came, went or changed since `before`
/// (it rolls, falls, shrinks away, is taken in hand or put down, a bite or
/// a bubble of it goes), or a suds pile still wobbles from its landing. A
/// dish waiting and a pile drying are rest: nothing of them moves.
fn props_move(before: &[ToyView], now: &[ToyView]) -> bool {
    let changed =
        |a: &ToyView, b: &ToyView| ToyView { age: 0.0, ..*a } != ToyView { age: 0.0, ..*b };
    before.len() != now.len()
        || before.iter().zip(now).any(|(a, b)| changed(a, b))
        || now
            .iter()
            .any(|view| matches!(view.kind, ToyKind::Foam { .. }) && view.age < PILE_WOBBLE)
}

/// `view` in its own window, its bottom centre on `floor`, or the window
/// hidden without one. True when the window has just come on screen.
fn show_toy(
    window: &CreatureWindow,
    stage: &creature_view::CreatureStage,
    view: Option<ToyView>,
    floor: f64,
    size: f64,
) -> bool {
    let Some(view) = view else {
        if window.is_shown() {
            window.hide();
        }
        return false;
    };
    let footprint = window.footprint();
    window.move_to(view.x - footprint.origin.x, floor);
    let fresh = !window.is_shown();
    if fresh {
        window.prime();
    }
    window.show_prop(stage, &view, size);
    if fresh {
        window.front();
    }
    fresh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creature::scene::{Antic, HideEdge, SceneHide};

    fn doing(activity: SceneActivity) -> CreatureScene {
        CreatureScene {
            activity,
            ..CreatureScene::default()
        }
    }

    #[test]
    fn standing_sleeping_and_peeking_are_rest_the_other_activities_move() {
        assert!(!scene_moves(&doing(SceneActivity::Idle)));
        assert!(!scene_moves(&doing(SceneActivity::Sleeping)));
        for activity in [
            SceneActivity::Walking,
            SceneActivity::Held,
            SceneActivity::Falling,
            SceneActivity::Clinging,
            SceneActivity::Eating,
            SceneActivity::Chasing,
            SceneActivity::Hunting,
            SceneActivity::Hiccuping,
            SceneActivity::Rolling,
            SceneActivity::ChasingHoop,
            SceneActivity::Playing,
        ] {
            assert!(scene_moves(&doing(activity)), "{activity:?}");
        }
        let hiding = |phase| CreatureScene {
            hide: Some(SceneHide {
                edge: HideEdge::Right,
                phase,
                time: 0.0,
                peek: 0.0,
                quiet: false,
            }),
            ..doing(SceneActivity::Hiding)
        };
        assert!(!scene_moves(&hiding(HidePhase::Peeking)));
        assert!(scene_moves(&hiding(HidePhase::Leaving)));
        assert!(scene_moves(&hiding(HidePhase::Returning)));
    }

    #[test]
    fn carried_in_the_air_and_petted_it_is_in_the_hand_a_walk_is_its_own() {
        assert!(in_hand(&doing(SceneActivity::Held)));
        assert!(in_hand(&doing(SceneActivity::Falling)));
        let petted = CreatureScene {
            petting: 0.4,
            ..CreatureScene::default()
        };
        assert!(in_hand(&petted));
        for activity in [
            SceneActivity::Idle,
            SceneActivity::Sleeping,
            SceneActivity::Walking,
            SceneActivity::Eating,
            SceneActivity::Rolling,
            SceneActivity::Playing,
        ] {
            assert!(!in_hand(&doing(activity)), "{activity:?}");
        }
    }

    #[test]
    fn a_toy_lying_there_is_rest_one_that_rolls_comes_or_goes_moves() {
        use crate::creature::scene::ToyLook;
        let toy = |kind, x: f64, age: f64| ToyView {
            kind,
            x,
            y: 0.0,
            spin: 0.0,
            scale: 1.0,
            held: false,
            age,
        };
        let dish = toy(ToyKind::Dish { berries: 3 }, 300.0, 0.0);
        let pile = |age| toy(ToyKind::Foam { left: 5 }, 200.0, age);
        assert!(!props_move(&[], &[]));
        // The dish waits; the pile dries for two minutes, older each tick.
        assert!(!props_move(&[dish], &[dish]));
        assert!(!props_move(&[pile(30.0)], &[pile(30.1)]));
        assert!(!props_move(&[dish, pile(30.0)], &[dish, pile(30.1)]));
        // Out, gone, a bite taken, a bubble burst.
        assert!(props_move(&[], &[dish]));
        assert!(props_move(&[dish], &[]));
        let bitten = toy(ToyKind::Dish { berries: 2 }, 300.0, 0.0);
        assert!(props_move(&[dish], &[bitten]));
        let burst = toy(ToyKind::Foam { left: 4 }, 200.0, 30.1);
        assert!(props_move(&[pile(30.0)], &[burst]));
        // The pile just landed and wobbles.
        assert!(props_move(&[pile(0.4)], &[pile(0.5)]));
        // The marble rolls, falls, shrinks away, is picked up.
        let marble = toy(
            ToyKind::Marble {
                look: ToyLook::Marble,
            },
            300.0,
            0.0,
        );
        assert!(!props_move(&[marble], &[marble]));
        for moved in [
            ToyView { x: 301.0, ..marble },
            ToyView { y: 4.0, ..marble },
            ToyView {
                spin: 0.1,
                ..marble
            },
            ToyView {
                scale: 0.9,
                ..marble
            },
            ToyView {
                held: true,
                ..marble
            },
        ] {
            assert!(props_move(&[marble], &[moved]), "{moved:?}");
        }
    }

    #[test]
    fn an_antic_and_a_petting_hand_move_it_where_it_stands() {
        let antic = CreatureScene {
            antic: Some(Antic::Hop),
            ..CreatureScene::default()
        };
        assert!(scene_moves(&antic));
        let petted = CreatureScene {
            petting: 0.4,
            ..CreatureScene::default()
        };
        assert!(scene_moves(&petted));
        // The last of a glow that fades for ever is not one.
        let faded = CreatureScene {
            petting: 0.001,
            ..CreatureScene::default()
        };
        assert!(!scene_moves(&faded));
    }
}
