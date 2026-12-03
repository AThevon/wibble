//! Sparkle 2, the update framework, found at run time: `scripts/bundle.sh`
//! embeds `Sparkle.framework` in the app's `Contents/Frameworks`, and this
//! file loads it from there (no link at build time), then starts its
//! standard updater through the Objective-C runtime. A build from the
//! checkout has no framework: nothing is loaded and nothing is asked.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, AnyProtocol, Bool, ClassBuilder, NSObject, Sel};
use objc2::{ClassType, MainThreadMarker, msg_send, sel};
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSBundle, NSError, NSString};

/// Where the framework sits in the app, from its executable.
const FRAMEWORK: &str = "../Frameworks/Sparkle.framework";
/// The class that brings Sparkle's standard windows with it.
const CONTROLLER: &std::ffi::CStr = c"SPUStandardUpdaterController";
/// The Info.plist key with the public half of the update signing key.
const KEY: &str = "SUPublicEDKey";

/// The updater, once started.
pub(crate) trait Updater {
    /// Lets Sparkle check about once a day by itself, or not.
    fn set_automatic(&mut self, on: bool);
    /// Checks now, in Sparkle's own window.
    fn check(&mut self);
    /// Whether Sparkle showed an update since the last call.
    fn shown(&mut self) -> bool;
}

/// What was found at start.
pub(crate) enum Found {
    /// No Sparkle beside the app: a build from the checkout, or a bundle
    /// built without `scripts/sparkle.sh`.
    Missing,
    /// Loaded, not started: a safe boot.
    Idle { version: String },
    /// Loaded, but the app carries no update key, so no update could be
    /// trusted (a development bundle).
    NoKey { version: String },
    /// Started.
    Running {
        version: String,
        updater: Box<dyn Updater>,
    },
    /// Sparkle is there and could not be used.
    Broken(String),
}

/// `Contents/Frameworks/Sparkle.framework` of the app whose executable is
/// `exe` (`Contents/MacOS/wibble`).
pub(crate) fn framework_beside(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    Some(macos.join(FRAMEWORK))
}

/// Whether `text` reads as an EdDSA public key: 32 bytes in base64.
pub(crate) fn is_key(text: &str) -> bool {
    let text = text.trim();
    let (body, pad) = text.split_at(text.len().min(43));
    text.len() == 44
        && pad == "="
        && body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
}

/// Finds Sparkle beside the running app and, unless `safe` (a safe boot),
/// starts it with automatic checks `automatic`. Main thread only.
pub(crate) fn find(automatic: bool, safe: bool) -> Found {
    let Some(path) = std::env::current_exe()
        .ok()
        .and_then(|exe| framework_beside(&exe))
        .filter(|path| path.is_dir())
    else {
        return Found::Missing;
    };
    let Some(mtm) = MainThreadMarker::new() else {
        return Found::Broken("not on the main thread".to_string());
    };
    let version = match load(&path) {
        Ok(version) => version,
        Err(why) => return Found::Broken(why),
    };
    if safe {
        return Found::Idle { version };
    }
    let key = info_string(&NSBundle::mainBundle(), KEY).unwrap_or_default();
    if !is_key(&key) {
        return Found::NoKey { version };
    }
    match Sparkle::start(automatic, mtm) {
        Ok(updater) => Found::Running {
            version,
            updater: Box::new(updater),
        },
        Err(why) => Found::Broken(why),
    }
}

/// Loads the framework at `path`: its version, or why not.
fn load(path: &Path) -> Result<String, String> {
    let text = path.to_string_lossy();
    let bundle = NSBundle::bundleWithPath(&NSString::from_str(&text))
        .ok_or_else(|| format!("{text} is not a bundle"))?;
    // SAFETY: Sparkle is a plain Objective-C framework; loading it runs
    // only its class registrations.
    unsafe { bundle.loadAndReturnError() }.map_err(|error| describe(&error))?;
    if AnyClass::get(CONTROLLER).is_none() {
        return Err(format!("{text} has no {}", CONTROLLER.to_string_lossy()));
    }
    Ok(info_string(&bundle, "CFBundleShortVersionString").unwrap_or_else(|| "2".to_string()))
}

fn info_string(bundle: &NSBundle, key: &str) -> Option<String> {
    let value = bundle.objectForInfoDictionaryKey(&NSString::from_str(key))?;
    let text = value.downcast::<NSString>().ok()?;
    Some(text.to_string())
}

/// The error's text, and the loader's own words when it has some.
fn describe(error: &NSError) -> String {
    let text = error.localizedDescription().to_string();
    let detail = error
        .userInfo()
        .objectForKey(&NSString::from_str("NSDebugDescription"))
        .and_then(|value| value.downcast::<NSString>().ok())
        .map(|value| value.to_string());
    match detail {
        Some(detail) => format!("{text} {detail}"),
        None => text,
    }
}

/// Sparkle's standard updater and the delegate it holds weakly.
struct Sparkle {
    controller: Retained<AnyObject>,
    _delegate: Retained<NSObject>,
}

impl Sparkle {
    fn start(automatic: bool, _mtm: MainThreadMarker) -> Result<Self, String> {
        let class = AnyClass::get(CONTROLLER).ok_or("Sparkle is not loaded")?;
        let delegate = new_delegate();
        let none: Option<&AnyObject> = None;
        // SAFETY: `-[SPUStandardUpdaterController
        // initWithStartingUpdater:updaterDelegate:userDriverDelegate:]`, on
        // the main thread, with a delegate that answers the two optional
        // methods it defines (and inherits the rest from NSObject).
        let controller: Retained<AnyObject> = unsafe {
            let fresh: objc2::rc::Allocated<AnyObject> = msg_send![class, alloc];
            msg_send![
                fresh,
                initWithStartingUpdater: Bool::NO,
                updaterDelegate: none,
                userDriverDelegate: &*delegate
            ]
        };
        let mut sparkle = Sparkle {
            controller,
            _delegate: delegate,
        };
        // Set before it starts, so Sparkle never asks for permission itself.
        sparkle.set_automatic(automatic);
        let updater = sparkle.updater();
        // SAFETY: `-[SPUUpdater startUpdater:]`, once, on the main thread.
        let started: Result<(), Retained<NSError>> =
            unsafe { msg_send![&*updater, startUpdater: _] };
        started.map_err(|error| describe(&error))?;
        Ok(sparkle)
    }

    fn updater(&self) -> Retained<AnyObject> {
        // SAFETY: `-[SPUStandardUpdaterController updater]`, never nil.
        unsafe { msg_send![&*self.controller, updater] }
    }
}

impl Updater for Sparkle {
    fn set_automatic(&mut self, on: bool) {
        let updater = self.updater();
        // SAFETY: `-[SPUUpdater setAutomaticallyChecksForUpdates:]`.
        let () = unsafe { msg_send![&*updater, setAutomaticallyChecksForUpdates: Bool::new(on)] };
    }

    fn check(&mut self) {
        // An accessory app: bring its windows forward, Sparkle's with them.
        if let Some(mtm) = MainThreadMarker::new() {
            NSApplication::sharedApplication(mtm).activate();
        }
        let none: Option<&AnyObject> = None;
        // SAFETY: `-[SPUStandardUpdaterController checkForUpdates:]`.
        let () = unsafe { msg_send![&*self.controller, checkForUpdates: none] };
    }

    fn shown(&mut self) -> bool {
        take_shown()
    }
}

/// Set when Sparkle is about to show an update; the module takes it.
static SHOWN: AtomicBool = AtomicBool::new(false);

fn take_shown() -> bool {
    SHOWN.swap(false, Ordering::Relaxed)
}

/// The class name of the user driver's delegate.
pub(crate) const DELEGATE: &std::ffi::CStr = c"WibbleUpdatesDelegate";

/// The user driver's delegate class, made once at run time (Sparkle's
/// protocol only exists once Sparkle is loaded, so it is not a
/// `define_class!`). It says Wibble supports gentle reminders, as a
/// background app must, and notes when an update is shown.
pub(crate) fn delegate_class() -> &'static AnyClass {
    static CLASS: OnceLock<&'static AnyClass> = OnceLock::new();
    CLASS.get_or_init(|| {
        let mut builder =
            ClassBuilder::new(DELEGATE, NSObject::class()).expect("the delegate class is new");
        if let Some(protocol) = AnyProtocol::get(c"SPUStandardUserDriverDelegate") {
            builder.add_protocol(protocol);
        }
        extern "C-unwind" fn gentle(_this: &NSObject, _cmd: Sel) -> Bool {
            Bool::YES
        }
        extern "C-unwind" fn will_show(
            _this: &NSObject,
            _cmd: Sel,
            _handled: Bool,
            _update: *mut AnyObject,
            _state: *mut AnyObject,
        ) {
            SHOWN.store(true, Ordering::Relaxed);
        }
        // SAFETY: the types are those of `SPUStandardUserDriverDelegate`:
        // `-(BOOL)supportsGentleScheduledUpdateReminders` and
        // `-(void)standardUserDriverWillHandleShowingUpdate:(BOOL)
        // forUpdate:(SUAppcastItem *) state:(SPUUserUpdateState *)`.
        unsafe {
            builder.add_method(
                sel!(supportsGentleScheduledUpdateReminders),
                gentle as extern "C-unwind" fn(_, _) -> _,
            );
            builder.add_method(
                sel!(standardUserDriverWillHandleShowingUpdate:forUpdate:state:),
                will_show as extern "C-unwind" fn(_, _, _, _, _),
            );
        }
        builder.register()
    })
}

fn new_delegate() -> Retained<NSObject> {
    let class = delegate_class();
    // SAFETY: a subclass of NSObject with no ivars: `new` is its initializer.
    unsafe { msg_send![class, new] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_framework_sits_in_the_app_beside_its_executable() {
        let exe = Path::new("/Applications/Wibble.app/Contents/MacOS/wibble");
        assert_eq!(
            framework_beside(exe).unwrap(),
            Path::new("/Applications/Wibble.app/Contents/MacOS/../Frameworks/Sparkle.framework")
        );
    }

    #[test]
    fn only_a_real_key_counts() {
        assert!(is_key("pfIShU4dEXqPd5ObYNfDBiQWcXozk7estwzTnF9BamQ="));
        assert!(!is_key("SPARKLE_PUBLIC_KEY_NOT_SET"));
        assert!(!is_key(""));
        assert!(!is_key("pfIShU4dEXqPd5ObYNfDBiQWcXozk7estwzTnF9Bam=="));
        assert!(!is_key("pfIShU4dEXqPd5ObYNfDBiQWcXozk7estwzTnF9BamQ"));
    }

    #[test]
    fn the_delegate_answers_what_sparkle_asks() {
        let class = delegate_class();
        assert_eq!(class.name(), DELEGATE);
        assert!(
            class
                .instance_method(sel!(supportsGentleScheduledUpdateReminders))
                .is_some()
        );
        let delegate = new_delegate();
        // SAFETY: the method the class was given above.
        let gentle: Bool = unsafe { msg_send![&*delegate, supportsGentleScheduledUpdateReminders] };
        assert!(gentle.as_bool());
        let none: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: the method the class was given above.
        let () = unsafe {
            msg_send![&*delegate, standardUserDriverWillHandleShowingUpdate: Bool::YES, forUpdate: none, state: none]
        };
        assert!(take_shown());
        assert!(!take_shown(), "taken once");
    }

    /// Loads the framework `scripts/sparkle.sh` fetched:
    /// `cargo test sparkle_loads_for_real -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn sparkle_loads_for_real() {
        let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/sparkle");
        let version = std::fs::read_dir(&vendor)
            .expect("run scripts/sparkle.sh first")
            .filter_map(Result::ok)
            .map(|entry| entry.path().join("Sparkle.framework"))
            .find(|path| path.is_dir())
            .expect("a Sparkle.framework under vendor/sparkle");
        let loaded = load(&version).expect("Sparkle loads");
        println!("Sparkle {loaded} from {}", version.display());
        assert!(loaded.starts_with('2'));
    }
}
