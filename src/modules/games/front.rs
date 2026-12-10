//! The app in front, read from `NSWorkspace` on the main thread, and
//! whether it says it is a game: the category in its `Info.plist`, or a
//! place in a Steam library. Never what it shows (its windows' sizes are
//! for `screen`).

use std::cell::RefCell;

use objc2_app_kit::{NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSBundle, NSString};

/// The `Info.plist` key an app files itself under.
const CATEGORY: &str = "LSApplicationCategoryType";
/// Every game category's prefix (`public.app-category.games`, and the
/// kinds of game: `public.app-category.puzzle-games`...).
const CATEGORIES: &str = "public.app-category.";

/// Why an app counts as a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// Its `Info.plist` files it under a game category.
    Says,
    /// It lies in a Steam library (`.../steamapps/common/...`).
    Steam,
    /// The user counts it as one.
    Marked,
}

/// The app in front.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Front {
    /// Its bundle id, or its executable's name without one: what the
    /// lists of the settings keep.
    pub(crate) id: String,
    /// Whether `id` is a bundle id.
    pub(crate) bundled: bool,
    /// Its name for people; empty when nothing names it.
    pub(crate) name: String,
    /// What the app says of itself ([`Why::Says`], [`Why::Steam`]), or
    /// `None`: never [`Why::Marked`], which is the user's.
    pub(crate) declared: Option<Why>,
    /// Its process, to find its windows and what keeps the display awake
    /// for it.
    pub(crate) pid: i32,
    /// Where its bundle lies (`/Applications/Google Chrome.app`), if it has
    /// one: its helpers lie inside.
    pub(crate) place: Option<String>,
}

thread_local! {
    /// The last app read, by its process: an app keeps its bundle, its
    /// name and its category for its whole life.
    static LAST: RefCell<Option<(i32, Front)>> = const { RefCell::new(None) };
}

/// The app in front now, if macOS names one. Main thread. Two modules ask
/// every 2 s; the same app as last time is the same answer, without asking
/// it its bundle, paths and name again.
pub(crate) fn read() -> Option<Front> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let pid = app.processIdentifier();
    let known = LAST.with_borrow(|last| {
        last.as_ref()
            .filter(|(last, _)| *last == pid)
            .map(|(_, front)| front.clone())
    });
    if known.is_some() {
        return known;
    }
    let front = describe(&app)?;
    LAST.with_borrow_mut(|last| *last = Some((pid, front.clone())));
    Some(front)
}

/// What `app` is: its id, its name, whether it says it is a game.
fn describe(app: &NSRunningApplication) -> Option<Front> {
    let bundle_id = app.bundleIdentifier().map(|id| id.to_string());
    let bundle_path = app
        .bundleURL()
        .and_then(|url| url.path())
        .map(|path| path.to_string());
    let executable = app
        .executableURL()
        .and_then(|url| url.path())
        .map(|path| path.to_string());
    let id = bundle_id.clone().or_else(|| {
        let path = executable.as_deref()?;
        let name = path.rsplit('/').next()?;
        (!name.is_empty()).then(|| name.to_string())
    })?;
    let name = app
        .localizedName()
        .map(|name| name.to_string())
        .unwrap_or_default();
    let home = std::env::var("HOME").unwrap_or_default();
    let category = bundle_path
        .as_deref()
        .filter(|path| !guarded(path, &home))
        .and_then(category_of);
    let path = bundle_path.as_deref().or(executable.as_deref());
    Some(Front {
        declared: declared(category.as_deref(), path),
        bundled: bundle_id.is_some(),
        id,
        name,
        pid: app.processIdentifier(),
        place: bundle_path,
    })
}

/// The folders whose files macOS guards behind a question to the user
/// ("would like to access files in your Documents folder"), under the
/// home folder, and the volumes it asks about too (removable, network).
const GUARDED: [&str; 5] = [
    "Desktop/",
    "Documents/",
    "Downloads/",
    "Library/CloudStorage/",
    "Library/Mobile Documents/",
];

/// Whether reading the bundle at `path` could make macOS ask the user:
/// an app built or unpacked in a guarded folder of `home`, or one on
/// another volume. Its category is then never read (nothing in front
/// ever asks for a permission), and only its place can say it is a game.
pub(crate) fn guarded(path: &str, home: &str) -> bool {
    if path.starts_with("/Volumes/") {
        return true;
    }
    let home = home.trim_end_matches('/');
    !home.is_empty()
        && path
            .strip_prefix(home)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|rest| GUARDED.iter().any(|folder| rest.starts_with(folder)))
}

/// The category the bundle at `path` files itself under. `NSBundle`
/// keeps each bundle it opened, so reading it again is a lookup.
fn category_of(path: &str) -> Option<String> {
    let bundle = NSBundle::bundleWithPath(&NSString::from_str(path))?;
    let value = bundle.objectForInfoDictionaryKey(&NSString::from_str(CATEGORY))?;
    let text = value.downcast::<NSString>().ok()?;
    Some(text.to_string())
}

/// Whether an app filed under `category`, found at `path`, says it is a
/// game.
pub(crate) fn declared(category: Option<&str>, path: Option<&str>) -> Option<Why> {
    if category.is_some_and(is_game_category) {
        Some(Why::Says)
    } else if path.is_some_and(in_steam_library) {
        Some(Why::Steam)
    } else {
        None
    }
}

/// `public.app-category.games`, or a kind of game
/// (`public.app-category.action-games`...).
pub(crate) fn is_game_category(category: &str) -> bool {
    category
        .strip_prefix(CATEGORIES)
        .is_some_and(|kind| kind == "games" || kind.ends_with("-games"))
}

/// Whether `path` lies in a Steam library, on any disk: where Steam puts
/// the games it installs. Steam itself is not there.
pub(crate) fn in_steam_library(path: &str) -> bool {
    path.to_ascii_lowercase().contains("/steamapps/common/")
}
