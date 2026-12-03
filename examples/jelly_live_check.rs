//! The live check: the jelly's real creature window on screen for under a
//! minute, driven by a script, and what it drew read back.
//!
//! It runs the app's own window code (`wibble::ui::creature_window`,
//! `wibble::ui::creature_view`: the `NSPanel`, its `CAMetalLayer`, the
//! `CreatureStage` with its `Animator` and `Renderer`, the `Pacer`) on the
//! real behaviour (`wibble::behavior::Creature`), ticked at 30 Hz by an
//! `NSTimer`. The few lines of the app's tick that tie them together
//! (`src/app/tick.rs`: the room, the touches, the windows) are mirrored
//! here; nothing else of the app is built.
//!
//! Sandboxed: an accessory app (no Dock icon, no menu bar), no settings
//! read or written, no module, no keychain, network, AppleScript, hotkey,
//! microphone, camera or screen capture. The pointer the windows see is set
//! by the script (`cursor::pretend`), the user's own is never moved; clicks
//! and drags are `NSEvent`s sent to the window, and its touches come back
//! through its own `Handlers::touch`. It quits by itself, after 57 s at
//! most (a watchdog), even on error.
//!
//! `cargo run --release --example jelly_live_check -- <out dir>`: writes
//! `report.json` and `frames/*.png` there (each frame twice: as drawn,
//! transparent, and `*_debug.png` over a checker with the hit boxes).

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use block2::RcBlock;
use glam::DVec2;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSApplication, NSApplicationActivationPolicy, NSEvent, NSEventModifierFlags, NSEventType,
    NSScreen, NSStatusWindowLevel, NSWindowOcclusionState,
};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{
    NSPoint, NSProcessInfo, NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize, NSTimer,
};
use objc2_quartz_core::{CACurrentMediaTime, CAMetalLayer};
use serde_json::{Map, Value, json};
use wibble::behavior::{Attention, Creature, Overhead, PointerPlay, Temperament, World};
use wibble::creature::footprint::{Footprint, Rect};
use wibble::creature::palette::{self, Palette};
use wibble::creature::scene::SceneActivity;
use wibble::render::Quality;
use wibble::ui::creature_view::{self, Capture, CreatureStage, FrameStats, Reach};
use wibble::ui::creature_window::{CreatureWindow, Handlers, Role};
use wibble::ui::cursor;
use wibble::ui::design::thought::{self, Thought};
use wibble::ui::displays::{self, Display};
use wibble::ui::touch::Touch;

/// Ticks a second, as the app ticks while the creature is awake at rest
/// (it ticks 60 on the display's frames once it moves, `app::cadence`:
/// this check keeps its own timer), and the
/// longest stretch of time one tick runs the behaviour over.
const HZ: f64 = 30.0;
const LONGEST_STEP: f64 = 0.1;
/// The behaviour's dice, the same each run.
const SEED: u64 = 7;
/// The watchdog quits the process this long after launch, whatever happens.
const WATCHDOG: Duration = Duration::from_secs(57);

type Report = Arc<Mutex<Map<String, Value>>>;

thread_local! {
    static HARNESS: RefCell<Option<Harness>> = const { RefCell::new(None) };
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("wibble-live"));
    let frames = out.join("frames");
    if let Err(error) = std::fs::create_dir_all(&frames) {
        eprintln!("live check: {}: {error}", frames.display());
        std::process::exit(1);
    }
    let started = Instant::now();
    let host_start = CACurrentMediaTime();
    let report: Report = Arc::new(Mutex::new(Map::new()));
    watchdog(&report, &out, started);
    std::panic::set_hook(Box::new({
        let (report, out) = (Arc::clone(&report), out.clone());
        move |info| {
            eprintln!("live check: panic: {info}");
            note(&report, "panic", json!(info.to_string()));
            finish(&report, &out, 3);
        }
    }));
    // SAFETY: still single threaded but for the watchdog, which reads no
    // environment.
    unsafe {
        // The qualities and sizes the script sets are under test, not the
        // environment's.
        std::env::remove_var("WIBBLE_QUALITY");
        std::env::remove_var("WIBBLE_SIZE");
    }

    let Some(main_thread) = MainThreadMarker::new() else {
        eprintln!("live check: not on the main thread");
        std::process::exit(1);
    };
    let app = NSApplication::sharedApplication(main_thread);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    if let Err(error) = wibble::ui::design::start(main_thread) {
        eprintln!("live check: design: {error}");
    }
    let harness = Harness::new(main_thread, out, Arc::clone(&report), started, host_start);
    HARNESS.with(|cell| cell.replace(Some(harness)));
    start_ticking();
    app.run();
}

/// Ticks the harness `HZ` times a second from the main run loop, in every
/// mode (a tracking loop does not stop it).
fn start_ticking() {
    let each_tick = RcBlock::new(|_: NonNull<NSTimer>| {
        HARNESS.with(|cell| {
            if let Ok(mut harness) = cell.try_borrow_mut()
                && let Some(harness) = harness.as_mut()
            {
                harness.tick();
            }
        });
    });
    // SAFETY: the block runs on the main thread only, fired by its run loop.
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(1.0 / HZ, true, &each_tick) };
    // SAFETY: a new timer handed to the main run loop, in the common modes
    // (a constant of Foundation's).
    unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
}

/// Quits the process `WATCHDOG` after `started`, the report written with
/// what it has.
fn watchdog(report: &Report, out: &Path, started: Instant) {
    let (report, out) = (Arc::clone(report), out.to_path_buf());
    std::thread::spawn(move || {
        std::thread::sleep(WATCHDOG.saturating_sub(started.elapsed()));
        eprintln!("live check: watchdog, quitting");
        note(&report, "watchdog", json!("timed out"));
        finish(&report, &out, 2);
    });
}

fn note(report: &Report, key: &str, value: Value) {
    if let Ok(mut map) = report.lock() {
        map.insert(key.to_string(), value);
    }
}

/// Writes the report and quits with `code`.
fn finish(report: &Report, out: &Path, code: i32) -> ! {
    let text = report
        .lock()
        .map(|map| serde_json::to_string_pretty(&Value::Object(map.clone())).unwrap_or_default())
        .unwrap_or_default();
    let path = out.join("report.json");
    if let Err(error) = std::fs::write(&path, text) {
        eprintln!("live check: {}: {error}", path.display());
    }
    std::process::exit(code);
}

/// CPU seconds this process used so far, user and system.
fn cpu_seconds() -> f64 {
    // SAFETY: getrusage fills the struct it is given.
    let usage = unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage
    };
    let tv = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
    tv(usage.ru_utime) + tv(usage.ru_stime)
}

/// What a frame was drawn with, as the harness saw it.
#[derive(Clone, Copy)]
struct Drawn {
    reach: Reach,
    shift: (f64, f64),
    footprint: Footprint,
}

/// One step of the script: called each tick with the seconds since it
/// began, until it says it is done.
type Step = Box<dyn FnMut(&mut Harness, f64) -> bool>;

/// What the frame counters said at the start of a measure.
#[derive(Clone, Copy)]
struct Mark {
    at: Instant,
    cpu: f64,
    drawn: u64,
    presented: u64,
    skipped: u64,
    finished: u64,
    gpu_ns: u64,
    ticks: u64,
    double_draws: u64,
}

/// The display the creature is on this tick, and its room there.
struct Room {
    displays: Vec<Display>,
    home: Display,
    world: World,
}

struct Harness {
    mtm: MainThreadMarker,
    out: PathBuf,
    report: Report,
    started: Instant,
    host_start: f64,
    body: CreatureWindow,
    spill: CreatureWindow,
    stage: CreatureStage,
    creature: Creature,
    /// The y of the floor the creature stands on, on screen.
    floor: f64,
    attention: Attention,
    /// The scene's activity, forced (sleeping), when set.
    force: Option<SceneActivity>,
    /// Nothing moves: the creature keeps its last frame (the windows still
    /// draw it, as a new look asks).
    frozen: bool,
    /// The body window stays out of sight: the tick does not order it in.
    kept_hidden: bool,
    /// Where the windows see the pointer.
    pointer: NSPoint,
    /// What the body window's handler was told, not yet handled.
    touches: Rc<RefCell<Vec<Touch>>>,
    stats: Arc<FrameStats>,
    spill_stats: Arc<FrameStats>,
    last_tick: Instant,
    ticks: u64,
    /// The longest gap between two ticks and the longest tick since the
    /// last mark (seconds).
    worst_gap: f64,
    worst_tick: f64,
    tick_seconds: f64,
    steps: VecDeque<(String, Step)>,
    step_started: Option<Instant>,
    touches_seen: Vec<String>,
    failures: Vec<String>,
    /// Where the loop and hands were on the last frames drawn, by the
    /// frame counter after each.
    reach_drawn: VecDeque<(u64, Drawn)>,
    /// The frames read back, straight RGBA, by name.
    captures: HashMap<String, Vec<u8>>,
    /// Ticks that drew the creature's window more than once.
    double_draws: u64,
}

/// A creature at `x` with `footprint`, which never hunts the pointer: the
/// script moves the pointer around it and must not start a game.
fn creature_at(x: f64, footprint: Footprint) -> Creature {
    creature_with(x, footprint, SEED)
}

/// As [`creature_at`], with the dice of `seed`.
fn creature_with(x: f64, footprint: Footprint, seed: u64) -> Creature {
    let mut creature = Creature::new(x, footprint, &Temperament::JELLY, seed);
    creature.set_pointer_play(PointerPlay::Off);
    creature
}

impl Harness {
    fn new(
        mtm: MainThreadMarker,
        out: PathBuf,
        report: Report,
        started: Instant,
        host_start: f64,
    ) -> Self {
        let footprint = Footprint::jelly(1.0);
        let touches: Rc<RefCell<Vec<Touch>>> = Rc::default();
        let handlers = Handlers {
            touch: {
                let touches = Rc::clone(&touches);
                Rc::new(move |touch| touches.borrow_mut().push(touch))
            },
            // The menu itself is never opened here.
            menu: Rc::new(|_, _| {}),
            // Nothing is dropped on it here.
            drag: Rc::new(|_| {}),
        };
        let body = CreatureWindow::new(mtm, Role::Body, &footprint, Some(handlers));
        let spill = CreatureWindow::new(mtm, Role::Spill, &footprint, None);
        let stats = Arc::new(FrameStats::default());
        let spill_stats = Arc::new(FrameStats::default());
        body.count_frames(Arc::clone(&stats));
        spill.count_frames(Arc::clone(&spill_stats));
        let mut harness = Self {
            mtm,
            out,
            report,
            started,
            host_start,
            body,
            spill,
            stage: CreatureStage::new(),
            creature: creature_at(0.0, footprint),
            floor: 0.0,
            attention: Attention::default(),
            force: None,
            frozen: false,
            kept_hidden: false,
            pointer: NSPoint::new(0.0, 0.0),
            touches,
            stats,
            spill_stats,
            last_tick: Instant::now(),
            ticks: 0,
            worst_gap: 0.0,
            worst_tick: 0.0,
            tick_seconds: 0.0,
            steps: VecDeque::new(),
            step_started: None,
            touches_seen: Vec::new(),
            failures: Vec::new(),
            reach_drawn: VecDeque::new(),
            captures: HashMap::new(),
            double_draws: 0,
        };
        harness.light();
        harness.place_idle(1.0);
        harness.pointer_far();
        harness.note(
            "screens",
            json!(
                NSScreen::screens(mtm)
                    .iter()
                    .map(|s| {
                        let f = s.frame();
                        json!({"frame": [f.origin.x, f.origin.y, f.size.width, f.size.height],
                               "scale": s.backingScaleFactor()})
                    })
                    .collect::<Vec<_>>()
            ),
        );
        harness.script();
        harness
    }

    fn note(&self, key: &str, value: Value) {
        note(&self.report, key, value);
    }

    fn fail(&mut self, what: String) {
        eprintln!("live check: FAIL {what}");
        self.failures.push(what);
    }

    fn check(&mut self, ok: bool, what: impl Into<String>) -> bool {
        let what = what.into();
        if ok {
            println!("  ok   {what}");
        } else {
            self.fail(what);
        }
        ok
    }

    // --- The app's tick, mirrored from `src/app/tick.rs`. ---

    fn tick(&mut self) {
        let now = Instant::now();
        let gap = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;
        self.worst_gap = self.worst_gap.max(gap);
        self.ticks += 1;
        let busy = Instant::now();
        let room = self.room();
        // What the user did since the last tick first, then the creature.
        let touches: Vec<Touch> = self.touches.borrow_mut().drain(..).collect();
        for touch in touches {
            self.touches_seen.push(format!("{touch:?}"));
            self.touched(touch);
        }
        let drawn = self.stats.drawn.load(Ordering::Relaxed);
        if let Some(room) = room {
            self.animate(gap.min(LONGEST_STEP), &room);
        }
        let now_drawn = self.stats.drawn.load(Ordering::Relaxed);
        if now_drawn > drawn + 1 {
            self.double_draws += 1;
        }
        if now_drawn != drawn {
            let drawn = Drawn {
                reach: self.stage.reach(),
                shift: self.body.shift(),
                footprint: *self.creature.footprint(),
            };
            self.reach_drawn.push_back((now_drawn, drawn));
            if self.reach_drawn.len() > 16 {
                self.reach_drawn.pop_front();
            }
        }
        let spent = busy.elapsed().as_secs_f64();
        self.worst_tick = self.worst_tick.max(spent);
        self.tick_seconds += spent;
        self.run_script();
    }

    /// The creature's body box on screen.
    fn body_rect(&self) -> NSRect {
        let body = self.creature.footprint().body;
        let at = self.creature.position();
        NSRect::new(
            NSPoint::new(at.x + body.x, self.floor + at.y + body.y),
            NSSize::new(body.width, body.height),
        )
    }

    /// The display under the creature's body and its room there; a new
    /// floor when that display's is not the one it stood on.
    fn room(&mut self) -> Option<Room> {
        let displays = displays::current(self.mtm);
        let home = displays::home_of(middle_of(self.body_rect()), &displays)?;
        let floor = home.visible.origin.y;
        if floor != self.floor {
            self.creature.shift_ground(floor - self.floor);
            self.floor = floor;
        }
        let open = displays::openings(&home, self.body_rect(), &displays);
        let world = world_on(&home, self.creature.footprint()).with_openings(open);
        Some(Room {
            displays,
            home,
            world,
        })
    }

    fn touched(&mut self, touch: Touch) {
        match touch {
            Touch::Lift => self.creature.lift(),
            Touch::CarryTo { x, y } => self.creature.carry_to(x, y - self.floor),
            Touch::Drop => self.creature.let_go(),
            Touch::Rub(distance) => self.creature.rub(distance),
            // A tap opens the detail view in the app: only recorded here.
            Touch::Tap | Touch::Wipe(_) | Touch::TapSuds | Touch::TapHeld | Touch::Pull => {}
        }
    }

    /// The creature's part of the app's tick (no toys, no detail view, no
    /// held pointer): the behaviour over `dt`, shown in its two windows.
    fn animate(&mut self, dt: f64, room: &Room) {
        let floor = self.floor;
        if self.creature.is_carried()
            && let Some(origin) = self.body.carry_origin()
        {
            self.creature.carry_to(origin.x, origin.y - floor);
        }
        let pointer = cursor::location();
        self.creature
            .see_pointer(Some(DVec2::new(pointer.x, pointer.y - floor)));
        let dt = if self.frozen { 0.0 } else { dt };
        self.creature.tick(dt, &room.world, self.attention);

        let footprint = *self.creature.footprint();
        let at = self.creature.position();
        let origin = NSPoint::new(at.x, floor + at.y);
        let canvas = footprint.canvas();
        let frame = NSRect::new(
            NSPoint::new(origin.x, origin.y - footprint.pad),
            NSSize::new(canvas.x, canvas.y),
        );
        let overhead = self.creature.overhead(self.attention);
        let mut scene = self.creature.scene(self.attention);
        if let Some(activity) = self.force {
            scene.activity = activity;
        }
        self.stage.update(dt, &scene);

        let (fitted, _) = displays::fit(frame, &room.home);
        self.body.place(fitted, origin, false);
        let fresh = !self.kept_hidden && !self.body.is_shown();
        if fresh {
            self.body.prime();
        }
        self.body
            .show_creature(&mut self.stage, &scene, overhead, None);
        if fresh {
            self.body.front();
        }
        match displays::neighbour_of(frame, &room.home, &room.displays) {
            Some(next) => {
                let (over, _) = displays::fit(frame, &next);
                self.spill.place(over, origin, false);
                let fresh = !self.spill.is_shown();
                if fresh {
                    self.spill.prime();
                }
                self.spill
                    .show_creature(&mut self.stage, &scene, overhead, None);
                if fresh {
                    self.spill.front();
                }
            }
            None => {
                if self.spill.is_shown() {
                    self.spill.hide();
                }
            }
        }
    }

    /// The new size the creature module would ask for: the creature keeps
    /// its middle, its windows take the new canvas.
    fn resize_creature(&mut self, size: f64) {
        let footprint = Footprint::jelly(size);
        if footprint == *self.creature.footprint() {
            return;
        }
        self.creature.resize(footprint);
        self.body.resize(&footprint);
        self.spill.resize(&footprint);
    }

    // --- Setting the scene. ---

    /// The primary display's room for the creature, and its floor.
    fn primary_room(&self) -> Option<(World, f64)> {
        let display = displays::current(self.mtm).into_iter().next()?;
        Some((
            world_on(&display, self.creature.footprint()),
            display.visible.origin.y,
        ))
    }

    /// A fresh creature at `size`, standing still near the primary
    /// display's right corner (the detail view "open" holds it there).
    fn place_idle(&mut self, size: f64) {
        self.place(size, false);
    }

    /// As [`Harness::place_idle`], in the middle of the display if `middle`.
    fn place(&mut self, size: f64, middle: bool) {
        let footprint = Footprint::jelly(size);
        let (world, floor) = self
            .primary_room()
            .unwrap_or((World::for_area(0.0, 800.0, 600.0, &footprint), 0.0));
        self.floor = floor;
        let x = if middle {
            (world.left + world.right) / 2.0
        } else {
            world.right - 24.0
        };
        self.creature = creature_at(x, footprint);
        self.attention = Attention {
            panel_open: true,
            ..Attention::default()
        };
        self.force = None;
    }

    /// A fresh creature walking: its first seconds run ahead, out of sight,
    /// until it sets off on a stroll long enough for a measure.
    fn place_walking(&mut self) {
        self.place_walking_from(false);
    }

    /// As [`Harness::place_walking`], from the middle of the display: the
    /// window whole on it, its draw shift steady.
    fn place_walking_middle(&mut self) {
        self.place_walking_from(true);
    }

    fn place_walking_from(&mut self, middle: bool) {
        let size = self.creature.footprint().size;
        self.place(size, middle);
        self.attention = Attention::default();
        let footprint = *self.creature.footprint();
        let (world, _) = self
            .primary_room()
            .unwrap_or((World::for_area(0.0, 800.0, 600.0, &footprint), 0.0));
        let start = self.creature.position().x;
        let far = self.pointer;
        let pointer = Some(DVec2::new(far.x, far.y - self.floor));
        // Runs `creature` ahead until it sets off walking, then on while it
        // walks, `seconds` at most: when it set off, and for how long.
        let walks = |creature: &mut Creature, seconds: f64, all_the_way: bool| {
            let dt = 1.0 / HZ;
            let mut t = 0.0;
            let step = |creature: &mut Creature, t: &mut f64| {
                creature.see_pointer(pointer);
                creature.tick(dt, &world, Attention::default());
                *t += dt;
            };
            while t < seconds && creature.activity() != SceneActivity::Walking {
                step(creature, &mut t);
            }
            let set_off = t;
            while all_the_way && t < seconds && creature.activity() == SceneActivity::Walking {
                step(creature, &mut t);
            }
            (set_off, t - set_off)
        };
        // The first dice whose first stroll lasts a measure and more.
        for seed in SEED..SEED + 16 {
            let mut twin = creature_with(start, footprint, seed);
            let (set_off, walked) = walks(&mut twin, 40.0, true);
            if walked >= 4.0 {
                let mut creature = creature_with(start, footprint, seed);
                walks(&mut creature, set_off + 1.0, false);
                self.creature = creature;
                return;
            }
        }
        eprintln!("live check: no stroll of 4 s found, the creature rests");
    }

    /// The pointer far from the creature, on the main screen.
    fn pointer_far(&mut self) {
        let at = NSScreen::mainScreen(self.mtm).map_or(NSPoint::new(10.0, 10.0), |s| {
            let f = s.visibleFrame();
            NSPoint::new(f.origin.x + 40.0, f.origin.y + f.size.height - 40.0)
        });
        self.set_pointer(at);
    }

    fn set_pointer(&mut self, at: NSPoint) {
        self.pointer = at;
        cursor::pretend(Some(at));
    }

    /// The screen point of the footprint point `p` (window points, y up,
    /// before the shift).
    fn screen_point(&self, p: DVec2) -> NSPoint {
        let origin = self.body.frame().origin;
        let (dx, dy) = self.body.shift();
        NSPoint::new(origin.x + dx + p.x, origin.y + dy + p.y)
    }

    fn appearance(&self, dark: bool) {
        // SAFETY: AppKit's appearance name constants are immutable statics.
        let name = unsafe {
            if dark {
                NSAppearanceNameDarkAqua
            } else {
                NSAppearanceNameAqua
            }
        };
        let appearance = NSAppearance::appearanceNamed(name);
        self.body.panel().setAppearance(appearance.as_deref());
        self.spill.panel().setAppearance(appearance.as_deref());
    }

    fn light(&self) {
        self.appearance(false);
    }

    fn set_quality(&mut self, quality: Quality) {
        self.stage.set_quality(quality, false);
    }

    /// A mouse event at the screen point `at` in the creature's window.
    fn mouse_event(&self, kind: NSEventType, at: NSPoint) -> Option<Retained<NSEvent>> {
        let frame = self.body.frame();
        let local = NSPoint::new(at.x - frame.origin.x, at.y - frame.origin.y);
        NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind,
            local,
            NSEventModifierFlags::empty(),
            NSProcessInfo::processInfo().systemUptime(),
            self.body.panel().windowNumber(),
            None,
            0,
            1,
            1.0,
        )
    }

    /// Sends a mouse event at the screen point `at` to the creature's
    /// window, as AppKit would deliver it.
    fn send_mouse(&self, kind: NSEventType, at: NSPoint) {
        match self.mouse_event(kind, at) {
            Some(event) => self.body.panel().sendEvent(&event),
            None => eprintln!("live check: no {kind:?} event"),
        }
    }

    fn mark(&self) -> Mark {
        Mark {
            at: Instant::now(),
            cpu: cpu_seconds(),
            drawn: self.stats.drawn.load(Ordering::Relaxed),
            presented: self.stats.presented.load(Ordering::Relaxed),
            skipped: self.stats.skipped.load(Ordering::Relaxed),
            finished: self.stats.finished.load(Ordering::Relaxed),
            gpu_ns: self.stats.gpu_ns.load(Ordering::Relaxed),
            ticks: self.ticks,
            double_draws: self.double_draws,
        }
    }

    fn reset_worst(&mut self) {
        self.worst_gap = 0.0;
        self.worst_tick = 0.0;
        self.tick_seconds = 0.0;
    }

    /// What happened since `from`: rates per second, GPU and CPU.
    fn measured(&self, from: Mark) -> Value {
        let now = self.mark();
        let secs = now.at.duration_since(from.at).as_secs_f64().max(1e-3);
        let finished = now.finished - from.finished;
        let ticks = (now.ticks - from.ticks).max(1);
        json!({
            "seconds": round(secs, 2),
            "ticks_per_s": round((now.ticks - from.ticks) as f64 / secs, 1),
            "drawn_per_s": round((now.drawn - from.drawn) as f64 / secs, 1),
            "presented_per_s": round((now.presented - from.presented) as f64 / secs, 1),
            "skipped": now.skipped - from.skipped,
            "gpu_ms_per_frame": round((now.gpu_ns - from.gpu_ns) as f64 / 1e6 / finished.max(1) as f64, 3),
            "cpu_percent_of_a_core": round(100.0 * (now.cpu - from.cpu) / secs, 2),
            "main_thread_ms_per_tick": round(1000.0 * self.tick_seconds / ticks as f64, 3),
            "worst_tick_ms": round(1000.0 * self.worst_tick, 2),
            "worst_gap_between_ticks_ms": round(1000.0 * self.worst_gap, 1),
            "ticks_drawing_twice": now.double_draws - from.double_draws,
        })
    }

    // --- The script. ---

    fn run_script(&mut self) {
        let Some((name, mut step)) = self.steps.pop_front() else {
            self.done();
        };
        let started = *self.step_started.get_or_insert_with(Instant::now);
        self.note("step", json!(name.clone()));
        if step(self, started.elapsed().as_secs_f64()) {
            self.step_started = None;
        } else {
            self.steps.push_front((name, step));
        }
    }

    fn step(&mut self, name: &str, step: impl FnMut(&mut Harness, f64) -> bool + 'static) {
        self.steps.push_back((name.to_string(), Box::new(step)));
    }

    /// Waits `seconds`.
    fn wait(&mut self, seconds: f64) {
        self.step("wait", move |_, t| t >= seconds);
    }

    fn script(&mut self) {
        self.step("launch", |h, t| {
            let drawn = h.stats.drawn.load(Ordering::Relaxed);
            let first = f64::from_bits(h.stats.first_presented.load(Ordering::Relaxed));
            if first > 0.0 {
                let ms = (first - h.host_start) * 1000.0;
                h.note(
                    "launch",
                    json!({
                        "first_frame_on_screen_ms": round(ms, 1),
                        "first_frame_on_screen_tick": h.ticks,
                        "drawn_before_it": drawn,
                    }),
                );
                println!("first frame on screen {ms:.0} ms after launch");
                return true;
            }
            if t > 10.0 {
                let occlusion = h.body.panel().occlusionState();
                h.fail(format!(
                    "no frame on screen 10 s after launch (drawn {drawn}, live {}, visible {}, occlusion {:?})",
                    h.body.is_live(),
                    h.body.panel().isVisible(),
                    occlusion
                ));
                return true;
            }
            false
        });
        self.wait(0.3);
        self.step("window", |h, _| {
            h.check_window(1.0);
            true
        });
        self.pointer_steps();
        self.capture("idle_light", 0.0, |_| {});
        // A tick draws once at most: 30 a second; Battery caps the motion
        // at `SPARE_FPS`, and so does the sleep on every quality.
        let most = |quality: Quality| match quality {
            Quality::Battery => f64::from(creature_view::SPARE_FPS) + 0.5,
            _ => HZ + 0.5,
        };
        for quality in [Quality::Battery, Quality::Balanced, Quality::Effects] {
            self.measure(
                &format!("idle_{quality:?}"),
                quality,
                4.0,
                most(quality),
                |h| h.place_idle(1.0),
            );
        }
        // Here, by the screen's edge, the window is kept whole and the draw
        // shifted: on Battery a new shift draws at once, past the cap (a
        // known choice left open). In the middle of the screen the cap holds.
        for quality in [Quality::Battery, Quality::Balanced, Quality::Effects] {
            let most = most(quality).max(HZ + 0.5);
            self.measure(&format!("walking_{quality:?}"), quality, 2.5, most, |h| {
                h.place_walking()
            });
        }
        self.measure(
            "walking_Battery_middle",
            Quality::Battery,
            2.5,
            most(Quality::Battery),
            |h| h.place_walking_middle(),
        );
        self.loop_pointer_steps();
        self.step("walking capture", |h, _| {
            h.set_quality(Quality::Balanced);
            h.place_walking();
            true
        });
        self.capture("walking", 0.8, |_| {});
        self.step("click", |h, _| {
            h.place_idle(1.0);
            true
        });
        self.wait(0.5);
        self.click_steps();
        self.menu_steps();
        self.petting_steps();
        self.capture("petted", 0.0, |h| h.pointer_far());
        self.hidden_steps();
        self.overhead_steps();
        self.drag_steps();
        self.step("sleep", |h, _| {
            h.place_idle(1.0);
            h.force = Some(SceneActivity::Sleeping);
            true
        });
        self.measure(
            "sleeping_Balanced",
            Quality::Balanced,
            3.0,
            f64::from(creature_view::SPARE_FPS) + 0.5,
            |_| {},
        );
        self.capture("sleeping", 0.0, |h| h.place_idle(1.0));
        // Awake again, and its eyes open, before the light and dark frames
        // are frozen.
        self.wait(1.5);
        self.step("freeze", |h, _| {
            h.frozen = true;
            true
        });
        self.capture("idle_light_before_dark", 0.5, |_| {});
        self.step("dark", |h, _| {
            h.appearance(true);
            true
        });
        self.capture("idle_dark", 0.2, |h| h.light());
        self.capture("idle_light_after_dark", 0.2, |h| h.frozen = false);
        self.step("dark compared", |h, _| {
            let diff = |a: &str, b: &str| {
                let (Some(a), Some(b)) = (h.captures.get(a), h.captures.get(b)) else {
                    return f64::NAN;
                };
                mean_difference(a, b)
            };
            let light = diff("idle_light_before_dark", "idle_light_after_dark");
            let dark = diff("idle_light_before_dark", "idle_dark");
            h.note(
                "dark_theme",
                json!({"light_vs_light": round(light, 2), "light_vs_dark": round(dark, 2)}),
            );
            h.check(
                dark > 2.0 * light.max(0.5),
                format!("the dark theme draws differently (mean difference {dark:.2} vs {light:.2} light to light)"),
            );
            true
        });
        for (name, palette) in palette::THEMES {
            let label = format!("palette_{}", name.to_lowercase());
            self.step(&label, move |h, _| {
                h.stage.set_palette(palette);
                true
            });
            // The wash takes 1.1 s.
            self.capture(&label, 1.3, |_| {});
        }
        self.step("palette back", |h, _| {
            h.stage.set_palette(Palette::default());
            true
        });
        self.wait(1.3);
        for (name, size) in [("tiny", 0.6), ("huge", 1.7), ("standard", 1.0)] {
            self.resize_steps(name, size);
        }
        self.step("spill", |h, _| {
            let screens = NSScreen::screens(h.mtm).len();
            h.note(
                "spill",
                json!({
                    "screens": screens,
                    "reached": screens > 1,
                    "drawn_while_hidden": h.spill_stats.drawn.load(Ordering::Relaxed),
                    "visible": h.spill.panel().isVisible(),
                }),
            );
            true
        });
    }

    fn done(&mut self) -> ! {
        let failures = std::mem::take(&mut self.failures);
        let total = self.started.elapsed().as_secs_f64();
        self.note("failures", json!(failures));
        self.note("seconds", json!(round(total, 1)));
        self.note(
            "touches_seen",
            json!(
                self.touches_seen
                    .iter()
                    .take(60)
                    .cloned()
                    .collect::<Vec<_>>()
            ),
        );
        self.note("step", json!("done"));
        println!(
            "live check: {} failure(s) in {total:.1} s, report in {}",
            failures.len(),
            self.out.join("report.json").display()
        );
        cursor::pretend(None);
        finish(&self.report, &self.out, i32::from(!failures.is_empty()));
    }

    /// Measures `seconds` at `quality` after `setup`, and checks that no
    /// frame was skipped, no tick drew twice and at most `most` frames a
    /// second were drawn.
    fn measure(
        &mut self,
        name: &str,
        quality: Quality,
        seconds: f64,
        most: f64,
        mut setup: impl FnMut(&mut Harness) + 'static,
    ) {
        let name = name.to_string();
        let mut from: Option<Mark> = None;
        self.step(&name.clone(), move |h, t| {
            if from.is_none() {
                h.set_quality(quality);
                setup(h);
                // A quarter second to settle (a new look draws at once).
                if t < 0.25 {
                    return false;
                }
                h.reset_worst();
                from = Some(h.mark());
                return false;
            }
            if t < seconds + 0.25 {
                return false;
            }
            let Some(from) = from else { return true };
            let measured = h.measured(from);
            println!("{name}: {measured}");
            let count = |key: &str| measured[key].as_f64().unwrap_or(f64::NAN);
            let (skipped, twice, drawn) = (
                count("skipped"),
                count("ticks_drawing_twice"),
                count("drawn_per_s"),
            );
            h.check(
                skipped == 0.0,
                format!("{name}: no frame skipped ({skipped})"),
            );
            h.check(
                twice == 0.0,
                format!("{name}: no tick draws twice ({twice})"),
            );
            h.check(
                drawn <= most,
                format!("{name}: {drawn} frames a second drawn, {most} at most"),
            );
            h.note(&format!("measure_{name}"), measured);
            true
        });
    }

    /// Waits `after` seconds, reads back the next frame drawn, saves it as
    /// `name` and checks it against the footprint; then `then`.
    fn capture(&mut self, name: &str, after: f64, mut then: impl FnMut(&mut Harness) + 'static) {
        let name = name.to_string();
        let mut asked: Option<f64> = None;
        self.step(&format!("capture {name}"), move |h, t| {
            if t < after {
                return false;
            }
            let Some(at) = asked else {
                if h.body.capture_next() {
                    asked = Some(t);
                } else if t > after + 3.0 {
                    h.fail(format!("{name}: no Metal view to read back"));
                    then(h);
                    return true;
                }
                return false;
            };
            if let Some(capture) = h.body.take_capture() {
                let reach = h.reach_of(&capture);
                h.analyse(&name, &capture, &reach);
                then(h);
                return true;
            }
            if t - at > 2.0 {
                h.fail(format!("{name}: the frame never came back"));
                then(h);
                return true;
            }
            false
        });
    }

    /// Where the loop and hands were on the frame `capture` read back.
    fn reach_of(&self, capture: &Capture) -> Drawn {
        self.reach_drawn
            .iter()
            .find(|(count, _)| Some(*count) == capture.drawn)
            .map(|(_, drawn)| *drawn)
            .unwrap_or_else(|| {
                eprintln!("live check: frame {:?} not in the history", capture.drawn);
                Drawn {
                    reach: self.stage.reach(),
                    shift: self.body.shift(),
                    footprint: *self.creature.footprint(),
                }
            })
    }

    // --- The checks. ---

    fn check_window(&mut self, size: f64) {
        let panel = self.body.panel();
        let footprint = Footprint::jelly(size);
        let canvas = footprint.canvas();
        let frame = panel.frame();
        let background = panel.backgroundColor().alphaComponent();
        let scale = panel.backingScaleFactor();
        let screen = panel.screen().map(|s| s.frame());
        let body = footprint.body;
        let (dx, dy) = self.body.shift();
        let body_on_screen = NSRect::new(
            NSPoint::new(frame.origin.x + dx + body.x, frame.origin.y + dy + body.y),
            NSSize::new(body.width, body.height),
        );
        let showing = displays::home_of(middle_of(body_on_screen), &displays::current(self.mtm))
            .map(|d| d.frame);
        let layer = metal_layer(&self.body);
        let layer_info = layer.as_ref().map(|layer| {
            let drawable = layer.drawableSize();
            json!({
                "opaque": layer.isOpaque(),
                "contents_scale": layer.contentsScale(),
                "drawable_size": [drawable.width, drawable.height],
                "framebuffer_only": layer.framebufferOnly(),
                "maximum_drawable_count": layer.maximumDrawableCount(),
            })
        });
        let level = panel.level();
        let occlusion = panel.occlusionState();
        let info = json!({
            "frame": [frame.origin.x, frame.origin.y, frame.size.width, frame.size.height],
            "expected_size": [canvas.x, canvas.y],
            "opaque": panel.isOpaque(),
            "background_alpha": background,
            "has_shadow": panel.hasShadow(),
            "level": level,
            "backing_scale": scale,
            "screen": screen.map(|f| [f.origin.x, f.origin.y, f.size.width, f.size.height]),
            "visible": panel.isVisible(),
            "occluded": !occlusion.contains(NSWindowOcclusionState::Visible),
            "ignores_mouse": panel.ignoresMouseEvents(),
            "shift": [dx, dy],
            "floor": self.floor,
            "metal_layer": layer_info,
        });
        println!("window: {info}");
        self.note(&format!("window_{size}"), info);
        let opaque = panel.isOpaque();
        self.check(!opaque, "the window is not opaque");
        self.check(background == 0.0, "its background is clear");
        self.check(level == NSStatusWindowLevel, "at the status window level");
        // AppKit keeps a window's frame in whole points: a canvas of x.5
        // points gets a window half a point taller, its view kept exact.
        let sized = (frame.size.width - canvas.x).abs() <= 0.5
            && (frame.size.height - canvas.y).abs() <= 0.5;
        self.check(
            sized,
            format!(
                "sized {}x{} (Footprint::jelly({size}).canvas), is {}x{}",
                canvas.x, canvas.y, frame.size.width, frame.size.height
            ),
        );
        self.check(
            screen.is_some() && screen == showing,
            "on the screen the creature stands on",
        );
        if let Some(layer) = layer {
            self.check(!layer.isOpaque(), "its Metal layer is not opaque");
            // The drawables cover the view pixel for pixel; the view is
            // the window's content, in whole points (the canvas within half
            // a point, checked above).
            let d = layer.drawableSize();
            let view = self.body.host_view().bounds().size;
            let exact = (d.width - (view.width * scale).round()).abs() < 0.5
                && (d.height - (view.height * scale).round()).abs() < 0.5;
            self.check(
                exact,
                format!(
                    "drawables {}x{} px for a view of {}x{} pt at {scale}x (canvas {}x{})",
                    d.width, d.height, view.width, view.height, canvas.x, canvas.y
                ),
            );
        } else {
            self.fail("no CAMetalLayer in the window".into());
        }
        // The feet on the floor: the drawing's ground is `pad` up from
        // the window's bottom, at the display's floor.
        let feet = frame.origin.y + dy;
        self.check(
            (feet - (self.floor + self.creature.position().y)).abs() < 0.5,
            format!(
                "the ground drawn at y {feet}, the creature's {}",
                self.floor + self.creature.position().y
            ),
        );
    }

    fn pointer_steps(&mut self) {
        let fp = Footprint::jelly(1.0);
        let body = fp.body;
        let points = [
            (
                "body",
                DVec2::new(body.center_x(), body.y + body.height * 0.5),
                true,
            ),
            ("hole (grab)", fp.grab, true),
            (
                "antenna",
                DVec2::new(fp.hit[1].center_x(), fp.hit[1].y + 0.5 * fp.hit[1].height),
                true,
            ),
            (
                "arm tip",
                DVec2::new(fp.hit[2].x + 2.0, fp.hit[2].y + 0.5 * fp.hit[2].height),
                true,
            ),
            (
                "window top left, off it",
                DVec2::new(4.0, fp.window.y - 4.0),
                false,
            ),
            (
                "beside the feet, off it",
                DVec2::new(body.x - 12.0, 4.0),
                false,
            ),
            (
                "in the pad, off it",
                DVec2::new(fp.window.x / 2.0, -fp.pad / 2.0),
                false,
            ),
            ("off the window", DVec2::new(-40.0, 40.0), false),
        ];
        for (name, p, on) in points {
            let mut waited = 0;
            self.step(&format!("pointer {name}"), move |h, _| {
                if waited == 0 {
                    let at = h.screen_point(p);
                    h.set_pointer(at);
                }
                waited += 1;
                // Two ticks: `show_creature` follows the pointer each tick.
                if waited < 3 {
                    return false;
                }
                let ignores = h.body.panel().ignoresMouseEvents();
                let says = fp.hits(p);
                h.check(
                    ignores != on && says == on,
                    format!("pointer {name}: hits {says}, the window takes the mouse: {}", !ignores),
                );
                let entry = json!({"point": name, "on_creature": on, "hits": says, "takes_mouse": !ignores});
                if let Ok(mut map) = h.report.lock() {
                    let list = map.entry("pointer").or_insert_with(|| json!([]));
                    if let Some(list) = list.as_array_mut() {
                        list.push(entry);
                    }
                }
                true
            });
        }
        self.step("pointer away", |h, _| {
            h.pointer_far();
            true
        });
    }

    /// While it walks, puts the pointer on the antenna's loop each tick
    /// and checks on the next one that the window takes the mouse exactly
    /// where the creature's view says it is on the creature: in the
    /// footprint's boxes or the loop and hands where they swung to.
    fn loop_pointer_steps(&mut self) {
        let mut first = true;
        let mut set: Option<DVec2> = None;
        let (mut checked, mut agreed, mut out_of_box, mut out_taken) = (0, 0, 0, 0);
        self.step("pointer on the swinging loop", move |h, t| {
            if std::mem::take(&mut first) {
                h.set_quality(Quality::Balanced);
                h.place_walking();
                return false;
            }
            let fp = *h.creature.footprint();
            let reach = h.stage.reach();
            if set.is_some() {
                // This tick's `show_creature` saw the pointer where it is
                // now in the window, which has moved on.
                let mouse = cursor::location();
                let origin = h.body.frame().origin;
                let (dx, dy) = h.body.shift();
                let p = DVec2::new(mouse.x - origin.x - dx, mouse.y - origin.y - dy);
                let takes = !h.body.panel().ignoresMouseEvents();
                let expected = fp.hits(p) || creature_view::reaches(&reach, p);
                checked += 1;
                agreed += u32::from(takes == expected);
                if !fp.hits(p) && expected {
                    out_of_box += 1;
                    out_taken += u32::from(takes);
                }
            }
            if t > 3.0 {
                h.check(
                    checked > 0 && agreed == checked,
                    format!("the window takes the mouse where the view says, {agreed} ticks of {checked}"),
                );
                // Walking, the loop swings out of its box: on those ticks
                // only the view's reach can take the mouse.
                h.check(
                    out_of_box > 0 && out_taken == out_of_box,
                    format!(
                        "the loop out of the antenna's box takes the mouse, {out_taken} ticks of {out_of_box}"
                    ),
                );
                h.note(
                    "loop_pointer",
                    json!({"ticks": checked, "agreed": agreed, "loop_out_of_its_box": out_of_box,
                           "taken_there": out_taken}),
                );
                h.pointer_far();
                return true;
            }
            // The pointer on the loop where it is now: the next tick it has
            // swung on a little, as under a hand held still.
            set = reach[0].map(|(centre, _)| centre);
            if let Some(p) = set {
                let at = h.screen_point(p);
                h.set_pointer(at);
            }
            false
        });
    }

    /// Something working: the dots over its head, drawn by Core Graphics in the
    /// creature's own view (under the Metal layer), read back from the
    /// view alone.
    fn overhead_steps(&mut self) {
        let mut first = true;
        self.step("overhead", move |h, t| {
            if std::mem::take(&mut first) {
                h.place_idle(1.0);
                h.attention.working = true;
                return false;
            }
            if t < 0.6 {
                return false;
            }
            let fp = *h.creature.footprint();
            let shift = h.body.shift();
            let overhead = h.creature.overhead(h.attention);
            let view = h.body.host_view();
            let bounds = view.bounds();
            let Some(rep) = view.bitmapImageRepForCachingDisplayInRect(bounds) else {
                h.fail("overhead: no bitmap to cache the view in".into());
                return true;
            };
            view.cacheDisplayInRect_toBitmapImageRep(bounds, &rep);
            let (w, hgt) = (rep.pixelsWide() as usize, rep.pixelsHigh() as usize);
            let (row, spp) = (rep.bytesPerRow() as usize, rep.samplesPerPixel() as usize);
            let alpha_first = rep
                .bitmapFormat()
                .contains(objc2_app_kit::NSBitmapFormat::AlphaFirst);
            let data = rep.bitmapData();
            if data.is_null() || spp < 4 {
                h.fail(format!("overhead: unreadable bitmap ({spp} samples)"));
                return true;
            }
            // SAFETY: the rep holds `hgt` rows of `row` bytes.
            let bytes = unsafe { std::slice::from_raw_parts(data, row * hgt) };
            let scale = w as f64 / bounds.size.width;
            let anchor = fp.facing(fp.chat, h.creature.facing() > 0.0);
            // The pebble hangs its tail over the anchor; its outline and
            // shadow reach a few points past its body.
            let pebble = thought::body(Thought::Dots(3), CGPoint::new(anchor.x, anchor.y));
            let margin = 4.0;
            let around = Rect::new(
                pebble.origin.x - margin,
                anchor.y - margin,
                pebble.size.width + 2.0 * margin,
                pebble.origin.y + pebble.size.height - anchor.y + 2.0 * margin,
            );
            let (mut near, mut far, mut rgba) = (0u64, 0u64, vec![0u8; w * hgt * 4]);
            for y in 0..hgt {
                for x in 0..w {
                    let i = y * row + x * spp;
                    let px = if alpha_first {
                        [bytes[i + 1], bytes[i + 2], bytes[i + 3], bytes[i]]
                    } else {
                        [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]
                    };
                    rgba[(y * w + x) * 4..][..4].copy_from_slice(&px);
                    if px[3] == 0 {
                        continue;
                    }
                    let p = DVec2::new(
                        (x as f64 + 0.5) / scale - shift.0,
                        (hgt - y) as f64 / scale - shift.1,
                    );
                    if around.contains(p) {
                        near += 1;
                    } else {
                        far += 1;
                    }
                }
            }
            let path = h.out.join("frames").join("overhead_dots_view.png");
            if let Err(error) = wibble::render::write_png(&path, w as u32, hgt as u32, &rgba) {
                h.fail(format!("overhead: {error}"));
            }
            h.note(
                "overhead",
                json!({"overhead": format!("{overhead:?}"), "anchor": [anchor.x, anchor.y], "pebble_box_pt": [around.x, around.y, around.right(), around.top()],
                       "drawn_near_px": near, "drawn_elsewhere_px": far}),
            );
            h.check(
                matches!(overhead, Overhead::Working { .. }),
                format!("working, it shows {overhead:?}"),
            );
            h.check(
                near > 0 && far == 0,
                format!("the dots drawn over its head only ({near} px there, {far} elsewhere)"),
            );
            h.attention.working = false;
            true
        });
    }

    /// The right-click menu comes only over the creature (the menu itself
    /// is not opened).
    fn menu_steps(&mut self) {
        self.step("menu", |h, _| {
            let fp = *h.creature.footprint();
            let on = h.screen_point(fp.grab);
            let off = h.screen_point(DVec2::new(4.0, fp.window.y - 4.0));
            let ask = |h: &Harness, at| {
                h.mouse_event(NSEventType::RightMouseDown, at)
                    .is_some_and(|event| h.body.would_open_menu(&event))
            };
            let (over, beside) = (ask(h, on), ask(h, off));
            h.check(
                over && !beside,
                format!("the menu over it ({over}), not beside it ({beside})"),
            );
            true
        });
    }

    /// Mouse moves over it, no button: strokes, then hearts.
    fn petting_steps(&mut self) {
        let mut moves = 0;
        let mut direct = false;
        self.step("petting", move |h, t| {
            if moves == 0 {
                h.place_idle(1.0);
                h.touches_seen.clear();
            }
            let fp = *h.creature.footprint();
            let body = fp.body;
            // Strokes across its body, 10 pt a tick (300 pt/s), turning at
            // its sides: slow enough not to read as a shake (behavior::shake).
            let span = body.width - 6.0;
            let travel = (f64::from(moves) * 10.0) % (2.0 * span);
            let x = body.x + 3.0 + if travel < span { travel } else { 2.0 * span - travel };
            let at = h.screen_point(DVec2::new(x, body.y + body.height * 0.75));
            h.set_pointer(at);
            let routed = h.touches_seen.iter().any(|e| e.starts_with("Rub"));
            if moves > 1 && t < 0.4 {
                h.send_mouse(NSEventType::MouseMoved, at);
            } else if moves > 1 {
                // AppKit routes moves by its tracking areas, from where the
                // real pointer is: a sent move does not reach the view.
                // Then the view's own handler, as AppKit calls it.
                if !direct && !routed {
                    direct = true;
                }
                if direct && let Some(event) = h.mouse_event(NSEventType::MouseMoved, at) {
                    // SAFETY: `mouseMoved:` takes an NSEvent, on the main thread.
                    let () = unsafe { objc2::msg_send![h.body.host_view(), mouseMoved: &*event] };
                }
            }
            moves += 1;
            if t < 2.0 && !h.creature.is_glowing() {
                return false;
            }
            let strokes = h.touches_seen.iter().filter(|e| e.starts_with("Rub")).count();
            let overhead = h.creature.overhead(h.attention);
            h.note(
                "petting",
                json!({"strokes": strokes, "glowing": h.creature.is_glowing(), "overhead": format!("{overhead:?}"),
                       "moves_sent_through_the_window_reached_the_view": !direct}),
            );
            h.check(
                strokes > 0 && h.creature.is_glowing(),
                format!("mouse moves over it pet it ({strokes} rubs, {overhead:?})"),
            );
            true
        });
    }

    /// Hidden, the window draws nothing; shown again, at once.
    fn hidden_steps(&mut self) {
        let mut stage = 0;
        let mut drawn = 0;
        self.step("hidden", move |h, t| {
            match stage {
                0 => {
                    h.kept_hidden = true;
                    h.body.hide();
                    drawn = h.stats.drawn.load(Ordering::Relaxed);
                    stage = 1;
                }
                1 if t > 0.8 => {
                    let while_hidden = h.stats.drawn.load(Ordering::Relaxed) - drawn;
                    h.check(
                        while_hidden == 0,
                        format!("hidden, it drew {while_hidden} frames"),
                    );
                    h.kept_hidden = false;
                    h.body.front();
                    drawn = h.stats.drawn.load(Ordering::Relaxed);
                    stage = 2;
                }
                2 if t > 1.0 => {
                    let after = h.stats.drawn.load(Ordering::Relaxed) - drawn;
                    h.check(
                        after > 0,
                        format!("shown again, it drew {after} frames in 0.2 s"),
                    );
                    return true;
                }
                _ => {}
            }
            false
        });
    }

    fn click_steps(&mut self) {
        let mut sent = 0;
        self.step("click on it", move |h, t| {
            let at = h.screen_point(h.creature.footprint().grab);
            match sent {
                0 => {
                    h.set_pointer(at);
                    sent = 1;
                    false
                }
                1 if t > 0.15 => {
                    h.touches_seen.clear();
                    h.send_mouse(NSEventType::LeftMouseDown, at);
                    sent = 2;
                    false
                }
                2 if t > 0.25 => {
                    h.send_mouse(NSEventType::LeftMouseUp, at);
                    sent = 3;
                    false
                }
                3 if t > 0.4 => {
                    let clicked = h.touches_seen.iter().any(|e| e == "Tap");
                    h.check(
                        clicked,
                        format!("a click on it is a tap ({:?})", h.touches_seen),
                    );
                    h.note("click", json!({"events": h.touches_seen.clone()}));
                    h.pointer_far();
                    true
                }
                _ => false,
            }
        });
    }

    /// Grabs it by the hole, lifts it 160 pt and 60 pt aside over 0.6 s,
    /// holds, lets go; then waits for it to land.
    fn drag_steps(&mut self) {
        let mut stage = 0;
        let mut start = NSPoint::new(0.0, 0.0);
        let mut window_start = NSPoint::new(0.0, 0.0);
        let mut trace: Vec<Value> = Vec::new();
        let mut released_at = 0.0;
        let mut top = 0.0f64;
        let mut asked_capture = false;
        let mut creature_start = DVec2::ZERO;
        self.step("drag", move |h, t| {
            let frame = h.body.frame();
            trace.push(json!([round(t, 3), round(h.creature.position().x, 1), round(h.creature.position().y, 1), format!("{:?}", h.creature.activity()), round(frame.origin.y, 1)]));
            match stage {
                0 => {
                    h.place_idle(1.0);
                    stage = 1;
                    false
                }
                1 if t > 0.4 => {
                    start = h.screen_point(h.creature.footprint().grab);
                    window_start = frame.origin;
                    creature_start = h.creature.position();
                    h.set_pointer(start);
                    stage = 2;
                    false
                }
                2 if t > 0.55 => {
                    h.touches_seen.clear();
                    h.send_mouse(NSEventType::LeftMouseDown, start);
                    stage = 3;
                    false
                }
                3 => {
                    let k = ((t - 0.6) / 0.6).clamp(0.0, 1.0);
                    let at = NSPoint::new(start.x - 60.0 * k, start.y + 160.0 * k);
                    if t > 0.6 {
                        h.set_pointer(at);
                        h.send_mouse(NSEventType::LeftMouseDragged, at);
                    }
                    if t > 1.0 && !asked_capture {
                        asked_capture = h.body.capture_next();
                        }
                    if let Some(capture) = h.body.take_capture() {
                        let reach = h.reach_of(&capture);
                        h.analyse("grabbed", &capture, &reach);
                    }
                    if t > 1.6 {
                        let held = h.creature.is_carried();
                        let moved = h.creature.position() - creature_start;
                        let window_moved = (frame.origin.x - window_start.x, frame.origin.y - window_start.y);
                        h.check(
                            held,
                            format!(
                                "held while dragged ({:?})",
                                h.touches_seen.iter().take(4).collect::<Vec<_>>()
                            ),
                        );
                        h.check(
                            (moved.x + 60.0).abs() < 1.5 && (moved.y - 160.0).abs() < 1.5,
                            format!(
                                "it followed the drag by ({:.1}, {:.1}), (-60, 160) expected (its window by {:.1}, {:.1}, kept whole on the screen)",
                                moved.x, moved.y, window_moved.0, window_moved.1
                            ),
                        );
                        let under = h.screen_point(h.creature.footprint().grab);
                        h.check(
                            (under.x - at.x).abs() < 1.5 && (under.y - at.y).abs() < 1.5,
                            format!("the hole stays under the pointer (off by {:.1}, {:.1})", under.x - at.x, under.y - at.y),
                        );
                        h.send_mouse(NSEventType::LeftMouseUp, at);
                        released_at = t;
                        stage = 4;
                    }
                    false
                }
                4 => {
                    if let Some(capture) = h.body.take_capture() {
                        let reach = h.reach_of(&capture);
                        h.analyse("grabbed", &capture, &reach);
                    }
                    top = top.max(h.creature.position().y);
                    let landed = h.creature.position().y == 0.0 && !h.creature.is_carried() && t - released_at > 0.1;
                    if landed || t - released_at > 4.0 {
                        let fell = t - released_at;
                        let frame = h.body.frame();
                        let (_, dy) = h.body.shift();
                        h.check(h.touches_seen.iter().any(|e| e == "Drop"), "the mouse up drops it");
                        h.check(landed, format!("it fell and landed in {fell:.2} s"));
                        h.check(
                            (frame.origin.y + dy - h.floor).abs() < 0.5,
                            format!("its feet back on the ground (window bottom {} + {dy} vs floor {})", frame.origin.y, h.floor),
                        );
                        h.note(
                            "drag",
                            json!({
                                "events": h.touches_seen.iter().take(8).cloned().collect::<Vec<_>>(),
                                "fall_seconds": round(fell, 3),
                                "height_at_release": round(top, 1),
                                "landed": landed,
                                "activity_after": format!("{:?}", h.creature.activity()),
                                "trace": trace.clone(),
                            }),
                        );
                        h.pointer_far();
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });
    }

    /// Resizes it to `size` in the middle of the screen: its window takes
    /// the new canvas, its middle and its feet stay.
    fn resize_steps(&mut self, name: &str, size: f64) {
        let label = format!("resize {name}");
        let mut first = true;
        self.step(&format!("{label}: placed"), move |h, t| {
            if std::mem::take(&mut first) {
                let size = h.creature.footprint().size;
                h.place(size, true);
            }
            t > 0.3
        });
        let mut before: Option<(f64, f64)> = None;
        let mut ticks = 0;
        self.step(&label, move |h, _| {
            let middle = |h: &Harness| {
                let fp = h.creature.footprint();
                let feet = h.screen_point(fp.origin);
                (feet.x, feet.y)
            };
            if before.is_none() {
                before = Some(middle(h));
                h.resize_creature(size);
                return false;
            }
            ticks += 1;
            if ticks < 4 {
                return false;
            }
            let Some(old) = before else { return true };
            let new = middle(h);
            h.check(
                (old.0 - new.0).abs() <= 1.0 && (old.1 - new.1).abs() <= 0.5,
                format!(
                    "resized to {size}, its feet stay: ({:.1}, {:.1}) -> ({:.1}, {:.1})",
                    old.0, old.1, new.0, new.1
                ),
            );
            h.check_window(size);
            true
        });
        self.capture(&format!("size_{name}"), 0.3, |_| {});
    }

    /// Saves `capture` as `name` and checks it against the footprint.
    fn analyse(&mut self, name: &str, capture: &Capture, drawn: &Drawn) {
        let reach = &drawn.reach;
        let fp = drawn.footprint;
        let shift = drawn.shift;
        let (w, h) = (capture.width, capture.height);
        let canvas = fp.canvas();
        let scale = w as f64 / canvas.x;
        let ppm = fp.points_per_meter;
        let margin = 0.03 * ppm;
        let grow = |r: Rect| {
            Rect::new(
                r.x - margin,
                r.y - margin,
                r.width + 2.0 * margin,
                r.height + 2.0 * margin,
            )
        };
        let grown: Vec<Rect> = fp.hit.iter().copied().map(grow).collect();
        let body = fp.body;
        let shadow = Rect::new(
            body.x - 0.12 * ppm,
            -fp.pad - 1.0,
            body.width + 0.24 * ppm,
            fp.pad + 1.0 + 0.05 * ppm,
        );
        let mut drawn = 0u64;
        let mut stray = 0u64;
        let mut stray_box: Option<[f64; 4]> = None;
        let mut opaque = 0u64;
        let mut opaque_in_hit = 0u64;
        let mut opaque_box: Option<[f64; 4]> = None;
        let mut body_px = 0u64;
        let mut body_opaque = 0u64;
        let mut dirty = 0u64;
        let mut corner_alpha = 0u8;
        let mut lowest_opaque = f64::INFINITY;
        let grow_box = |b: &mut Option<[f64; 4]>, x: f64, y: f64| {
            let v = b.get_or_insert([x, y, x, y]);
            v[0] = v[0].min(x);
            v[1] = v[1].min(y);
            v[2] = v[2].max(x);
            v[3] = v[3].max(y);
        };
        let corner = (8.0 * scale) as usize;
        for py in 0..h {
            for px in 0..w {
                let i = (py * w + px) * 4;
                let (b, g, r, a) = (
                    capture.bgra[i],
                    capture.bgra[i + 1],
                    capture.bgra[i + 2],
                    capture.bgra[i + 3],
                );
                let p = DVec2::new(
                    (px as f64 + 0.5) / scale - shift.0,
                    (h - py) as f64 / scale - 0.5 / scale - shift.1,
                );
                let in_corner =
                    (px < corner || px >= w - corner) && (py < corner || py >= h - corner);
                if in_corner {
                    corner_alpha = corner_alpha.max(a);
                }
                if a == 0 && (r | g | b) != 0 {
                    dirty += 1;
                }
                if body.contains(p) {
                    body_px += 1;
                    if a >= 200 {
                        body_opaque += 1;
                    }
                }
                if a == 0 {
                    continue;
                }
                drawn += 1;
                let on = fp.hits(p) || creature_view::reaches(reach, p);
                let allowed = on || grown.iter().any(|r| r.contains(p)) || shadow.contains(p);
                if !allowed {
                    stray += 1;
                    grow_box(&mut stray_box, p.x, p.y);
                }
                if a >= 128 && !(shadow.contains(p) && p.y < 0.0) {
                    opaque += 1;
                    if on {
                        opaque_in_hit += 1;
                    }
                    grow_box(&mut opaque_box, p.x, p.y);
                    lowest_opaque = lowest_opaque.min(p.y);
                }
            }
        }
        let union = fp.hit.iter().fold(None, |acc: Option<[f64; 4]>, r| {
            Some(match acc {
                None => [r.x, r.y, r.right(), r.top()],
                Some(b) => [
                    b[0].min(r.x),
                    b[1].min(r.y),
                    b[2].max(r.right()),
                    b[3].max(r.top()),
                ],
            })
        });
        let in_hit = opaque_in_hit as f64 / opaque.max(1) as f64;
        let body_fill = body_opaque as f64 / body_px.max(1) as f64;
        let rounded = |b: Option<[f64; 4]>| b.map(|b| b.map(|v| round(v, 1)));
        let info = json!({
            "pixels": [w, h],
            "scale": round(scale, 3),
            "size": fp.size,
            "shift": [shift.0, shift.1],
            "drawn_px": drawn,
            "stray_px": stray,
            "stray_box_pt": rounded(stray_box),
            "opaque_box_pt": rounded(opaque_box),
            "hit_box_pt": rounded(union),
            "opaque_inside_hit": round(in_hit, 4),
            "body_fill": round(body_fill, 3),
            "lowest_opaque_pt": round(lowest_opaque, 2),
            "zero_alpha_with_colour_px": dirty,
            "corner_alpha_max": corner_alpha,
        });
        println!("capture {name}: {info}");
        self.note(&format!("capture_{name}"), info);
        self.check(drawn > 0, format!("{name}: something drawn"));
        self.check(
            corner_alpha == 0,
            format!("{name}: the window's corners exactly clear"),
        );
        self.check(dirty == 0, format!("{name}: clear pixels are exactly zero"));
        // Held, its body swings out of its boxes. Walking, the antenna
        // leans out of the body's box, but the reach follows its loop and
        // both ends of its stem.
        let least = match name {
            "grabbed" => 0.95,
            _ => 0.99,
        };
        self.check(
            in_hit >= least,
            format!(
                "{name}: {:.1}% of the creature's opaque pixels where the hit test says",
                100.0 * in_hit
            ),
        );
        // Held, its body swings out (the mouse stays taken while pressed).
        // Walking, its body leans a few points past its box.
        let most = if name == "walking" { drawn / 200 } else { 0 };
        if name != "grabbed" {
            self.check(
                stray <= most,
                format!(
                    "{name}: nothing drawn away from the creature ({stray} px, {most} allowed)"
                ),
            );
        }
        let path = self.out.join("frames").join(format!("{name}.png"));
        let rgba = straight_rgba(&capture.bgra);
        if let Err(error) = wibble::render::write_png(&path, w as u32, h as u32, &rgba) {
            self.fail(format!("{name}: {error}"));
        }
        self.captures.insert(name.to_string(), rgba.clone());
        let debug = debug_image(&rgba, w, h, scale, shift, &fp, reach);
        let path = self.out.join("frames").join(format!("{name}_debug.png"));
        if let Err(error) = wibble::render::write_png(&path, w as u32, h as u32, &debug) {
            self.fail(format!("{name}: {error}"));
        }
    }
}

/// The room for a creature of `footprint` on `display`, no side open.
fn world_on(display: &Display, footprint: &Footprint) -> World {
    let visible = display.visible;
    World::for_area(
        visible.origin.x,
        visible.origin.x + visible.size.width,
        visible.size.height,
        footprint,
    )
}

fn middle_of(rect: NSRect) -> NSPoint {
    NSPoint::new(
        rect.origin.x + rect.size.width / 2.0,
        rect.origin.y + rect.size.height / 2.0,
    )
}

/// The Metal layer the window draws in: its host view's first subview's.
fn metal_layer(window: &CreatureWindow) -> Option<Retained<CAMetalLayer>> {
    let metal = window.host_view().subviews().firstObject()?;
    metal.layer()?.downcast::<CAMetalLayer>().ok()
}

fn round(v: f64, digits: i32) -> f64 {
    let k = 10f64.powi(digits);
    (v * k).round() / k
}

/// The mean difference (0..255 a channel) of two RGBA frames over the
/// pixels opaque in both.
fn mean_difference(a: &[u8], b: &[u8]) -> f64 {
    let (mut sum, mut n) = (0.0, 0u64);
    for (x, y) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        if x[3] < 250 || y[3] < 250 {
            continue;
        }
        for c in 0..3 {
            sum += (f64::from(x[c]) - f64::from(y[c])).abs();
        }
        n += 3;
    }
    if n == 0 { f64::NAN } else { sum / n as f64 }
}

/// Premultiplied BGRA to straight RGBA.
fn straight_rgba(bgra: &[u8]) -> Vec<u8> {
    bgra.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[b, g, r, a]| {
            let un = |c: u8| match a {
                0 => 0,
                a => ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8,
            };
            [un(r), un(g), un(b), a]
        })
        .collect()
}

/// `rgba` over a checker, the hit boxes in magenta, the ground in cyan
/// and the window's edge in grey: to look at.
fn debug_image(
    rgba: &[u8],
    w: usize,
    h: usize,
    scale: f64,
    shift: (f64, f64),
    fp: &Footprint,
    reach: &Reach,
) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    for py in 0..h {
        for px in 0..w {
            let i = (py * w + px) * 4;
            let check = if ((px / 12) + (py / 12)) % 2 == 0 {
                200.0
            } else {
                160.0
            };
            let a = f64::from(rgba[i + 3]) / 255.0;
            for c in 0..3 {
                out[i + c] = (f64::from(rgba[i + c]) * a + check * (1.0 - a)).round() as u8;
            }
            out[i + 3] = 255;
        }
    }
    let mut put = |x: f64, y: f64, color: [u8; 3]| {
        // Footprint points to pixels from the top.
        let px = ((x + shift.0) * scale).floor();
        let py = (h as f64 - (y + shift.1) * scale).floor();
        if px >= 0.0 && py >= 0.0 && (px as usize) < w && (py as usize) < h {
            let i = (py as usize * w + px as usize) * 4;
            out[i..i + 3].copy_from_slice(&color);
        }
    };
    let step = 0.5 / scale;
    for r in fp.hit {
        let mut t = 0.0;
        while t <= r.width {
            put(r.x + t, r.y, [255, 0, 255]);
            put(r.x + t, r.top(), [255, 0, 255]);
            t += step;
        }
        let mut t = 0.0;
        while t <= r.height {
            put(r.x, r.y + t, [255, 0, 255]);
            put(r.right(), r.y + t, [255, 0, 255]);
            t += step;
        }
    }
    for &(centre, radius) in reach.iter().flatten() {
        let mut a = 0.0f64;
        while a < std::f64::consts::TAU {
            put(
                centre.x + radius * a.cos(),
                centre.y + radius * a.sin(),
                [255, 140, 0],
            );
            a += step / radius;
        }
    }
    let mut x = -shift.0;
    while x < fp.window.x {
        put(x, 0.0, [0, 200, 220]);
        x += step;
    }
    for py in 0..h {
        for px in [0, w - 1] {
            let i = (py * w + px) * 4;
            out[i..i + 3].copy_from_slice(&[90, 90, 90]);
        }
    }
    for px in 0..w {
        for py in [0, h - 1] {
            let i = (py * w + px) * 4;
            out[i..i + 3].copy_from_slice(&[90, 90, 90]);
        }
    }
    out
}
