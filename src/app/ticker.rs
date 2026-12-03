//! What makes the app tick: the display's frames while the creature is
//! seen awake, a timer otherwise.
//!
//! [`cadence`](super::cadence) says how the next ticks should come. On the
//! display's frames, a [`FrameLink`] on the creature's display calls the
//! tick in step with the refresh, and a slow timer watches that it does;
//! on a timer, the link is paused. The app never stops ticking: a new link
//! drives only from its first frame (the timer keeps the rate until then),
//! and one that gives no frame for a second is let go for the timer. A
//! link is tried again on that display a few seconds later, then less and
//! less often: a display that slept gets its frames back.

use std::ptr::NonNull;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};

use crate::ui::displays::{self, Display};
use crate::ui::frame_link::{Frame, FrameLink};

use super::cadence::Cadence;
use super::core::CORE;

/// While the frames drive the tick, how often the timer looks whether they
/// still come, seconds.
const WATCH_EVERY: f64 = 0.5;
/// No tick for this long while the frames should drive it: they stalled.
const STALLED: Duration = Duration::from_millis(250);
/// Stalled this many looks in a row, the link is let go for the timer.
const MOST_STALLS: u8 = 2;
/// A new link that gave no frame after this long is let go.
const PROVE_WITHIN: Duration = Duration::from_secs(1);
/// How long after a link was let go another is tried on the same display,
/// doubled each time it fails again, up to [`RETRY_AT_MOST`].
const RETRY_AFTER: Duration = Duration::from_secs(5);
const RETRY_AT_MOST: Duration = Duration::from_secs(300);

/// What calls the tick now.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drive {
    /// The display's frames, the timer only watching.
    Frames,
    /// The timer, every so many seconds.
    Timer(f64),
}

/// How `cadence` is driven: by the frames when it asks for them and a link
/// gives them, else by the timer at the same rate.
fn drive_of(cadence: Cadence, link: bool) -> Drive {
    match cadence {
        Cadence::Frames { .. } if link => Drive::Frames,
        other => Drive::Timer(other.interval()),
    }
}

/// Whether a link gave a frame yet.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Proof {
    /// None since it was made, then.
    Awaited(Instant),
    Given,
}

/// A display whose link gave no frames, and when another may be tried.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Broken {
    on: Display,
    again: Instant,
}

/// What a look of the watching timer finds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    /// The frames come: the timer's fire is no tick.
    Fine,
    /// None lately: the timer ticks in their place.
    Stalled,
    /// None again: it ticks, and the link is to be let go.
    GiveUp,
}

/// What the ticker knows of its link: on which display, proven or not,
/// where one failed. The decisions, apart from the link itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Links {
    /// The display the link runs on.
    link: Option<(Display, Proof)>,
    broken: Option<Broken>,
    /// Links let go in a row, with no frames coming steadily in between.
    failed: u8,
    /// Looks in a row that found the frames stalled.
    stalls: u8,
}

impl Links {
    /// Before the next ticks, frames being wanted or not, the creature on
    /// `home`: whether the link goes, and whether one is to be made.
    ///
    /// It goes when the creature is on another display (or the same at
    /// another rate), when it gave no frame in its first second, and when
    /// it has given none yet and none is wanted any more. One is made when
    /// frames are wanted and there is none, unless one failed on this
    /// display and its time to try again has not come.
    fn settle(&mut self, wants_frames: bool, home: Option<&Display>, now: Instant) -> (bool, bool) {
        let mut goes = false;
        if let Some((on, proof)) = self.link {
            let awaited = match proof {
                Proof::Awaited(since) => Some(now.saturating_duration_since(since)),
                Proof::Given => None,
            };
            let moved = home.is_some_and(|home| !same(&on, home));
            let late = awaited.is_some_and(|waited| waited >= PROVE_WITHIN);
            let idle = awaited.is_some() && !(wants_frames && home.is_some());
            if late && !moved {
                self.fail(on, now);
            }
            if moved || late || idle {
                self.link = None;
                self.stalls = 0;
                goes = true;
            }
        }
        let Some(home) = home else {
            return (goes, false);
        };
        if self
            .broken
            .is_some_and(|broken| !same(&broken.on, home) || now >= broken.again)
        {
            self.broken = None;
        }
        let make = wants_frames && self.link.is_none() && self.broken.is_none();
        (goes, make)
    }

    /// A link was made on `on`: it drives from its first frame.
    fn made(&mut self, on: Display, now: Instant) {
        self.link = Some((on, Proof::Awaited(now)));
    }

    /// The link gave a frame.
    fn frame_came(&mut self) {
        if let Some((_, proof)) = &mut self.link {
            *proof = Proof::Given;
        }
    }

    /// Whether the link's frames may drive the tick: it gave one.
    fn proven(&self) -> bool {
        matches!(self.link, Some((_, Proof::Given)))
    }

    /// The watching timer fired, the last tick `since_tick` ago.
    fn look(&mut self, since_tick: Duration, now: Instant) -> Look {
        if since_tick < STALLED {
            // They come steadily: the next failure is a first one.
            self.stalls = 0;
            self.failed = 0;
            return Look::Fine;
        }
        self.stalls += 1;
        if self.stalls < MOST_STALLS {
            return Look::Stalled;
        }
        self.stalls = 0;
        if let Some((on, _)) = self.link.take() {
            self.fail(on, now);
        }
        Look::GiveUp
    }

    /// The link on `on` gave no frames: none there for a while, longer
    /// each time in a row.
    fn fail(&mut self, on: Display, now: Instant) {
        self.failed = self.failed.saturating_add(1);
        self.broken = Some(Broken {
            on,
            again: now + retry_after(self.failed),
        });
    }
}

/// How long after the `failed`th link let go in a row another is tried.
fn retry_after(failed: u8) -> Duration {
    let doubled = u32::from(failed.saturating_sub(1)).min(16);
    RETRY_AFTER.saturating_mul(1 << doubled).min(RETRY_AT_MOST)
}

pub(crate) struct Ticker {
    cadence: Cadence,
    drive: Drive,
    timer: Retained<NSTimer>,
    /// The link, on the display `links` says.
    link: Option<FrameLink>,
    links: Links,
}

impl Ticker {
    /// Ticks at `cadence` on the timer, from now.
    pub fn start(cadence: Cadence) -> Self {
        let drive = drive_of(cadence, false);
        Self {
            cadence,
            drive,
            timer: schedule(cadence.interval()),
            link: None,
            links: Links::default(),
        }
    }

    /// Seconds between two ticks now.
    pub fn interval(&self) -> f64 {
        self.cadence.interval()
    }

    /// Ticks at `cadence` from now on, the creature being on `home`.
    pub fn set(&mut self, mtm: MainThreadMarker, cadence: Cadence, home: Option<&Display>) {
        let wants_frames = matches!(cadence, Cadence::Frames { .. });
        let now = Instant::now();
        let (goes, make) = self.links.settle(wants_frames, home, now);
        if goes {
            // Maybe from its own frame: its target holds itself the while.
            self.link = None;
        }
        if make && let Some(home) = home {
            self.link = displays::screen_of(mtm, home).map(|screen| {
                FrameLink::on(mtm, &screen, cadence.hz(), move |frame| {
                    fire(mtm, Some(frame));
                })
            });
            if self.link.is_some() {
                self.links.made(*home, now);
            }
        }
        let runs = wants_frames && home.is_some();
        if let Some(link) = &self.link {
            if runs {
                link.set_rate(cadence.hz());
            }
            link.set_paused(!runs);
        }
        // Until its first frame the timer keeps the rate.
        self.drive_by(drive_of(cadence, runs && self.links.proven()));
        self.cadence = cadence;
    }

    /// `drive` calls the tick from now on.
    fn drive_by(&mut self, drive: Drive) {
        if drive != self.drive {
            self.timer.invalidate();
            self.timer = schedule(match drive {
                Drive::Frames => WATCH_EVERY,
                Drive::Timer(interval) => interval,
            });
            self.links.stalls = 0;
        }
        self.drive = drive;
    }

    /// The timer fired, the last tick having run at `last_tick`: whether it
    /// is a tick. Not while the frames drive it, unless they stalled; a
    /// link that stalls again and again is let go.
    fn timer_ticks(&mut self, last_tick: Instant) -> bool {
        if self.drive != Drive::Frames {
            return true;
        }
        match self.links.look(last_tick.elapsed(), Instant::now()) {
            Look::Fine => false,
            Look::Stalled => true,
            Look::GiveUp => {
                crate::log::warning!("the display gives no frames, ticking on a timer for now");
                self.link = None;
                self.drive_by(Drive::Timer(self.cadence.interval()));
                true
            }
        }
    }

    /// No more ticks.
    pub fn stop(&mut self) {
        self.timer.invalidate();
        self.link = None;
        self.links = Links::default();
    }
}

/// The same screen at the same rate (its bars aside: the Dock may move).
fn same(one: &Display, other: &Display) -> bool {
    one.frame == other.frame && one.hz == other.hz
}

/// One tick, from the timer (`frame` none) or for a frame of the display,
/// then the end of the app if it quit.
fn fire(mtm: MainThreadMarker, frame: Option<Frame>) {
    let quitting = CORE.with(|cell| {
        let Ok(mut held) = cell.try_borrow_mut() else {
            return false;
        };
        held.as_mut().is_some_and(|core| {
            let ticks = match frame {
                Some(_) => {
                    core.ticker.links.frame_came();
                    true
                }
                None => core.ticker.timer_ticks(core.last_tick),
            };
            if ticks {
                core.tick(frame);
            }
            core.quitting
        })
    });
    if quitting {
        NSApplication::sharedApplication(mtm).terminate(None);
    }
}

/// Ticks this far apart or more come on a slow timer: asleep, out of sight.
const SLOW: f64 = 0.2;

/// How late the timer may fire, `interval` seconds apart: a tenth of it, or
/// a quarter on a slow timer, where nothing moves fast and a tick a little
/// late is unseen (the behaviour runs over the real time elapsed), so
/// macOS can wake the Mac for it and for others at once.
fn tolerance(interval: f64) -> f64 {
    if interval >= SLOW {
        interval / 4.0
    } else {
        interval / 10.0
    }
}

/// A repeating timer every `interval` seconds, also while a menu tracks
/// or a window is dragged.
fn schedule(interval: f64) -> Retained<NSTimer> {
    let on_fire = RcBlock::new(move |_: NonNull<NSTimer>| {
        if let Some(mtm) = MainThreadMarker::new() {
            fire(mtm, None);
        }
    });
    // SAFETY: the block only runs on the main thread, from the run loop.
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(interval, true, &on_fire) };
    // Tolerance lets macOS group the wake-ups with the system's own.
    timer.setTolerance(tolerance(interval));
    // SAFETY: the main thread's run loop takes a new timer in the
    // common modes, a constant Foundation defines.
    unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    timer
}

#[cfg(test)]
mod tests {
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    use super::*;

    fn display(x: f64, hz: f64) -> Display {
        let frame = NSRect::new(NSPoint::new(x, 0.0), NSSize::new(1512.0, 982.0));
        Display {
            frame,
            visible: frame,
            hz,
        }
    }

    const SOON: Duration = Duration::from_millis(16);
    const LONG: Duration = Duration::from_millis(500);

    /// A link on `on` that gave its first frame.
    fn running(on: &Display, now: Instant) -> Links {
        let mut links = Links::default();
        assert_eq!(links.settle(true, Some(on), now), (false, true));
        links.made(*on, now);
        links.frame_came();
        assert!(links.proven());
        links
    }

    #[test]
    fn a_slow_timer_may_fire_later_to_share_its_wake_up() {
        // Asleep (4 a second), out of sight (2): a quarter of the interval.
        assert_eq!(tolerance(0.25), 0.0625);
        assert_eq!(tolerance(0.5), 0.125);
        // Busy out of sight (30 a second), or until a link's first frame: a tenth.
        assert!((tolerance(1.0 / 30.0) - 1.0 / 300.0).abs() < 1e-12);
        assert!((tolerance(1.0 / 60.0) - 1.0 / 600.0).abs() < 1e-12);
    }

    #[test]
    fn frames_drive_only_with_a_link_and_the_timer_takes_the_same_rate() {
        let frames = Cadence::Frames { hz: 60.0 };
        assert_eq!(drive_of(frames, true), Drive::Frames);
        assert_eq!(drive_of(frames, false), Drive::Timer(1.0 / 60.0));
        let timer = Cadence::Timer { hz: 6.0 };
        assert_eq!(drive_of(timer, true), Drive::Timer(1.0 / 6.0));
        assert_eq!(drive_of(timer, false), Drive::Timer(1.0 / 6.0));
    }

    #[test]
    fn a_link_is_for_one_screen_at_one_rate() {
        let laptop = display(0.0, 60.0);
        assert!(same(&laptop, &laptop));
        // Its Dock shown or hidden changes nothing.
        let docked = Display {
            visible: NSRect::new(NSPoint::new(0.0, 80.0), NSSize::new(1512.0, 902.0)),
            ..laptop
        };
        assert!(same(&laptop, &docked));
        assert!(!same(&laptop, &display(0.0, 120.0)));
        assert!(!same(&laptop, &display(1512.0, 60.0)));
    }

    #[test]
    fn a_link_is_made_when_frames_are_wanted_and_drives_from_its_first_frame() {
        let laptop = display(0.0, 60.0);
        let now = Instant::now();
        let mut links = Links::default();
        // On a timer: none.
        assert_eq!(links.settle(false, Some(&laptop), now), (false, false));
        // No display known: none either.
        assert_eq!(links.settle(true, None, now), (false, false));
        assert_eq!(links.settle(true, Some(&laptop), now), (false, true));
        links.made(laptop, now);
        assert!(!links.proven());
        // Made once, not at every tick.
        assert_eq!(
            links.settle(true, Some(&laptop), now + SOON),
            (false, false)
        );
        links.frame_came();
        assert!(links.proven());
        // Asleep then awake again: the same link, paused meanwhile.
        assert_eq!(
            links.settle(false, Some(&laptop), now + LONG),
            (false, false)
        );
        assert_eq!(
            links.settle(true, Some(&laptop), now + 2 * LONG),
            (false, false)
        );
        assert!(links.proven());
    }

    #[test]
    fn another_display_or_another_rate_takes_a_new_link() {
        let laptop = display(0.0, 60.0);
        let now = Instant::now();
        for other in [display(1512.0, 60.0), display(0.0, 120.0)] {
            let mut links = running(&laptop, now);
            assert_eq!(links.settle(true, Some(&other), now), (true, true));
            links.made(other, now);
            // The new one has yet to give a frame.
            assert!(!links.proven());
            assert_eq!(links.broken, None);
        }
        // Gone while on a timer, the old link goes and none is made yet.
        let mut links = running(&laptop, now);
        let other = display(1512.0, 60.0);
        assert_eq!(links.settle(false, Some(&other), now), (true, false));
        // Its display unplugged, no home for a tick: the link waits.
        let mut links = running(&laptop, now);
        assert_eq!(links.settle(true, None, now), (false, false));
        assert!(links.proven());
    }

    #[test]
    fn frames_that_stall_once_tick_on_the_timer_and_twice_let_the_link_go() {
        let laptop = display(0.0, 60.0);
        let now = Instant::now();
        let mut links = running(&laptop, now);
        assert_eq!(links.look(SOON, now), Look::Fine);
        // One look with no frame, then they come again.
        assert_eq!(links.look(LONG, now), Look::Stalled);
        assert_eq!(links.look(SOON, now), Look::Fine);
        assert_eq!(links.look(LONG, now), Look::Stalled);
        assert!(links.proven());
        // Two in a row.
        assert_eq!(links.look(LONG, now), Look::GiveUp);
        assert_eq!(links.link, None);
        assert_eq!(
            links.broken,
            Some(Broken {
                on: laptop,
                again: now + RETRY_AFTER
            })
        );
        // None is made there until then.
        let before = now + RETRY_AFTER - SOON;
        assert_eq!(links.settle(true, Some(&laptop), before), (false, false));
    }

    #[test]
    fn a_link_let_go_is_tried_again_later_and_at_once_on_another_display() {
        let laptop = display(0.0, 60.0);
        let now = Instant::now();
        let mut links = running(&laptop, now);
        links.look(LONG, now);
        links.look(LONG, now);
        // On another display, at once.
        let mut moved = links;
        let other = display(1512.0, 60.0);
        assert_eq!(moved.settle(true, Some(&other), now), (false, true));
        // On the same one, five seconds later.
        let later = now + RETRY_AFTER;
        assert_eq!(links.settle(true, Some(&laptop), later), (false, true));
        links.made(laptop, later);
        // Its frames come: back on the link, and the next failure waits
        // five seconds again.
        links.frame_came();
        assert!(links.proven());
        assert_eq!(links.look(SOON, later), Look::Fine);
        assert_eq!(links.failed, 0);
    }

    #[test]
    fn a_new_link_with_no_frame_in_a_second_goes_and_each_failure_waits_longer() {
        let laptop = display(0.0, 60.0);
        let mut now = Instant::now();
        let mut links = Links::default();
        let mut waits = Vec::new();
        for _ in 0..8 {
            assert_eq!(links.settle(true, Some(&laptop), now), (false, true));
            links.made(laptop, now);
            // The timer drives meanwhile.
            assert!(!links.proven());
            now += PROVE_WITHIN;
            assert_eq!(links.settle(true, Some(&laptop), now), (true, false));
            let again = links.broken.expect("it failed there").again;
            waits.push((again - now).as_secs());
            now = again;
        }
        assert_eq!(waits, [5, 10, 20, 40, 80, 160, 300, 300]);
    }

    #[test]
    fn a_link_with_no_frame_yet_goes_when_frames_are_no_longer_wanted() {
        let laptop = display(0.0, 60.0);
        let now = Instant::now();
        let mut links = Links::default();
        links.settle(true, Some(&laptop), now);
        links.made(laptop, now);
        // Asleep before its first frame: not a failure.
        assert_eq!(
            links.settle(false, Some(&laptop), now + SOON),
            (true, false)
        );
        assert_eq!(links.broken, None);
        assert_eq!(links.settle(true, Some(&laptop), now + LONG), (false, true));
    }

    #[test]
    fn the_wait_doubles_up_to_five_minutes() {
        assert_eq!(retry_after(1), RETRY_AFTER);
        assert_eq!(retry_after(2), 2 * RETRY_AFTER);
        assert_eq!(retry_after(200), RETRY_AT_MOST);
        assert_eq!(retry_after(0), RETRY_AFTER);
    }
}
