//! The creature's windows: its body, the part of it spilling over the next
//! display, a toy lying free, the suds pile. Each is a floating panel that
//! lets clicks through outside the creature.
//!
//! Coordinates: a window's *origin* is the bottom-left corner of its
//! footprint's window on screen (y up), where the behaviour's `x` and `y`
//! put it. The panel itself is the footprint's canvas, `pad` points taller
//! downwards, and may be moved to stay whole on one display: the *shift*
//! is the origin minus the panel's corner, and everything is drawn that far
//! off the corner so it stays where it belongs on screen. A window sits on
//! whole points: while the creature moves, the shift also carries the
//! fraction of a point the window dropped (`CreatureWindow::place`).

use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use block2::RcBlock;
use glam::DVec2;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSCursor, NSDragOperation, NSDraggingContext, NSDraggingDestination,
    NSDraggingFormation, NSDraggingInfo, NSDraggingItem, NSDraggingSession, NSDraggingSource,
    NSEvent, NSEventModifierFlags, NSGraphicsContext, NSImage, NSPanel, NSPasteboardWriting,
    NSTrackingArea, NSTrackingAreaOptions, NSView, NSWindowOcclusionState,
};
use objc2_core_graphics::CGContext;
use objc2_foundation::{
    NSMutableArray, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL,
};

use crate::behavior::{Overhead, TOY_PAD, TOY_WINDOW, ToyView};
use crate::creature::footprint::{Footprint, Rect};
use crate::creature::scene::CreatureScene;
use crate::module::carry::{Carry, Catcher, Dropped, Given};
use crate::ui::creature_view::{self, Capture, CreatureStage, FrameStats, LiveView, Share, Shown};
use crate::ui::design::thought::Badge;
use crate::ui::drag::{self, DragEvent, Flight};
use crate::ui::held::{self, Anim, HeldView, Look};
use crate::ui::touch::{Surface, Touch, TouchTracker};
use crate::ui::{cursor, floating, privacy};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The creature itself: taps, carries, rubs, the menu.
    Body,
    /// The creature's part over the next display: drawn, never touched.
    Spill,
    /// A dish or a marble lying free: drawn, never touched.
    Prop,
    /// The suds pile: wiped and tapped.
    Suds,
}

impl Role {
    fn surface(self) -> Option<Surface> {
        match self {
            Role::Body => Some(Surface::Body),
            Role::Suds => Some(Surface::Suds),
            Role::Spill | Role::Prop => None,
        }
    }

    fn draws_creature(self) -> bool {
        matches!(self, Role::Body | Role::Spill)
    }
}

pub struct Handlers {
    pub touch: Rc<dyn Fn(Touch)>,
    /// Right click or Control-click on the body: the body rect on screen and the pointer.
    pub menu: Rc<dyn Fn(NSRect, NSPoint)>,
    /// A drag over the body, a drop on it, what it holds dragged out.
    pub drag: Rc<dyn Fn(DragEvent)>,
}

/// How far round the creature a drag in the air already counts as on it,
/// points: a file is aimed less finely than a click.
const DRAG_MARGIN: f64 = 12.0;
/// How long after a drop what it then holds flies from where it fell,
/// seconds.
const DROP_FRESH: f64 = 3.0;
/// The most files of a drag out that show a sheet; the others go bare.
const DRAG_IMAGES: usize = held::SHEETS;

/// What a change of what the creature holds was ([`CreatureWindow::set_carry`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carried {
    /// Nothing to act: the same lot, one restored, one let go from a menu.
    Same,
    /// This many more, just dropped on it: they fly to it.
    Caught(usize),
    /// Fewer, right after a drag out that something took.
    Given,
}

/// What the creature holds, in its window.
struct Held {
    carry: Carry,
    look: Rc<Look>,
    anim: Option<Anim>,
    /// Where it is held now (window points), catching up with the hand,
    /// and when it last moved (seconds of the window's clock).
    at: Option<DVec2>,
    moved: f64,
    /// The side it holds on, 1 facing right, -1 left, between the two
    /// while it turns round (`held::turn`); none before it was first drawn.
    side: Option<f64>,
    /// How big it is drawn at rest (its style's), for the pointer's target.
    scale: f64,
    view: Retained<HeldView>,
    /// Dragged out: the drag's pictures show it, not the window.
    hidden: bool,
    /// The pointer is on it: it is held out a little, `offer` of the way
    /// (0 .. 1).
    hover: bool,
    offer: f64,
    /// It still moves.
    busy: bool,
}

/// The suds pile's hit box in its window, meters: a little past the foam's
/// 0.22 m across, as tall as the pile stands.
const SUDS_HIT: (f64, f64) = (0.30, 0.22);

/// Everything one window keeps between ticks.
pub struct HostState {
    role: Role,
    footprint: Footprint,
    tracker: TouchTracker,
    /// The origin minus the panel's corner (see the module docs).
    shift: (f64, f64),
    /// The frame and the origin it was last placed at.
    placed: Option<(NSRect, NSPoint)>,
    handlers: Option<Handlers>,
    /// Metal's drawing, once the renderer is ready.
    live: Option<Box<LiveView>>,
    /// The stage's generation `live` draws (`CreatureStage::generation`).
    generation: u64,
    /// No Metal here (no device, no creature, or drawing failed): the
    /// placeholder is drawn instead.
    no_metal: bool,
    /// Draw on the next show even though the window is not visible yet.
    primed: bool,
    /// Coming into sight, it stays see-through until a frame drawn since
    /// has reached the screen (see [`unveil`]).
    veil: Option<Veil>,
    /// What was shown last, kept to redraw the overhead pebble and to reuse
    /// its frame's buffers.
    shown: Option<Box<Shown>>,
    /// Counted frames, for the live check.
    stats: Option<Arc<FrameStats>>,
    /// It may be touched (not while it waits out of sight during the
    /// welcome, nor on its way in after it).
    touchable: bool,
    /// A module takes what is dropped on it, and what of it.
    catching: Option<Catcher>,
    /// What it holds, drawn on it.
    held: Option<Held>,
    /// A drag is over its body now.
    over: bool,
    /// What it holds is being dragged out, and the files that drag took.
    giving: bool,
    giving_files: Vec<std::path::PathBuf>,
    /// How many things the drag over it carries, counted as it came.
    over_count: usize,
    /// A drag in the air, seen before it comes over the window.
    flight: Flight,
    /// Where the last drop fell (window points) and when.
    dropped: Option<(DVec2, f64)>,
    /// When a drag out of what it held last ended with something taking it.
    gave: Option<f64>,
    /// The window's clock starts here.
    born: Instant,
    /// What VoiceOver reads after its name: the glance's words.
    value: String,
}

define_class!(
    /// The content view of a creature window: takes its mouse events and
    /// draws the placeholder and the overhead pebble; Metal draws in a
    /// subview that lets every event through.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleCreatureHost"]
    #[ivars = RefCell<HostState>]
    pub struct CreatureHost;

    unsafe impl NSObjectProtocol for CreatureHost {}

    unsafe impl NSDraggingDestination for CreatureHost {
        #[unsafe(method(draggingEntered:))]
        fn drag_entered(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            self.drag_over(sender)
        }

        #[unsafe(method(draggingUpdated:))]
        fn drag_updated(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            self.drag_over(sender)
        }

        #[unsafe(method(draggingExited:))]
        fn drag_exited(&self, _sender: Option<&ProtocolObject<dyn NSDraggingInfo>>) {
            self.drag_gone();
        }

        #[unsafe(method(draggingEnded:))]
        fn drag_done(&self, _sender: &ProtocolObject<dyn NSDraggingInfo>) {
            self.drag_gone();
        }

        // The creature moves under a still pointer: keep being asked.
        #[unsafe(method(wantsPeriodicDraggingUpdates))]
        fn drag_periodic(&self) -> bool {
            true
        }

        #[unsafe(method(prepareForDragOperation:))]
        fn drag_prepare(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            self.drag_answer(sender).is_some()
        }

        #[unsafe(method(performDragOperation:))]
        fn drag_perform(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            self.take_drop(sender)
        }
    }

    unsafe impl NSDraggingSource for CreatureHost {
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn pull_mask(
            &self,
            _session: &NSDraggingSession,
            context: NSDraggingContext,
        ) -> NSDragOperation {
            self.given_as(context)
        }

        /// Copy only: a key held as it drops (Command, kept down from
        /// the press that pulled the files) must not narrow that to
        /// nothing. With moves allowed the keys choose, as in the Finder.
        #[unsafe(method(ignoreModifierKeysForDraggingSession:))]
        fn pull_ignores_keys(&self, _session: &NSDraggingSession) -> bool {
            !self.movable()
        }

        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        fn pull_done(&self, _session: &NSDraggingSession, _at: NSPoint, operation: NSDragOperation) {
            self.pull_ended(operation);
        }
    }

    impl CreatureHost {
        #[unsafe(method(acceptsFirstMouse:))]
        fn first_click_counts(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, event: &NSEvent) {
            if event.modifierFlags().contains(NSEventModifierFlags::Control) {
                self.open_menu(event);
                return;
            }
            let Some(at) = self.on_screen(event) else {
                return;
            };
            let on_target = self.on_target(at);
            let origin = self.origin_on_screen();
            // On what it holds, or anywhere on it with Command: the press
            // takes that out instead of lifting it. A click stays what
            // it was there: on the lot, its list; elsewhere, a tap.
            let command = event.modifierFlags().contains(NSEventModifierFlags::Command);
            let on_held = self.on_held(at);
            let pulls = on_held || (command && on_target && self.holds());
            if let Ok(mut state) = self.ivars().try_borrow_mut() {
                if pulls {
                    state
                        .tracker
                        .press_held((at.x, at.y), (origin.x, origin.y), on_held);
                } else {
                    state.tracker.press((at.x, at.y), (origin.x, origin.y), on_target);
                }
            }
        }

        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, event: &NSEvent) {
            let Some(at) = self.on_screen(event) else {
                return;
            };
            let touches = match self.ivars().try_borrow_mut() {
                Ok(mut state) => match state.role.surface() {
                    Some(surface) => state.tracker.drag((at.x, at.y), surface),
                    None => Vec::new(),
                },
                Err(_) => return,
            };
            if touches.contains(&Touch::Lift) {
                let grip = NSCursor::closedHandCursor();
                grip.set();
            }
            if touches.contains(&Touch::Pull) {
                // The drag starts here, with this event: the core only
                // hears of it once it began.
                self.begin_pull(event);
                return;
            }
            self.send(&touches);
        }

        #[unsafe(method(mouseUp:))]
        fn released(&self, event: &NSEvent) {
            let Some(at) = self.on_screen(event) else {
                return;
            };
            let (touch, was_lifted) = match self.ivars().try_borrow_mut() {
                Ok(mut state) => {
                    let lifted = state.tracker.lifted();
                    let touch = match state.role.surface() {
                        Some(surface) => state.tracker.release((at.x, at.y), surface),
                        None => None,
                    };
                    (touch, lifted)
                }
                Err(_) => return,
            };
            if was_lifted {
                let plain = NSCursor::arrowCursor();
                plain.set();
            }
            self.send(touch.as_slice());
        }

        #[unsafe(method(mouseMoved:))]
        fn moved(&self, event: &NSEvent) {
            let Some(at) = self.on_screen(event) else {
                return;
            };
            let on_body = self.role() == Role::Body && self.on_target(at);
            let on_held = self.on_held(at);
            let (rub, was_on_held) = match self.ivars().try_borrow_mut() {
                Ok(mut state) => {
                    let was = state
                        .held
                        .as_mut()
                        .is_some_and(|held| std::mem::replace(&mut held.hover, on_held));
                    (state.tracker.hover((at.x, at.y), on_body), was)
                }
                Err(_) => return,
            };
            // An open hand over what it holds: it can be taken.
            if on_held {
                NSCursor::openHandCursor().set();
            } else if was_on_held {
                NSCursor::arrowCursor().set();
            }
            self.send(rub.as_slice());
        }

        #[unsafe(method(mouseExited:))]
        fn left(&self, _event: &NSEvent) {
            if let Ok(mut state) = self.ivars().try_borrow_mut() {
                state.tracker.hover((0.0, 0.0), false);
                if let Some(held) = state.held.as_mut() {
                    held.hover = false;
                }
            }
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_pressed(&self, event: &NSEvent) {
            self.open_menu(event);
        }

        #[unsafe(method(drawRect:))]
        fn redraw(&self, _area: NSRect) {
            self.paint();
        }

        // To VoiceOver the creature is a button: VO-Space opens its pocket
        // as a click does, the menu action (VO-Shift-M) opens its menu.
        #[unsafe(method(isAccessibilityElement))]
        fn accessibility_element(&self) -> bool {
            self.role() == Role::Body
        }

        #[unsafe(method(accessibilityRole))]
        fn accessibility_role(&self) -> *const NSString {
            // SAFETY: AppKit's accessibility role constants are immutable statics.
            unsafe { objc2_app_kit::NSAccessibilityButtonRole as *const NSString }
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            let body = self.role() == Role::Body;
            if body {
                self.send(&[Touch::Tap]);
            }
            body
        }

        #[unsafe(method(accessibilityPerformShowMenu))]
        fn accessibility_show_menu(&self) -> bool {
            self.show_menu_for_voiceover()
        }

        #[unsafe(method(updateTrackingAreas))]
        fn update_tracking_areas(&self) {
            // SAFETY: NSView's own implementation, called first as AppKit asks.
            let _: () = unsafe { msg_send![super(self), updateTrackingAreas] };
            self.track_pointer();
        }
    }
);

impl CreatureHost {
    /// The menu opened from VoiceOver: under the creature's middle.
    fn show_menu_for_voiceover(&self) -> bool {
        if self.role() != Role::Body {
            return false;
        }
        let body = self.body_on_screen();
        let middle = NSPoint::new(
            body.origin.x + body.size.width / 2.0,
            body.origin.y + body.size.height / 2.0,
        );
        let handler = self
            .ivars()
            .try_borrow()
            .ok()
            .and_then(|state| state.handlers.as_ref().map(|h| Rc::clone(&h.menu)));
        if let Some(handler) = handler {
            handler(body, middle);
        }
        true
    }
}

impl CreatureHost {
    fn new(mtm: MainThreadMarker, size: NSSize, state: HostState) -> Retained<Self> {
        let fresh = Self::alloc(mtm).set_ivars(RefCell::new(state));
        let bounds = NSRect::new(NSPoint::ZERO, size);
        // SAFETY: the designated initializer of NSView, sent once to this
        // new allocation.
        let host: Retained<Self> = unsafe { msg_send![super(fresh), initWithFrame: bounds] };
        host.track_pointer();
        host
    }

    fn state(&self) -> Ref<'_, HostState> {
        self.ivars().borrow()
    }

    fn state_mut(&self) -> RefMut<'_, HostState> {
        self.ivars().borrow_mut()
    }

    fn role(&self) -> Role {
        self.ivars()
            .try_borrow()
            .map_or(Role::Spill, |state| state.role)
    }

    /// One tracking area over the whole view, for moves, exits and the
    /// cursor, whether Wibble is active or not.
    fn track_pointer(&self) {
        for old in self.trackingAreas().iter() {
            self.removeTrackingArea(&old);
        }
        use NSTrackingAreaOptions as Track;
        let options = Track::MouseMoved
            | Track::MouseEnteredAndExited
            | Track::ActiveAlways
            | Track::InVisibleRect;
        let owner: &AnyObject = self;
        // SAFETY: `self` owns the area and outlives it (the view removes
        // its areas before adding new ones); no user info.
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                options,
                Some(owner),
                None,
            )
        };
        self.addTrackingArea(&area);
    }

    /// `event`'s point on screen (y up).
    fn on_screen(&self, event: &NSEvent) -> Option<NSPoint> {
        Some(
            self.window()?
                .convertPointToScreen(event.locationInWindow()),
        )
    }

    /// The footprint window's corner on screen.
    fn origin_on_screen(&self) -> NSPoint {
        let corner = self.window().map_or(NSPoint::ZERO, |w| w.frame().origin);
        let shift = self.ivars().try_borrow().map_or((0.0, 0.0), |s| s.shift);
        NSPoint::new(corner.x + shift.0, corner.y + shift.1)
    }

    /// Whether the screen point `at` is on what this window lets the user
    /// touch: the creature (its footprint's boxes, or a hand or the antenna
    /// where they swung out of them), or the suds pile.
    fn on_target(&self, at: NSPoint) -> bool {
        let origin = self.origin_on_screen();
        let p = DVec2::new(at.x - origin.x, at.y - origin.y);
        let Ok(state) = self.ivars().try_borrow() else {
            return false;
        };
        match state.role {
            Role::Body => {
                state.footprint.hits(p)
                    || state
                        .shown
                        .as_ref()
                        .is_some_and(|shown| creature_view::reaches(&shown.reach, p))
                    || held_target(&state).is_some_and(|target| target.contains(p))
            }
            Role::Suds => state.footprint.hits(p),
            Role::Spill | Role::Prop => false,
        }
    }

    /// Whether the screen point `at` is on the creature or within `margin`
    /// points of it: what a drag in the air aims at.
    fn near_target(&self, at: NSPoint, margin: f64) -> bool {
        [-1.0, 0.0, 1.0].iter().any(|dx| {
            [-1.0, 0.0, 1.0]
                .iter()
                .any(|dy| self.on_target(NSPoint::new(at.x + dx * margin, at.y + dy * margin)))
        })
    }

    /// Whether the screen point `at` is on what the creature holds.
    fn on_held(&self, at: NSPoint) -> bool {
        let origin = self.origin_on_screen();
        let p = DVec2::new(at.x - origin.x, at.y - origin.y);
        self.ivars()
            .try_borrow()
            .is_ok_and(|state| held_target(&state).is_some_and(|target| target.contains(p)))
    }

    /// Whether it holds something that can be taken out now.
    fn holds(&self) -> bool {
        self.ivars()
            .try_borrow()
            .is_ok_and(|state| held_target(&state).is_some())
    }

    fn tell(&self, event: DragEvent) {
        let handler = self
            .ivars()
            .try_borrow()
            .ok()
            .and_then(|state| state.handlers.as_ref().map(|h| Rc::clone(&h.drag)));
        if let Some(handler) = handler {
            handler(event);
        }
    }

    /// What a drag at `sender`'s point is answered with: nothing off the
    /// creature, for a drag of its own, or while no module takes drops.
    fn drag_answer(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> Option<NSDragOperation> {
        // What was just taken from it is not caught again.
        if sender.draggingSource().is_some() {
            return None;
        }
        let taking = self.ivars().try_borrow().is_ok_and(|state| {
            state.role == Role::Body && state.catching.is_some() && !state.giving
        });
        if !taking {
            return None;
        }
        // The dragging location is in the window's coordinates.
        let at = self
            .window()?
            .convertPointToScreen(sender.draggingLocation());
        if !self.near_target(at, DRAG_MARGIN) {
            return None;
        }
        let mask = sender.draggingSourceOperationMask();
        let offered = drag::Offered {
            generic: mask.contains(NSDragOperation::Generic),
            copy: mask.contains(NSDragOperation::Copy),
            link: mask.contains(NSDragOperation::Link),
        };
        drag::answer(offered).map(|answer| match answer {
            drag::Answer::Generic => NSDragOperation::Generic,
            drag::Answer::Copy => NSDragOperation::Copy,
            drag::Answer::Link => NSDragOperation::Link,
        })
    }

    fn drag_over(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
        let answer = self.drag_answer(sender);
        let was = match self.ivars().try_borrow_mut() {
            Ok(mut state) => std::mem::replace(&mut state.over, answer.is_some()),
            Err(_) => return NSDragOperation::None,
        };
        let Some(answer) = answer else {
            if was {
                self.tell(DragEvent::Gone);
            }
            return NSDragOperation::None;
        };
        if !was {
            // Counted once, as it comes: a drag of a thousand files is
            // not counted again at each of its updates.
            let count = drag::count(&sender.draggingPasteboard());
            if let Ok(mut state) = self.ivars().try_borrow_mut() {
                state.over_count = count;
            }
            self.tell(DragEvent::Over { count });
        }
        let count = self.ivars().try_borrow().map_or(0, |s| s.over_count);
        sender.setNumberOfValidItemsForDrop(count as isize);
        answer
    }

    fn drag_gone(&self) {
        let was = self
            .ivars()
            .try_borrow_mut()
            .is_ok_and(|mut state| std::mem::replace(&mut state.over, false));
        if was {
            self.tell(DragEvent::Gone);
        }
    }

    /// Reads the drop and tells the core; true when something was taken.
    /// Only the pasteboard is read here: what is made of it comes after.
    fn take_drop(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
        if self.drag_answer(sender).is_none() {
            self.drag_gone();
            return false;
        }
        let Some(window) = self.window() else {
            return false;
        };
        let at = window.convertPointToScreen(sender.draggingLocation());
        let origin = self.origin_on_screen();
        let text = self
            .ivars()
            .try_borrow()
            .is_ok_and(|state| state.catching.is_some_and(|catcher| catcher.text));
        let things = drag::read(&sender.draggingPasteboard(), text);
        if things.is_empty() {
            self.drag_gone();
            return false;
        }
        if let Ok(mut state) = self.ivars().try_borrow_mut() {
            state.over = false;
            let now = state.born.elapsed().as_secs_f64();
            state.dropped = Some((DVec2::new(at.x - origin.x, at.y - origin.y), now));
        }
        self.tell(DragEvent::Dropped(Dropped { things }));
        true
    }

    /// The module lets a drag out move a file, as the Finder would.
    fn movable(&self) -> bool {
        self.ivars()
            .try_borrow()
            .is_ok_and(|state| state.held.as_ref().is_some_and(|held| held.carry.movable))
    }

    /// What a drag of what it holds lets its destination do
    /// ([`given_mask`]); nothing on Wibble's own windows.
    fn given_as(&self, context: NSDraggingContext) -> NSDragOperation {
        if context != NSDraggingContext::OutsideApplication {
            return NSDragOperation::None;
        }
        given_mask(self.movable())
    }

    /// Starts the drag of what it holds, with the mouse event that pulled
    /// it: one item per file, the first ones as the sheets it held, from
    /// where they were drawn.
    fn begin_pull(&self, event: &NSEvent) {
        let (files, look, at, size, shift) = {
            let Ok(state) = self.ivars().try_borrow() else {
                return;
            };
            let Some(held) = state.held.as_ref() else {
                return;
            };
            let Some(at) = held.at else {
                return;
            };
            (
                // A file deleted since it was last looked for stays here:
                // no dead path goes out.
                held.carry
                    .files
                    .iter()
                    .filter(|path| path.exists())
                    .cloned()
                    .collect::<Vec<_>>(),
                Rc::clone(&held.look),
                at,
                held::sheet_size(&state.footprint),
                state.shift,
            )
        };
        let items = NSMutableArray::<NSDraggingItem>::new();
        let palette = held::paper_palette();
        // Room round a sheet for its shadow and its edge.
        let pad = 4.0;
        for (i, path) in files.iter().enumerate() {
            let Some(path) = path.to_str() else {
                continue;
            };
            let url = NSURL::fileURLWithPath(&NSString::from_str(path));
            let writer: &ProtocolObject<dyn NSPasteboardWriting> = ProtocolObject::from_ref(&*url);
            let item = NSDraggingItem::initWithPasteboardWriter(NSDraggingItem::alloc(), writer);
            let offset = held::fan_offset(i);
            // The frame is in the view's coordinates (y up, as the window's).
            let frame = NSRect::new(
                NSPoint::new(
                    at.x + shift.0 + offset.x - size.0 / 2.0 - pad,
                    at.y + shift.1 + offset.y - size.1 / 2.0 - pad,
                ),
                NSSize::new(size.0 + 2.0 * pad, size.1 + 2.0 * pad),
            );
            let image = (i < DRAG_IMAGES).then(|| {
                let look = Rc::clone(&look);
                // Drawn when asked, at each display's density.
                let handler = RcBlock::new(move |area: NSRect| -> Bool {
                    let Some(graphics) = NSGraphicsContext::currentContext() else {
                        return Bool::NO;
                    };
                    let cg = graphics.CGContext();
                    let c = Some(&*cg);
                    CGContext::save_g_state(c);
                    CGContext::translate_ctm(c, area.size.width / 2.0, area.size.height / 2.0);
                    held::draw_one(&cg, &look, i, size, &palette);
                    CGContext::restore_g_state(c);
                    Bool::YES
                });
                NSImage::imageWithSize_flipped_drawingHandler(frame.size, false, &handler)
            });
            let contents: Option<&AnyObject> = image.as_deref().map(|image| image as &AnyObject);
            // SAFETY: the contents are an NSImage, one of what a dragging
            // item draws; the frame is in this view's coordinates.
            unsafe { item.setDraggingFrame_contents(frame, contents) };
            items.addObject(&item);
        }
        if items.is_empty() {
            return;
        }
        if let Ok(mut state) = self.ivars().try_borrow_mut() {
            // The session has the mouse from here: no release will come.
            state.tracker.cancel();
            state.giving = true;
            state.giving_files = files.clone();
            if let Some(held) = state.held.as_mut() {
                held.hidden = true;
                held.hover = false;
                held.view.clear();
            }
        }
        let source: &ProtocolObject<dyn NSDraggingSource> = ProtocolObject::from_ref(self);
        let session = self.beginDraggingSessionWithItems_event_source(&items, event, source);
        session.setAnimatesToStartingPositionsOnCancelOrFail(true);
        session.setDraggingFormation(NSDraggingFormation::Stack);
        self.tell(DragEvent::PullBegan);
    }

    /// The drag of what it held ended, with `operation`.
    fn pull_ended(&self, operation: NSDragOperation) {
        let taken = operation != NSDragOperation::None;
        let mut files = Vec::new();
        if let Ok(mut state) = self.ivars().try_borrow_mut() {
            state.giving = false;
            files = std::mem::take(&mut state.giving_files);
            let now = state.born.elapsed().as_secs_f64();
            state.gave = taken.then_some(now);
            if let Some(held) = state.held.as_mut().filter(|_| !taken) {
                // Cancelled: macOS has slid the drag's pictures back to
                // where they left from (this is told once they are
                // there), so it simply has them again.
                held.hidden = false;
                held.anim = Some(Anim::Appear { at: now });
            }
        }
        NSCursor::arrowCursor().set();
        let keep = NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Option);
        self.tell(DragEvent::PullEnded(Given { files, taken, keep }));
    }

    fn send(&self, touches: &[Touch]) {
        if touches.is_empty() {
            return;
        }
        let handler = self
            .ivars()
            .try_borrow()
            .ok()
            .and_then(|state| state.handlers.as_ref().map(|h| Rc::clone(&h.touch)));
        if let Some(handler) = handler {
            for touch in touches {
                handler(*touch);
            }
        }
    }

    fn open_menu(&self, event: &NSEvent) {
        if !self.would_open_menu(event) {
            return;
        }
        let Some(at) = self.on_screen(event) else {
            return;
        };
        let body = self.body_on_screen();
        let handler = self
            .ivars()
            .try_borrow()
            .ok()
            .and_then(|state| state.handlers.as_ref().map(|h| Rc::clone(&h.menu)));
        if let Some(handler) = handler {
            handler(body, at);
        }
    }

    /// Whether a right click with `event` opens the creature's menu: on the
    /// body window, on the creature, with no press under way.
    fn would_open_menu(&self, event: &NSEvent) -> bool {
        let pressing = self
            .ivars()
            .try_borrow()
            .map_or(true, |s| s.tracker.pressing());
        self.role() == Role::Body
            && !pressing
            && self.on_screen(event).is_some_and(|at| self.on_target(at))
    }

    /// The footprint's body box on screen.
    fn body_on_screen(&self) -> NSRect {
        let origin = self.origin_on_screen();
        let body = self
            .ivars()
            .try_borrow()
            .map_or(Rect::new(0.0, 0.0, 0.0, 0.0), |s| s.footprint.body);
        NSRect::new(
            NSPoint::new(origin.x + body.x, origin.y + body.y),
            NSSize::new(body.width, body.height),
        )
    }

    /// Takes the mouse only where the user can touch something, so clicks
    /// on the empty pixels around the creature reach the apps below (a
    /// transparent window takes every click by default).
    fn follow_pointer(&self) {
        let Some(window) = self.window() else {
            return;
        };
        let (role, pressing, touchable, over, flying) = match self.ivars().try_borrow_mut() {
            Ok(mut state) => {
                // A drag in the air (only looked for while drops are
                // taken): the window takes the mouse a little before the
                // drag reaches the body, so it is told the drag came in.
                let watches = state.role == Role::Body && state.catching.is_some() && !state.giving;
                let flying = watches && state.flight.watch(drag::button_down(), drag::drag_count);
                (
                    state.role,
                    state.tracker.pressing(),
                    state.touchable,
                    state.over,
                    flying,
                )
            }
            Err(_) => return,
        };
        let at = cursor::location();
        let takes = touchable
            && role.surface().is_some()
            && (pressing
                || over
                || self.on_target(at)
                || (flying && self.near_target(at, DRAG_MARGIN)));
        if window.ignoresMouseEvents() == takes {
            window.setIgnoresMouseEvents(!takes);
        }
    }

    /// Draws with Core Graphics: the placeholder creature without Metal,
    /// the overhead pebble always (for the creature's windows).
    fn paint(&self) {
        let Ok(state) = self.ivars().try_borrow() else {
            return;
        };
        let Some(shown) = state.shown.as_deref() else {
            return;
        };
        if !state.role.draws_creature() {
            return;
        }
        let Some(graphics) = NSGraphicsContext::currentContext() else {
            return;
        };
        let cg = graphics.CGContext();
        let height = self.bounds().size.height;
        let g = Some(&*cg);
        // `creature_view` draws for a view whose y grows down: turn this
        // one's y-up space over first.
        CGContext::save_g_state(g);
        CGContext::translate_ctm(g, 0.0, height);
        CGContext::scale_ctm(g, 1.0, -1.0);
        if state.live.is_some() {
            // Z's and hearts are the dots layer's (`LiveView::show_dots`).
            if creature_view::draws_dots(shown.overhead, shown.badge.is_some()) {
                creature_view::draw_bubble(&cg, shown, &state.footprint, height, state.shift);
            }
        } else {
            creature_view::draw(&cg, shown, &state.footprint, height, state.shift);
        }
        CGContext::restore_g_state(g);
    }

    fn show_creature(
        &self,
        stage: &CreatureStage,
        scene: &CreatureScene,
        overhead: Overhead,
        badge: Option<&Rc<Badge>>,
    ) {
        let Ok(mut state) = self.ivars().try_borrow_mut() else {
            return;
        };
        // Last tick's frame buffers, reused: nothing allocated on a steady tick.
        let mut frame = state.shown.as_mut().and_then(|shown| shown.frame.take());
        match (&mut frame, stage.frame()) {
            (Some(into), Some(from)) => creature_view::copy_frame(into, from),
            (_, from) => frame = from.cloned(),
        }
        let shown = Shown {
            scene: *scene,
            frame,
            overhead,
            badge: badge.cloned(),
            palette: stage.palette(),
            recolor: stage.recolor(),
            toy_window: None,
            reach: stage.reach(),
            grip: stage.grip(scene.facing >= 0.0),
        };
        let metal = self.present_live(&mut state, stage, &shown);
        // With Metal, the view itself only draws a thought bubble or a
        // badge; z's and hearts go on the dots layer over the drawing, which
        // swaps a little picture when they step (asleep, all night long)
        // where a redraw of the view would go through the whole window.
        let mine = |overhead: Overhead, badge: Option<*const Badge>, facing: f32| {
            creature_view::draws_dots(overhead, badge.is_some()).then_some((
                overhead,
                badge,
                facing.signum(),
            ))
        };
        let badge_ptr = badge.map(Rc::as_ptr);
        let redraw = !metal
            || state.shown.as_ref().is_none_or(|old| {
                mine(
                    old.overhead,
                    old.badge.as_ref().map(Rc::as_ptr),
                    old.scene.facing,
                ) != mine(overhead, badge_ptr, scene.facing)
            });
        if metal {
            let footprint = state.footprint;
            let shift = DVec2::new(state.shift.0, state.shift.1);
            let anchor = footprint.facing(footprint.chat, scene.facing >= 0.0) + shift;
            let dots = if creature_view::draws_dots(overhead, badge.is_some()) {
                Overhead::Nothing
            } else {
                overhead
            };
            if let Some(live) = state.live.as_mut() {
                live.show_dots(dots, &shown.palette, anchor, footprint.unit);
            }
        }
        // Into last tick's box: nothing allocated on a steady tick.
        match state.shown.as_mut() {
            Some(old) => **old = shown,
            None => state.shown = Some(Box::new(shown)),
        }
        let on_top = tend_held(&mut state);
        drop(state);
        // What it holds stays over the Metal drawing, which comes later.
        if let Some(view) = on_top
            && self
                .subviews()
                .lastObject()
                .is_none_or(|last| !std::ptr::eq(&*last, &**view as &NSView))
        {
            self.addSubview(&view);
        }
        if redraw {
            self.setNeedsDisplayInRect(self.bounds());
        }
        self.follow_pointer();
    }

    fn show_prop(&self, stage: &CreatureStage, view: &ToyView, size: f64) {
        let Ok(mut state) = self.ivars().try_borrow_mut() else {
            return;
        };
        let footprint = state.footprint;
        let ppm = footprint.points_per_meter;
        let model = glam::Mat4::from_translation(glam::Vec3::new(
            (footprint.window.x / 2.0) as f32,
            0.0,
            0.0,
        )) * glam::Mat4::from_scale(glam::Vec3::splat(ppm as f32));
        let canvas = footprint.canvas();
        let shown = Shown {
            scene: CreatureScene {
                size: size as f32,
                ..Default::default()
            },
            frame: Some(crate::render::toy_frame(vec![view.pose(ppm)], model)),
            overhead: Overhead::Nothing,
            badge: None,
            palette: stage.palette(),
            recolor: None,
            toy_window: Some((canvas.x, canvas.y)),
            reach: Default::default(),
            grip: None,
        };
        self.present_live(&mut state, stage, &shown);
        state.shown = Some(Box::new(shown));
        drop(state);
        self.follow_pointer();
    }

    /// Draws `shown` with Metal; false when this window has no Metal path
    /// (then the placeholder is drawn).
    fn present_live(&self, state: &mut HostState, stage: &CreatureStage, shown: &Shown) -> bool {
        if state.generation != stage.generation() {
            // Another creature is on stage: this one's renderer, and its
            // buffers with it, go.
            if let Some(view) = state.live.take() {
                view.remove();
            }
            state.no_metal = false;
            state.generation = stage.generation();
        }
        if state.no_metal {
            return false;
        }
        if state.live.is_none() {
            let made = match stage.renderer() {
                Share::Compiling => return false,
                Share::Ready(renderer) => LiveView::new(self.mtm(), self, *renderer),
                Share::Unavailable => None,
            };
            let Some(mut view) = made else {
                state.no_metal = true;
                return false;
            };
            view.count_frames(state.stats.clone());
            state.live = Some(Box::new(view));
        }
        let primed = std::mem::take(&mut state.primed);
        let shift = state.shift;
        let Some(view) = state.live.as_mut() else {
            return false;
        };
        // A hidden window (the spill twin, most of the time) draws nothing,
        // nor one no one can see: covered, or its display asleep or locked
        // (the creature breathes all night, and `nextDrawable` would wait on
        // the main thread for a drawable the compositor does not hand back).
        // Seen again, it draws at once.
        let seen = self.window().is_some_and(|window| {
            window.isVisible()
                // See-through (out of sight backstage): nothing to draw.
                && window.alphaValue() > 1e-3
                && window
                    .occlusionState()
                    .contains(NSWindowOcclusionState::Visible)
        });
        if primed {
            view.forget();
        } else if !seen {
            view.forget();
            return true;
        }
        match view.present(shown, stage.quality(), shift, stage.time(), stage.tempo()) {
            Ok(_) => true,
            Err(error) => {
                crate::log::warning!("drawing the creature: {error}; drawing the placeholder");
                view.remove();
                state.live = None;
                state.no_metal = true;
                false
            }
        }
    }
}

/// What a drag of what it holds lets its destination do: a copy and
/// nothing else, so an original never moves (the neutral operation is the
/// Finder's leave to move a file within its disk, a link would leave an
/// alias to a file that only exists here). With `movable` (the module's
/// setting) the destination chooses as for a drag from the Finder; never
/// a delete.
fn given_mask(movable: bool) -> NSDragOperation {
    if movable {
        NSDragOperation::Copy
            | NSDragOperation::Generic
            | NSDragOperation::Link
            | NSDragOperation::Move
    } else {
        NSDragOperation::Copy
    }
}

/// What the pointer takes as what it holds, in window points: nothing
/// while it holds nothing, has not been drawn yet, or is being dragged out.
fn held_target(state: &HostState) -> Option<Rect> {
    let held = state.held.as_ref().filter(|held| !held.hidden)?;
    Some(held::target(
        held.at?,
        held::sheet_size(&state.footprint),
        held.scale,
        state.footprint.body.width,
    ))
}

/// How long it takes to hold out what the pointer comes for, seconds.
const OFFER: f64 = 0.14;

/// Moves what it holds with where it holds it and poses it for now; its
/// view when there is one, to keep it over the others.
fn tend_held(state: &mut HostState) -> Option<Retained<HeldView>> {
    let HostState {
        held,
        shown,
        footprint,
        shift,
        born,
        ..
    } = state;
    let held = held.as_mut()?;
    let shown = shown.as_ref()?;
    let now = born.elapsed().as_secs_f64();
    let dt = (now - held.moved).max(0.0);
    let right = shown.scene.facing >= 0.0;
    // Reduce Motion, or asleep: it rests where it is, nothing drifts.
    let reduced = crate::ui::design::motion::reduced();
    let still = reduced || creature_view::calm(&shown.scene);
    // Turning round, it changes hands over a moment, not in one frame.
    let side = match held.side {
        Some(side) if !reduced => held::turn(side, right, dt),
        _ if right => 1.0,
        _ => -1.0,
    };
    let turning = side.abs() < 1.0;
    held.side = Some(side);
    let rest = held::rest(footprint, shown.grip, side, now, still);
    held.scale = rest.scale;
    let at = held::follow(held.at, rest.at, dt);
    let lag = rest.at - at;
    held.at = Some(at);
    held.moved = now;
    if held.hidden {
        held.busy = false;
        held.offer = 0.0;
        return Some(held.view.clone());
    }
    let wanted = if held.hover { 1.0 } else { 0.0 };
    held.offer = if reduced {
        wanted
    } else {
        held.offer + (wanted - held.offer).clamp(-dt / OFFER, dt / OFFER)
    };
    let rest = held::carried(&rest, at, lag, held.offer);
    let pose = held::pose(
        held.anim,
        now,
        &rest,
        held.carry.count,
        held.anim.is_some() && reduced,
    );
    if pose.done {
        held.anim = None;
    }
    held.busy = !pose.done || lag.length() > 0.5 || held.offer != wanted || turning;
    // Never cut by the window's edge, nor drawn under the ground.
    let size = held::sheet_size(footprint);
    let frame = held.view.bounds();
    let bounds = Rect::new(-shift.0, -shift.1, frame.size.width, frame.size.height);
    let pose = held::kept_in(pose, size, bounds, 0.0);
    held.view.show(&held.look, pose, size, *shift);
    Some(held.view.clone())
}

pub struct CreatureWindow {
    shell: Retained<NSPanel>,
    host: Retained<CreatureHost>,
}

impl CreatureWindow {
    /// A hidden window for `role`. Props and suds take
    /// [`prop_footprint`]; `handlers` only matter for the body and the suds.
    pub fn new(
        mtm: MainThreadMarker,
        role: Role,
        footprint: &Footprint,
        handlers: Option<Handlers>,
    ) -> Self {
        let canvas = footprint.canvas();
        let size = NSSize::new(canvas.x, canvas.y);
        let shell = floating::panel(
            mtm,
            NSRect::new(NSPoint::ZERO, size),
            floating::FloatStyle::Creature,
        );
        let state = HostState {
            role,
            footprint: *footprint,
            tracker: TouchTracker::default(),
            shift: (0.0, footprint.pad),
            placed: None,
            handlers,
            live: None,
            generation: 0,
            no_metal: false,
            primed: false,
            veil: None,
            shown: None,
            stats: None,
            touchable: true,
            catching: None,
            held: None,
            over: false,
            giving: false,
            giving_files: Vec::new(),
            over_count: 0,
            flight: Flight::default(),
            dropped: None,
            gave: None,
            born: Instant::now(),
            value: String::new(),
        };
        let host = CreatureHost::new(mtm, size, state);
        shell.setContentView(Some(&host));
        // Until the first show says where the creature is, clicks go through.
        shell.setIgnoresMouseEvents(true);
        Self { shell, host }
    }

    /// A new size: the panel keeps its bottom-left corner until the next
    /// `place` or `move_to`.
    pub fn resize(&self, footprint: &Footprint) {
        let canvas = footprint.canvas();
        {
            let mut state = self.host.state_mut();
            state.footprint = *footprint;
            state.shift = (0.0, footprint.pad);
            state.placed = None;
            if let Some(live) = state.live.as_mut() {
                live.forget();
            }
        }
        let corner = self.shell.frame().origin;
        let frame = NSRect::new(corner, NSSize::new(canvas.x, canvas.y));
        self.shell.setFrame_display(frame, false);
        self.host.setNeedsDisplay(true);
    }

    /// A prop or suds window for the jelly at `size`.
    pub fn resize_prop(&self, size: f64) {
        self.resize(&prop_footprint(size));
    }

    /// Shows `frame` whole on one display, the drawing shifted so it stays where it was.
    ///
    /// `frame` is the panel's frame on screen (the canvas, usually moved by
    /// `displays::fit`); `origin` is where the footprint window's corner
    /// really is (the behaviour's `x` and the floor plus its `y`).
    ///
    /// A window sits on whole points. `fine`, the drawing makes up for the
    /// fraction the window dropped, to the pixel: a walk of half a point a
    /// tick glides instead of stepping a point every other tick. It is
    /// for a creature drawn on every tick, since a new shift draws at
    /// once; otherwise the shift is the asked frame's, the same all along
    /// a walk, and the pacer keeps its rate. A creature placed where it
    /// was keeps its shift either way: nothing jumps once it stands.
    pub fn place(&self, frame: NSRect, origin: NSPoint, fine: bool) {
        let scale = (fine && !whole_points_only()).then(|| self.shell.backingScaleFactor());
        let moved_drawing = {
            let mut state = self.host.state_mut();
            let stays = state.placed == Some((frame, origin));
            state.placed = Some((frame, origin));
            let shift = if stays {
                state.shift
            } else {
                shift_of(frame, origin, scale)
            };
            let changed = state.shift != shift;
            state.shift = shift;
            changed
        };
        // Compared as AppKit keeps it, or a frame off whole points would be
        // set again every tick.
        if self.shell.frame() != whole_points(frame) {
            self.shell.setFrame_display(frame, false);
        }
        if moved_drawing {
            self.host.setNeedsDisplay(true);
        }
    }

    /// Puts the footprint window's corner at (`left`, `bottom`) on screen, unshifted.
    pub fn move_to(&self, left: f64, bottom: f64) {
        let footprint = self.footprint();
        let canvas = footprint.canvas();
        let frame = NSRect::new(
            NSPoint::new(left, bottom - footprint.pad),
            NSSize::new(canvas.x, canvas.y),
        );
        self.place(frame, NSPoint::new(left, bottom), false);
    }

    pub fn frame(&self) -> NSRect {
        self.shell.frame()
    }

    /// The footprint window's corner minus the panel's (see the module docs).
    pub fn shift(&self) -> (f64, f64) {
        self.host.state().shift
    }

    /// The footprint's body box on screen: where the menu and the detail
    /// view hang from.
    pub fn body_on_screen(&self) -> NSRect {
        self.host.body_on_screen()
    }

    /// For the live check and snapshots: the panel (`sendEvent`,
    /// `windowNumber`, `occlusionState`, `ignoresMouseEvents`, `setAppearance`).
    pub fn panel(&self) -> &NSPanel {
        &self.shell
    }

    /// For the live check and snapshots: the host view (bitmap captures, subviews).
    pub fn host_view(&self) -> &NSView {
        &self.host
    }

    /// Shows the creature as `scene` says, with `overhead` over its head
    /// (or `badge`, a glance, when the creature has nothing there).
    pub fn show_creature(
        &self,
        stage: &mut CreatureStage,
        scene: &CreatureScene,
        overhead: Overhead,
        badge: Option<&Rc<Badge>>,
    ) {
        self.host.show_creature(stage, scene, overhead, badge);
    }

    /// Shows one of the jelly's toys as `view` says, the jelly at `size`,
    /// in the colours `stage` wears.
    pub fn show_prop(&self, stage: &CreatureStage, view: &ToyView, size: f64) {
        self.host.show_prop(stage, view, size);
    }

    /// Draws once before the window is ordered in, so it never shows a stale picture.
    pub fn prime(&self) {
        self.host.state_mut().primed = true;
    }

    /// While carried: the window origin that keeps the grab point under the live cursor.
    pub fn carry_origin(&self) -> Option<NSPoint> {
        let at = cursor::location();
        let (x, y) = self.host.state().tracker.carry_origin((at.x, at.y))?;
        Some(NSPoint::new(x, y))
    }

    pub fn set_shielded(&self, on: bool) {
        privacy::shield(&self.shell, on);
    }

    /// The window's name for VoiceOver (a borderless panel shows no title).
    pub fn set_label(&self, label: &str) {
        self.shell.setTitle(&NSString::from_str(label));
        self.host
            .setAccessibilityLabel(Some(&NSString::from_str(label)));
    }

    /// What VoiceOver reads after its name: the glance's words ("" none),
    /// then what it holds.
    pub fn set_value(&self, value: &str) {
        self.host.state_mut().value = value.to_string();
        self.tell_value();
    }

    fn tell_value(&self) {
        let value = {
            let state = self.host.state();
            let holding = state.held.as_ref().map_or("", |held| &held.carry.words);
            match (state.value.is_empty(), holding.is_empty()) {
                (_, true) => state.value.clone(),
                (true, false) => holding.to_string(),
                (false, false) => format!("{} {holding}", state.value),
            }
        };
        let text = NSString::from_str(&value);
        let value: &AnyObject = &text;
        // SAFETY: a window's accessibility value may be any string.
        unsafe { NSAccessibility::setAccessibilityValue(&*self.shell, Some(value)) };
        // SAFETY: as above, on its view, which VoiceOver reaches first.
        unsafe { NSAccessibility::setAccessibilityValue(&**self.host, Some(value)) };
    }

    pub fn front(&self) {
        self.shell.orderFrontRegardless();
    }

    /// Whether what is dropped on the creature is taken, and what of it:
    /// the window registers for drags only while a module takes them.
    pub fn set_catching(&self, catcher: Option<Catcher>) {
        {
            let mut state = self.host.state_mut();
            if state.catching == catcher {
                return;
            }
            state.catching = catcher;
        }
        match catcher {
            Some(catcher) => self
                .host
                .registerForDraggedTypes(&drag::dragged_types(catcher.text)),
            None => self.host.unregisterDraggedTypes(),
        }
    }

    /// What the creature holds, drawn on it and dragged out of it; `None`
    /// (or a count of 0) when it holds nothing. What a drop just brought
    /// flies to its hand from where it fell.
    pub fn set_carry(&self, carry: Option<&Carry>) -> Carried {
        let mtm = self.host.mtm();
        {
            let mut state = self.host.state_mut();
            let now = state.born.elapsed().as_secs_f64();
            let before = state.held.as_ref().map_or(0, |held| held.carry.count);
            // Fewer right after a drag out that something took: given.
            let given = |state: &mut HostState, after: usize| {
                let fresh = state.gave.take().is_some_and(|at| now - at < DROP_FRESH);
                if fresh && after < before {
                    Carried::Given
                } else {
                    Carried::Same
                }
            };
            let Some(carry) = carry.filter(|carry| carry.count > 0) else {
                if let Some(held) = state.held.take() {
                    held.view.removeFromSuperview();
                }
                let change = given(&mut state, 0);
                drop(state);
                self.tell_value();
                return change;
            };
            let dropped = state.dropped.filter(|(_, at)| now - at < DROP_FRESH);
            let change = if dropped.is_some() && carry.count > before {
                Carried::Caught(carry.count - before)
            } else {
                given(&mut state, carry.count)
            };
            let thumb = |old: Option<&Held>| match (&carry.thumb, old) {
                (Some(path), Some(old)) if old.carry.thumb.as_ref() == Some(path) => {
                    old.look.thumb.clone()
                }
                (Some(path), _) => Look::thumb_at(path),
                (None, _) => None,
            };
            match state.held.as_mut() {
                Some(held) if held.carry == *carry && !held.hidden => return Carried::Same,
                Some(held) => {
                    held.anim = match dropped {
                        _ if held.hidden => Some(Anim::Appear { at: now }),
                        Some((from, _)) if carry.count > before => Some(Anim::Arrive {
                            from,
                            at: now,
                            before,
                            coming: carry.count - before,
                        }),
                        _ => held.anim,
                    };
                    held.look = Rc::new(Look {
                        count: carry.count,
                        first: carry.first,
                        thumb: thumb(Some(held)),
                    });
                    held.carry = carry.clone();
                    held.hidden = false;
                    held.busy = true;
                }
                None => {
                    let anim = match dropped {
                        Some((from, _)) => Anim::Arrive {
                            from,
                            at: now,
                            before: 0,
                            coming: carry.count,
                        },
                        None => Anim::Appear { at: now },
                    };
                    state.held = Some(Held {
                        carry: carry.clone(),
                        look: Rc::new(Look {
                            count: carry.count,
                            first: carry.first,
                            thumb: thumb(None),
                        }),
                        anim: Some(anim),
                        at: None,
                        moved: now,
                        side: None,
                        scale: 1.0,
                        view: HeldView::new(mtm, &self.host),
                        hidden: false,
                        hover: false,
                        offer: 0.0,
                        busy: true,
                    });
                }
            }
            state.dropped = None;
            drop(state);
            self.tell_value();
            change
        }
    }

    /// What it holds still moves (a flight, a thump, catching up with its
    /// hand): the tick stays fast.
    pub fn held_busy(&self) -> bool {
        self.host
            .state()
            .held
            .as_ref()
            .is_some_and(|held| held.busy)
    }

    /// What it holds is being dragged out.
    pub fn is_giving(&self) -> bool {
        self.host.state().giving
    }

    /// A drag is over its body.
    pub fn is_drag_over(&self) -> bool {
        self.host.state().over
    }

    /// The creature shivers once with its pocket's tiles as the pocket's
    /// edit mode begins, `wait` seconds from now (when the tiles do): its
    /// drawing's layer turned a little each way about its feet, still
    /// 0.4 s later (`ui::pocket::edit::look`); no new reaction of its own.
    /// Nothing with Reduce Motion, or while it is drawn without a layer.
    pub fn shiver(&self, wait: f64) {
        if crate::ui::design::motion::reduced() {
            return;
        }
        for view in self.host.subviews().iter() {
            if let Some(layer) = view.layer() {
                crate::ui::pocket::edit::look::play_shiver_about(&layer, (0.5, 0.0), wait);
            }
        }
    }

    /// Whether the creature may be touched: not while it waits out of
    /// sight or peeks during the welcome, nor on its way in after it
    /// (clicks go through, and VoiceOver passes it by while out of sight).
    pub fn set_touchable(&self, touchable: bool) {
        let mut state = self.host.state_mut();
        if state.touchable == touchable {
            return;
        }
        state.touchable = touchable;
        drop(state);
        if !touchable {
            self.shell.setIgnoresMouseEvents(true);
        }
        self.host.setAccessibilityElement(touchable);
    }

    /// How opaque the window is, 0 .. 1 (the fades of Reduce Motion, out
    /// of sight backstage); set only when it changes. Coming into sight
    /// (from see-through, or ordered out), it stays see-through until a
    /// frame drawn for where it is now has reached the screen: the layer
    /// still holds the last picture drawn, wherever and however the
    /// creature was then, and would flash it for a frame or two.
    pub fn set_opacity(&self, opacity: f64) {
        let opacity = opacity.clamp(0.0, 1.0);
        let seen = self.shell.isVisible() && self.shell.alphaValue() > 1e-3;
        let alpha = {
            let mut state = self.host.state_mut();
            let live = state
                .live
                .as_ref()
                .map(|live| (live.committed(), live.settled()));
            let (alpha, prime) = unveil(&mut state.veil, seen, opacity, live);
            if prime {
                state.primed = true;
            }
            alpha
        };
        if (self.shell.alphaValue() - alpha).abs() > 1e-3 {
            self.shell.setAlphaValue(alpha);
        }
    }

    pub fn hide(&self) {
        self.shell.orderOut(None);
    }

    /// One level over the windows of its kind (`raised`): the welcome's
    /// window is at theirs, and the wibble stands on its drawing on the
    /// last step. Back at its own level otherwise.
    pub fn set_raised(&self, raised: bool) {
        let level = objc2_app_kit::NSStatusWindowLevel + isize::from(raised);
        if self.shell.level() != level {
            self.shell.setLevel(level);
        }
    }

    /// Another creature is on stage (its `generation`): this window lets its
    /// renderer and the old creature's Metal buffers go now, shown or not
    /// (a hidden prop or spill window may not draw again for a long while),
    /// and makes its share of the new one at its next draw.
    pub fn release_live(&self, generation: u64) {
        let mut state = self.host.state_mut();
        if state.generation == generation {
            return;
        }
        if let Some(view) = state.live.take() {
            view.remove();
        }
        state.no_metal = false;
        state.generation = generation;
    }

    pub fn is_shown(&self) -> bool {
        self.shell.isVisible()
    }

    /// Covered by other windows, or on a display that sleeps.
    pub fn is_occluded(&self) -> bool {
        !self
            .shell
            .occlusionState()
            .contains(NSWindowOcclusionState::Visible)
    }

    pub fn footprint(&self) -> Footprint {
        self.host.state().footprint
    }
}

/// What `examples/jelly_live_check.rs` asks of the real windows; the app
/// itself never counts nor reads back.
impl CreatureWindow {
    /// Counts the frames Metal draws here into `stats`, from now on.
    pub fn count_frames(&self, stats: Arc<FrameStats>) {
        let mut state = self.host.state_mut();
        if let Some(live) = state.live.as_mut() {
            live.count_frames(Some(Arc::clone(&stats)));
        }
        state.stats = Some(stats);
    }

    /// Reads back the next frame Metal draws here; false before Metal draws.
    pub fn capture_next(&self) -> bool {
        let mut state = self.host.state_mut();
        state
            .live
            .as_mut()
            .map(|live| live.capture_next())
            .is_some()
    }

    /// The frame [`CreatureWindow::capture_next`] asked for, once drawn.
    pub fn take_capture(&self) -> Option<Capture> {
        self.host.state_mut().live.as_mut()?.take_capture()
    }

    /// Whether Metal draws here (not the placeholder, nor nothing yet).
    pub fn is_live(&self) -> bool {
        self.host.state().live.is_some()
    }

    /// Whether a right click with `event` would open the creature's menu.
    pub fn would_open_menu(&self, event: &NSEvent) -> bool {
        self.host.would_open_menu(event)
    }
}

/// A toy window's footprint for the jelly at `size`: [`TOY_WINDOW`] wide
/// and tall, [`TOY_PAD`] under the ground, the toy's bottom centre at its
/// middle; its hit box is the suds pile there.
pub fn prop_footprint(size: f64) -> Footprint {
    let jelly = Footprint::jelly(size);
    let ppm = jelly.points_per_meter;
    let window = DVec2::new(TOY_WINDOW.0, TOY_WINDOW.1) * ppm;
    let origin = DVec2::new(window.x / 2.0, 0.0);
    let (wide, high) = (SUDS_HIT.0 * ppm, SUDS_HIT.1 * ppm);
    let pile = Rect::new(origin.x - wide / 2.0, 0.0, wide, high);
    Footprint {
        window,
        body: pile,
        hit: [pile; 3],
        origin,
        grab: origin,
        wall_left: origin,
        wall_right: origin,
        ceiling: origin,
        carry: origin,
        strike: origin,
        chat: origin,
        pad: (TOY_PAD * ppm).round(),
        ..jelly
    }
}

/// `frame` as AppKit keeps a window: its corner on whole points (the
/// fraction dropped) and its size rounded up. A half-point canvas (sizes
/// 1.3 and 1.7) or a corner between two points never reads back equal.
fn whole_points(frame: NSRect) -> NSRect {
    NSRect::new(
        NSPoint::new(frame.origin.x.floor(), frame.origin.y.floor()),
        NSSize::new(frame.size.width.ceil(), frame.size.height.ceil()),
    )
}

/// How far the drawing is shifted off the corner of a panel asked at
/// `frame`, the footprint window's corner being at `origin`. With `scale`
/// (pixels a point), off the corner the window really takes (whole
/// points), to the nearest pixel: the fraction the window dropped is drawn.
/// Without, off the corner asked.
fn shift_of(frame: NSRect, origin: NSPoint, scale: Option<f64>) -> (f64, f64) {
    let Some(scale) = scale.filter(|scale| scale.is_finite() && *scale >= 1.0) else {
        return (origin.x - frame.origin.x, origin.y - frame.origin.y);
    };
    let corner = whole_points(frame).origin;
    let pixel = |points: f64| (points * scale).round() / scale;
    (pixel(origin.x - corner.x), pixel(origin.y - corner.y))
}

/// `WIBBLE_WHOLE_POINTS` set: never the fraction of a point in the drawing,
/// to compare a walk with and without on a real screen.
fn whole_points_only() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| {
        std::env::var("WIBBLE_WHOLE_POINTS")
            .is_ok_and(|value| !matches!(value.trim(), "" | "0" | "false" | "no" | "off"))
    })
}

/// Ticks a window coming into sight waits at most for its first frame
/// to reach the screen (a frame dropped by Metal never says so).
const VEILED_TICKS: u8 = 6;

/// A window coming into sight, see-through until a frame committed
/// after `mark` has reached the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Veil {
    mark: u64,
    ticks: u8,
}

/// The opacity a window shows now, and whether it must draw this tick
/// though it is not seen yet: `wanted` is the opacity asked for, `seen`
/// whether it shows already (ordered in and not see-through), `live` its
/// Metal drawing's frames committed and settled (`None`: no Metal layer
/// yet, nothing stale to show).
fn unveil(
    veil: &mut Option<Veil>,
    seen: bool,
    wanted: f64,
    live: Option<(u64, u64)>,
) -> (f64, bool) {
    if wanted <= 0.0 {
        *veil = None;
        return (0.0, false);
    }
    let Some((committed, settled)) = live else {
        *veil = None;
        return (wanted, false);
    };
    match veil {
        None if seen => (wanted, false),
        None => {
            *veil = Some(Veil {
                mark: committed,
                ticks: 0,
            });
            (0.0, true)
        }
        Some(held) => {
            // Another layer since (a new kind on stage): all it drew is
            // fresh.
            if committed < held.mark {
                held.mark = 0;
            }
            if settled > held.mark || held.ticks >= VEILED_TICKS {
                *veil = None;
                (wanted, false)
            } else {
                held.ticks += 1;
                (0.0, true)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn coming_into_sight_waits_for_a_fresh_frame_on_screen() {
        use super::unveil;
        let mut veil = None;
        // Out of sight backstage: see-through, nothing to draw.
        assert_eq!(unveil(&mut veil, true, 0.0, Some((40, 40))), (0.0, false));
        // A peek starts: the layer still holds frame 40, drawn elsewhere.
        assert_eq!(unveil(&mut veil, false, 1.0, Some((40, 40))), (0.0, true));
        // Frame 41 committed for the peek, not on screen yet: still hidden.
        assert_eq!(unveil(&mut veil, false, 1.0, Some((41, 40))), (0.0, true));
        // On screen: it shows, and is seen from then on.
        assert_eq!(unveil(&mut veil, false, 1.0, Some((42, 41))), (1.0, false));
        assert_eq!(veil, None);
        assert_eq!(unveil(&mut veil, true, 1.0, Some((43, 42))), (1.0, false));
    }

    #[test]
    fn a_veil_never_holds_forever_nor_without_a_layer() {
        use super::{VEILED_TICKS, unveil};
        let mut veil = None;
        assert_eq!(unveil(&mut veil, false, 1.0, Some((7, 7))), (0.0, true));
        for _ in 0..VEILED_TICKS {
            assert_eq!(unveil(&mut veil, false, 1.0, Some((7, 7))), (0.0, true));
        }
        assert_eq!(unveil(&mut veil, false, 1.0, Some((7, 7))), (1.0, false));
        // No Metal layer yet (a new kind compiling): nothing stale to show.
        let mut veil = None;
        assert_eq!(unveil(&mut veil, false, 1.0, None), (1.0, false));
        // A new layer since the veil: its own first frame lifts it.
        let mut veil = None;
        assert_eq!(unveil(&mut veil, false, 1.0, Some((90, 90))), (0.0, true));
        assert_eq!(unveil(&mut veil, false, 1.0, Some((1, 0))), (0.0, true));
        assert_eq!(unveil(&mut veil, false, 1.0, Some((2, 1))), (1.0, false));
    }

    #[test]
    fn a_fade_in_waits_too_and_a_fade_out_is_at_once() {
        use super::unveil;
        let mut veil = None;
        assert_eq!(unveil(&mut veil, false, 0.2, Some((3, 3))), (0.0, true));
        assert_eq!(unveil(&mut veil, false, 0.4, Some((4, 4))), (0.4, false));
        assert_eq!(unveil(&mut veil, true, 0.1, Some((5, 5))), (0.1, false));
        assert_eq!(unveil(&mut veil, true, 0.0, Some((6, 6))), (0.0, false));
    }

    use glam::DVec2;
    use objc2::{ClassType, sel};
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    use super::{CreatureHost, Role, prop_footprint, shift_of, whole_points};
    use crate::behavior::{TOY_PAD, TOY_WINDOW};
    use crate::creature::footprint::POINTS_PER_METER;

    #[test]
    fn a_drag_out_only_ever_offers_a_copy_unless_moves_are_allowed() {
        use objc2_app_kit::NSDragOperation;
        // Neither the neutral operation (the Finder's leave to move a
        // file within its disk) nor a move, a link or a delete.
        assert_eq!(super::given_mask(false), NSDragOperation::Copy);
        let finder = super::given_mask(true);
        assert!(finder.contains(NSDragOperation::Move | NSDragOperation::Generic));
        assert!(!finder.contains(NSDragOperation::Delete));
    }

    #[test]
    fn the_host_class_registers_with_its_overrides() {
        let class = CreatureHost::class();
        assert_eq!(class.name().to_str(), Ok("WibbleCreatureHost"));
        for name in [
            sel!(acceptsFirstMouse:),
            sel!(mouseDown:),
            sel!(mouseDragged:),
            sel!(mouseUp:),
            sel!(mouseMoved:),
            sel!(mouseExited:),
            sel!(rightMouseDown:),
            sel!(drawRect:),
            sel!(updateTrackingAreas),
            sel!(draggingEntered:),
            sel!(draggingUpdated:),
            sel!(draggingExited:),
            sel!(draggingEnded:),
            sel!(wantsPeriodicDraggingUpdates),
            sel!(prepareForDragOperation:),
            sel!(performDragOperation:),
            sel!(draggingSession:sourceOperationMaskForDraggingContext:),
            sel!(ignoreModifierKeysForDraggingSession:),
            sel!(draggingSession:endedAtPoint:operation:),
        ] {
            assert!(class.instance_method(name).is_some(), "{name:?}");
        }
    }

    #[test]
    fn only_the_body_and_the_suds_are_touched() {
        assert!(Role::Body.surface().is_some());
        assert!(Role::Suds.surface().is_some());
        assert!(Role::Spill.surface().is_none());
        assert!(Role::Prop.surface().is_none());
        assert!(Role::Spill.draws_creature());
        assert!(!Role::Suds.draws_creature());
    }

    #[test]
    fn a_prop_window_is_the_toy_window_at_the_size() {
        for size in [0.6, 1.0, 1.7] {
            let fp = prop_footprint(size);
            let ppm = POINTS_PER_METER * size;
            assert!((fp.points_per_meter - ppm).abs() < 1e-9);
            assert!((fp.window.x - TOY_WINDOW.0 * ppm).abs() < 1e-9);
            assert!((fp.window.y - TOY_WINDOW.1 * ppm).abs() < 1e-9);
            assert_eq!(fp.pad, (TOY_PAD * ppm).round());
            assert_eq!(fp.origin, DVec2::new(fp.window.x / 2.0, 0.0));
        }
    }

    #[test]
    fn the_suds_hit_box_sits_on_the_ground_in_the_middle() {
        let fp = prop_footprint(1.0);
        let middle = fp.window.x / 2.0;
        assert!(fp.hits(DVec2::new(middle, 1.0)));
        assert!(fp.hits(DVec2::new(middle + 20.0, 30.0)));
        assert!(!fp.hits(DVec2::new(middle, fp.window.y - 1.0)));
        assert!(!fp.hits(DVec2::new(2.0, 1.0)));
    }

    #[test]
    fn a_fine_shift_draws_the_fraction_the_window_dropped_to_the_pixel() {
        let pad = 18.0;
        let at = |x: f64, y: f64| {
            let origin = NSPoint::new(x, y);
            let frame = NSRect::new(NSPoint::new(x, y - pad), NSSize::new(200.0, 220.0));
            (frame, origin)
        };
        // Plain: the asked frame's, the same all along a walk.
        for x in [412.0, 412.3, 412.75] {
            let (frame, origin) = at(x, 80.0);
            assert_eq!(shift_of(frame, origin, None), (0.0, pad));
        }
        // Fine at two pixels a point: the window at 412, the drawing half
        // a point on, then a whole one.
        let fine = |x: f64, y: f64, scale: f64| {
            let (frame, origin) = at(x, y);
            shift_of(frame, origin, Some(scale))
        };
        assert_eq!(fine(412.0, 80.0, 2.0), (0.0, pad));
        assert_eq!(fine(412.2, 80.0, 2.0), (0.0, pad));
        assert_eq!(fine(412.3, 80.0, 2.0), (0.5, pad));
        assert_eq!(fine(412.6, 80.0, 2.0), (0.5, pad));
        assert_eq!(fine(412.8, 80.0, 2.0), (1.0, pad));
        assert_eq!(fine(412.0, 80.6, 2.0), (0.0, pad + 0.5));
        // Left of the main display too: the window takes the point below.
        assert_eq!(fine(-300.4, 80.0, 2.0), (0.5, pad));
        // One pixel a point: whole points, the nearest.
        assert_eq!(fine(412.4, 80.0, 1.0), (0.0, pad));
        assert_eq!(fine(412.6, 80.0, 1.0), (1.0, pad));
        // A walk of 0.525 point a tick moves a pixel a tick, two now and
        // then, and never back: the window's steps and the shift add up.
        let mut last = f64::NEG_INFINITY;
        for tick in 0..240 {
            let x = 412.0 + 0.525 * f64::from(tick);
            let (frame, origin) = at(x, 80.0);
            let drawn = whole_points(frame).origin.x + shift_of(frame, origin, Some(2.0)).0;
            assert!((drawn - x).abs() <= 0.25 + 1e-9, "{drawn} for {x}");
            if tick > 0 {
                let step = drawn - last;
                assert!(
                    step == 0.5 || step == 1.0,
                    "a step of {step} at tick {tick}"
                );
            }
            last = drawn;
        }
        // A frame kept whole on its display (moved off the origin): the
        // shift is still to the corner the window takes.
        let frame = NSRect::new(NSPoint::new(1300.4, 62.0), NSSize::new(200.0, 220.0));
        let origin = NSPoint::new(1420.9, 80.0);
        assert_eq!(shift_of(frame, origin, Some(2.0)), (121.0, 18.0));
    }

    #[test]
    fn a_frame_compares_on_whole_points_as_appkit_keeps_it() {
        let asked = NSRect::new(NSPoint::new(201.25, 99.5), NSSize::new(306.0, 428.5));
        let placed = whole_points(asked);
        assert_eq!(placed.origin, NSPoint::new(201.0, 99.0));
        assert_eq!(placed.size, NSSize::new(306.0, 429.0));
        assert_eq!(whole_points(placed), placed);
    }
}
