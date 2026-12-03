//! A kind's own play with its toys (docs/creature.md, "Own play"): for each
//! toy, the beats it plays through (a notice, the approach, a few acts it
//! picks among by weight and repeats, a finish, a give up), each beat its
//! own clip, and cues on the clip's clock that say what the toy does: held
//! at a socket from one cue (spinning there, or not) and let go at another
//! with a velocity, after which it flies on the toy's own physics and
//! lands; a dish's bite taken into the hold and eaten.
//!
//! Declared in `<id>.play.json` beside the kind's GLB, written by its
//! Blender build ([`Plays::parse`] says the format); a kind without one, or
//! a toy it does not list, plays as the jelly does (`behavior::toys`).
//! The behaviour runs the beats and owns where the toy is; the motion
//! engine plays each beat's clip and draws the toy at its socket while it
//! is held (`scene::SceneBeat`).
//!
//! Creature space is the motion engine's: meters from the origin between
//! its feet, glTF axes as it faces right (x the way it faces, y up, z
//! toward the viewer); facing left, x is mirrored.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::scene::ToyLook;

/// The clips' frame rate (docs/creature.md, "Clips").
pub const FPS: f64 = 30.0;

/// A point in creature space, meters.
pub type Point = [f32; 3];

/// Where the toy's centre goes when a cue names no point and its socket is
/// not in the meta: in front of the belly.
const SOMEWHERE: Point = [0.0, 0.4, 0.12];

/// The most a cue may say: a let go's speed on each axis (m/s), a hold's
/// offset from its socket (m), a spin (radians a second).
const MAX_RELEASE: f32 = 10.0;
const MAX_OFFSET: f32 = 1.0;
const MAX_SPIN: f32 = 60.0;

/// A kind's own plays, one per toy that has one.
#[derive(Debug, Default, PartialEq)]
pub struct Plays {
    books: Vec<PlayBook>,
}

/// None: every toy plays as the jelly's.
pub static NONE: Plays = Plays { books: Vec::new() };

/// How one toy is played.
#[derive(Debug, PartialEq)]
pub struct PlayBook {
    pub toy: ToyLook,
    /// Played once as the toy comes out, before it goes to it.
    pub notice: Option<Beat>,
    pub approach: Approach,
    /// Played once at the toy, the first time it gets there, before the
    /// first act (it sits down by its tray): the acts start from where it
    /// leaves it.
    pub settle: Option<Beat>,
    /// What it does with the toy, picked by weight among those whose
    /// [`Needs`] hold.
    pub acts: Vec<Act>,
    /// How many acts before the finish (a dish ends sooner, its bites gone).
    pub rounds: (u8, u8),
    /// After the last act.
    pub finish: Option<Beat>,
    /// When it cannot get to the toy in time.
    pub give_up: Option<Beat>,
}

/// How it goes to the toy before an act.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    /// The toy this far from its middle, meters, as it plays.
    pub stand: f64,
    pub face: Face,
}

/// Which way it faces the toy once there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// Toward it: the toy ahead, on its +x side.
    Toward,
    /// Away from it: the toy behind, on its -x side (the jelly's berry
    /// hand, `socket_hand_R`, is there).
    Away,
}

/// One act among those it picks from.
#[derive(Debug, PartialEq)]
pub struct Act {
    pub beat: Beat,
    pub weight: f64,
    /// Played this many times in a row.
    pub repeat: (u8, u8),
    pub needs: Needs,
}

/// Where the toy must be for an act to be picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    Any,
    /// Free, at its feet.
    Free,
    /// In its hold (from the act before).
    Held,
}

/// One clip played through once, and what the toy does on its clock.
#[derive(Debug, PartialEq)]
pub struct Beat {
    /// The beat's name, for the docs and the traces.
    pub name: String,
    /// A clip of the kind's GLB: one the engine knows (`motion::meta`) or
    /// one of its own (the meta lists it).
    pub clip: String,
    pub seconds: f64,
    /// By time.
    pub cues: Vec<Cue>,
}

/// Something the toy does at a moment of a beat.
#[derive(Debug, PartialEq)]
pub struct Cue {
    /// Seconds into the beat.
    pub at: f64,
    pub action: Action,
    /// The toy's centre at that moment, creature space: written by the
    /// build from the socket's place at that frame, else the socket's rest
    /// place. The behaviour lets go of the toy from here.
    pub point: Point,
}

#[derive(Debug, PartialEq)]
pub enum Action {
    /// From now on the toy (a dish: its next bite) follows these sockets
    /// (their middle, two hands holding it), its centre `offset` from
    /// there in creature space, turning `spin` radians a second about its
    /// up axis (a ball on a fingertip).
    Hold {
        sockets: Vec<String>,
        offset: Point,
        spin: f32,
    },
    /// Let go, at this velocity (creature space x and y, meters a second):
    /// a toss, a header, a kick. A dish's bite let go is eaten.
    Release { velocity: [f32; 2] },
    /// The bite in its hold is eaten (a dish).
    Eat,
}

impl Plays {
    /// The play of `toy`, if the kind has one.
    pub fn of(&self, toy: ToyLook) -> Option<&PlayBook> {
        self.books.iter().find(|book| book.toy == toy)
    }

    pub fn is_empty(&self) -> bool {
        self.books.is_empty()
    }

    /// From a play file and the kind's meta (its clips' lengths and events,
    /// its sockets' rest places). The play file:
    ///
    /// ```json
    /// { "toys": { "beach_ball": {
    ///     "notice": { "clip": "glasses_peek" },
    ///     "approach": { "stand_m": 0.42, "face": "toward" },
    ///     "acts": [ { "name": "spin", "clip": "ball_spin", "weight": 2,
    ///                 "repeat": [1, 2], "needs": "free",
    ///                 "cues": [ { "event": "grab", "hold": "socket_finger_R",
    ///                             "offset_m": [0, 0.077, 0], "spin_rad_s": 12,
    ///                             "at_m": [0.3, 0.9, 0.1] },
    ///                           { "frame": 52, "release_m_s": [0.4, 1.2] } ] } ],
    ///     "rounds": [2, 3],
    ///     "finish": { "clip": "shaka" },
    ///     "give_up": { "clip": "remark_cool" } } } }
    /// ```
    ///
    /// A toy by its look's name (`ToyLook::name`). An optional `settle`
    /// beat plays once at the toy before the first act. A beat is as long as
    /// its `frames`, else its clip's in the meta. A cue is at its `frame`
    /// or at its clip's `event` (the meta's), and does one of `hold` (a
    /// socket or a list of them), `release_m_s` or `eat`. Unknown fields
    /// are ignored; anything else wrong is an error, naming where.
    pub fn parse(play: &str, meta: Option<&str>) -> Result<Plays, String> {
        let file: File = serde_json::from_str(play).map_err(|e| format!("bad play JSON: {e}"))?;
        let meta: MetaFile = match meta {
            Some(text) => serde_json::from_str(text).map_err(|e| format!("bad meta JSON: {e}"))?,
            None => MetaFile::default(),
        };
        let mut books = Vec::new();
        for (name, toy) in file.toys {
            let look = ToyLook::named(&name).ok_or_else(|| format!("play: no toy `{name}`"))?;
            books.push(
                toy.book(look, &meta)
                    .map_err(|e| format!("play `{name}`: {e}"))?,
            );
        }
        Ok(Plays { books })
    }
}

impl PlayBook {
    /// The act to play next, `roll` in 0 .. 1: by weight among those its
    /// toy's place allows (`held`: in its hold).
    pub fn pick(&self, held: bool, roll: f64) -> Option<usize> {
        let fits = |act: &Act| match act.needs {
            Needs::Any => true,
            Needs::Free => !held,
            Needs::Held => held,
        };
        let total: f64 = self.acts.iter().filter(|a| fits(a)).map(|a| a.weight).sum();
        if total <= 0.0 {
            return None;
        }
        let mut left = roll.clamp(0.0, 1.0) * total;
        let mut last = None;
        for (i, act) in self.acts.iter().enumerate().filter(|(_, a)| fits(a)) {
            last = Some(i);
            if left < act.weight {
                return Some(i);
            }
            left -= act.weight;
        }
        last
    }

    /// How many acts this time, `roll` in 0 .. 1.
    pub fn rounds(&self, roll: f64) -> u8 {
        between(self.rounds, roll)
    }
}

impl Act {
    /// How many times in a row this time, `roll` in 0 .. 1.
    pub fn repeats(&self, roll: f64) -> u8 {
        between(self.repeat, roll)
    }
}

/// An integer of `lo ..= hi`, `roll` in 0 .. 1.
fn between((lo, hi): (u8, u8), roll: f64) -> u8 {
    let span = f64::from(hi.saturating_sub(lo)) + 1.0;
    lo + ((roll.clamp(0.0, 0.999_999) * span) as u8).min(hi.saturating_sub(lo))
}

impl Beat {
    /// The cues past `from` up to `to` (seconds into the beat): those at
    /// 0 come with the beat's first step (`from` below 0).
    pub fn cues_in(&self, from: f64, to: f64) -> impl Iterator<Item = &Cue> {
        self.cues
            .iter()
            .filter(move |cue| cue.at > from && cue.at <= to)
    }
}

impl ToyLook {
    /// Its name in a play file.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bubbleberries => "bubbleberries",
            Self::Marble => "marble",
            Self::Suds => "suds",
            Self::Crystals => "crystals",
            Self::Pebble => "pebble",
            Self::Yarn => "yarn",
            Self::Feather => "feather",
            Self::Juice => "juice",
            Self::BeachBall => "beach_ball",
            Self::WateringCan => "watering_can",
            Self::Dandelion => "dandelion",
        }
    }

    /// The look called `name` in a play file.
    pub fn named(name: &str) -> Option<Self> {
        const ALL: [ToyLook; 11] = [
            ToyLook::Bubbleberries,
            ToyLook::Marble,
            ToyLook::Suds,
            ToyLook::Crystals,
            ToyLook::Pebble,
            ToyLook::Yarn,
            ToyLook::Feather,
            ToyLook::Juice,
            ToyLook::BeachBall,
            ToyLook::WateringCan,
            ToyLook::Dandelion,
        ];
        ALL.into_iter().find(|look| look.name() == name)
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct File {
    toys: BTreeMap<String, FileBook>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileBook {
    notice: Option<FileBeat>,
    approach: FileApproach,
    settle: Option<FileBeat>,
    acts: Vec<FileBeat>,
    rounds: Option<[u8; 2]>,
    finish: Option<FileBeat>,
    give_up: Option<FileBeat>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileApproach {
    stand_m: Option<f64>,
    face: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileBeat {
    name: Option<String>,
    clip: String,
    frames: Option<f64>,
    weight: Option<f64>,
    repeat: Option<[u8; 2]>,
    needs: Option<String>,
    cues: Vec<FileCue>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileCue {
    frame: Option<f64>,
    event: Option<String>,
    hold: Option<Value>,
    offset_m: Option<Point>,
    spin_rad_s: Option<f32>,
    release_m_s: Option<[f32; 2]>,
    eat: Option<bool>,
    at_m: Option<Point>,
}

/// What the play needs of the meta.
#[derive(Deserialize, Default)]
#[serde(default)]
struct MetaFile {
    clips: Vec<MetaClip>,
    sockets: Vec<MetaSocket>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct MetaClip {
    name: String,
    frames: Option<f64>,
    events: BTreeMap<String, Value>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct MetaSocket {
    name: String,
    rest_position_gltf: Option<Point>,
}

/// The jelly's: the marble this far off its middle as it plays
/// (`behavior::toys::MARBLE_STAND`).
const STAND: f64 = 0.42;

impl FileBook {
    fn book(self, toy: ToyLook, meta: &MetaFile) -> Result<PlayBook, String> {
        let beat = |beat: FileBeat, role: &str| beat.beat(role, meta);
        let acts = self
            .acts
            .into_iter()
            .enumerate()
            .map(|(i, act)| {
                let weight = act.weight.unwrap_or(1.0);
                let repeat = act.repeat.unwrap_or([1, 1]);
                let needs = match act.needs.as_deref() {
                    None | Some("any") => Needs::Any,
                    Some("free") => Needs::Free,
                    Some("held") => Needs::Held,
                    Some(other) => return Err(format!("act {i}: needs `{other}`")),
                };
                if !(weight.is_finite() && weight >= 0.0) || repeat[0] == 0 || repeat[1] < repeat[0]
                {
                    return Err(format!("act {i}: weight or repeat"));
                }
                Ok(Act {
                    beat: beat(act, &format!("act {i}"))?,
                    weight,
                    repeat: (repeat[0], repeat[1]),
                    needs,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if acts.is_empty() {
            return Err("no acts".into());
        }
        let rounds = self.rounds.unwrap_or([3, 3]);
        if rounds[0] == 0 || rounds[1] < rounds[0] {
            return Err("rounds".into());
        }
        let face = match self.approach.face.as_deref() {
            None | Some("toward") => Face::Toward,
            Some("away") => Face::Away,
            Some(other) => return Err(format!("approach: face `{other}`")),
        };
        let stand = self.approach.stand_m.unwrap_or(STAND);
        if !(stand.is_finite() && (0.0..2.0).contains(&stand)) {
            return Err("approach: stand_m".into());
        }
        Ok(PlayBook {
            toy,
            notice: self.notice.map(|b| beat(b, "notice")).transpose()?,
            approach: Approach { stand, face },
            settle: self.settle.map(|b| beat(b, "settle")).transpose()?,
            acts,
            rounds: (rounds[0], rounds[1]),
            finish: self.finish.map(|b| beat(b, "finish")).transpose()?,
            give_up: self.give_up.map(|b| beat(b, "give_up")).transpose()?,
        })
    }
}

impl FileBeat {
    fn beat(self, role: &str, meta: &MetaFile) -> Result<Beat, String> {
        let name = self.name.unwrap_or_else(|| role.to_string());
        if self.clip.is_empty() {
            return Err(format!("{name}: no clip"));
        }
        let clip = meta.clips.iter().find(|c| c.name == self.clip);
        let frames = self
            .frames
            .or(clip.and_then(|c| c.frames))
            .filter(|f| f.is_finite() && *f > 0.0)
            .ok_or_else(|| format!("{name}: how long is `{}`?", self.clip))?;
        let mut cues = Vec::new();
        for (i, cue) in self.cues.into_iter().enumerate() {
            let at = match (cue.frame, &cue.event) {
                (Some(frame), _) => frame,
                (None, Some(event)) => clip
                    .and_then(|c| c.events.get(event))
                    .and_then(Value::as_f64)
                    .ok_or_else(|| format!("{name}: cue {i}: no event `{event}`"))?,
                (None, None) => return Err(format!("{name}: cue {i}: no frame or event")),
            };
            if !(at.is_finite() && (0.0..=frames).contains(&at)) {
                return Err(format!("{name}: cue {i}: frame {at} out of the clip"));
            }
            let action = match (&cue.hold, cue.release_m_s, cue.eat) {
                (Some(hold), None, None | Some(false)) => {
                    let sockets: Vec<String> = match hold {
                        Value::String(one) => vec![one.clone()],
                        Value::Array(many) => many
                            .iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect(),
                        _ => Vec::new(),
                    };
                    if sockets.is_empty() {
                        return Err(format!("{name}: cue {i}: hold what?"));
                    }
                    let offset = cue.offset_m.unwrap_or_default();
                    if offset
                        .iter()
                        .any(|v| !(v.is_finite() && v.abs() <= MAX_OFFSET))
                    {
                        return Err(format!("{name}: cue {i}: offset_m"));
                    }
                    let spin = cue.spin_rad_s.unwrap_or(0.0);
                    if !(spin.is_finite() && spin.abs() <= MAX_SPIN) {
                        return Err(format!("{name}: cue {i}: spin_rad_s"));
                    }
                    Action::Hold {
                        sockets,
                        offset,
                        spin,
                    }
                }
                (None, Some(velocity), None | Some(false)) => {
                    if velocity
                        .iter()
                        .any(|v| !(v.is_finite() && v.abs() <= MAX_RELEASE))
                    {
                        return Err(format!("{name}: cue {i}: release_m_s"));
                    }
                    Action::Release { velocity }
                }
                (None, None, Some(true)) => Action::Eat,
                _ => return Err(format!("{name}: cue {i}: one of hold, release_m_s, eat")),
            };
            let point = cue
                .at_m
                .unwrap_or_else(|| meta.rest_point(&action, cues.last()));
            if point.iter().any(|v| !v.is_finite()) {
                return Err(format!("{name}: cue {i}: at_m"));
            }
            cues.push(Cue {
                at: at / FPS,
                action,
                point,
            });
        }
        cues.sort_by(|a, b| a.at.total_cmp(&b.at));
        Ok(Beat {
            name,
            clip: self.clip,
            seconds: frames / FPS,
            cues,
        })
    }
}

impl MetaFile {
    /// Where a cue without a point has the toy: a hold at its sockets' rest
    /// places (their middle) and its offset; a release where the cue
    /// before held it.
    fn rest_point(&self, action: &Action, before: Option<&Cue>) -> Point {
        let at = |name: &str| {
            self.sockets
                .iter()
                .find(|s| s.name == name)
                .and_then(|s| s.rest_position_gltf)
        };
        match action {
            Action::Hold {
                sockets, offset, ..
            } => {
                let found: Vec<Point> = sockets.iter().filter_map(|s| at(s)).collect();
                if found.is_empty() {
                    return SOMEWHERE;
                }
                let n = found.len() as f32;
                std::array::from_fn(|k| found.iter().map(|p| p[k]).sum::<f32>() / n + offset[k])
            }
            _ => before.map_or(SOMEWHERE, |cue| cue.point),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const META: &str = r#"{
        "clips": [
            { "name": "shaka", "frames": 60, "events": {} },
            { "name": "lazy_high_five", "frames": 40, "events": { "high_five": 20 } }
        ],
        "sockets": [
            { "name": "socket_hand_L", "rest_position_gltf": [0.36, 0.23, 0.06] },
            { "name": "socket_hand_R", "rest_position_gltf": [-0.36, 0.23, 0.06] }
        ]
    }"#;

    const PLAY: &str = r#"{ "toys": { "beach_ball": {
        "approach": { "stand_m": 0.5, "face": "away" },
        "acts": [
            { "name": "spin", "clip": "shaka", "weight": 3, "needs": "free", "repeat": [1, 2],
              "cues": [
                { "frame": 6, "hold": "socket_hand_R", "offset_m": [0, 0.08, 0], "spin_rad_s": 12 },
                { "frame": 54, "release_m_s": [0.5, 1.5], "at_m": [-0.3, 0.5, 0.1] }
              ] },
            { "name": "bat", "clip": "lazy_high_five", "needs": "held",
              "cues": [ { "event": "high_five", "release_m_s": [1.8, 2.0] } ] },
            { "name": "hug", "clip": "lazy_high_five", "weight": 1,
              "cues": [ { "frame": 0, "hold": ["socket_hand_L", "socket_hand_R"] } ] }
        ],
        "rounds": [2, 4],
        "finish": { "clip": "shaka", "frames": 30 }
    } } }"#;

    fn plays() -> Plays {
        Plays::parse(PLAY, Some(META)).unwrap()
    }

    #[test]
    fn a_play_file_parses_against_its_meta() {
        let plays = plays();
        assert!(plays.of(ToyLook::Marble).is_none());
        let book = plays.of(ToyLook::BeachBall).unwrap();
        assert_eq!(
            book.approach,
            Approach {
                stand: 0.5,
                face: Face::Away
            }
        );
        assert_eq!(book.rounds, (2, 4));
        assert!(book.notice.is_none() && book.give_up.is_none());
        let finish = book.finish.as_ref().unwrap();
        assert_eq!((finish.name.as_str(), finish.seconds), ("finish", 1.0));
        let spin = &book.acts[0];
        assert_eq!((spin.beat.clip.as_str(), spin.beat.seconds), ("shaka", 2.0));
        assert_eq!(
            (spin.weight, spin.repeat, spin.needs),
            (3.0, (1, 2), Needs::Free)
        );
        let hold = &spin.beat.cues[0];
        assert_eq!(hold.at, 0.2);
        assert_eq!(
            hold.action,
            Action::Hold {
                sockets: vec!["socket_hand_R".into()],
                offset: [0.0, 0.08, 0.0],
                spin: 12.0
            }
        );
        // No point given: the socket's rest place and the offset.
        assert!((hold.point[1] - 0.31).abs() < 1e-6 && hold.point[0] == -0.36);
        let release = &spin.beat.cues[1];
        assert_eq!(
            release.action,
            Action::Release {
                velocity: [0.5, 1.5]
            }
        );
        assert_eq!((release.at, release.point), (1.8, [-0.3, 0.5, 0.1]));
        // At the clip's event, from the meta; let go where it was held.
        let bat = &book.acts[1].beat;
        assert_eq!(bat.cues[0].at, 20.0 / FPS);
        assert_eq!(bat.cues[0].point, SOMEWHERE);
        // Two hands: their middle.
        let hug = &book.acts[2].beat.cues[0];
        assert_eq!(hug.point, [0.0, 0.23, 0.06]);
    }

    #[test]
    fn mistakes_are_named() {
        let bad = |play: &str| Plays::parse(play, Some(META)).unwrap_err();
        assert!(bad(r#"{"toys":{"dragon":{"acts":[{"clip":"shaka"}]}}}"#).contains("dragon"));
        assert!(bad(r#"{"toys":{"marble":{}}}"#).contains("no acts"));
        assert!(bad(r#"{"toys":{"marble":{"acts":[{"clip":"nope"}]}}}"#).contains("nope"));
        let no_event = r#"{"toys":{"marble":{"acts":[{"clip":"shaka",
            "cues":[{"event":"grab","hold":"socket_hand_R"}]}]}}}"#;
        assert!(bad(no_event).contains("grab"));
        let both = r#"{"toys":{"marble":{"acts":[{"clip":"shaka",
            "cues":[{"frame":3,"hold":"socket_hand_R","eat":true}]}]}}}"#;
        assert!(bad(both).contains("one of"));
        let late =
            r#"{"toys":{"marble":{"acts":[{"clip":"shaka","cues":[{"frame":90,"eat":true}]}]}}}"#;
        assert!(bad(late).contains("out of the clip"));
        // Beyond a toss, a hold or a spin a toy can take (1e39 reads as inf).
        let cue = |c: &str| {
            format!(r#"{{"toys":{{"marble":{{"acts":[{{"clip":"shaka","cues":[{c}]}}]}}}}}}"#)
        };
        let fast = cue(r#"{"frame":3,"release_m_s":[1e39,0]}"#);
        assert!(bad(&fast).contains("cue 0: release_m_s"));
        assert!(bad(&cue(r#"{"frame":3,"release_m_s":[0,40]}"#)).contains("release_m_s"));
        let far = cue(r#"{"frame":3,"hold":"socket_hand_R","offset_m":[0,3,0]}"#);
        assert!(bad(&far).contains("offset_m"));
        let whirl = cue(r#"{"frame":3,"hold":"socket_hand_R","spin_rad_s":1e39}"#);
        assert!(bad(&whirl).contains("spin_rad_s"));
        assert!(Plays::parse("{", None).is_err());
        assert!(Plays::parse("{}", None).unwrap().is_empty());
    }

    #[test]
    fn acts_are_picked_by_weight_where_the_toy_is() {
        let plays = plays();
        let book = plays.of(ToyLook::BeachBall).unwrap();
        // Free: spin (3) or hug (1).
        assert_eq!(book.pick(false, 0.0), Some(0));
        assert_eq!(book.pick(false, 0.74), Some(0));
        assert_eq!(book.pick(false, 0.76), Some(2));
        assert_eq!(book.pick(false, 1.0), Some(2));
        // Held: bat (1) or hug (1).
        assert_eq!(book.pick(true, 0.2), Some(1));
        assert_eq!(book.pick(true, 0.7), Some(2));
        let counts: Vec<u8> = [0.0, 0.3, 0.6, 0.99].map(|r| book.rounds(r)).to_vec();
        assert_eq!(counts, [2, 2, 3, 4]);
        assert_eq!(book.acts[0].repeats(0.49), 1);
        assert_eq!(book.acts[0].repeats(0.51), 2);
        assert_eq!(book.acts[1].repeats(0.99), 1);
    }

    #[test]
    fn cues_come_once_each_in_their_step() {
        let plays = plays();
        let hug = &plays.of(ToyLook::BeachBall).unwrap().acts[2].beat;
        assert_eq!(hug.cues_in(-1.0, 0.0).count(), 1);
        assert_eq!(hug.cues_in(0.0, 0.1).count(), 0);
        let spin = &plays.of(ToyLook::BeachBall).unwrap().acts[0].beat;
        let mut seen = 0;
        let mut t = -1.0;
        while t < spin.seconds {
            let next = (t + 1.0 / 30.0).max(0.0);
            seen += spin.cues_in(t, next).count();
            t = next;
        }
        assert_eq!(seen, 2);
    }

    #[test]
    fn every_look_has_a_name() {
        for look in [
            ToyLook::Bubbleberries,
            ToyLook::Marble,
            ToyLook::Suds,
            ToyLook::Crystals,
            ToyLook::Pebble,
            ToyLook::Yarn,
            ToyLook::Feather,
            ToyLook::Juice,
            ToyLook::BeachBall,
        ] {
            assert_eq!(ToyLook::named(look.name()), Some(look));
        }
    }
}
