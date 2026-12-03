use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::front::{self, Front, Why};
use super::watch::{ENDS_AFTER, Watch};
use super::{FORGET, Games, GamesPrefs, IGNORE, MARK, MEANWHILE, Meanwhile, ON};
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
        let (shown, now) = (Rc::clone(&front), Rc::clone(&clock));
        let mut games = Games::with(
            Box::new(move || shown.borrow().clone()),
            Box::new(move || now.get()),
            Duration::ZERO,
        );
        games.start(&mut host);
        Self {
            games,
            front,
            clock,
            host,
        }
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
    assert_eq!(watch.read(false, 100), None);
    assert_eq!(watch.read(true, 102), None, "a Cmd-Tab through it");
    assert_eq!(watch.read(true, 104), Some(true));
    assert_eq!(watch.read(true, 106), None, "said once");
    assert_eq!(watch.since(), Some(102));
    assert!(watch.playing());
    assert_eq!(watch.read(false, 108), None, "a look at a chat");
    assert_eq!(watch.read(true, 110), None, "and back: the same game");
    assert_eq!(watch.read(false, 112), None);
    assert_eq!(watch.read(false, 112 + ENDS_AFTER - 1), None);
    assert_eq!(watch.read(false, 112 + ENDS_AFTER), Some(false));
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
