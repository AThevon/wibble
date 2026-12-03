//! Whether a microphone or a camera is in use, by any app, from Core Audio
//! and Core Media I/O. Reading these properties needs no permission: Wibble
//! never opens a device, it only asks whether one is running.
//!
//! Plain C calls, declared here: no crate wraps Core Media I/O, and these few
//! do not justify one for Core Audio.

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{self, NonNull};

use objc2::rc::autoreleasepool;
use objc2_app_kit::NSRunningApplication;
use objc2_core_foundation::{CFRetained, CFString};

use super::watch::{Mic, User};

type ObjectId = u32;
type Status = i32;

#[repr(C)]
struct Address {
    selector: u32,
    scope: u32,
    element: u32,
}

const fn code(text: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*text)
}

const SYSTEM_OBJECT: ObjectId = 1;
const SCOPE_GLOBAL: u32 = code(b"glob");
const ELEMENT_MAIN: u32 = 0;
/// Core Audio's process objects (macOS 14.2 and later).
const PROCESS_LIST: u32 = code(b"prs#");
/// A process object: whether it records from any input now.
const PROCESS_IS_RUNNING_INPUT: u32 = code(b"piri");
/// A process object: its process id.
const PROCESS_PID: u32 = code(b"ppid");
/// A process object: its bundle id (a `CFString` the caller releases).
const PROCESS_BUNDLE_ID: u32 = code(b"pbid");
const DEFAULT_INPUT_DEVICE: u32 = code(b"dIn ");
/// A device (audio or video): whether any process uses it now.
const IS_RUNNING_SOMEWHERE: u32 = code(b"gone");
const CMIO_DEVICES: u32 = code(b"dev#");

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectGetPropertyDataSize(
        object: ObjectId,
        address: *const Address,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
    ) -> Status;
    fn AudioObjectGetPropertyData(
        object: ObjectId,
        address: *const Address,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
        data: *mut c_void,
    ) -> Status;
}

#[link(name = "CoreMediaIO", kind = "framework")]
unsafe extern "C" {
    fn CMIOObjectGetPropertyDataSize(
        object: ObjectId,
        address: *const Address,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
    ) -> Status;
    fn CMIOObjectGetPropertyData(
        object: ObjectId,
        address: *const Address,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: u32,
        used: *mut u32,
        data: *mut c_void,
    ) -> Status;
}

fn global(selector: u32) -> Address {
    Address {
        selector,
        scope: SCOPE_GLOBAL,
        element: ELEMENT_MAIN,
    }
}

/// A Core Audio property holding one `u32`.
fn audio_u32(object: ObjectId, selector: u32) -> Option<u32> {
    let address = global(selector);
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: `address`, `size` and `value` are valid for the call, and
    // `size` says how many bytes `value` holds.
    let status = unsafe {
        AudioObjectGetPropertyData(
            object,
            &address,
            0,
            ptr::null(),
            &mut size,
            (&raw mut value).cast(),
        )
    };
    (status == 0 && size as usize == size_of::<u32>()).then_some(value)
}

/// A Core Audio property holding a list of object ids.
fn audio_ids(object: ObjectId, selector: u32) -> Option<Vec<ObjectId>> {
    let address = global(selector);
    let mut size = 0u32;
    // SAFETY: valid pointers; this only asks for the size.
    let status =
        unsafe { AudioObjectGetPropertyDataSize(object, &address, 0, ptr::null(), &mut size) };
    if status != 0 {
        return None;
    }
    let mut ids = vec![0 as ObjectId; size as usize / size_of::<ObjectId>()];
    let mut size = (ids.len() * size_of::<ObjectId>()) as u32;
    if ids.is_empty() {
        return Some(ids);
    }
    // SAFETY: `ids` holds `size` bytes; Core Audio writes at most that and
    // says how many it wrote.
    let status = unsafe {
        AudioObjectGetPropertyData(
            object,
            &address,
            0,
            ptr::null(),
            &mut size,
            ids.as_mut_ptr().cast(),
        )
    };
    if status != 0 {
        return None;
    }
    ids.truncate(size as usize / size_of::<ObjectId>());
    Some(ids)
}

/// A Core Audio property holding a `CFString`, which the caller owns.
fn audio_string(object: ObjectId, selector: u32) -> Option<String> {
    let address = global(selector);
    let mut value: *const c_void = ptr::null();
    let mut size = size_of::<*const c_void>() as u32;
    // SAFETY: `value` holds the one pointer the call may write; `size` says
    // so.
    let status = unsafe {
        AudioObjectGetPropertyData(
            object,
            &address,
            0,
            ptr::null(),
            &mut size,
            (&raw mut value).cast(),
        )
    };
    if status != 0 || size as usize != size_of::<*const c_void>() {
        return None;
    }
    let value = NonNull::new(value.cast_mut().cast::<CFString>())?;
    // SAFETY: Core Audio hands over a retained `CFString` for this property;
    // `CFRetained` releases it.
    let string = unsafe { CFRetained::from_raw(value) };
    Some(string.to_string()).filter(|s| !s.is_empty())
}

/// Who a recording process is: its bundle id (or its name, without one),
/// and the name of its app as people know it (empty when nothing names it:
/// the module says "an app" in the user's language).
fn user(process: ObjectId) -> User {
    let pid = audio_u32(process, PROCESS_PID).map(|pid| pid as libc::pid_t);
    let bundle_id = audio_string(process, PROCESS_BUNDLE_ID);
    let app_name = pid.and_then(|pid| {
        autoreleasepool(|_| {
            NSRunningApplication::runningApplicationWithProcessIdentifier(pid)
                .and_then(|app| app.localizedName())
                .map(|name| name.to_string())
        })
    });
    let process_name = pid.and_then(process_name);
    let id = bundle_id
        .clone()
        .or_else(|| process_name.clone())
        .unwrap_or_else(|| "unknown".to_string());
    let name = app_name.or(process_name).or(bundle_id).unwrap_or_default();
    User { id, name }
}

/// The short name of process `pid`.
fn process_name(pid: libc::pid_t) -> Option<String> {
    let mut buffer = [0u8; 256];
    // SAFETY: `buffer` holds the bytes the call may write, as said.
    let len = unsafe { libc::proc_name(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    let len = usize::try_from(len).ok().filter(|&len| len > 0)?;
    Some(String::from_utf8_lossy(&buffer[..len.min(buffer.len())]).to_string())
}

/// Whether any app records from a microphone, and which; `None` when Core
/// Audio cannot tell. Asks each process first (exact: playing music does
/// not count), then, before macOS 14.2, whether the default input device
/// runs (no users known then).
pub(crate) fn microphone() -> Option<Mic> {
    if let Some(processes) = audio_ids(SYSTEM_OBJECT, PROCESS_LIST) {
        let mut known = false;
        let mut users: Vec<User> = Vec::new();
        for process in processes {
            match audio_u32(process, PROCESS_IS_RUNNING_INPUT) {
                Some(0) => known = true,
                Some(_) => users.push(user(process)),
                None => {}
            }
        }
        if !users.is_empty() {
            return Some(Mic {
                in_use: true,
                users,
            });
        }
        if known {
            return Some(Mic::default());
        }
    }
    let device = audio_u32(SYSTEM_OBJECT, DEFAULT_INPUT_DEVICE).filter(|&id| id != 0)?;
    audio_u32(device, IS_RUNNING_SOMEWHERE).map(|running| Mic {
        in_use: running != 0,
        users: Vec::new(),
    })
}

/// A Core Media I/O property holding one `u32`.
fn video_u32(object: ObjectId, selector: u32) -> Option<u32> {
    let address = global(selector);
    let mut value = 0u32;
    let mut used = 0u32;
    // SAFETY: `value` holds the `u32` the call may write; `used` reports it.
    let status = unsafe {
        CMIOObjectGetPropertyData(
            object,
            &address,
            0,
            ptr::null(),
            size_of::<u32>() as u32,
            &mut used,
            (&raw mut value).cast(),
        )
    };
    (status == 0 && used as usize == size_of::<u32>()).then_some(value)
}

/// Whether any app uses a camera; `None` when Core Media I/O cannot tell.
pub(crate) fn camera_in_use() -> Option<bool> {
    let address = global(CMIO_DEVICES);
    let mut size = 0u32;
    // SAFETY: valid pointers; this only asks for the size.
    let status = unsafe {
        CMIOObjectGetPropertyDataSize(SYSTEM_OBJECT, &address, 0, ptr::null(), &mut size)
    };
    if status != 0 {
        return None;
    }
    let mut devices = vec![0 as ObjectId; size as usize / size_of::<ObjectId>()];
    if devices.is_empty() {
        return Some(false);
    }
    let mut used = 0u32;
    // SAFETY: `devices` holds `size` bytes; `used` says how many were written.
    let status = unsafe {
        CMIOObjectGetPropertyData(
            SYSTEM_OBJECT,
            &address,
            0,
            ptr::null(),
            (devices.len() * size_of::<ObjectId>()) as u32,
            &mut used,
            devices.as_mut_ptr().cast(),
        )
    };
    if status != 0 {
        return None;
    }
    devices.truncate(used as usize / size_of::<ObjectId>());
    let mut known = false;
    for device in devices {
        match video_u32(device, IS_RUNNING_SOMEWHERE) {
            Some(0) => known = true,
            Some(_) => return Some(true),
            None => {}
        }
    }
    known.then_some(false)
}
