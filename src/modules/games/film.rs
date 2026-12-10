//! Whether the app in front shows a film in full screen, from what the
//! screen says of it: pure, tested without a Mac. Full screen alone is
//! never a film: many people work in full screen.

/// The video players: in full screen, one of them shows a film even when
/// nothing says the display is kept awake for it. A bundle id here also
/// covers its variants (`com.eltima.ElmediaPlayer.MAS`). In alphabetical
/// order.
const PLAYERS: [&str; 11] = [
    "com.apple.QuickTimePlayerX",
    "com.apple.TV",
    "com.cocoable.Movist",
    "com.colliderli.iina",
    "com.eltima.ElmediaPlayer",
    "com.firecore.infuse",
    "com.movist.MovistPro",
    "io.mpv",
    "org.videolan.vlc",
    "tv.plex.desktop",
    "tv.plex.htpc",
];

/// How many apps are remembered as keeping the display awake for their
/// films.
const REMEMBERED: usize = 16;

/// What the screen shows of the app in front.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sight {
    /// One of its windows covers a whole display.
    pub(crate) full: bool,
    /// Something keeps the display awake for it (a video plays: every
    /// player and every browser asks for that while one plays, and lets
    /// go at the pause); `None` when that could not be read. Read only in
    /// full screen.
    pub(crate) held: Option<bool>,
}

/// Whether `id` is a video player.
pub(crate) fn player(id: &str) -> bool {
    PLAYERS.iter().any(|player| {
        let id = id.as_bytes();
        id.len() >= player.len()
            && id[..player.len()].eq_ignore_ascii_case(player.as_bytes())
            && matches!(id.get(player.len()), None | Some(b'.'))
    })
}

/// Tells films from readings of the app in front.
#[derive(Debug, Default)]
pub(super) struct Films {
    /// Apps seen keeping the display awake in full screen: for them, that
    /// alone says a film plays, and its end is a pause.
    keep_awake: Vec<String>,
}

impl Films {
    /// Whether the app `id`, as `sight` shows it, plays a film: in full
    /// screen, while something keeps the display awake for it; or a video
    /// player in full screen, unless it was seen doing that before (then
    /// its letting go is a pause).
    pub(super) fn film(&mut self, id: &str, sight: Sight) -> bool {
        if !sight.full {
            return false;
        }
        match sight.held {
            Some(true) => {
                if !self.keep_awake.iter().any(|known| known == id) {
                    if self.keep_awake.len() >= REMEMBERED {
                        self.keep_awake.remove(0);
                    }
                    self.keep_awake.push(id.to_string());
                }
                true
            }
            Some(false) => player(id) && !self.keep_awake.iter().any(|known| known == id),
            None => player(id),
        }
    }
}

/// A rectangle in the displays' space (points, y down, the primary
/// display's top-left corner at the origin), as Core Graphics gives
/// windows and displays.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Area {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

/// How far a window's edge may be from the display's and still meet it.
const SLACK: f64 = 1.0;

/// A display, in the windows' space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Display {
    pub(crate) area: Area,
    /// How much of its top a camera housing takes (0 without one): a
    /// full-screen window sits under it.
    pub(crate) notch: f64,
}

/// Whether `window` fills one of `displays`, as a full-screen window does.
/// One that sits under a camera housing is a point taller than a window
/// filling the space under the menu bar, and macOS keeps the menu bar's
/// windows on screen in full screen there: it is full screen only while
/// the desktop does not show on that display (`desktops`, the Finder's
/// desktop windows on screen), as in a full-screen space.
pub(crate) fn full_screen(window: Area, displays: &[Display], desktops: &[Area]) -> bool {
    displays.iter().any(|display| {
        if covers(window, display.area, 0.0) {
            return true;
        }
        covers(window, display.area, display.notch)
            && !desktops
                .iter()
                .any(|desktop| desktop.height > 0.0 && overlaps(*desktop, display.area))
    })
}

/// Whether `window` covers `display` whole: every edge on the display's,
/// but the top, which may sit up to `notch` lower.
pub(crate) fn covers(window: Area, display: Area, notch: f64) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= SLACK;
    let top = window.y - display.y;
    near(window.x, display.x)
        && near(window.x + window.width, display.x + display.width)
        && near(window.y + window.height, display.y + display.height)
        && top >= -SLACK
        && top <= notch.max(0.0) + SLACK
        && display.width > 0.0
        && display.height > 0.0
}

/// Whether `a` and `b` share some of their surface.
fn overlaps(a: Area, b: Area) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// The kinds of power assertion that keep the display on
/// (`kIOPMAssertPreventUserIdleDisplaySleep`, and its older name).
const DISPLAY_KINDS: [&str; 2] = ["NoDisplaySleepAssertion", "PreventUserIdleDisplaySleep"];

/// A power assertion, as macOS lists them by process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    /// The process holding it.
    pub(crate) pid: i32,
    /// The process it says it holds it for, if any.
    pub(crate) behalf: Option<i32>,
    /// Its kind (`PreventUserIdleDisplaySleep`).
    pub(crate) kind: String,
    /// It is on (its level is not 0).
    pub(crate) on: bool,
}

/// Whether one of `held` keeps the display on for the app whose process
/// is `front` and whose bundle lies at `place`: held by it, by one of its
/// helpers (a process whose executable lies in its bundle, as `path_of`
/// gives it), or for it. Never one held by `own` (Wibble's own, to keep
/// the Mac awake).
pub(crate) fn keeps_display_for(
    held: &[Held],
    front: i32,
    place: Option<&str>,
    own: i32,
    mut path_of: impl FnMut(i32) -> Option<String>,
) -> bool {
    let inside = |path: &str| {
        place.is_some_and(|place| {
            let place = place.trim_end_matches('/');
            !place.is_empty()
                && path
                    .strip_prefix(place)
                    .is_some_and(|rest| rest.starts_with('/'))
        })
    };
    held.iter()
        .filter(|held| held.on && DISPLAY_KINDS.contains(&held.kind.as_str()))
        .filter(|held| held.pid != own)
        .any(|held| {
            [Some(held.pid), held.behalf]
                .into_iter()
                .flatten()
                .filter(|&pid| pid > 0 && pid != own)
                .any(|pid| pid == front || path_of(pid).is_some_and(|path| inside(&path)))
        })
}
