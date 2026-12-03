//! EventKit for the agenda and reminders modules: one thread per module that
//! owns its own event store, asks macOS for access the first time, reads
//! when the store says it changed and every few minutes, and sends what it
//! read to the module. Nothing here runs on the main thread, and nothing
//! starts unless the module's switch is on (and never in a safe boot).
//!
//! The module only sees [`Feed`]: tests feed it by hand, so they never
//! touch the user's calendars or reminders.

use std::ptr::NonNull;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, Bool, ProtocolObject};
use objc2_app_kit::NSWorkspace;
use objc2_event_kit::{
    EKAuthorizationStatus, EKEntityType, EKEventStore, EKEventStoreChangedNotification,
};
use objc2_foundation::{
    NSBundle, NSDate, NSError, NSNotification, NSNotificationCenter, NSObjectProtocol, NSString,
    NSURL,
};

/// What macOS lets Wibble see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Access {
    /// Not known yet: no answer from the thread, or macOS is asking the user.
    Asking,
    Granted,
    /// Refused, restricted by the Mac's owner, or write-only.
    Refused,
    /// Not the Wibble app (a run from the checkout has no Info.plist to
    /// explain why it asks), so it never asks.
    NoApp,
}

/// What the thread tells the module.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum News<T> {
    Access(Access),
    Read(T),
    /// An action asked with [`Feed::act`] was done, or why not.
    Did(Result<(), String>),
}

/// The module's end of the thread.
pub(crate) trait Feed<T> {
    /// What the thread said since the last call, oldest first.
    fn drain(&mut self) -> Vec<News<T>>;
    /// Asks the thread to act on the item `id` (complete a reminder).
    fn act(&mut self, id: &str);
}

/// The kind of items a thread reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entity {
    Events,
    Reminders,
}

impl Entity {
    fn ek(self) -> EKEntityType {
        match self {
            Entity::Events => EKEntityType::Event,
            Entity::Reminders => EKEntityType::Reminder,
        }
    }

    /// The Info.plist key macOS shows when it asks.
    fn usage_key(self) -> &'static str {
        match self {
            Entity::Events => "NSCalendarsFullAccessUsageDescription",
            Entity::Reminders => "NSRemindersFullAccessUsageDescription",
        }
    }
}

/// Reads the store, on the thread.
pub(crate) type Read<T> = fn(&EKEventStore) -> Option<T>;
/// Acts on one item of the store, on the thread.
pub(crate) type Act = fn(&EKEventStore, &str) -> Result<(), String>;

enum Command {
    /// Read again (the store changed, or macOS answered).
    Refresh,
    /// The user answered macOS's question.
    Answered,
    Act(String),
    Stop,
}

/// A thread reading one kind of item, while it lives.
pub(crate) struct Kit<T> {
    commands: Sender<Command>,
    news: Receiver<News<T>>,
}

impl<T: Send + 'static> Kit<T> {
    /// Starts the thread: it asks for access if macOS has never been asked
    /// (the prompt the user sees right after turning the module on), then
    /// reads with `read` now, on every change and every `every`.
    pub(crate) fn open(
        name: &str,
        entity: Entity,
        every: Duration,
        read: Read<T>,
        act: Option<Act>,
    ) -> Self {
        let (commands, inbox) = mpsc::channel();
        let (tell, news) = mpsc::channel();
        let again = commands.clone();
        let spawned = thread::Builder::new()
            .name(format!("wibble-{name}"))
            .spawn(move || run(entity, every, read, act, inbox, again, tell));
        if let Err(why) = spawned {
            crate::log::warning!("could not start the {name} reader: {why}");
        }
        Self { commands, news }
    }
}

impl<T> Feed<T> for Kit<T> {
    fn drain(&mut self) -> Vec<News<T>> {
        self.news.try_iter().collect()
    }

    fn act(&mut self, id: &str) {
        let _ = self.commands.send(Command::Act(id.to_string()));
    }
}

impl<T> Drop for Kit<T> {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
    }
}

/// The thread: one store, kept for its whole life.
fn run<T>(
    entity: Entity,
    every: Duration,
    read: Read<T>,
    act: Option<Act>,
    inbox: Receiver<Command>,
    again: Sender<Command>,
    tell: Sender<News<T>>,
) {
    // SAFETY: a plain new store, used only on this thread.
    let store = unsafe { EKEventStore::new() };
    let _observer = autoreleasepool(|_| Observer::new(&store, again.clone()));
    let mut told = None;
    let mut access = access_now(entity);
    if access == Access::Asking {
        if has_usage(entity) {
            ask(&store, entity, again);
        } else {
            access = Access::NoApp;
        }
    }
    let mut first = true;
    loop {
        let command = if first {
            Command::Refresh
        } else {
            match inbox.recv_timeout(every) {
                Ok(command) => command,
                Err(RecvTimeoutError::Timeout) => Command::Refresh,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        };
        first = false;
        // A burst of changes reads once, after every action asked.
        for command in std::iter::once(command).chain(inbox.try_iter()) {
            match command {
                Command::Stop => return,
                Command::Act(id) => {
                    if let Some(act) = act {
                        let done = autoreleasepool(|_| act(&store, &id));
                        if tell.send(News::Did(done)).is_err() {
                            return;
                        }
                    }
                }
                // SAFETY: forgets what the store kept from before the answer.
                Command::Answered => unsafe { store.reset() },
                Command::Refresh => {}
            }
        }
        if access != Access::NoApp {
            access = access_now(entity);
        }
        if told != Some(access) {
            told = Some(access);
            if tell.send(News::Access(access)).is_err() {
                return;
            }
        }
        if access == Access::Granted
            && let Some(items) = autoreleasepool(|_| read(&store))
            && tell.send(News::Read(items)).is_err()
        {
            return;
        }
    }
}

/// What macOS says now.
pub(crate) fn access_now(entity: Entity) -> Access {
    // SAFETY: a class method that only reads the app's TCC state.
    let status = unsafe { EKEventStore::authorizationStatusForEntityType(entity.ek()) };
    match status {
        EKAuthorizationStatus::FullAccess => Access::Granted,
        EKAuthorizationStatus::NotDetermined => Access::Asking,
        _ => Access::Refused,
    }
}

/// Whether this app's Info.plist explains why it asks: without it, macOS
/// would end the app at the question. Never on a quiet Mac
/// ([`crate::safe_boot::quiet`]).
pub(crate) fn has_usage(entity: Entity) -> bool {
    if crate::safe_boot::quiet() {
        return false;
    }
    autoreleasepool(|_| {
        let key = NSString::from_str(entity.usage_key());
        NSBundle::mainBundle()
            .objectForInfoDictionaryKey(&key)
            .is_some()
    })
}

/// Asks macOS for full access; the answer comes back as `Answered`.
fn ask(store: &EKEventStore, entity: Entity, again: Sender<Command>) {
    let block = RcBlock::new(move |_granted: Bool, _error: *mut NSError| {
        let _ = again.send(Command::Answered);
    });
    let handler = RcBlock::as_ptr(&block);
    // SAFETY: the block lives as long as EventKit keeps it (it copies it),
    // and only sends on a channel, safe on any thread.
    unsafe {
        match entity {
            Entity::Events => store.requestFullAccessToEventsWithCompletion(handler),
            Entity::Reminders => store.requestFullAccessToRemindersWithCompletion(handler),
        }
    }
}

/// Asks macOS for full access from a store of its own, for the welcome
/// (the module's thread reads once it is on): the caller keeps the store
/// until macOS answered. Only when this app explains why it asks.
pub(crate) fn ask_once(entity: Entity) -> Retained<EKEventStore> {
    // SAFETY: a plain new store, kept by the caller.
    let store = unsafe { EKEventStore::new() };
    if has_usage(entity) {
        let block = RcBlock::new(move |_granted: Bool, _error: *mut NSError| {});
        let handler = RcBlock::as_ptr(&block);
        // SAFETY: EventKit copies the block, which does nothing.
        unsafe {
            match entity {
                Entity::Events => store.requestFullAccessToEventsWithCompletion(handler),
                Entity::Reminders => store.requestFullAccessToRemindersWithCompletion(handler),
            }
        }
    }
    store
}

/// Hears the store's change notices while it lives.
struct Observer {
    center: Retained<NSNotificationCenter>,
    token: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl Observer {
    fn new(store: &EKEventStore, again: Sender<Command>) -> Self {
        let center = NSNotificationCenter::defaultCenter();
        let block = RcBlock::new(move |_notice: NonNull<NSNotification>| {
            let _ = again.send(Command::Refresh);
        });
        let object: &AnyObject = store.as_ref();
        // SAFETY: a constant EventKit defines for the whole process; no
        // queue, so the block runs where the notice is posted, and it only
        // sends on a channel.
        let token = unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(EKEventStoreChangedNotification),
                Some(object),
                None,
                &block,
            )
        };
        Self { center, token }
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        // SAFETY: `token` is what this center returned when adding it.
        unsafe { self.center.removeObserver(self.token.as_ref()) };
    }
}

/// Opens `url` (a System Settings page) with the app that handles it.
pub(crate) fn open_url(url: &str) {
    autoreleasepool(|_| {
        let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) else {
            return;
        };
        if !NSWorkspace::sharedWorkspace().openURL(&url) {
            crate::log::warning!("could not open System Settings");
        }
    });
}

/// `at` (seconds since the epoch) as a date.
pub(crate) fn date(at: u64) -> Retained<NSDate> {
    NSDate::dateWithTimeIntervalSince1970(at as f64)
}

/// A date in seconds since the epoch (0 before 1970).
pub(crate) fn secs(date: &NSDate) -> u64 {
    let since = date.timeIntervalSince1970();
    if since.is_finite() && since > 0.0 {
        since as u64
    } else {
        0
    }
}

/// The local midnight `days` days after the day `at` falls on.
pub(crate) fn day_start(at: u64, days: i32) -> Option<u64> {
    let when = libc::time_t::try_from(at).ok()?;
    // SAFETY: `tm` is a C struct of integers and one pointer, for which all
    // zero bits are a valid value.
    let mut fields: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers name live locals for the whole call.
    let written = unsafe { libc::localtime_r(&when, &mut fields) };
    if written.is_null() {
        return None;
    }
    fields.tm_mday += days;
    fields.tm_hour = 0;
    fields.tm_min = 0;
    fields.tm_sec = 0;
    fields.tm_isdst = -1;
    // SAFETY: `fields` is a live, initialised `tm`; `mktime` normalises it.
    let unix = unsafe { libc::mktime(&mut fields) };
    u64::try_from(unix).ok()
}

/// "3 pm", "3:30 pm" in English, "15 h", "15 h 30" in French: the local
/// time of `at`, the keys taken from the module's own table.
pub(crate) fn clock(at: u64, tr: &crate::i18n::Tr, keys: &ClockKeys) -> String {
    let Some(time) = crate::daytime::of(at) else {
        return String::new();
    };
    let (hour, minute) = (time.hour, time.minute);
    let m = format!("{minute:02}");
    match tr.lang() {
        crate::i18n::Lang::En => {
            let h = match hour % 12 {
                0 => 12,
                h => h,
            };
            let key = match (hour < 12, minute == 0) {
                (true, true) => keys.am,
                (true, false) => keys.am_minutes,
                (false, true) => keys.pm,
                (false, false) => keys.pm_minutes,
            };
            tr.with(key, &[("h", &h.to_string()), ("m", &m)])
        }
        crate::i18n::Lang::Fr => {
            let key = if minute == 0 {
                keys.pm
            } else {
                keys.pm_minutes
            };
            tr.with(key, &[("h", &hour.to_string()), ("m", &m)])
        }
    }
}

/// A module's keys for [`clock`]: in French, only the `pm` ones are used
/// (a 24-hour clock).
pub(crate) struct ClockKeys {
    pub(crate) am: &'static str,
    pub(crate) am_minutes: &'static str,
    pub(crate) pm: &'static str,
    pub(crate) pm_minutes: &'static str,
}

/// `text` on one line, at most `max` characters, an ellipsis where it was cut.
pub(crate) fn short(text: &str, max: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= max {
        return line;
    }
    let kept: String = line.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

#[cfg(test)]
pub(crate) mod fake {
    //! A feed fed by hand.

    use std::cell::RefCell;
    use std::rc::Rc;

    use super::{Feed, News};

    /// What a test sends, and what the module asked.
    pub(crate) struct Pipe<T> {
        pub(crate) news: Vec<News<T>>,
        pub(crate) acted: Vec<String>,
        /// How many feeds were opened.
        pub(crate) opened: usize,
    }

    impl<T> Default for Pipe<T> {
        fn default() -> Self {
            Self {
                news: Vec::new(),
                acted: Vec::new(),
                opened: 0,
            }
        }
    }

    pub(crate) type Shared<T> = Rc<RefCell<Pipe<T>>>;

    pub(crate) struct Fed<T>(pub(crate) Shared<T>);

    impl<T> Feed<T> for Fed<T> {
        fn drain(&mut self) -> Vec<News<T>> {
            std::mem::take(&mut self.0.borrow_mut().news)
        }

        fn act(&mut self, id: &str) {
            self.0.borrow_mut().acted.push(id.to_string());
        }
    }
}
