//! A keyboard shortcut heard anywhere on the Mac (the pocket's: Control,
//! Option and Space by default, `module::pocket::Keys`), through Carbon's
//! `RegisterEventHotKey`, which needs no Accessibility permission (the
//! system hands the app only that one key combination, never the other
//! keys typed). Registered while a [`Hotkey`] lives; dropping it lets the
//! combination go. Several may live at once, each with its own id: a
//! handler runs only for its own and lets the others through.

use std::ffi::c_void;
use std::rc::Rc;

use crate::module::pocket::{Key, Keys};

/// Space's virtual key code (`kVK_Space`).
const KEY_SPACE: u32 = 0x31;
/// Carbon's modifier masks (`cmdKey`, `shiftKey`, `optionKey`, `controlKey`).
const COMMAND: u32 = 1 << 8;
const SHIFT: u32 = 1 << 9;
const OPTION: u32 = 1 << 11;
const CONTROL: u32 = 1 << 12;
/// The virtual key codes (`kVK_ANSI_*`) of the letters, `a` to `z`, and
/// of the digits, `0` to `9`: where the key is, on any layout.
const LETTERS: [u32; 26] = [
    0x00, 0x0B, 0x08, 0x02, 0x0E, 0x03, 0x05, 0x04, 0x22, 0x26, 0x28, 0x25, 0x2E, 0x2D, 0x1F, 0x23,
    0x0C, 0x0F, 0x01, 0x11, 0x20, 0x09, 0x0D, 0x07, 0x10, 0x06,
];
const DIGITS: [u32; 10] = [0x1D, 0x12, 0x13, 0x14, 0x15, 0x17, 0x16, 0x1A, 0x1C, 0x19];

/// Whether macOS itself answers `keys` (its keyboard shortcuts turned on
/// in System Settings, as the input source ones on Control-Space and
/// Control-Option-Space): `RegisterEventHotKey` still succeeds then, but
/// the system takes the keys first. Read from its preferences file, as
/// JSON through `plutil`; anything unreadable counts as free.
pub fn system_holds(keys: Keys) -> bool {
    let Some(home) = std::env::var_os("HOME") else {
        return false;
    };
    let file =
        std::path::Path::new(&home).join("Library/Preferences/com.apple.symbolichotkeys.plist");
    let Ok(out) = std::process::Command::new("/usr/bin/plutil")
        .args(["-convert", "json", "-o", "-"])
        .arg(&file)
        .stderr(std::process::Stdio::null())
        .output()
    else {
        return false;
    };
    serde_json::from_slice(&out.stdout).is_ok_and(|prefs| held_by(&prefs, keys))
}

/// Whether one of the turned-on system shortcuts in `prefs` (the
/// `com.apple.symbolichotkeys` preferences as JSON) is `keys`.
pub fn held_by(prefs: &serde_json::Value, keys: Keys) -> bool {
    /// AppKit's modifier flags, as the file keeps them.
    const NS_SHIFT: u64 = 1 << 17;
    const NS_CONTROL: u64 = 1 << 18;
    const NS_OPTION: u64 = 1 << 19;
    const NS_COMMAND: u64 = 1 << 20;
    let (code, _) = carbon(keys);
    let mut wanted = 0;
    for (on, mask) in [
        (keys.shift, NS_SHIFT),
        (keys.control, NS_CONTROL),
        (keys.option, NS_OPTION),
        (keys.command, NS_COMMAND),
    ] {
        if on {
            wanted |= mask;
        }
    }
    let Some(all) = prefs["AppleSymbolicHotKeys"].as_object() else {
        return false;
    };
    all.values().any(|entry| {
        let on =
            entry["enabled"].as_bool().unwrap_or(false) || entry["enabled"].as_u64() == Some(1);
        let parameters = &entry["value"]["parameters"];
        on && parameters[1].as_u64() == Some(u64::from(code))
            && parameters[2]
                .as_u64()
                .map(|m| m & (NS_SHIFT | NS_CONTROL | NS_OPTION | NS_COMMAND))
                == Some(wanted)
    })
}

/// The virtual key code and Carbon's modifiers of `keys`.
pub fn carbon(keys: Keys) -> (u32, u32) {
    let code = match keys.key {
        Key::Space => KEY_SPACE,
        Key::Letter(c) => LETTERS[(c as u8).saturating_sub(b'a').min(25) as usize],
        Key::Digit(c) => DIGITS[(c as u8).saturating_sub(b'0').min(9) as usize],
    };
    let mut modifiers = 0;
    for (on, mask) in [
        (keys.control, CONTROL),
        (keys.option, OPTION),
        (keys.shift, SHIFT),
        (keys.command, COMMAND),
    ] {
        if on {
            modifiers |= mask;
        }
    }
    (code, modifiers)
}
/// The key at the virtual key code `code` (an `NSEvent`'s `keyCode`), if
/// it is one a shortcut may use: Space, a letter or a digit, by where it
/// is, as [`carbon`] registers it.
pub fn key_of(code: u16) -> Option<Key> {
    let code = u32::from(code);
    if code == KEY_SPACE {
        return Some(Key::Space);
    }
    if let Some(at) = LETTERS.iter().position(|each| *each == code) {
        return Some(Key::Letter((b'a' + at as u8) as char));
    }
    DIGITS
        .iter()
        .position(|each| *each == code)
        .map(|at| Key::Digit((b'0' + at as u8) as char))
}

/// `kEventClassKeyboard` ('keyb') and `kEventHotKeyPressed`.
const CLASS_KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const HOT_KEY_PRESSED: u32 = 5;
/// The app's signature for its shortcut ('wibb').
const SIGNATURE: u32 = u32::from_be_bytes(*b"wibb");

#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct EventHotKeyId {
    signature: u32,
    id: u32,
}

type Handler = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: Handler,
        count: u32,
        types: *const EventTypeSpec,
        user_data: *mut c_void,
        out: *mut *mut c_void,
    ) -> i32;
    fn RemoveEventHandler(handler: *mut c_void) -> i32;
    fn GetEventParameter(
        event: *mut c_void,
        name: u32,
        kind: u32,
        actual_kind: *mut u32,
        size: usize,
        actual_size: *mut usize,
        data: *mut c_void,
    ) -> i32;
    fn RegisterEventHotKey(
        key: u32,
        modifiers: u32,
        id: EventHotKeyId,
        target: *mut c_void,
        options: u32,
        out: *mut *mut c_void,
    ) -> i32;
    fn UnregisterEventHotKey(hotkey: *mut c_void) -> i32;
}

/// What the shortcut runs, and its id: boxed, so its address stays put.
struct Heard {
    id: u32,
    run: Rc<dyn Fn()>,
}

type Run = Box<Heard>;

/// `kEventParamDirectObject` ('----'), `typeEventHotKeyID` ('hkid'), and
/// `eventNotHandledErr`: the event goes on to the next handler.
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
const HOT_KEY_ID: u32 = u32::from_be_bytes(*b"hkid");
const NOT_HANDLED: i32 = -9874;

/// The shortcut, registered until dropped.
pub struct Hotkey {
    hotkey: *mut c_void,
    handler: *mut c_void,
    _run: Run,
}

extern "C" fn pressed(_call: *mut c_void, event: *mut c_void, data: *mut c_void) -> i32 {
    if data.is_null() {
        return NOT_HANDLED;
    }
    // SAFETY: `data` is the `Heard` the `Hotkey` owns; the handler is
    // removed before it is dropped, and Carbon calls it on the main thread.
    let heard = unsafe { &*(data as *const Heard) };
    let mut id = EventHotKeyId {
        signature: 0,
        id: 0,
    };
    // SAFETY: Carbon's documented call, writing at most the size given
    // into a live local of that size.
    let read = unsafe {
        GetEventParameter(
            event,
            DIRECT_OBJECT,
            HOT_KEY_ID,
            std::ptr::null_mut(),
            std::mem::size_of::<EventHotKeyId>(),
            std::ptr::null_mut(),
            &mut id as *mut EventHotKeyId as *mut c_void,
        )
    };
    // Another shortcut's: the next handler hears it.
    if read == 0 && (id.signature != SIGNATURE || id.id != heard.id) {
        return NOT_HANDLED;
    }
    (heard.run)();
    0
}

impl Hotkey {
    /// `keys` run `run` from now on (on the main thread); `None` when the
    /// system refused it (another app holds it).
    pub fn register(keys: Keys, run: Rc<dyn Fn()>) -> Option<Hotkey> {
        Hotkey::register_as(keys, 1, run)
    }

    /// `keys` run `run`, as the shortcut numbered `id` (1 is the pocket's).
    pub fn register_as(keys: Keys, id: u32, run: Rc<dyn Fn()>) -> Option<Hotkey> {
        let (code, modifiers) = carbon(keys);
        let run: Run = Box::new(Heard { id, run });
        let data = &*run as *const Heard as *mut c_void;
        let types = [EventTypeSpec {
            class: CLASS_KEYBOARD,
            kind: HOT_KEY_PRESSED,
        }];
        let mut handler = std::ptr::null_mut();
        let mut hotkey = std::ptr::null_mut();
        // SAFETY: Carbon's documented calls, with a handler that lives as
        // long as `run` (both go in `Drop`), on the app's own event target.
        unsafe {
            let target = GetApplicationEventTarget();
            if InstallEventHandler(target, pressed, 1, types.as_ptr(), data, &mut handler) != 0 {
                return None;
            }
            let id = EventHotKeyId {
                signature: SIGNATURE,
                id,
            };
            if RegisterEventHotKey(code, modifiers, id, target, 0, &mut hotkey) != 0 {
                RemoveEventHandler(handler);
                return None;
            }
        }
        Some(Hotkey {
            hotkey,
            handler,
            _run: run,
        })
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        // SAFETY: both were registered by `register` and not removed since.
        unsafe {
            UnregisterEventHotKey(self.hotkey);
            RemoveEventHandler(self.handler);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_system_shortcut_turned_on_holds_its_keys() {
        let keys = crate::module::pocket::Keys::default();
        let prefs = |enabled: bool| {
            serde_json::json!({"AppleSymbolicHotKeys": {
                "61": {"enabled": enabled, "value": {"parameters": [32, 49, 786432], "type": "standard"}},
                "60": {"enabled": true, "value": {"parameters": [32, 49, 262144], "type": "standard"}}
            }})
        };
        assert!(super::held_by(&prefs(true), keys));
        assert!(!super::held_by(&prefs(false), keys));
        assert!(!super::held_by(&serde_json::json!({}), keys));
    }

    use super::*;

    #[test]
    fn every_key_comes_back_from_its_code() {
        use super::{carbon, key_of};
        let keys = |key| Keys {
            key,
            ..Keys::default()
        };
        for c in ('a'..='z')
            .map(Key::Letter)
            .chain(('0'..='9').map(Key::Digit))
        {
            let (code, _) = carbon(keys(c));
            assert_eq!(key_of(code as u16), Some(c));
        }
        assert_eq!(key_of(0x31), Some(Key::Space));
        // Return, Esc and an arrow are no shortcut's key.
        assert_eq!(key_of(0x24), None);
        assert_eq!(key_of(0x35), None);
        assert_eq!(key_of(0x7B), None);
    }

    #[test]
    fn the_default_is_control_option_space() {
        assert_eq!(carbon(Keys::default()), (KEY_SPACE, CONTROL | OPTION));
        let keys = Keys::from_code("option+command+shift+k").unwrap();
        assert_eq!(carbon(keys), (0x28, OPTION | COMMAND | SHIFT));
        let keys = Keys::from_code("ctrl+opt+a").unwrap();
        assert_eq!(carbon(keys).0, 0x00);
        assert_eq!(carbon(Keys::from_code("ctrl+cmd+z").unwrap()).0, 0x06);
        assert_eq!(carbon(Keys::from_code("ctrl+cmd+0").unwrap()).0, 0x1D);
        assert_eq!(carbon(Keys::from_code("ctrl+cmd+9").unwrap()).0, 0x19);
    }
}
