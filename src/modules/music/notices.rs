//! Hearing the players' notices: Music and Spotify post one to every app
//! (through the distributed notification center) each time they play,
//! pause, stop or change track, and macOS tells when one quits. No
//! permission, no polling: Wibble only listens.
//!
//! The players' notices are heard as they come, also while Wibble is not
//! the active app, which is nearly always (the music plays in Music): once
//! an app has been active, AppKit suspends its distributed notices each
//! time it is not any more, and holds those of an observer that does not
//! ask to have them at once until the app is active again.

use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::mpsc::{self, Receiver, Sender};

use block2::RcBlock;
use objc2::Message;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey,
    NSWorkspaceDidTerminateApplicationNotification,
};
use objc2_core_foundation::{
    CFDictionary, CFNotificationCenter, CFNotificationName, CFNotificationSuspensionBehavior,
    CFRetained, CFString,
};
use objc2_foundation::{
    NSDictionary, NSNotification, NSNotificationCenter, NSNumber, NSObjectProtocol, NSString,
};

use super::players::{self, KEYS, Notice, Player};

/// Notices heard, while it lives: dropping it stops listening.
pub struct Listener {
    notices: Receiver<Notice>,
    /// Kept for their lifetime: dropping one stops it. None when a test
    /// sends the notices.
    _observers: Vec<Observer>,
}

enum Observer {
    /// A block added to a center, and the token the center returned.
    Block {
        center: Retained<NSNotificationCenter>,
        token: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    },
    /// A player's notices, from the distributed center, delivered at once.
    Player {
        center: CFRetained<CFNotificationCenter>,
        /// What the callback is handed; boxed, so it stays where the center
        /// was told it is.
        hears: Box<Hears>,
    },
}

impl Drop for Observer {
    fn drop(&mut self) {
        match self {
            // SAFETY: `token` is what this center returned when adding it.
            Observer::Block { center, token } => unsafe { center.removeObserver(token.as_ref()) },
            // SAFETY: `hears` is the observer pointer this center was given;
            // removed for every name before the box goes.
            Observer::Player { center, hears } => unsafe {
                center.remove_observer(ptr::from_ref::<Hears>(hears).cast(), None, ptr::null());
            },
        }
    }
}

/// Which player a callback hears, and where it sends what it read.
struct Hears {
    player: Player,
    notices: Sender<Notice>,
}

impl Listener {
    /// Starts listening. Call it on the main thread: the notices arrive on
    /// its run loop.
    pub(crate) fn start() -> Self {
        Self::hearing(Player::ALL.map(Player::notice_name))
    }

    /// Starts listening to the notices named `names` (Music's, then
    /// Spotify's), on the main thread too.
    pub(crate) fn hearing(names: [&str; 2]) -> Self {
        let (tx, notices) = mpsc::channel();
        let mut observers = Vec::new();
        if let Some(distributed) = CFNotificationCenter::distributed_center() {
            for (player, name) in Player::ALL.into_iter().zip(names) {
                observers.push(observe_player(&distributed, name, player, tx.clone()));
            }
        }
        let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
        let block = RcBlock::new(move |notification: NonNull<NSNotification>| {
            // SAFETY: the center hands a valid notification for the call.
            let notification = unsafe { notification.as_ref() };
            if let Some(player) = quit_player(notification) {
                let _ = tx.send(Notice {
                    player,
                    playing: false,
                    track: None,
                });
            }
        });
        // SAFETY: a constant AppKit defines for the whole process.
        let quit = unsafe { NSWorkspaceDidTerminateApplicationNotification };
        observers.push(observe(&workspace, &quit.to_string(), &block));
        Self {
            notices,
            _observers: observers,
        }
    }

    /// A listener that hears only what the test sends.
    #[cfg(test)]
    pub(super) fn fed() -> (Self, Sender<Notice>) {
        let (tx, notices) = mpsc::channel();
        let listener = Self {
            notices,
            _observers: Vec::new(),
        };
        (listener, tx)
    }

    /// The notices heard since the last call, oldest first.
    pub(crate) fn drain(&self) -> Vec<Notice> {
        self.notices.try_iter().collect()
    }
}

/// Hears `player`'s notices named `name` as they are posted, whether Wibble
/// is the active app or not: delivered at once, where a suspended center
/// would hold them until Wibble is active again.
fn observe_player(
    center: &CFRetained<CFNotificationCenter>,
    name: &str,
    player: Player,
    notices: Sender<Notice>,
) -> Observer {
    let hears = Box::new(Hears { player, notices });
    let name = CFString::from_str(name);
    // SAFETY: `hears` outlives the registration (the returned `Observer`
    // removes it before dropping the box), and `heard` reads it as a
    // `Hears`; no object filter.
    unsafe {
        center.add_observer(
            ptr::from_ref::<Hears>(&hears).cast(),
            Some(heard),
            Some(&name),
            ptr::null(),
            CFNotificationSuspensionBehavior::DeliverImmediately,
        );
    }
    Observer::Player {
        center: center.clone(),
        hears,
    }
}

/// A player's notice, as the distributed center hands it.
unsafe extern "C-unwind" fn heard(
    _center: *mut CFNotificationCenter,
    observer: *mut c_void,
    _name: *const CFNotificationName,
    _object: *const c_void,
    info: *const CFDictionary,
) {
    // SAFETY: `observer` is the `Hears` this callback was added with, alive
    // while it is registered.
    let Some(hears) = (unsafe { observer.cast::<Hears>().as_ref() }) else {
        return;
    };
    let Some(info) = NonNull::new(info.cast_mut()) else {
        return;
    };
    // SAFETY: a `CFDictionary` is an `NSDictionary` (toll-free bridged),
    // valid for the call.
    let info = unsafe { info.cast::<NSDictionary>().as_ref() };
    if let Some(notice) = read_info(hears.player, info) {
        let _ = hears.notices.send(notice);
    }
}

fn observe(
    center: &NSNotificationCenter,
    name: &str,
    block: &RcBlock<dyn Fn(NonNull<NSNotification>)>,
) -> Observer {
    let name = NSString::from_str(name);
    // SAFETY: no object filter, no queue (the block runs where the notice is
    // delivered), and the block only sends on a channel, safe on any thread.
    let token = unsafe {
        center.addObserverForName_object_queue_usingBlock(Some(&name), None, None, block)
    };
    Observer::Block {
        center: center.retain(),
        token,
    }
}

/// The notice `player` posted, read from its `userInfo`.
fn read_info(player: Player, info: &NSDictionary) -> Option<Notice> {
    autoreleasepool(|_| {
        let values = KEYS.map(|key| {
            let key = NSString::from_str(key);
            info.objectForKey(&key).and_then(|value| text(&value))
        });
        players::notice(player, &values)
    })
}

/// A string or a number as text.
fn text(value: &AnyObject) -> Option<String> {
    if let Some(string) = value.downcast_ref::<NSString>() {
        return Some(string.to_string());
    }
    value
        .downcast_ref::<NSNumber>()
        .map(|number| number.stringValue().to_string())
}

/// The player that just quit, if the app that quit is one.
fn quit_player(notification: &NSNotification) -> Option<Player> {
    autoreleasepool(|_| {
        let info = notification.userInfo()?;
        // SAFETY: a constant AppKit defines for the whole process.
        let key = unsafe { NSWorkspaceApplicationKey };
        let app = info.objectForKey(key)?;
        let app = app.downcast_ref::<NSRunningApplication>()?;
        Player::from_bundle_id(&app.bundleIdentifier()?.to_string())
    })
}
