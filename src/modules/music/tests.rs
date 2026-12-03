use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};

use super::notices::Listener;
use super::players::{self, Notice, Player};
use super::watch::{Playing, Step, Watch, dance_tempo};
use super::{ASK_TEMPO, Answer, Music, MusicPrefs, ON};
use crate::creature::reaction::DEFAULT_BPM;
use crate::i18n;
use crate::module::{Module, Part, Stance, Value};
use crate::modules::testing::{TestHost, outline, press};

fn values(state: &str, others: [Option<&str>; 4]) -> [Option<String>; 5] {
    let [a, b, c, d] = others.map(|v| v.map(str::to_string));
    [Some(state.to_string()), a, b, c, d]
}

fn dance(bpm: u16) -> Option<Stance> {
    Some(Stance::Dance { bpm })
}

#[test]
fn the_players_notices_are_read() {
    let music = players::notice(
        Player::Music,
        &values("Playing", [Some("123"), None, None, None]),
    );
    assert_eq!(
        music,
        Some(Notice {
            player: Player::Music,
            playing: true,
            track: Some("123".to_string())
        })
    );
    let spotify = players::notice(
        Player::Spotify,
        &values("Paused", [None, Some("spotify:track:x"), None, None]),
    )
    .unwrap();
    assert!(!spotify.playing);
    assert_eq!(spotify.track.as_deref(), Some("spotify:track:x"));
    let named = players::notice(
        Player::Music,
        &values("Stopped", [None, None, Some("Song"), Some("Band")]),
    )
    .unwrap();
    assert_eq!(named.track.as_deref(), Some("Song / Band"));
    assert_eq!(players::notice(Player::Music, &Default::default()), None);
    assert_eq!(
        players::notice(Player::Music, &values("Rewinding", [None; 4])),
        None
    );
}

#[test]
fn tempo_answers_are_read() {
    assert_eq!(players::parse_tempo("128"), Some(128));
    assert_eq!(players::parse_tempo("97.6\n"), Some(98));
    assert_eq!(players::parse_tempo("0"), None);
    assert_eq!(players::parse_tempo(""), None);
    assert_eq!(players::parse_tempo("execution error"), None);
}

#[test]
fn a_refusal_is_told_apart_from_other_failures() {
    assert!(players::is_refusal(
        "osascript failed: execution error: Not authorized to send Apple events to Music. (-1743)"
    ));
    assert!(!players::is_refusal("osascript took more than 5s"));
}

#[test]
fn tempos_fold_into_a_danceable_range() {
    assert_eq!(dance_tempo(None), DEFAULT_BPM);
    assert_eq!(dance_tempo(Some(0)), DEFAULT_BPM);
    assert_eq!(dance_tempo(Some(124)), 124);
    assert_eq!(dance_tempo(Some(60)), 120);
    assert_eq!(dance_tempo(Some(31)), 124);
    assert_eq!(dance_tempo(Some(200)), 100);
    assert_eq!(dance_tempo(Some(999)), 124);
}

#[test]
fn a_song_starts_the_dance_at_its_tempo_and_another_tempo_changes_it() {
    let mut watch = Watch::default();
    assert_eq!(watch.read(Playing::Stopped, 0), None);
    assert_eq!(
        watch.read(Playing::Plays(Some(128)), 10),
        Some(Step::Dance(128))
    );
    assert_eq!(watch.read(Playing::Plays(Some(128)), 16), None);
    assert_eq!(
        watch.read(Playing::Plays(None), 22),
        Some(Step::Dance(DEFAULT_BPM))
    );
}

#[test]
fn a_lasting_pause_ends_the_dance() {
    let mut watch = Watch::default();
    watch.read(Playing::Plays(Some(100)), 0);
    assert_eq!(watch.read(Playing::Stopped, 6), None);
    assert_eq!(
        watch.read(Playing::Plays(Some(100)), 10),
        None,
        "skipped a track"
    );
    assert_eq!(watch.read(Playing::Stopped, 20), None);
    assert_eq!(watch.read(Playing::Stopped, 28), Some(Step::End));
    assert_eq!(watch.read(Playing::Stopped, 40), None);
}

#[test]
fn a_long_dance_is_said_only_when_its_tempo_changes() {
    let mut watch = Watch::default();
    watch.read(Playing::Plays(Some(100)), 0);
    for at in [60, 120, 600] {
        assert_eq!(watch.read(Playing::Plays(Some(100)), at), None, "at {at}");
    }
}

#[test]
fn stopping_during_a_dance_ends_it() {
    let mut watch = Watch::default();
    assert_eq!(watch.stop(), None);
    watch.read(Playing::Plays(None), 0);
    assert_eq!(watch.stop(), Some(Step::End));
    assert_eq!(watch.stop(), None);
}

/// A music module fed by the test: the notices it hears, the tempo
/// answers it gets (one per question), and how many questions it asked.
struct Rig {
    music: Music,
    notices: mpsc::Sender<Notice>,
    answers: Rc<Cell<Option<Answer>>>,
    asked: Rc<Cell<usize>>,
    /// The questions not answered yet, still awaited.
    _waiting: Rc<RefCell<Vec<mpsc::Sender<Answer>>>>,
    host: TestHost,
}

fn rig(prefs: MusicPrefs) -> Rig {
    let (listener, notices) = Listener::fed();
    let listener = Cell::new(Some(listener));
    let answers: Rc<Cell<Option<Answer>>> = Rc::default();
    let asked: Rc<Cell<usize>> = Rc::default();
    let waiting: Rc<RefCell<Vec<mpsc::Sender<Answer>>>> = Rc::default();
    let (to_answer, counter, unanswered) =
        (Rc::clone(&answers), Rc::clone(&asked), Rc::clone(&waiting));
    let ask = move || -> Receiver<Answer> {
        counter.set(counter.get() + 1);
        let (reply, replies) = mpsc::channel();
        match to_answer.take() {
            Some(answer) => reply.send(answer).unwrap(),
            None => unanswered.borrow_mut().push(reply),
        }
        replies
    };
    let mut music = Music::with(Box::new(move || listener.take()), Box::new(ask));
    let mut host = TestHost::new("music");
    host.prefs.write("music", &prefs).unwrap();
    music.start(&mut host);
    Rig {
        music,
        notices,
        answers,
        asked,
        _waiting: waiting,
        host,
    }
}

fn asking() -> MusicPrefs {
    MusicPrefs {
        ask_tempo: true,
        ..MusicPrefs::default()
    }
}

impl Rig {
    fn hear(&self, player: Player, playing: bool, track: &str) {
        self.notices
            .send(Notice {
                player,
                playing,
                track: Some(track.to_string()),
            })
            .unwrap();
    }

    fn tick(&mut self, now: u64) {
        self.music.tick(now, &mut self.host);
    }

    fn page(&self) -> String {
        outline(&self.music.settings(&self.host.tr))
    }
}

#[test]
fn spotify_playing_starts_the_dance_and_its_pause_ends_it() {
    let mut rig = rig(MusicPrefs::default());
    rig.tick(0);
    assert!(rig.host.stances.is_empty());
    rig.hear(Player::Spotify, true, "a");
    rig.tick(1);
    assert_eq!(rig.host.stances, [dance(DEFAULT_BPM)]);
    rig.hear(Player::Spotify, false, "a");
    rig.tick(2);
    rig.tick(5);
    assert_eq!(rig.host.stances.len(), 1, "a pause is not over yet");
    rig.tick(10);
    assert_eq!(rig.host.stances, [dance(DEFAULT_BPM), None]);
    assert_eq!(rig.asked.get(), 0, "Wibble never asks a player by default");
}

#[test]
fn a_player_that_quits_ends_the_dance() {
    let mut rig = rig(MusicPrefs::default());
    rig.hear(Player::Music, true, "a");
    rig.tick(0);
    rig.notices
        .send(Notice {
            player: Player::Music,
            playing: false,
            track: None,
        })
        .unwrap();
    rig.tick(1);
    rig.tick(9);
    assert_eq!(rig.host.stances, [dance(DEFAULT_BPM), None]);
}

#[test]
fn allowed_to_ask_it_asks_music_once_a_song() {
    let mut rig = rig(asking());
    rig.answers.set(Some(Ok(Some(128))));
    rig.hear(Player::Music, true, "song 1");
    rig.tick(0);
    assert_eq!(rig.host.stances, [dance(128)]);
    rig.hear(Player::Music, false, "song 1");
    rig.hear(Player::Music, true, "song 1");
    rig.tick(3);
    assert_eq!(rig.asked.get(), 1, "same song, not asked again");
    rig.answers.set(Some(Ok(None)));
    rig.hear(Player::Music, true, "song 2");
    rig.tick(4);
    assert_eq!(rig.asked.get(), 2);
    assert_eq!(rig.host.stances, [dance(128), dance(DEFAULT_BPM)]);
}

#[test]
fn the_dance_waits_for_the_tempo() {
    let mut rig = rig(asking());
    rig.hear(Player::Music, true, "song");
    rig.tick(0);
    assert!(rig.host.stances.is_empty(), "no answer yet");
    assert_eq!(rig.asked.get(), 1);
}

#[test]
fn a_refusal_stops_the_questions_and_is_the_modules_problem() {
    let mut rig = rig(asking());
    rig.answers.set(Some(Err(
        "osascript failed: Not authorized to send Apple events to Music. (-1743)".to_string(),
    )));
    rig.hear(Player::Music, true, "song 1");
    rig.tick(0);
    assert_eq!(rig.host.stances, [dance(DEFAULT_BPM)]);
    assert_eq!(rig.host.changed, [Part::Settings]);
    let problem = rig.host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("Music did not let Wibble ask"),
        "{problem}"
    );
    rig.hear(Player::Music, true, "song 2");
    rig.tick(1);
    assert_eq!(rig.asked.get(), 1, "not asked again");
    // Turned off and on, it may ask again, and the problem is gone.
    press(&mut rig.music, &mut rig.host, ASK_TEMPO, Value::Set(false));
    press(&mut rig.music, &mut rig.host, ASK_TEMPO, Value::Set(true));
    assert_eq!(rig.host.problems.last(), Some(&None));
    assert_eq!(rig.asked.get(), 2, "asked at once for the song playing");
}

#[test]
fn the_switches_drive_the_dance_and_the_questions() {
    let mut rig = rig(MusicPrefs::default());
    assert_eq!(
        rig.page(),
        "== Reactions: Music (main: on)\n\
         Switch on=true on: Dance to the music | When Music or Spotify plays, from the notices \
         they post: no permission.\n\
         == Services: Music (main: on)\n\
         Tile Music Apps On: Asking Music\n\
         Switch on=true on: Listen to what Music plays | When Music or Spotify plays, from the \
         notices they post: no permission.\n\
         Switch on=false ask_tempo: Ask Music the tempo | Off: the dance keeps 120 beats per \
         minute, and Wibble never asks Music anything.\n\
         Link Page(Reactions): Dance to the music | In Wibble › Reactions and calm.\n\
         == Permissions: Automation (Music)\n\
         Link Service(\"music\") (Off): Automation (Music) | For Music · not asked\n"
    );
    rig.hear(Player::Music, true, "song");
    rig.tick(0);
    press(&mut rig.music, &mut rig.host, ASK_TEMPO, Value::Set(true));
    assert_eq!(rig.asked.get(), 1, "asked at once for the song playing");
    let (saved, _) = rig.host.prefs.read::<MusicPrefs>("music");
    assert!(saved.ask_tempo);
    assert!(rig.page().contains("macOS asks you once whether it may."));
    press(&mut rig.music, &mut rig.host, ON, Value::Set(false));
    assert_eq!(rig.host.stances, [dance(DEFAULT_BPM), None]);
    let (saved, _) = rig.host.prefs.read::<MusicPrefs>("music");
    assert!(!saved.on);
    assert!(
        !rig.page().contains("ask_tempo"),
        "the tempo switch is gone"
    );
    // Off, it stopped listening: what a player posts reaches nobody.
    assert!(
        rig.notices
            .send(Notice {
                player: Player::Spotify,
                playing: true,
                track: None
            })
            .is_err()
    );
    rig.tick(20);
    assert_eq!(rig.host.stances.len(), 2);
}

#[test]
fn the_page_reads_in_french() {
    let mut rig = rig(MusicPrefs::default());
    rig.host = TestHost::new("music").french();
    let text = rig.page();
    assert!(
        text.contains("Switch on=true on: Danser sur la musique | Quand Musique ou Spotify joue"),
        "{text}"
    );
    assert!(
        text.contains("ask_tempo: Demander le tempo à Musique | Désactivé\u{a0}: la danse garde 120 battements"),
        "{text}"
    );
    assert!(!text.contains("music."), "a key without its text: {text}");
}

#[test]
fn unreadable_settings_fall_back_and_say_so() {
    let mut host = TestHost::new("music");
    host.prefs.write("music", &[1, 2]).unwrap();
    let mut music = Music::with(Box::new(|| None), Box::new(|| mpsc::channel().1));
    music.start(&mut host);
    assert!(music.prefs.on && !music.prefs.ask_tempo);
    let problem = host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("The music settings could not be read"),
        "{problem}"
    );
}

#[test]
fn the_texts_are_whole_in_both_languages() {
    assert_eq!(
        i18n::check(&[("music", &super::strings::STRINGS)]),
        Vec::<String>::new()
    );
    let music = Music::new();
    assert_eq!(music.id(), "music");
    assert_eq!(music.name(&TestHost::new("music").french().tr), "Musique");
}

#[test]
#[ignore = "asks Music on this Mac; run by hand"]
fn print_the_tempo_now() {
    eprintln!("{:?}", players::ask_tempo());
}
