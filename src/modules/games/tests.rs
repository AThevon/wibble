use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::film::{self, Area, Display, Films, Held, Sight};
use super::front::{self, Front, Why};
use super::watch::{ENDS_AFTER, FILM_ENDS_AFTER, Watch};
use super::{FILMS, FORGET, Games, GamesPrefs, IGNORE, MARK, MEANWHILE, Meanwhile, ON};
use crate::daytime;
use crate::i18n;
use crate::module::{Module, Stance, Value};
use crate::modules::testing::{TestHost, outline, press};

fn app(id: &str, name: &str, declared: Option<Why>) -> Front {
    Front {
        id: id.to_string(),
        bundled: true,
        name: name.to_string(),
        declared,
        pid: 0,
        place: None,
    }
}

fn game(id: &str, name: &str) -> Front {
    app(id, name, Some(Why::Says))
}

/// 14:00 on a weekday, on the Mac's clock.
fn two_pm() -> u64 {
    daytime::timestamp(2026, 11, 11, 14, 0).unwrap()
}

/// A started module, the app in front and the clock set by the test, read
/// at every poll.
struct Fed {
    games: Games,
    front: Rc<RefCell<Option<Front>>>,
    /// What the screen shows of the app in front.
    sight: Rc<Cell<Sight>>,
    /// How many times the screen was read.
    looks: Rc<Cell<u32>>,
    clock: Rc<Cell<u64>>,
    host: TestHost,
}

impl Fed {
    fn new() -> Self {
        Self::with(TestHost::new("games"))
    }

    fn with(mut host: TestHost) -> Self {
        let front = Rc::new(RefCell::new(None));
        let clock = Rc::new(Cell::new(two_pm()));
        let sight = Rc::new(Cell::new(Sight::default()));
        let looks = Rc::new(Cell::new(0));
        let (shown, now) = (Rc::clone(&front), Rc::clone(&clock));
        let (seen, looked) = (Rc::clone(&sight), Rc::clone(&looks));
        let mut games = Games::with(
            Box::new(move || shown.borrow().clone()),
            Box::new(move || now.get()),
            Duration::ZERO,
        )
        .seeing(Box::new(move |_| {
            looked.set(looked.get() + 1);
            seen.get()
        }));
        games.start(&mut host);
        Self {
            games,
            front,
            sight,
            looks,
            clock,
            host,
        }
    }

    /// `front` stays in front for `seconds`, the screen showing `sight`.
    fn sees(&mut self, front: Front, sight: Sight, seconds: u64) {
        self.sight.set(sight);
        self.shows(front, seconds);
    }

    /// `front` stays in front for `seconds`, read every 2 seconds.
    fn shows(&mut self, front: Front, seconds: u64) {
        *self.front.borrow_mut() = Some(front);
        for _ in 0..=seconds / 2 {
            self.games.poll(&mut self.host, Instant::now());
            self.clock.set(self.clock.get() + 2);
        }
    }

    fn page(&self) -> String {
        outline(&self.games.settings(&self.host.tr))
    }
}

#[test]
fn an_app_filed_under_games_says_it_is_one() {
    assert!(front::is_game_category("public.app-category.games"));
    assert!(front::is_game_category("public.app-category.puzzle-games"));
    assert!(front::is_game_category(
        "public.app-category.role-playing-games"
    ));
    assert!(!front::is_game_category(
        "public.app-category.developer-tools"
    ));
    assert!(!front::is_game_category("public.app-category.video"));
    assert!(!front::is_game_category("games"));
    assert_eq!(
        front::declared(Some("public.app-category.action-games"), None),
        Some(Why::Says)
    );
}

#[test]
fn a_steam_library_holds_games_on_any_disk_but_not_steam_itself() {
    let home = "/Users/a/Library/Application Support/Steam/steamapps/common/Hades/Hades.app";
    let disk = "/Volumes/Games/SteamLibrary/steamapps/common/Celeste/Celeste.app";
    assert_eq!(front::declared(None, Some(home)), Some(Why::Steam));
    assert_eq!(front::declared(None, Some(disk)), Some(Why::Steam));
    assert_eq!(front::declared(None, Some("/Applications/Steam.app")), None);
    assert_eq!(
        front::declared(
            Some("public.app-category.productivity"),
            Some("/Applications/Figma.app")
        ),
        None,
        "full screen or not, an app that does not say it is a game is not one"
    );
}

#[test]
fn a_game_in_front_a_moment_starts_and_a_few_seconds_without_it_end() {
    let mut watch = Watch::default();
    assert_eq!(watch.read(false, false, 100), None);
    assert_eq!(watch.read(true, false, 102), None, "a Cmd-Tab through it");
    assert_eq!(watch.read(true, false, 104), Some(true));
    assert_eq!(watch.read(true, false, 106), None, "said once");
    assert_eq!(watch.since(), Some(102));
    assert!(watch.playing());
    assert_eq!(watch.read(false, false, 108), None, "a look at a chat");
    assert_eq!(
        watch.read(true, false, 110),
        None,
        "and back: the same game"
    );
    assert_eq!(watch.read(false, false, 112), None);
    assert_eq!(watch.read(false, false, 112 + ENDS_AFTER - 1), None);
    assert_eq!(watch.read(false, false, 112 + ENDS_AFTER), Some(false));
    assert_eq!(watch.since(), None);
    assert!(!watch.playing());
}

#[test]
fn a_game_sends_it_out_of_sight_and_it_comes_back_after() {
    let mut fed = Fed::new();
    fed.shows(app("com.apple.Safari", "Safari", None), 4);
    assert!(fed.host.stances.is_empty());
    fed.shows(game("com.example.hades", "Hades"), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    fed.shows(game("com.example.hades", "Hades"), 600);
    assert_eq!(fed.host.stances.len(), 1, "said once for a long game");
    fed.shows(app("com.apple.Safari", "Safari", None), 4);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone), "not yet");
    fed.shows(app("com.apple.Safari", "Safari", None), 4);
    assert_eq!(fed.host.stance_now(), None, "a few seconds after");
}

#[test]
fn wibble_and_the_system_in_front_leave_the_game_where_it_is() {
    let mut fed = Fed::new();
    fed.shows(game("com.example.hades", "Hades"), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    // Its Settings opened from the menu bar, Spotlight, the lock screen.
    for passing in [
        crate::paths::BUNDLE_ID,
        "com.apple.Spotlight",
        "com.apple.loginwindow",
    ] {
        fed.shows(app(passing, "", None), 30);
    }
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    assert!(
        fed.page().contains("Hades says it is a game."),
        "{}",
        fed.page()
    );
}

#[test]
fn by_default_nothing_of_it_stays_on_screen_during_a_game() {
    assert_eq!(GamesPrefs::default().meanwhile, Meanwhile::Vanish);
    let (read, _) = Fed::new().host.prefs.read::<GamesPrefs>("games");
    assert_eq!(read.meanwhile, Meanwhile::Vanish, "nothing saved yet");
    let old: GamesPrefs = serde_json::from_str(r#"{"on": true}"#).unwrap();
    assert_eq!(old.meanwhile, Meanwhile::Vanish);
    assert_eq!(Meanwhile::Vanish.stance(), Stance::Gone);
    assert_eq!(Meanwhile::Edge.stance(), Stance::Out);
    assert_eq!(Meanwhile::Stay.stance(), Stance::Quiet);
}

#[test]
fn each_choice_holds_its_stance_and_a_game_under_way_follows_at_once() {
    let mut fed = Fed::new();
    fed.shows(game("com.example.hades", "Hades"), 2);
    press(&mut fed.games, &mut fed.host, MEANWHILE, Value::Pick(2));
    assert_eq!(fed.host.stance_now(), Some(Stance::Quiet));
    let (saved, _) = fed.host.prefs.read::<GamesPrefs>("games");
    assert_eq!(saved.meanwhile, Meanwhile::Stay);
    press(&mut fed.games, &mut fed.host, MEANWHILE, Value::Pick(1));
    assert_eq!(fed.host.stance_now(), Some(Stance::Out), "at the edge");
    // A choice that is none changes nothing.
    press(&mut fed.games, &mut fed.host, MEANWHILE, Value::Pick(7));
    assert_eq!(fed.host.stance_now(), Some(Stance::Out));
    fed.shows(app("com.apple.Safari", "Safari", None), 8);
    fed.shows(game("com.example.hades", "Hades"), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Out));
}

#[test]
fn switched_off_it_reads_nothing_and_lets_go() {
    let mut fed = Fed::new();
    fed.shows(game("com.example.hades", "Hades"), 2);
    press(&mut fed.games, &mut fed.host, ON, Value::Set(false));
    assert_eq!(fed.host.stance_now(), None);
    let reads = Rc::new(Cell::new(0));
    let counted = Rc::clone(&reads);
    let mut games = Games::with(
        Box::new(move || {
            counted.set(counted.get() + 1);
            None
        }),
        Box::new(two_pm),
        Duration::ZERO,
    );
    let mut host = TestHost::new("games");
    host.prefs
        .write("games", &serde_json::json!({ "on": false }))
        .unwrap();
    games.start(&mut host);
    games.poll(&mut host, Instant::now());
    assert_eq!(reads.get(), 0, "never asked");
    assert_eq!(
        outline(&games.settings(&host.tr)),
        "== Reactions: Games (main: on)\n\
         Switch on=false on: Step aside during games | An app that says it is a game, a Steam game, or one counted below. Never full screen alone.\n"
    );
}

#[test]
fn the_page_tells_the_game_under_way_and_why_it_counts() {
    let mut fed = Fed::new();
    let hades = app("com.example.hades", "Hades", Some(Why::Steam));
    fed.shows(hades, 2);
    assert_eq!(
        fed.page(),
        "== Reactions: Games (main: on)\n\
         Switch on=true on: Step aside during games | An app that says it is a game, a Steam game, or one counted below. Never full screen alone.\n\
         Pick chosen=0 meanwhile: While you play [Out of sight, nothing left on screen, Waiting \
         at the edge, In sight, quiet] (row)\n\
         Switch on=true films: Also during a full-screen film | A video playing in full screen, in a player or a browser.\n\
         Say: A game since 14:00: Hades.\n\
         Say: Hades comes from Steam: it counts as a game.\n\
         Press ignore: Not a game: ignore Hades\n"
    );
}

#[test]
fn an_app_that_is_no_game_for_the_user_is_ignored_at_once_and_counted_again_by_hand() {
    let mut fed = Fed::new();
    let launcher = game("com.example.launcher", "Launcher");
    fed.shows(launcher.clone(), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    fed.page();
    press(&mut fed.games, &mut fed.host, IGNORE, Value::Press);
    assert_eq!(fed.host.stance_now(), None, "back at once");
    let (saved, _) = fed.host.prefs.read::<GamesPrefs>("games");
    assert_eq!(saved.ignored, ["com.example.launcher"]);
    fed.shows(launcher.clone(), 30);
    assert_eq!(fed.host.stance_now(), None);
    let page = fed.page();
    assert!(
        page.contains("Press mark: Count Launcher as a game"),
        "{page}"
    );
    assert!(page.contains("Say: Not games: Launcher."), "{page}");
    press(&mut fed.games, &mut fed.host, MARK, Value::Press);
    let (saved, _) = fed.host.prefs.read::<GamesPrefs>("games");
    assert!(
        saved.ignored.is_empty() && saved.marked.is_empty(),
        "{saved:?}"
    );
    fed.shows(launcher, 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
}

#[test]
fn an_app_the_user_counts_is_a_game_until_they_say_otherwise() {
    let mut fed = Fed::new();
    let emulator = app("org.example.emulator", "Emulator", None);
    fed.shows(emulator.clone(), 4);
    assert!(fed.host.stances.is_empty());
    assert!(fed.page().contains("Press mark: Count Emulator as a game"));
    press(&mut fed.games, &mut fed.host, MARK, Value::Press);
    let (saved, _) = fed.host.prefs.read::<GamesPrefs>("games");
    assert_eq!(saved.marked, ["org.example.emulator"]);
    fed.shows(emulator.clone(), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    let page = fed.page();
    assert!(
        page.contains("Say: You count Emulator as a game."),
        "{page}"
    );
    assert!(page.contains("Say: Counted as games: Emulator."), "{page}");
    press(&mut fed.games, &mut fed.host, IGNORE, Value::Press);
    assert_eq!(fed.host.stance_now(), None);
    let (saved, _) = fed.host.prefs.read::<GamesPrefs>("games");
    assert!(
        saved.marked.is_empty() && saved.ignored.is_empty(),
        "{saved:?}"
    );
}

#[test]
fn forgetting_the_choices_clears_both_lists() {
    let mut fed = Fed::new();
    fed.shows(app("org.example.emulator", "Emulator", None), 4);
    fed.page();
    press(&mut fed.games, &mut fed.host, MARK, Value::Press);
    fed.shows(game("com.example.launcher", "Launcher"), 2);
    fed.page();
    press(&mut fed.games, &mut fed.host, IGNORE, Value::Press);
    let page = fed.page();
    assert!(
        page.contains("Press forget: Forget these choices"),
        "{page}"
    );
    press(&mut fed.games, &mut fed.host, FORGET, Value::Press);
    assert_eq!(
        fed.host.prefs.read::<GamesPrefs>("games").0,
        GamesPrefs::default()
    );
    assert!(!fed.page().contains("forget"));
}

#[test]
fn a_press_acts_on_the_app_the_user_saw() {
    let mut fed = Fed::new();
    fed.shows(game("com.example.hades", "Hades"), 2);
    fed.page();
    // Another app came in front after the page was drawn.
    fed.shows(app("com.apple.Safari", "Safari", None), 2);
    press(&mut fed.games, &mut fed.host, IGNORE, Value::Press);
    let (saved, _) = fed.host.prefs.read::<GamesPrefs>("games");
    assert_eq!(saved.ignored, ["com.example.hades"]);
}

#[test]
fn the_page_reads_in_french() {
    let mut fed = Fed::with(TestHost::new("games").french());
    fed.shows(game("com.example.hades", "Hades"), 2);
    let page = fed.page();
    assert!(page.contains("S’écarter pendant les jeux"), "{page}");
    assert!(page.contains("Hades se dit jeu."), "{page}");
    assert!(page.contains("Pas un jeu\u{a0}: ignorer Hades"), "{page}");
    assert!(!page.contains("games."), "a key without its text: {page}");
}

#[test]
fn unreadable_settings_fall_back_to_the_defaults_and_say_so() {
    let mut host = TestHost::new("games");
    host.prefs.write("games", &"on").unwrap();
    let fed = Fed::with(host);
    assert_eq!(fed.games.prefs, GamesPrefs::default());
    let problem = fed.host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("The games settings could not be read"),
        "{problem}"
    );
}

#[test]
fn the_texts_are_whole_in_both_languages() {
    assert_eq!(
        i18n::check(&[("games", &super::strings::STRINGS)]),
        Vec::<String>::new()
    );
    assert_eq!(Games::new().id(), "games");
}

#[test]
fn the_queue_of_fronts_is_read_every_two_seconds() {
    let queue = Rc::new(RefCell::new(VecDeque::from([
        game("a", "A"),
        game("b", "B"),
    ])));
    let next = Rc::clone(&queue);
    let mut games = Games::with(
        Box::new(move || next.borrow_mut().pop_front()),
        Box::new(two_pm),
        super::EVERY,
    );
    let mut host = TestHost::new("games");
    games.start(&mut host);
    let start = Instant::now();
    games.poll(&mut host, start);
    assert_eq!(queue.borrow().len(), 2, "the first read waits");
    games.poll(&mut host, start + Duration::from_secs(2));
    games.poll(&mut host, start + Duration::from_secs(3));
    assert_eq!(queue.borrow().len(), 1);
}

#[test]
fn an_app_in_a_guarded_folder_is_never_read() {
    let home = "/Users/me";
    assert!(front::guarded(
        "/Users/me/Documents/proj/build/Demo.app",
        home
    ));
    assert!(front::guarded("/Users/me/Downloads/Game.app", home));
    assert!(front::guarded("/Users/me/Desktop/Tool.app", home));
    assert!(front::guarded(
        "/Users/me/Library/Mobile Documents/com~apple~CloudDocs/A.app",
        home
    ));
    assert!(front::guarded(
        "/Users/me/Library/CloudStorage/Drive/B.app",
        home
    ));
    assert!(front::guarded(
        "/Volumes/Games/steamapps/common/C/C.app",
        home
    ));
    assert!(!front::guarded("/Applications/Chess.app", home));
    assert!(!front::guarded("/Users/me/Applications/Game.app", home));
    assert!(!front::guarded("/Users/me/projects/Demo.app", home));
    assert!(!front::guarded("/Users/meow/Documents/D.app", home));
    assert!(!front::guarded("/Users/me/Documents/D.app", ""));
}

/// Safari, a browser: no player of its own.
fn safari() -> Front {
    app("com.apple.Safari", "Safari", None)
}

fn quicktime() -> Front {
    app("com.apple.QuickTimePlayerX", "QuickTime Player", None)
}

/// In full screen, `held`: whether something keeps the display awake for
/// it (`None`: unreadable).
fn full(held: Option<bool>) -> Sight {
    Sight { full: true, held }
}

#[test]
fn the_video_players_are_known_with_their_variants() {
    for id in [
        "com.apple.QuickTimePlayerX",
        "com.apple.TV",
        "com.colliderli.iina",
        "org.videolan.vlc",
        "io.mpv",
        "com.firecore.infuse",
        "com.Eltima.ElmediaPlayer.MAS",
        "tv.plex.desktop",
    ] {
        assert!(film::player(id), "{id}");
    }
    for id in [
        "com.apple.Safari",
        "com.google.Chrome",
        "io.mpvx",
        "com.apple.TVRemote",
        "tv.plex.plexamp",
        "",
        "été",
    ] {
        assert!(!film::player(id), "{id}");
    }
}

#[test]
fn full_screen_alone_is_never_a_film() {
    let mut films = Films::default();
    assert!(!films.film("com.apple.Safari", full(Some(false))));
    assert!(!films.film("com.apple.Safari", full(None)));
    assert!(!films.film("com.figma.Desktop", full(Some(false))));
    assert!(
        !films.film(
            "com.apple.Safari",
            Sight {
                full: false,
                held: Some(true)
            }
        ),
        "a video in a window is no film to step aside for"
    );
    assert!(!films.film("com.apple.QuickTimePlayerX", Sight::default()));
}

#[test]
fn a_browser_plays_a_film_while_it_keeps_the_display_awake() {
    let mut films = Films::default();
    assert!(films.film("com.google.Chrome", full(Some(true))));
    assert!(
        !films.film("com.google.Chrome", full(Some(false))),
        "paused"
    );
}

#[test]
fn a_player_in_full_screen_plays_a_film_until_seen_to_pause() {
    let mut films = Films::default();
    assert!(films.film("org.videolan.vlc", full(None)), "unreadable");
    assert!(
        films.film("org.videolan.vlc", full(Some(false))),
        "a player that never keeps the display awake"
    );
    assert!(films.film("com.apple.QuickTimePlayerX", full(Some(true))));
    assert!(
        !films.film("com.apple.QuickTimePlayerX", full(Some(false))),
        "seen keeping it awake: letting go is a pause"
    );
    assert!(films.film("com.apple.QuickTimePlayerX", full(None)));
}

fn held(pid: i32, behalf: Option<i32>, kind: &str) -> Held {
    Held {
        pid,
        behalf,
        kind: kind.to_string(),
        on: true,
    }
}

#[test]
fn the_display_is_kept_awake_for_the_app_by_itself_its_helpers_or_on_its_behalf() {
    const CHROME: i32 = 500;
    const WIBBLE: i32 = 42;
    let place = Some("/Applications/Google Chrome.app");
    let paths = |pid: i32| {
        match pid {
        501 => Some(
            "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Helpers/Google Chrome Helper (GPU).app/Contents/MacOS/Google Chrome Helper (GPU)"
                .to_string(),
        ),
        502 => Some("/Applications/Google Chrome Canary.app/Contents/MacOS/x".to_string()),
        600 => Some("/usr/bin/caffeinate".to_string()),
        700 => Some(
            "/System/Library/Frameworks/WebKit.framework/XPCServices/com.apple.WebKit.GPU.xpc/Contents/MacOS/com.apple.WebKit.GPU"
                .to_string(),
        ),
        _ => None,
    }
    };
    let keeps = |list: &[Held]| film::keeps_display_for(list, CHROME, place, WIBBLE, paths);
    let display = "PreventUserIdleDisplaySleep";
    assert!(keeps(&[held(CHROME, None, display)]));
    assert!(keeps(&[held(CHROME, None, "NoDisplaySleepAssertion")]));
    assert!(keeps(&[held(501, None, display)]), "its GPU helper");
    assert!(keeps(&[held(700, Some(CHROME), display)]), "on its behalf");
    assert!(!keeps(&[held(502, None, display)]), "another app beside");
    assert!(!keeps(&[held(600, None, display)]), "caffeinate");
    assert!(!keeps(&[held(CHROME, None, "PreventUserIdleSystemSleep")]));
    assert!(!keeps(&[held(CHROME, None, "PreventSystemSleep")]));
    let mut off = held(CHROME, None, display);
    off.on = false;
    assert!(!keeps(&[off]));
    assert!(!keeps(&[]));
}

#[test]
fn wibble_keeping_the_mac_awake_is_never_a_film() {
    const WIBBLE: i32 = 42;
    let display = "PreventUserIdleDisplaySleep";
    let own = [held(WIBBLE, None, display)];
    assert!(!film::keeps_display_for(&own, WIBBLE, None, WIBBLE, |_| {
        None
    }));
    assert!(!film::keeps_display_for(
        &[held(WIBBLE, Some(500), display)],
        500,
        None,
        WIBBLE,
        |_| None
    ));
    // Its keep awake and a film at once: the film counts.
    let both = [held(WIBBLE, None, display), held(500, None, display)];
    assert!(film::keeps_display_for(&both, 500, None, WIBBLE, |_| None));
}

#[test]
fn a_full_screen_window_covers_its_display_whole_or_under_the_notch() {
    let display = Area {
        x: 0.0,
        y: 0.0,
        width: 1512.0,
        height: 982.0,
    };
    let side = Area {
        x: 1512.0,
        y: -200.0,
        width: 2560.0,
        height: 1440.0,
    };
    assert!(film::covers(display, display, 0.0));
    assert!(film::covers(side, side, 0.0));
    let under_notch = Area {
        y: 32.0,
        height: 950.0,
        ..display
    };
    assert!(film::covers(under_notch, display, 32.0));
    assert!(!film::covers(under_notch, display, 0.0), "no notch");
    let small = Area {
        x: 100.0,
        y: 100.0,
        width: 800.0,
        height: 600.0,
    };
    assert!(!film::covers(small, display, 32.0));
    assert!(!film::covers(display, side, 0.0), "another display");
    let wide = Area {
        width: 1500.0,
        ..display
    };
    assert!(!film::covers(wide, display, 0.0));
}

#[test]
fn a_film_starts_after_two_seconds_and_a_short_pause_does_not_end_it() {
    let mut watch = Watch::default();
    assert_eq!(watch.read(false, true, 100), None);
    assert_eq!(watch.read(false, true, 102), Some(true));
    assert!(watch.watching() && !watch.playing());
    assert_eq!(watch.film_since(), Some(100));
    assert_eq!(watch.read(false, false, 104), None, "a pause");
    assert_eq!(watch.read(false, false, 104 + FILM_ENDS_AFTER - 2), None);
    assert_eq!(
        watch.read(false, true, 104 + FILM_ENDS_AFTER),
        None,
        "and on"
    );
    assert_eq!(watch.read(false, false, 120), None);
    assert_eq!(watch.read(false, false, 120 + FILM_ENDS_AFTER), Some(false));
    assert!(!watch.aside());
    assert_eq!(watch.film_since(), None);
}

#[test]
fn a_game_and_a_film_hold_it_aside_until_both_are_over() {
    let mut watch = Watch::default();
    watch.read(true, false, 100);
    assert_eq!(watch.read(true, false, 102), Some(true));
    assert_eq!(watch.read(false, true, 104), None);
    assert_eq!(watch.read(false, true, 106), None, "the film took over");
    assert_eq!(watch.read(false, true, 104 + ENDS_AFTER), None);
    assert!(watch.watching() && !watch.playing());
    assert_eq!(watch.stop_game(), None, "the film holds it");
    assert_eq!(watch.stop_film(), Some(false));
}

#[test]
fn a_full_screen_film_sends_it_out_of_sight_until_paused_for_a_while() {
    let mut fed = Fed::new();
    fed.sees(safari(), Sight::default(), 4);
    assert!(fed.host.stances.is_empty());
    fed.sees(safari(), full(Some(true)), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    assert!(
        fed.page()
            .contains("Say: A film in full screen since 14:00: Safari."),
        "{}",
        fed.page()
    );
    // Paused a few seconds: it stays away.
    fed.sees(safari(), full(Some(false)), 6);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    fed.sees(safari(), full(Some(true)), 60);
    assert_eq!(fed.host.stances.len(), 1, "said once");
    // Paused for good: back after a while.
    fed.sees(safari(), full(Some(false)), FILM_ENDS_AFTER - 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    fed.sees(safari(), full(Some(false)), 4);
    assert_eq!(fed.host.stance_now(), None);
    assert!(!fed.page().contains("A film"));
}

#[test]
fn a_full_screen_app_that_plays_nothing_leaves_it_in_sight() {
    let mut fed = Fed::new();
    let figma = app("com.figma.Desktop", "Figma", None);
    fed.sees(figma, full(Some(false)), 60);
    fed.sees(safari(), full(Some(false)), 60);
    fed.sees(safari(), full(None), 60);
    assert!(fed.host.stances.is_empty());
}

#[test]
fn a_player_in_full_screen_sends_it_away_with_the_stance_chosen() {
    let mut fed = Fed::new();
    press(&mut fed.games, &mut fed.host, MEANWHILE, Value::Pick(1));
    fed.sees(quicktime(), full(None), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Out));
    fed.sees(quicktime(), Sight::default(), FILM_ENDS_AFTER + 2);
    assert_eq!(fed.host.stance_now(), None, "out of full screen");
}

#[test]
fn wibble_in_front_during_a_film_leaves_it_on() {
    let mut fed = Fed::new();
    fed.sees(safari(), full(Some(true)), 2);
    let looks = fed.looks.get();
    fed.sees(
        app(crate::paths::BUNDLE_ID, "Wibble", None),
        Sight::default(),
        30,
    );
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    assert_eq!(fed.looks.get(), looks, "the screen is not read for it");
}

#[test]
fn a_game_needs_no_look_at_the_screen() {
    let mut fed = Fed::new();
    fed.sees(game("com.example.hades", "Hades"), full(Some(true)), 10);
    assert_eq!(fed.looks.get(), 0);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
}

#[test]
fn films_switched_off_are_never_looked_for_and_the_one_under_way_ends() {
    let mut fed = Fed::new();
    fed.sees(safari(), full(Some(true)), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    press(&mut fed.games, &mut fed.host, FILMS, Value::Set(false));
    assert_eq!(fed.host.stance_now(), None, "back at once");
    let (saved, _) = fed.host.prefs.read::<GamesPrefs>("games");
    assert!(!saved.films);
    let looks = fed.looks.get();
    fed.sees(safari(), full(Some(true)), 60);
    assert_eq!(fed.looks.get(), looks);
    assert_eq!(fed.host.stance_now(), None);
    assert!(
        fed.page().contains("Switch on=false films"),
        "{}",
        fed.page()
    );
    press(&mut fed.games, &mut fed.host, FILMS, Value::Set(true));
    fed.sees(safari(), full(Some(true)), 2);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
}

#[test]
fn ignoring_a_game_leaves_a_film_and_turning_off_ends_both() {
    let mut fed = Fed::new();
    fed.sees(safari(), full(Some(true)), 2);
    fed.page();
    press(&mut fed.games, &mut fed.host, IGNORE, Value::Press);
    assert_eq!(fed.host.stance_now(), Some(Stance::Gone));
    press(&mut fed.games, &mut fed.host, ON, Value::Set(false));
    assert_eq!(fed.host.stance_now(), None);
}

#[test]
fn films_count_by_default_and_for_settings_saved_before_them() {
    assert!(GamesPrefs::default().films);
    let old: GamesPrefs = serde_json::from_str(r#"{"on": true, "meanwhile": "edge"}"#).unwrap();
    assert!(old.films);
}

#[test]
fn the_film_line_reads_in_french() {
    let mut fed = Fed::with(TestHost::new("games").french());
    fed.sees(safari(), full(Some(true)), 2);
    let page = fed.page();
    assert!(
        page.contains("Aussi pendant un film en plein écran"),
        "{page}"
    );
    assert!(
        page.contains("Un film en plein écran depuis 14:00\u{a0}: Safari."),
        "{page}"
    );
}

#[test]
fn under_the_notch_a_window_is_full_screen_only_while_the_desktop_is_gone() {
    // A 14-inch MacBook Pro, as measured: the camera housing takes the top
    // 32 points, the menu bar 33 and its windows stay on screen in full
    // screen. A full-screen window starts at 33, a zoomed one at 34; in a
    // full-screen space no desktop shows.
    let laptop = Display {
        area: Area {
            x: 0.0,
            y: 0.0,
            width: 1512.0,
            height: 982.0,
        },
        notch: 32.0,
    };
    let beside = Display {
        area: Area {
            x: 1512.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        },
        notch: 0.0,
    };
    let displays = [laptop, beside];
    let desktop = laptop.area;
    let desktop_beside = beside.area;
    let film = Area {
        y: 33.0,
        height: 949.0,
        ..laptop.area
    };
    let zoomed = Area {
        y: 34.0,
        height: 948.0,
        ..laptop.area
    };
    assert!(
        film::full_screen(film, &displays, &[]),
        "no desktop anywhere"
    );
    assert!(
        film::full_screen(film, &displays, &[desktop_beside]),
        "the desktop shows on the other display only"
    );
    assert!(
        !film::full_screen(zoomed, &displays, &[desktop, desktop_beside]),
        "zoomed: the desktop shows behind it"
    );
    assert!(
        !film::full_screen(film, &displays, &[desktop]),
        "the menu bar hides by itself: the window is as tall, the desktop shows"
    );
    assert!(
        film::full_screen(laptop.area, &displays, &[desktop]),
        "over the menu bar too"
    );
    assert!(film::full_screen(beside.area, &displays, &[desktop_beside]));
    let under_bar = Area {
        y: 25.0,
        height: 1055.0,
        ..beside.area
    };
    assert!(
        !film::full_screen(under_bar, &displays, &[]),
        "no notch there: a window under the menu bar's place is not full screen"
    );
}
