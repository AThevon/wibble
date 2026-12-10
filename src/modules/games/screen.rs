//! What the screen shows of the app in front, read without a permission:
//! whether one of its windows covers a whole display (the owner, level and
//! frame of each window on screen, from Core Graphics: never a window's
//! name, never what it shows), and, only then, whether something keeps
//! the display awake for it (the power assertions macOS lists by process,
//! as `pmset -g assertions` shows them). Main thread, every 2 seconds at
//! most, and only while films count.

use std::ffi::c_void;
use std::ptr::NonNull;

use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use objc2_core_foundation::{
    CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect,
};
use objc2_core_graphics::{
    CGRectMakeWithDictionaryRepresentation, CGWindowListCopyWindowInfo, CGWindowListOption,
    kCGNullWindowID, kCGWindowBounds, kCGWindowLayer, kCGWindowOwnerPID,
};

use super::film::{self, Area, Display, Held, Sight};
use super::front::Front;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    /// Every power assertion, by process (+1): a dictionary from process
    /// ids to arrays of assertions.
    fn IOPMCopyAssertionsByProcess(by_process: *mut *const c_void) -> i32;
}

/// What the screen shows of `front` now.
pub(crate) fn read(front: &Front) -> Sight {
    let full = full_screen(front.pid);
    let held = if full { held_for(front) } else { None };
    Sight { full, held }
}

/// `kCGDesktopIconWindowLevel`: the Finder's desktop, gone in a
/// full-screen space.
const DESKTOP_LAYER: i64 = -2_147_483_603;

/// Whether a window of `pid` fills a display.
fn full_screen(pid: i32) -> bool {
    let displays = displays();
    if displays.is_empty() {
        return false;
    }
    // The desktop elements are listed too: the desktop says whether the
    // space is a full-screen one.
    let options = CGWindowListOption::OptionOnScreenOnly;
    let Some(list) = CGWindowListCopyWindowInfo(options, kCGNullWindowID) else {
        return false;
    };
    // SAFETY: the window list is an array of dictionaries.
    let list = unsafe { CFRetained::cast_unchecked::<CFArray<CFDictionary>>(list) };
    // SAFETY: the keys are constants Core Graphics exports.
    let (owner_key, layer_key, bounds_key) =
        unsafe { (kCGWindowOwnerPID, kCGWindowLayer, kCGWindowBounds) };
    let mut desktops = Vec::new();
    let mut own = Vec::new();
    for window in list.iter() {
        // SAFETY: a window's description has string keys.
        let window = unsafe { window.cast_unchecked::<CFString, CFType>() };
        let number = |key: &CFString| {
            window
                .get(key)
                .and_then(|value| value.downcast_ref::<CFNumber>().and_then(CFNumber::as_i64))
        };
        let Some(layer) = number(layer_key) else {
            continue;
        };
        let desktop = layer == DESKTOP_LAYER;
        let mine = layer >= 0 && number(owner_key) == Some(i64::from(pid));
        if !desktop && !mine {
            continue;
        }
        let Some(bounds) = window
            .get(bounds_key)
            .and_then(|value| value.downcast::<CFDictionary>().ok())
        else {
            continue;
        };
        let mut rect = CGRect::default();
        // SAFETY: `bounds` is the window's bounds dictionary, `rect` is ours.
        if !unsafe { CGRectMakeWithDictionaryRepresentation(Some(&bounds), &mut rect) } {
            continue;
        }
        let area = Area {
            x: rect.origin.x,
            y: rect.origin.y,
            width: rect.size.width,
            height: rect.size.height,
        };
        if desktop {
            desktops.push(area);
        } else {
            own.push(area);
        }
    }
    own.into_iter()
        .any(|window| film::full_screen(window, &displays, &desktops))
}

/// The displays, in the windows' space (y down from the top of the
/// display with the menu bar), from `NSScreen`; none off the main thread.
fn displays() -> Vec<Display> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Vec::new();
    };
    let screens = NSScreen::screens(mtm);
    // The first screen is the one with the menu bar, at the origin.
    let Some(top) = screens
        .iter()
        .next()
        .map(|first| first.frame().origin.y + first.frame().size.height)
    else {
        return Vec::new();
    };
    screens
        .iter()
        .map(|screen| {
            let frame = screen.frame();
            Display {
                area: Area {
                    x: frame.origin.x,
                    y: top - (frame.origin.y + frame.size.height),
                    width: frame.size.width,
                    height: frame.size.height,
                },
                notch: screen.safeAreaInsets().top,
            }
        })
        .collect()
}

/// Whether something keeps the display awake for `front`; `None` when
/// the assertions could not be read.
fn held_for(front: &Front) -> Option<bool> {
    let held = assertions()?;
    let own = std::process::id() as i32;
    Some(film::keeps_display_for(
        &held,
        front.pid,
        front.place.as_deref(),
        own,
        path,
    ))
}

/// Every power assertion on the Mac.
fn assertions() -> Option<Vec<Held>> {
    let mut raw: *const c_void = std::ptr::null();
    // SAFETY: `raw` is ours to fill; it comes retained.
    let status = unsafe { IOPMCopyAssertionsByProcess(&mut raw) };
    let ptr = NonNull::new(raw.cast_mut())?.cast::<CFDictionary>();
    // SAFETY: a "Copy" call hands over its reference.
    let by_process = unsafe { CFRetained::from_raw(ptr) };
    if status != 0 {
        return None;
    }
    // SAFETY: process ids (numbers) to arrays of assertions.
    let by_process = unsafe { by_process.cast_unchecked::<CFNumber, CFArray<CFDictionary>>() };
    let kind_key = CFString::from_str("AssertType");
    let level_key = CFString::from_str("AssertLevel");
    let behalf_key = CFString::from_str("AssertionOnBehalfOfPID");
    let (pids, lists) = by_process.to_vecs();
    let mut held = Vec::new();
    for (pid, list) in pids.iter().zip(&lists) {
        let Some(pid) = pid.as_i32() else {
            continue;
        };
        for assertion in list.iter() {
            // SAFETY: an assertion's description has string keys.
            let assertion = unsafe { assertion.cast_unchecked::<CFString, CFType>() };
            let number = |key: &CFString| {
                assertion
                    .get(key)
                    .and_then(|value| value.downcast_ref::<CFNumber>().and_then(CFNumber::as_i64))
            };
            let Some(kind) = assertion
                .get(&kind_key)
                .and_then(|value| value.downcast::<CFString>().ok())
            else {
                continue;
            };
            held.push(Held {
                pid,
                behalf: number(&behalf_key).and_then(|pid| i32::try_from(pid).ok()),
                kind: kind.to_string(),
                on: number(&level_key).is_none_or(|level| level != 0),
            });
        }
    }
    Some(held)
}

/// `PROC_PIDPATHINFO_MAXSIZE`.
const PATH_MAX: usize = 4096;

/// The executable's path of `pid`.
fn path(pid: i32) -> Option<String> {
    let mut buffer = vec![0u8; PATH_MAX];
    // SAFETY: `buffer` holds `PATH_MAX` bytes.
    let len = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), PATH_MAX as u32) };
    let len = usize::try_from(len).ok().filter(|&len| len > 0)?;
    buffer.truncate(len.min(PATH_MAX));
    String::from_utf8(buffer).ok()
}
