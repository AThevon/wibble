//! The creature's clip list and what the runtime adds to each clip, from
//! `<kind>.meta.json` beside the GLB (docs/creature.md, docs/caillou.md), with
//! the documented table built in for an asset that comes without it.
//!
//! The first 45 clips are every wibble's (the jelly's, re-acted by each
//! kind under the same names and lengths); the rest are a kind's own
//! (Caillou's 20, then Tiggy's 25, `fall_brace` being both, then Melow's
//! 20, its brace, wake and glance at its wrist being the others', then
//! Sprig's 21, its walk's slots being Melow's): an asset
//! without one simply lacks it (`Library::has`), and the director plays
//! the shared clip in its place.
//!
//! The file is read with these structs only: the shared code never parses it.
//! Unknown fields are ignored and missing ones take the documented value, so the
//! asset track can add to the file freely.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

/// How many clips the engine knows (docs/creature.md, "Clips";
/// docs/caillou.md; docs/tiggy.md; docs/melow.md; docs/sprig.md), its slots for a kind's
/// own play's clips last.
pub const CLIPS: usize = 167 + OWN_SLOTS;
/// How many clips of its own, beyond those the engine knows by name, a
/// kind may have for its own play (`creature::play`): the meta lists them,
/// each takes a slot ([`ClipId::OWN`]).
pub const OWN_SLOTS: usize = 16;
/// How many of them every kind has: the jelly's.
pub const SHARED_CLIPS: usize = 45;

/// The clips of docs/creature.md, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ClipId {
    IdleBreathe,
    IdleLookaround,
    WalkWaddle,
    RollLoop,
    Dizzy,
    SleepEnter,
    SleepLoop,
    SleepyYawn,
    PetLoop,
    GrabbedKick,
    GrabbedDangle,
    FallTumble,
    LandBounce,
    ClingWallLoop,
    WallHopDown,
    HangTopLoop,
    HangSnapDrop,
    ChaseHoopJump,
    EatBerry,
    PlayMarble,
    SudsHiccup,
    ThinkLoop,
    ProudBubble,
    SadDroop,
    NudgeKnock,
    SurprisedPop,
    DanceLoop,
    QuietCallLoop,
    FocusLoop,
    RecolorWash,
    IdleStretch,
    IdleWave,
    IdleSneeze,
    IdlePeek,
    IdleHop,
    IdleHum,
    IdleTrip,
    IdleBalance,
    IdleSlowBlink,
    IdleCheckTime,
    ComeBackTada,
    HideBurrow,
    HideDive,
    PeekLoop,
    PeekSideLoop,
    // The jelly's own (docs/creature.md, "Idle"): its idle scenes.
    FilmPoke,
    SpeckCatch,
    AntennaPropeller,
    FrecklePiano,
    MeltPuddle,
    JiggleStartle,
    // Caillou's own (docs/caillou.md, "Clips").
    RollStart,
    RollStop,
    StumbleCatch,
    LandHeavy,
    ShyPeek,
    ShyHideLoop,
    DareTouch,
    HappyGlow,
    BlushShy,
    DelightedBristle,
    GrabbedPanicLoop,
    DustOff,
    SleepTurn,
    IdlePolish,
    IdleRockBack,
    FallBrace,
    WakeShy,
    IdleJuggle,
    IdleRollFun,
    WatchGlance,
    IdleCrystalCount,
    IdleNodOff,
    IdleRumbleBlame,
    IdleWaveMistake,
    IdleGrowthSpurt,
    IdleJustARock,
    // Tiggy's own (docs/tiggy.md, "Clips"); its brace is Caillou's `FallBrace`.
    StalkCrouch,
    ButtWiggle,
    Pounce,
    Strut,
    Prowl,
    Gallop,
    TinyRoar,
    LandCat,
    LandOverdo,
    GrabbedCool,
    GrabbedFlail,
    SleepCurl,
    EarTwitch,
    TailChase,
    GroomPaw,
    KnockOff,
    Flex,
    StretchCat,
    YawnBig,
    WakeUp,
    StrutLap,
    Swat,
    PounceCatch,
    GallopDrop,
    GallopRise,
    GallopSkid,
    SnubTurn,
    SniffStink,
    CrabHop,
    KneadBiscuits,
    FlySnap,
    LoafDoze,
    TailScold,
    // Melow's own (docs/melow.md, "Clips"); its brace is Caillou's
    // `FallBrace`, its wake Tiggy's `WakeUp`, its glance at its wrist
    // Caillou's `WatchGlance`.
    WalkStart,
    Jog,
    WalkStop,
    WalkStopRight,
    WalkTurn,
    GrabbedChill,
    GrabbedSpinGrabGlasses,
    LandCool,
    FingerGuns,
    Shaka,
    LazyHighFive,
    SnapNod,
    HandsBehindHead,
    SleepLounge,
    GlassesPeek,
    LeafFlick,
    YawnStretchCool,
    Sunbathe,
    SlowDance,
    AirGuitar,
    SipJuice,
    MoonwalkLap,
    ShadesPolish,
    BellyBongos,
    DozeCatch,
    AirCoinFlip,
    NailBuff,
    CloudGaze,
    RemarkCool,
    // Sprig's own (docs/sprig.md, "Clips"); its brace, wake, glance at its
    // mitten and its walk's start, hurry, stop and turn are the others'.
    BaskLoop,
    LeanToLight,
    Bloom,
    Droop,
    PerkUp,
    MorningStretch,
    PollenSneeze,
    LeafShake,
    LeafWave,
    HugRim,
    ParachuteFall,
    PlopLand,
    SleepFold,
    LeafCount,
    BreezeSway,
    LadybugPeek,
    SunSoak,
    BloomShow,
    RemarkLeaf,
    LeafHighFive,
    SunHop,
    StemTwirl,
    LeafFlop,
    SoilCheck,
    LeafFan,
    BudSniff,
    RootWiggle,
    LeafPolish,
    // Slots for the clips of a kind's own play, by the meta's names
    // ([`Meta::own`]).
    Own0,
    Own1,
    Own2,
    Own3,
    Own4,
    Own5,
    Own6,
    Own7,
    Own8,
    Own9,
    Own10,
    Own11,
    Own12,
    Own13,
    Own14,
    Own15,
}

impl ClipId {
    pub const ALL: [ClipId; CLIPS] = [
        Self::IdleBreathe,
        Self::IdleLookaround,
        Self::WalkWaddle,
        Self::RollLoop,
        Self::Dizzy,
        Self::SleepEnter,
        Self::SleepLoop,
        Self::SleepyYawn,
        Self::PetLoop,
        Self::GrabbedKick,
        Self::GrabbedDangle,
        Self::FallTumble,
        Self::LandBounce,
        Self::ClingWallLoop,
        Self::WallHopDown,
        Self::HangTopLoop,
        Self::HangSnapDrop,
        Self::ChaseHoopJump,
        Self::EatBerry,
        Self::PlayMarble,
        Self::SudsHiccup,
        Self::ThinkLoop,
        Self::ProudBubble,
        Self::SadDroop,
        Self::NudgeKnock,
        Self::SurprisedPop,
        Self::DanceLoop,
        Self::QuietCallLoop,
        Self::FocusLoop,
        Self::RecolorWash,
        Self::IdleStretch,
        Self::IdleWave,
        Self::IdleSneeze,
        Self::IdlePeek,
        Self::IdleHop,
        Self::IdleHum,
        Self::IdleTrip,
        Self::IdleBalance,
        Self::IdleSlowBlink,
        Self::IdleCheckTime,
        Self::ComeBackTada,
        Self::HideBurrow,
        Self::HideDive,
        Self::PeekLoop,
        Self::PeekSideLoop,
        Self::FilmPoke,
        Self::SpeckCatch,
        Self::AntennaPropeller,
        Self::FrecklePiano,
        Self::MeltPuddle,
        Self::JiggleStartle,
        Self::RollStart,
        Self::RollStop,
        Self::StumbleCatch,
        Self::LandHeavy,
        Self::ShyPeek,
        Self::ShyHideLoop,
        Self::DareTouch,
        Self::HappyGlow,
        Self::BlushShy,
        Self::DelightedBristle,
        Self::GrabbedPanicLoop,
        Self::DustOff,
        Self::SleepTurn,
        Self::IdlePolish,
        Self::IdleRockBack,
        Self::FallBrace,
        Self::WakeShy,
        Self::IdleJuggle,
        Self::IdleRollFun,
        Self::WatchGlance,
        Self::IdleCrystalCount,
        Self::IdleNodOff,
        Self::IdleRumbleBlame,
        Self::IdleWaveMistake,
        Self::IdleGrowthSpurt,
        Self::IdleJustARock,
        Self::StalkCrouch,
        Self::ButtWiggle,
        Self::Pounce,
        Self::Strut,
        Self::Prowl,
        Self::Gallop,
        Self::TinyRoar,
        Self::LandCat,
        Self::LandOverdo,
        Self::GrabbedCool,
        Self::GrabbedFlail,
        Self::SleepCurl,
        Self::EarTwitch,
        Self::TailChase,
        Self::GroomPaw,
        Self::KnockOff,
        Self::Flex,
        Self::StretchCat,
        Self::YawnBig,
        Self::WakeUp,
        Self::StrutLap,
        Self::Swat,
        Self::PounceCatch,
        Self::GallopDrop,
        Self::GallopRise,
        Self::GallopSkid,
        Self::SnubTurn,
        Self::SniffStink,
        Self::CrabHop,
        Self::KneadBiscuits,
        Self::FlySnap,
        Self::LoafDoze,
        Self::TailScold,
        Self::WalkStart,
        Self::Jog,
        Self::WalkStop,
        Self::WalkStopRight,
        Self::WalkTurn,
        Self::GrabbedChill,
        Self::GrabbedSpinGrabGlasses,
        Self::LandCool,
        Self::FingerGuns,
        Self::Shaka,
        Self::LazyHighFive,
        Self::SnapNod,
        Self::HandsBehindHead,
        Self::SleepLounge,
        Self::GlassesPeek,
        Self::LeafFlick,
        Self::YawnStretchCool,
        Self::Sunbathe,
        Self::SlowDance,
        Self::AirGuitar,
        Self::SipJuice,
        Self::MoonwalkLap,
        Self::ShadesPolish,
        Self::BellyBongos,
        Self::DozeCatch,
        Self::AirCoinFlip,
        Self::NailBuff,
        Self::CloudGaze,
        Self::RemarkCool,
        Self::BaskLoop,
        Self::LeanToLight,
        Self::Bloom,
        Self::Droop,
        Self::PerkUp,
        Self::MorningStretch,
        Self::PollenSneeze,
        Self::LeafShake,
        Self::LeafWave,
        Self::HugRim,
        Self::ParachuteFall,
        Self::PlopLand,
        Self::SleepFold,
        Self::LeafCount,
        Self::BreezeSway,
        Self::LadybugPeek,
        Self::SunSoak,
        Self::BloomShow,
        Self::RemarkLeaf,
        Self::LeafHighFive,
        Self::SunHop,
        Self::StemTwirl,
        Self::LeafFlop,
        Self::SoilCheck,
        Self::LeafFan,
        Self::BudSniff,
        Self::RootWiggle,
        Self::LeafPolish,
        Self::Own0,
        Self::Own1,
        Self::Own2,
        Self::Own3,
        Self::Own4,
        Self::Own5,
        Self::Own6,
        Self::Own7,
        Self::Own8,
        Self::Own9,
        Self::Own10,
        Self::Own11,
        Self::Own12,
        Self::Own13,
        Self::Own14,
        Self::Own15,
    ];

    /// The slots for a kind's own clips, in the order the meta lists them.
    pub const OWN: [ClipId; OWN_SLOTS] = [
        Self::Own0,
        Self::Own1,
        Self::Own2,
        Self::Own3,
        Self::Own4,
        Self::Own5,
        Self::Own6,
        Self::Own7,
        Self::Own8,
        Self::Own9,
        Self::Own10,
        Self::Own11,
        Self::Own12,
        Self::Own13,
        Self::Own14,
        Self::Own15,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        DEFAULTS[self.index()].0
    }

    /// The clip the engine knows by `name` (never a slot: [`Meta::find`]
    /// finds a kind's own clip too).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|id| !id.is_own() && id.name() == name)
    }

    /// A slot for a kind's own play's clip ([`ClipId::OWN`]).
    pub fn is_own(self) -> bool {
        self.index() >= CLIPS - OWN_SLOTS
    }

    /// Every kind has it (the jelly's 45), not only one kind.
    pub fn shared(self) -> bool {
        self.index() < SHARED_CLIPS
    }

    /// Whether a kind's clip `frames` long keeps to the table's `documented`
    /// length: every clip as long as the table says but the dance, a phrase
    /// each kind writes its own way, a whole number of beats (two at least)
    /// that the spin's 16 divide ([`DANCE_PHRASE_BEATS`]): it starts on a
    /// downbeat, and its frame 0 is the spin's landing.
    pub fn keeps_length(self, frames: u32, documented: u32) -> bool {
        if self == Self::DanceLoop {
            let phrase = DANCE_PHRASE_BEATS * DANCE_BEAT_FRAMES;
            frames >= 2 * DANCE_BEAT_FRAMES
                && frames.is_multiple_of(DANCE_BEAT_FRAMES)
                && phrase.is_multiple_of(frames)
        } else {
            frames == documented
        }
    }
}

/// A dance beat, frames at 30 a second: every kind's `dance_loop` is written
/// at 120 bpm (`director::dance_speed` plays it at the music's tempo).
pub const DANCE_BEAT_FRAMES: u32 = 15;
/// The dance's phrase, beats: four bars, a spin on the last beat
/// (`body.rs`, `dance_turns`). A kind's `dance_loop` is 2, 4, 8 or 16 beats.
pub const DANCE_PHRASE_BEATS: u32 = 16;

/// The procedural layers a clip takes (docs/creature.md): look-at, springs, squash,
/// feet, breathing, film, pendulum, ripples.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layers(pub u8);

impl Layers {
    pub const L: u8 = 1;
    pub const S: u8 = 2;
    pub const Q: u8 = 4;
    pub const F: u8 = 8;
    pub const B: u8 = 16;
    pub const M: u8 = 32;
    pub const P: u8 = 64;
    pub const R: u8 = 128;
    pub const ALL: Layers = Layers(255);

    /// From "L S Q" or "LSQ", "L(slow)" counting as L.
    pub fn parse(text: &str) -> Self {
        let mut bits = 0;
        let mut depth = 0;
        for c in text.chars() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ if depth > 0 => {}
                'L' => bits |= Self::L,
                'S' => bits |= Self::S,
                'Q' => bits |= Self::Q,
                'F' => bits |= Self::F,
                'B' => bits |= Self::B,
                'M' => bits |= Self::M,
                'P' => bits |= Self::P,
                'R' => bits |= Self::R,
                _ => {}
            }
        }
        Self(bits)
    }

    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::String(text) => Some(Self::parse(text)),
            Value::Array(items) => Some(Self(
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .fold(0, |bits, text| bits | Self::parse(text).0),
            )),
            _ => None,
        }
    }

    pub fn has(self, bit: u8) -> bool {
        self.0 & bit != 0
    }
}

/// A moment in a clip the runtime acts on (docs/creature.md: particles, pops,
/// ripples, the branch at the end of the hoop chase).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Impact,
    PushOff,
    Land,
    Snap,
    Launch,
    ThroughHoop,
    FilmFormed,
    Branch,
    BerryGrab,
    BerryToss,
    BerryInMouth,
    Swallow,
    FilmFlash,
    BurpBubble,
    Hiccup,
    FoamDrop,
    BubbleGrow,
    ProudBubbleSpawn,
    Drip,
    Knock,
    FilmPop,
    Jump,
    Beat,
    WipeStart,
    Shake,
    Bat,
    ThroughHole,
    OnLoop,
    Drop,
    Chase,
    Sneeze,
    Tada,
    // Caillou's (docs/caillou.md, "Clips").
    /// A puff of dust at its feet.
    DustPuff,
    /// A few sparkles off the crystals.
    Sparkle,
    /// The crystals flash once.
    CrystalFlash,
    /// Its mitten touches the pointer.
    Tap,
    /// A mitten pats the stone: a tiny puff at the hand.
    Pat,
    /// A step or a rock heavy enough to sound.
    Clunk,
    /// A sneeze that blows a puff of dust from its mouth.
    SneezeDust,
    // Tiggy's (docs/tiggy.md, "Clips").
    /// Its tiny roar comes out as a squeak (a sound; none yet).
    Squeak,
    /// The fierce pose after it, all show (a sound; none yet).
    Roar,
    /// Its feet leave the floor at what it pounces on.
    Pounce,
    /// The pebble it pushed goes over the edge.
    PebbleDrop,
    /// A lick of its paw.
    Lick,
    /// A tiny snore in its sleep: a z rises.
    Snore,
    /// It catches its own tail.
    Chomp,
    // Melow's (docs/melow.md, "Clips").
    /// A snap of its fingers (a sound; none yet).
    FingerSnap,
    /// Light sweeps across its lenses: a little star at its glasses.
    Ting,
    /// A finger pushes its glasses back up (a tiny click; none yet).
    GlassesPush,
    /// A sip from the juice box's straw (a sound; none yet).
    Sip,
    /// An air guitar strum (a sound; none yet).
    Strum,
    /// A finger gun fires: a tiny puff at its hand.
    Pew,
    /// Its hand meets the pointer: a little clap at its hand.
    HighFive,
    // Sprig's (docs/sprig.md, "Clips").
    /// Its bud pops open into a flower: petals' sparkle and pollen at its bud.
    BloomPop,
    /// A puff of pollen from its flower (a sneeze, a shake).
    Pollen,
    /// A few crumbs of soil fly from its pot on a hard landing.
    Crumbs,
    /// Droplets shaken off its leaves.
    Drops,
    /// Water pours from its watering can (a sound; none yet).
    Pour,
    /// It blows on its dandelion puff (a sound; none yet).
    Blow,
    /// The creak of a morning stretch (a sound; none yet).
    Stretch,
}

impl Event {
    /// The event a meta name stands for: `knock_1` and `knock_2` are both
    /// knocks. Unknown names are ignored.
    pub fn from_name(name: &str) -> Option<Self> {
        let base = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_');
        Some(match base {
            "impact" => Self::Impact,
            "push_off" => Self::PushOff,
            "land" => Self::Land,
            "snap" => Self::Snap,
            "launch" => Self::Launch,
            "through_hoop" => Self::ThroughHoop,
            "film_formed" => Self::FilmFormed,
            "branch" => Self::Branch,
            "berry_grab" => Self::BerryGrab,
            "berry_toss" => Self::BerryToss,
            "berry_in_mouth" => Self::BerryInMouth,
            "swallow" => Self::Swallow,
            "film_flash" => Self::FilmFlash,
            "burp_bubble" => Self::BurpBubble,
            "hiccup" => Self::Hiccup,
            "foam_drop" => Self::FoamDrop,
            "bubble_grow" => Self::BubbleGrow,
            "proud_bubble_spawn" => Self::ProudBubbleSpawn,
            "drip" => Self::Drip,
            "knock" => Self::Knock,
            "film_pop" => Self::FilmPop,
            "jump" => Self::Jump,
            "beat" => Self::Beat,
            "wipe_start" => Self::WipeStart,
            "shake" => Self::Shake,
            "bat" => Self::Bat,
            "through_hole" => Self::ThroughHole,
            "on_loop" => Self::OnLoop,
            "drop" => Self::Drop,
            "chase" => Self::Chase,
            "sneeze" => Self::Sneeze,
            "tada" => Self::Tada,
            "dust_puff" => Self::DustPuff,
            "sparkle" => Self::Sparkle,
            "crystal_flash" => Self::CrystalFlash,
            "tap" => Self::Tap,
            "pat" => Self::Pat,
            "clunk" => Self::Clunk,
            "sneeze_dust" => Self::SneezeDust,
            "squeak" => Self::Squeak,
            "roar" => Self::Roar,
            "pounce" => Self::Pounce,
            "pebble_drop" => Self::PebbleDrop,
            "lick" => Self::Lick,
            "snore" => Self::Snore,
            "chomp" => Self::Chomp,
            "finger_snap" => Self::FingerSnap,
            "ting" => Self::Ting,
            "glasses_push" => Self::GlassesPush,
            "sip" => Self::Sip,
            "strum" => Self::Strum,
            "pew" => Self::Pew,
            "high_five" => Self::HighFive,
            "bloom_pop" => Self::BloomPop,
            "pollen" => Self::Pollen,
            "crumbs" => Self::Crumbs,
            "drops" => Self::Drops,
            "pour" => Self::Pour,
            "blow" => Self::Blow,
            "stretch" => Self::Stretch,
            _ => return None,
        })
    }
}

/// What the runtime knows of one clip.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipInfo {
    pub frames: u32,
    pub looping: bool,
    /// Holds its last frame when it ends (`sad_droop`).
    pub hold_last: bool,
    pub layers: Layers,
    /// Events, by frame (30 fps).
    pub events: Vec<(Event, f32)>,
    /// A travelling clip's speed at 1x, meters per second (a gait of the
    /// meta's `gaits`; the walk's is [`Meta::walk_speed`]).
    pub gait_speed: Option<f32>,
}

/// One clip of the documented table: name, frames, loops, layers, events.
type Default6 = (
    &'static str,
    u32,
    bool,
    &'static str,
    &'static [(&'static str, f32)],
);

/// The documented table, with the events of the first built asset.
#[rustfmt::skip]
const DEFAULTS: [Default6; CLIPS] = [
    ("idle_breathe", 90, true, "L S B F M", &[]),
    ("idle_lookaround", 72, false, "S B F", &[]),
    ("walk_waddle", 24, true, "L S Q F B", &[]),
    ("roll_loop", 16, true, "S Q", &[]),
    ("dizzy", 45, false, "S Q B", &[]),
    ("sleep_enter", 60, false, "S B M", &[]),
    ("sleep_loop", 120, true, "B M", &[]),
    ("sleepy_yawn", 60, false, "S B M", &[]),
    ("pet_loop", 40, true, "L S Q R B", &[]),
    ("grabbed_kick", 30, false, "P S", &[]),
    ("grabbed_dangle", 60, true, "P S", &[]),
    ("fall_tumble", 20, true, "S Q M", &[]),
    ("land_bounce", 24, false, "S Q R F", &[("impact", 0.0)]),
    ("cling_wall_loop", 60, true, "S B", &[]),
    ("wall_hop_down", 24, false, "S Q F", &[("push_off", 5.0), ("land", 15.0)]),
    ("hang_top_loop", 60, true, "S P", &[]),
    ("hang_snap_drop", 30, false, "S Q", &[("snap", 1.0)]),
    ("chase_hoop_jump", 36, false, "L S Q M", &[("launch", 7.0), ("through_hoop", 14.0), ("land", 21.0), ("film_formed", 30.0), ("branch", 36.0)]),
    ("eat_berry", 84, false, "L S M", &[("berry_grab", 16.0), ("berry_toss", 23.0), ("berry_in_mouth", 27.0), ("swallow", 56.0), ("film_flash", 62.0), ("burp_bubble", 73.0)]),
    ("play_marble", 120, false, "L S M", &[("bat", 13.0), ("through_hole", 24.0), ("on_loop", 50.0), ("drop", 76.0), ("chase", 106.0)]),
    ("suds_hiccup", 48, false, "S Q", &[("hiccup_1", 7.0), ("hiccup_2", 18.0), ("foam_drop", 33.0)]),
    ("think_loop", 90, true, "S B M", &[]),
    ("proud_bubble", 54, false, "S Q M", &[("bubble_grow", 19.0), ("proud_bubble_spawn", 31.0)]),
    ("sad_droop", 45, false, "S B M", &[("drip", 40.0)]),
    ("nudge_knock", 30, false, "L S R", &[("knock_1", 15.0), ("knock_2", 19.0)]),
    ("surprised_pop", 24, false, "S Q M", &[("film_pop", 2.0), ("jump", 3.0), ("land", 12.0)]),
    ("dance_loop", 240, true, "S Q F M", &[("beat", 0.0)]),
    ("quiet_call_loop", 120, true, "L(slow) B", &[]),
    ("focus_loop", 180, true, "B", &[]),
    ("recolor_wash", 48, false, "S M", &[("film_pop", 14.0), ("wipe_start", 15.0), ("shake", 22.0)]),
    ("idle_stretch", 75, false, "S B F", &[("shake", 52.0)]),
    ("idle_wave", 60, false, "L S B F", &[]),
    ("idle_sneeze", 66, false, "S B", &[("sneeze", 26.0)]),
    ("idle_peek", 84, false, "S B F", &[]),
    ("idle_hop", 36, false, "S Q", &[("jump", 8.0), ("land", 19.0)]),
    ("idle_hum", 120, false, "S F", &[]),
    ("idle_trip", 78, false, "S B", &[]),
    ("idle_balance", 90, false, "S B", &[]),
    ("idle_slow_blink", 54, false, "L S B F", &[]),
    ("idle_check_time", 72, false, "S B F", &[]),
    ("come_back_tada", 40, false, "S Q", &[("tada", 9.0)]),
    ("hide_burrow", 30, false, "S", &[]),
    ("hide_dive", 24, false, "S", &[]),
    ("peek_loop", 120, true, "L S B", &[]),
    ("peek_side_loop", 90, true, "L S B", &[]),
    ("film_poke", 144, false, "S B F M", &[("knock_1", 38.0), ("knock_2", 62.0), ("knock_3", 66.0), ("knock_4", 92.0), ("film_pop", 93.0)]),
    ("speck_catch", 156, false, "S B F", &[("knock", 69.0), ("tap", 96.0), ("sparkle", 97.0)]),
    ("antenna_propeller", 126, false, "S Q", &[("jump", 57.0), ("land", 94.0), ("shake", 110.0)]),
    ("freckle_piano", 168, false, "S B F", &[("finger_snap", 24.0), ("finger_snap_2", 47.0), ("finger_snap_3", 64.0), ("finger_snap_4", 70.0), ("finger_snap_5", 75.0), ("finger_snap_6", 80.0), ("finger_snap_7", 86.0), ("finger_snap_8", 92.0), ("finger_snap_9", 97.0), ("finger_snap_10", 102.0), ("finger_snap_11", 113.0), ("sparkle", 114.0), ("finger_snap_12", 115.0)]),
    ("melt_puddle", 162, false, "S F", &[("snap", 95.0), ("knock_1", 120.0), ("knock_2", 127.0)]),
    ("jiggle_startle", 150, false, "S B F", &[("shake", 4.0), ("hiccup", 69.0), ("shake_2", 100.0)]),
    ("roll_start", 14, false, "S", &[("push_off", 7.0)]),
    ("roll_stop", 24, false, "S Q F", &[("clunk", 5.0), ("dust_puff", 5.0)]),
    ("stumble_catch", 40, false, "S B F", &[("clunk", 14.0), ("dust_puff", 14.0)]),
    ("land_heavy", 40, false, "S Q R F", &[("impact", 0.0), ("dust_puff", 0.0), ("clunk", 5.0), ("clunk_2", 36.0)]),
    ("shy_peek", 84, false, "L S B", &[]),
    ("shy_hide_loop", 60, true, "L S B", &[]),
    ("dare_touch", 72, false, "L S B F", &[("tap", 40.0), ("crystal_flash", 40.0), ("clunk", 47.0)]),
    ("happy_glow", 48, false, "L S B", &[]),
    ("blush_shy", 54, false, "L S B F", &[]),
    ("delighted_bristle", 36, false, "S Q", &[("crystal_flash", 7.0), ("sparkle", 8.0)]),
    ("grabbed_panic_loop", 24, true, "P S", &[]),
    ("dust_off", 60, false, "S B F", &[("pat_1", 8.0), ("pat_2", 16.0), ("pat_3", 24.0), ("sparkle", 44.0)]),
    ("sleep_turn", 90, false, "B M", &[]),
    ("idle_polish", 96, false, "S B F", &[("sparkle", 70.0)]),
    ("idle_rock_back", 90, false, "S B", &[("clunk", 22.0), ("clunk_2", 70.0), ("dust_puff", 70.0)]),
    ("fall_brace", 8, false, "S", &[]),
    ("wake_shy", 66, false, "S B F", &[]),
    ("idle_juggle", 90, false, "S B", &[("sparkle", 20.0), ("clunk", 62.0), ("crystal_flash", 62.0), ("sparkle_2", 62.0), ("clunk_2", 76.0)]),
    ("idle_roll_fun", 84, false, "S B", &[("push_off", 10.0), ("clunk", 44.0), ("dust_puff", 44.0)]),
    ("watch_glance", 45, false, "S B", &[]),
    ("idle_crystal_count", 165, false, "S B F", &[("sparkle", 127.0), ("crystal_flash", 138.0)]),
    ("idle_nod_off", 156, false, "S B", &[("clunk", 98.0), ("crystal_flash", 99.0)]),
    ("idle_rumble_blame", 144, false, "S B", &[("clunk", 10.0), ("clunk_2", 40.0), ("clunk_3", 78.0), ("dust_puff", 78.0), ("clunk_4", 89.0), ("dust_puff_2", 89.0), ("clunk_5", 113.0)]),
    ("idle_wave_mistake", 132, false, "S B", &[]),
    ("idle_growth_spurt", 150, false, "S B", &[("crystal_flash", 21.0), ("clunk", 27.0), ("tap", 51.0), ("sparkle", 52.0), ("crystal_flash_2", 104.0), ("sparkle_2", 105.0), ("clunk_2", 111.0), ("dust_puff", 111.0)]),
    ("idle_just_a_rock", 168, false, "S B", &[("clunk", 22.0), ("dust_puff", 22.0), ("clunk_2", 118.0)]),
    ("stalk_crouch", 40, true, "L S F", &[]),
    ("butt_wiggle", 24, true, "S F", &[]),
    ("pounce", 60, false, "S Q F", &[("pounce", 4.0), ("launch", 4.0), ("land", 16.0), ("dust_puff", 16.0), ("lick", 38.0)]),
    ("strut", 32, true, "L S Q F B", &[]),
    ("prowl", 40, true, "L S F B", &[]),
    ("gallop", 14, true, "F", &[]),
    ("tiny_roar", 66, false, "S B F", &[("squeak", 16.0), ("roar", 34.0)]),
    (
        "land_cat",
        40,
        false,
        "S Q R F",
        &[("impact", 0.0), ("dust_puff", 0.0), ("sparkle", 9.0)],
    ),
    ("land_overdo", 54, false, "S Q R F", &[("impact", 0.0), ("dust_puff", 0.0), ("dust_puff_2", 17.0), ("pat", 41.0)]),
    ("grabbed_cool", 60, true, "P S", &[]),
    ("grabbed_flail", 36, true, "P S", &[]),
    ("sleep_curl", 90, false, "B M", &[]),
    ("ear_twitch", 16, false, "B", &[]),
    ("tail_chase", 78, false, "S B F", &[("pounce", 14.0), ("dust_puff", 57.0)]),
    ("groom_paw", 84, false, "S B F", &[("lick", 14.0)]),
    ("knock_off", 90, false, "S B F", &[("tap", 24.0), ("tap_2", 41.0), ("tap_3", 59.0), ("pebble_drop", 64.0)]),
    ("flex", 60, false, "S B F", &[("sparkle", 42.0)]),
    ("stretch_cat", 75, false, "S B F", &[("squeak", 22.0)]),
    ("yawn_big", 60, false, "S B M", &[("squeak", 42.0)]),
    ("wake_up", 84, false, "S B F", &[("squeak", 52.0)]),
    ("strut_lap", 84, false, "S F", &[("sparkle", 70.0)]),
    ("swat", 24, false, "S Q F", &[("tap", 9.0)]),
    ("pounce_catch", 60, false, "S Q F", &[("tap", 45.0)]),
    ("gallop_drop", 14, false, "F", &[]),
    ("gallop_rise", 20, false, "F", &[]),
    ("gallop_skid", 40, false, "F", &[("dust_puff", 2.0)]),
    ("snub_turn", 120, false, "S B F", &[]),
    ("sniff_stink", 126, false, "S B F", &[]),
    ("crab_hop", 108, false, "S B F", &[("dust_puff", 69.0)]),
    ("knead_biscuits", 136, false, "S B F", &[("pat", 20.0)]),
    ("fly_snap", 150, false, "S B F", &[("pat", 66.0), ("lick", 122.0)]),
    ("loaf_doze", 168, false, "S B F", &[]),
    ("tail_scold", 144, false, "S B F", &[]),
    ("walk_start", 36, false, "L S F", &[]),
    ("jog", 20, true, "L S F B", &[]),
    ("walk_stop", 36, false, "L S F", &[]),
    ("walk_stop_right", 36, false, "L S F", &[]),
    ("walk_turn", 30, false, "S F", &[]),
    ("grabbed_chill", 60, true, "P S", &[]),
    ("grabbed_spin_grab_glasses", 36, true, "P S", &[]),
    ("land_cool", 48, false, "S Q R F", &[("dust_puff", 0.0), ("impact", 0.0), ("glasses_push", 34.0), ("ting", 36.0)]),
    ("finger_guns", 40, false, "L S F", &[("pew", 14.0), ("ting", 14.0), ("pew_2", 22.0)]),
    ("shaka", 60, false, "L S F", &[]),
    ("lazy_high_five", 40, false, "L S F", &[("high_five", 20.0)]),
    ("snap_nod", 66, false, "S F", &[("finger_snap", 8.0), ("finger_snap_2", 20.0), ("finger_snap_3", 32.0), ("finger_snap_4", 44.0)]),
    ("hands_behind_head", 90, false, "S B F", &[]),
    ("sleep_lounge", 90, false, "B M", &[("snore", 72.0)]),
    ("glasses_peek", 54, false, "L S B", &[("glasses_push", 39.0)]),
    ("leaf_flick", 36, false, "S B F", &[]),
    ("yawn_stretch_cool", 75, false, "S B M", &[("shake", 44.0)]),
    ("sunbathe", 120, false, "S B", &[]),
    ("slow_dance", 120, false, "S F", &[("finger_snap", 110.0)]),
    ("air_guitar", 78, false, "S B F", &[("strum", 12.0), ("strum_2", 20.0), ("strum_3", 28.0), ("strum_4", 36.0), ("strum_5", 44.0), ("strum_6", 52.0)]),
    ("sip_juice", 90, false, "S B F", &[("sip", 26.0), ("sip_2", 54.0), ("glasses_push", 86.0)]),
    ("moonwalk_lap", 84, false, "S F", &[("glasses_push", 76.0), ("ting", 77.0)]),
    ("shades_polish", 152, false, "S B F", &[("ting", 108.0), ("glasses_push", 128.0)]),
    ("belly_bongos", 120, false, "S B F", &[("finger_snap", 98.0)]),
    ("doze_catch", 150, false, "S F", &[("snore", 70.0), ("glasses_push", 117.0), ("ting", 118.0)]),
    ("air_coin_flip", 126, false, "S B F", &[("tap", 46.0), ("tap_2", 77.0)]),
    ("nail_buff", 114, false, "S B F", &[("tap", 77.0)]),
    ("cloud_gaze", 165, false, "S B F", &[("glasses_push", 144.0)]),
    ("remark_cool", 36, false, "S B", &[]),
    ("bask_loop", 120, true, "S B F", &[]),
    ("lean_to_light", 48, false, "L S F", &[]),
    ("bloom", 150, false, "S Q B", &[("bloom_pop", 35.0), ("pollen", 37.0)]),
    ("droop", 60, false, "S B", &[]),
    ("perk_up", 45, false, "S Q B", &[]),
    ("morning_stretch", 75, false, "S B F", &[("stretch", 16.0)]),
    ("pollen_sneeze", 66, false, "S B", &[("sneeze", 26.0), ("pollen", 27.0)]),
    ("leaf_shake", 36, false, "S B F", &[]),
    ("leaf_wave", 60, false, "L S B F", &[]),
    ("hug_rim", 60, true, "P S", &[]),
    ("parachute_fall", 30, true, "S Q M", &[]),
    ("plop_land", 48, false, "S Q R F", &[("impact", 0.0), ("dust_puff", 0.0), ("crumbs", 0.0), ("pat", 35.0)]),
    ("sleep_fold", 90, false, "B M", &[("snore", 74.0)]),
    ("leaf_count", 90, false, "S B", &[]),
    ("breeze_sway", 120, false, "S F", &[]),
    ("ladybug_peek", 84, false, "S B F", &[]),
    ("sun_soak", 54, false, "L S B F", &[]),
    ("bloom_show", 78, false, "S B", &[("bloom_pop", 27.0), ("pollen", 28.0)]),
    ("remark_leaf", 36, false, "S B", &[]),
    ("leaf_high_five", 40, false, "L S F", &[("high_five", 19.0), ("squeak", 20.0)]),
    ("sun_hop", 36, false, "S Q", &[("jump", 9.0), ("land", 20.0)]),
    ("stem_twirl", 132, false, "S B F", &[("squeak", 86.0)]),
    ("leaf_flop", 162, false, "S B F", &[]),
    ("soil_check", 138, false, "S B F", &[]),
    ("leaf_fan", 126, false, "S B F", &[]),
    ("bud_sniff", 126, false, "S B F", &[("pollen", 45.0)]),
    ("root_wiggle", 114, false, "S B F", &[("sparkle", 77.0)]),
    ("leaf_polish", 120, false, "S B F", &[("tap", 62.0)]),
    ("(own 0)", 30, false, "L S B F", &[]),
    ("(own 1)", 30, false, "L S B F", &[]),
    ("(own 2)", 30, false, "L S B F", &[]),
    ("(own 3)", 30, false, "L S B F", &[]),
    ("(own 4)", 30, false, "L S B F", &[]),
    ("(own 5)", 30, false, "L S B F", &[]),
    ("(own 6)", 30, false, "L S B F", &[]),
    ("(own 7)", 30, false, "L S B F", &[]),
    ("(own 8)", 30, false, "L S B F", &[]),
    ("(own 9)", 30, false, "L S B F", &[]),
    ("(own 10)", 30, false, "L S B F", &[]),
    ("(own 11)", 30, false, "L S B F", &[]),
    ("(own 12)", 30, false, "L S B F", &[]),
    ("(own 13)", 30, false, "L S B F", &[]),
    ("(own 14)", 30, false, "L S B F", &[]),
    ("(own 15)", 30, false, "L S B F", &[]),
];

/// The travelling clips other than the walk, and their speed at 1x (m/s,
/// docs/tiggy.md, docs/melow.md, the meta's `gaits`): the director plays them so their
/// feet keep up with the ground.
const GAITS: [(ClipId, f32); 7] = [
    (ClipId::Strut, 0.1875),
    (ClipId::Prowl, 0.105),
    (ClipId::StalkCrouch, 0.075),
    (ClipId::Gallop, 0.9),
    (ClipId::GallopDrop, 0.9),
    (ClipId::GallopRise, 0.3),
    (ClipId::Jog, 1.0),
];

/// What the runtime knows of the creature, beyond the GLB.
#[derive(Clone, Debug, PartialEq)]
pub struct Meta {
    pub fps: f32,
    pub clips: [ClipInfo; CLIPS],
    /// Bones whose clip values are only targets for the springs.
    pub simulation_owned: Vec<String>,
    /// Bone tails in glTF creature space, when the file lists the bones.
    pub tails: BTreeMap<String, glam::Vec3>,
    /// The walk's speed at 1x, meters per second.
    pub walk_speed: f32,
    pub squash_limits: (f32, f32),
    /// How much the hole and the eyes undo the body's squash (docs/creature.md).
    pub hole_counter: f32,
    pub eye_counter: f32,
    /// A rigid body (the meta's `rigid`, Caillou's stone): the runtime's
    /// squash keeps the whole cog scale, the clip's times its own, within
    /// `squash_limits`, and nothing ripples over it.
    pub rigid: bool,
    /// The radius it rolls on, meters (`roll.radius_m`, else
    /// `footprint.roll_radius`): the roll's spin is distance over it.
    pub roll_radius: f32,
    /// A tail the engine sways and swishes over the clips' (Tiggy's: the
    /// meta's `tail`), if the kind has one.
    pub tail: Option<Tail>,
    /// A stem the engine sways over the clips' (Melow's: the meta's
    /// `stem`, its leaf last), if the kind has one.
    pub stem: Option<Tail>,
    /// The names of the kind's own clips the engine does not know, in the
    /// meta's order, each in its slot of [`ClipId::OWN`] (the clips of its
    /// own play; past the slots they are left out).
    pub own: Vec<String>,
    /// How a plant leans toward the light (Sprig's: the meta's
    /// `light_lean` and `leaves`), if the kind is one.
    pub light: Option<LightLean>,
    /// Sunglasses the engine may lower and brows it may raise (Melow's:
    /// the meta's `glasses` and `brows`), if the kind wears them.
    pub shades: Option<Shades>,
    /// Two-bone arms the mixer blends as arms (Melow's: the meta's `arms`,
    /// docs/melow.md, "Its arms"), if the kind lists them.
    pub arms: Option<Arms>,
}

/// A kind's two-bone arms: each chain's shoulder, forearm and hand joints,
/// and the body they keep out of (its middle and radii, glTF creature space
/// at rest), if given.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arms {
    pub chains: Vec<[String; 3]>,
    pub body: Option<(glam::Vec3, glam::Vec3)>,
}

/// A melow's sunglasses and brows (docs/melow.md, "The sunglasses and the
/// eyes"), as its clips move them, so the engine moves them alike: the
/// glasses lowered all the way are a turn about creature X (radians) about
/// their bone's head and a move (creature axes, meters); a brow raised
/// (1) moves up the face by `brow_up` (creature axes, meters).
#[derive(Clone, Debug, PartialEq)]
pub struct Shades {
    pub bone: String,
    pub turn: f32,
    pub shift: glam::Vec3,
    pub brows: Vec<String>,
    pub brow_up: glam::Vec3,
}

/// How far back a brow goes as it goes up the face, for each meter up
/// (`melow_clips.brows`: the rind curves away over the frame).
const BROW_BACK: f32 = 0.85;

/// A plant's lean toward the light (docs/sprig.md, "The lean toward the
/// light"): for a light at (dx, dy) (dx across, + toward its left, which is
/// screen right facing right; dy up), each bone of `across` turns its top
/// toward it by its degrees times dx about the view axis, each of `up`
/// lifts by its degrees times dy about its axis (creature axes); and its
/// leaves, each with its petiole and blade, their lift, swing and roll
/// axes, and how a pose's degrees are shared between the two bones.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightLean {
    pub across: Vec<(String, f32)>,
    pub up: Vec<(String, f32, glam::Vec3)>,
    pub leaves: Vec<Leaf>,
    /// The share of a pose's (lift, swing, roll) its petiole takes; the
    /// blade takes the rest.
    pub petiole_share: glam::Vec3,
    /// The leaves' named poses' degrees, each leaf's (lift, swing, roll)
    /// in the order of `leaves`: wilted (`droop`).
    pub droop: Vec<glam::Vec3>,
}

/// One of a plant's leaves: its petiole and its blade, and the axes its
/// poses turn it about (creature axes, at rest).
#[derive(Clone, Debug, PartialEq)]
pub struct Leaf {
    pub petiole: String,
    pub blade: String,
    pub lift: glam::Vec3,
    pub swing: glam::Vec3,
    pub roll: glam::Vec3,
}

/// A kind's tail (docs/tiggy.md, "Bones and sockets"): its chain of bones
/// from the root, and the spring the clips bake its follow-through with,
/// for the engine's own sway and swish to match.
#[derive(Clone, Debug, PartialEq)]
pub struct Tail {
    pub bones: Vec<String>,
    pub hz: f32,
    pub damping: f32,
    /// How much later each bone swings than the one before, radians.
    pub phase_step: f32,
}

impl Default for Meta {
    fn default() -> Self {
        Self {
            fps: 30.0,
            clips: std::array::from_fn(|i| {
                let (_, frames, looping, layers, events) = DEFAULTS[i];
                ClipInfo {
                    frames,
                    looping,
                    hold_last: matches!(
                        ClipId::ALL[i],
                        ClipId::SadDroop | ClipId::FallBrace | ClipId::LeanToLight | ClipId::Droop
                    ),
                    layers: Layers::parse(layers),
                    events: events
                        .iter()
                        .filter_map(|&(name, frame)| Some((Event::from_name(name)?, frame)))
                        .collect(),
                    gait_speed: GAITS
                        .iter()
                        .find(|(clip, _)| clip.index() == i)
                        .map(|&(_, speed)| speed),
                }
            }),
            simulation_owned: [
                "antenna_02",
                "antenna_03",
                "antenna_04",
                "antenna_loop",
                "cheek_L",
                "cheek_R",
                "film_center",
            ]
            .map(String::from)
            .to_vec(),
            tails: BTreeMap::new(),
            walk_speed: 0.25,
            squash_limits: (0.72, 1.35),
            hole_counter: 0.35,
            eye_counter: 0.5,
            rigid: false,
            roll_radius: ROLL_RADIUS,
            tail: None,
            stem: None,
            own: Vec::new(),
            light: None,
            shades: None,
            arms: None,
        }
    }
}

/// The jelly's roll radius, meters, the default.
pub const ROLL_RADIUS: f32 = 0.33;

#[derive(Deserialize, Default)]
#[serde(default)]
struct File {
    fps: Option<f32>,
    clips: Vec<FileClip>,
    simulation_owned_bones: Option<Vec<String>>,
    simulation_owned: Option<Vec<String>>,
    bones: Vec<FileBone>,
    walk: Option<FileWalk>,
    squash: Option<FileSquash>,
    rigid: Option<Value>,
    roll: Option<FileRoll>,
    footprint: Option<FileFootprint>,
    gaits: BTreeMap<String, FileWalk>,
    tail: Option<FileTail>,
    stem: Option<FileTail>,
    light_lean: Option<FileLightLean>,
    leaves: Option<FileLeaves>,
    arms: Option<FileArms>,
    glasses: Option<FileGlasses>,
    brows: Option<FileBrows>,
}

/// Blender space (Z up, -Y toward the viewer), as `melow_clips.glasses`
/// keys them.
#[derive(Deserialize, Default)]
#[serde(default)]
struct FileGlasses {
    bone: String,
    pivot: Option<[f32; 3]>,
    lowered: Option<FileLowered>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileLowered {
    rot_deg_world_x: f32,
    slide_centre: Option<[f32; 3]>,
    forward_m: f32,
    down_m: f32,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileArms {
    chains: Vec<[String; 3]>,
    body: Option<FileBody>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileBrows {
    bones: Vec<String>,
    raise_m: f32,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileBody {
    centre_gltf: Option<[f32; 3]>,
    radii_gltf: Option<[f32; 3]>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileLightLean {
    across_deg: BTreeMap<String, f32>,
    up_deg: BTreeMap<String, f32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileLeaves {
    each: BTreeMap<String, FileLeaf>,
    poses: BTreeMap<String, BTreeMap<String, FilePose>>,
    share: FileShare,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileLeaf {
    bones: Vec<String>,
    lift_axis_gltf: Option<[f32; 3]>,
    swing_axis_gltf: Option<[f32; 3]>,
    roll_axis_gltf: Option<[f32; 3]>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FilePose {
    lift: f32,
    swing: f32,
    roll: f32,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileShare {
    petiole: Option<[f32; 3]>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileTail {
    bones: Vec<String>,
    /// A stem's leaf, swayed after its bones.
    leaf: Option<String>,
    secondary: Option<FileTailSpring>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileTailSpring {
    freq_hz: Option<f32>,
    damping: Option<f32>,
    phase_step_rad: Option<f32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileRoll {
    radius_m: Option<f32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileFootprint {
    roll_radius: Option<f32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileClip {
    name: String,
    frames: Option<u32>,
    #[serde(rename = "loop")]
    looping: Option<bool>,
    hold_last_frame: Option<bool>,
    layers: Value,
    events: BTreeMap<String, Value>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileBone {
    name: String,
    tail: Option<[f32; 3]>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileWalk {
    speed_m_s: Option<f32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileSquash {
    limits: Option<[f32; 2]>,
    hole_counter_fraction: Option<f32>,
    eye_counter_fraction: Option<f32>,
}

impl Meta {
    /// The file at `path`, over the documented defaults.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let file: File = serde_json::from_str(text).map_err(|e| format!("bad meta JSON: {e}"))?;
        let mut meta = Self::default();
        if let Some(fps) = file.fps.filter(|fps| fps.is_finite() && *fps > 0.0) {
            meta.fps = fps;
        }
        for clip in &file.clips {
            let id = match ClipId::from_name(&clip.name) {
                Some(id) => id,
                None if clip.name.is_empty() || meta.own.contains(&clip.name) => continue,
                None => match ClipId::OWN.get(meta.own.len()) {
                    Some(&slot) => {
                        meta.own.push(clip.name.clone());
                        slot
                    }
                    None => continue,
                },
            };
            let info = &mut meta.clips[id.index()];
            if let Some(frames) = clip.frames {
                info.frames = frames;
            }
            if let Some(looping) = clip.looping {
                info.looping = looping;
            }
            if let Some(hold) = clip.hold_last_frame {
                info.hold_last = hold;
            }
            if let Some(layers) = Layers::from_value(&clip.layers) {
                info.layers = layers;
            }
            if !clip.events.is_empty() {
                let mut events: Vec<(Event, f32)> = clip
                    .events
                    .iter()
                    .filter_map(|(name, frame)| {
                        Some((Event::from_name(name)?, frame.as_f64()? as f32))
                    })
                    .collect();
                events.sort_by(|a, b| a.1.total_cmp(&b.1));
                info.events = events;
            }
        }
        if let Some(bones) = file.simulation_owned_bones.or(file.simulation_owned) {
            meta.simulation_owned = bones;
        }
        for bone in &file.bones {
            if let Some([x, y, z]) = bone.tail {
                // Blender (x, y, z) is glTF (x, z, -y).
                meta.tails
                    .insert(bone.name.clone(), glam::Vec3::new(x, z, -y));
            }
        }
        if let Some(speed) = file.walk.and_then(|w| w.speed_m_s)
            && speed.is_finite()
            && speed > 0.0
        {
            meta.walk_speed = speed;
        }
        if let Some(squash) = file.squash {
            if let Some([low, high]) = squash.limits
                && low.is_finite()
                && high.is_finite()
                && 0.0 < low
                && low < 1.0
                && high > 1.0
            {
                meta.squash_limits = (low, high);
            }
            if let Some(hole) = squash.hole_counter_fraction {
                meta.hole_counter = hole.clamp(0.0, 1.0);
            }
            if let Some(eye) = squash.eye_counter_fraction {
                meta.eye_counter = eye.clamp(0.0, 1.0);
            }
        }
        meta.rigid = file.rigid.is_some_and(|rigid| !rigid.is_null());
        let radius = file
            .roll
            .and_then(|roll| roll.radius_m)
            .or(file.footprint.and_then(|f| f.roll_radius));
        if let Some(radius) = radius.filter(|r| r.is_finite() && *r > 0.05 && *r < 2.0) {
            meta.roll_radius = radius;
        }
        for (name, gait) in &file.gaits {
            if let (Some(id), Some(speed)) = (ClipId::from_name(name), gait.speed_m_s)
                && id != ClipId::WalkWaddle
                && speed.is_finite()
                && speed > 0.0
            {
                meta.clips[id.index()].gait_speed = Some(speed);
            }
        }
        let chain = |tail: FileTail, hz: f32, damping: f32| {
            let spring = tail.secondary.unwrap_or_default();
            let positive = |v: Option<f32>, default: f32| {
                v.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(default)
            };
            Tail {
                bones: tail.bones.into_iter().chain(tail.leaf).collect(),
                hz: positive(spring.freq_hz, hz),
                damping: positive(spring.damping, damping).min(1.0),
                phase_step: spring
                    .phase_step_rad
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.9),
            }
        };
        if let Some(tail) = file.tail.filter(|tail| !tail.bones.is_empty()) {
            meta.tail = Some(chain(tail, 2.6, 0.32));
        }
        if let Some(stem) = file.stem.filter(|stem| !stem.bones.is_empty()) {
            meta.stem = Some(chain(stem, 3.4, 0.30));
        }
        if let Some(arms) = file.arms.filter(|arms| !arms.chains.is_empty()) {
            let body = arms.body.and_then(|b| {
                let centre = glam::Vec3::from(b.centre_gltf?);
                let radii = glam::Vec3::from(b.radii_gltf?);
                (centre.is_finite() && radii.is_finite() && radii.min_element() > 0.01)
                    .then_some((centre, radii))
            });
            meta.arms = Some(Arms {
                chains: arms.chains,
                body,
            });
        }
        if let Some(lean) = file.light_lean {
            meta.light = Some(light_lean(lean, file.leaves.unwrap_or_default()));
        }
        if let Some(glasses) = file.glasses {
            meta.shades = shades(glasses, file.brows.unwrap_or_default());
        }
        Ok(meta)
    }

    pub fn clip(&self, id: ClipId) -> &ClipInfo {
        &self.clips[id.index()]
    }

    /// The clip called `name`: one the engine knows, else one of the
    /// kind's own in its slot.
    pub fn find(&self, name: &str) -> Option<ClipId> {
        ClipId::from_name(name).or_else(|| {
            let i = self.own.iter().position(|own| own == name)?;
            ClipId::OWN.get(i).copied()
        })
    }

    /// The name of `id` in the asset: a slot's is its own clip's.
    pub fn name_of(&self, id: ClipId) -> &str {
        match ClipId::OWN.iter().position(|&slot| slot == id) {
            Some(i) => self.own.get(i).map_or("", String::as_str),
            None => id.name(),
        }
    }
}

/// A plant's lean from its meta's `light_lean` and `leaves`: a finite
/// axis of some length, else that leaf (or that lift) is left out.
/// The glasses lowered all the way as `melow_clips.glasses_offset(1)`
/// keys them: turned about world X round the slide centre (inside the
/// melon), slid straight down and toward the viewer; in creature axes.
fn shades(glasses: FileGlasses, brows: FileBrows) -> Option<Shades> {
    let lowered = glasses.lowered?;
    let (pivot, centre) = (glasses.pivot?, lowered.slide_centre?);
    if glasses.bone.is_empty() {
        return None;
    }
    let turn = lowered.rot_deg_world_x.to_radians();
    let (sin, cos) = turn.sin_cos();
    let (y, z) = (pivot[1] - centre[1], pivot[2] - centre[2]);
    // Blender (x, y, z): the turn's move of the pivot, then the slides.
    let moved = [
        0.0,
        y * cos - z * sin - y - lowered.forward_m,
        y * sin + z * cos - z - lowered.down_m,
    ];
    // Blender (x, y, z) is glTF (x, z, -y).
    let shift = glam::Vec3::new(moved[0], moved[2], -moved[1]);
    let up = brows.raise_m.max(0.0);
    let shades = Shades {
        bone: glasses.bone,
        turn,
        shift,
        brows: brows.bones,
        brow_up: glam::Vec3::new(0.0, up, -BROW_BACK * up),
    };
    (shades.turn.is_finite() && shades.shift.is_finite() && shades.brow_up.is_finite())
        .then_some(shades)
}

fn light_lean(lean: FileLightLean, leaves: FileLeaves) -> LightLean {
    let axis = |a: Option<[f32; 3]>| {
        a.map(glam::Vec3::from)
            .filter(|v| v.is_finite() && v.length() > 0.5)
            .map(glam::Vec3::normalize)
    };
    let finite = |deg: &f32| deg.is_finite() && deg.abs() < 90.0;
    let mut out = LightLean {
        across: lean
            .across_deg
            .into_iter()
            .filter(|(_, deg)| finite(deg))
            .collect(),
        petiole_share: leaves
            .share
            .petiole
            .map(glam::Vec3::from)
            .filter(|v| v.is_finite())
            .unwrap_or(glam::Vec3::splat(0.5))
            .clamp(glam::Vec3::ZERO, glam::Vec3::ONE),
        ..LightLean::default()
    };
    let droop = leaves.poses.get("droop");
    for (name, leaf) in &leaves.each {
        let (Some(lift), Some(swing), Some(roll)) = (
            axis(leaf.lift_axis_gltf),
            axis(leaf.swing_axis_gltf),
            axis(leaf.roll_axis_gltf),
        ) else {
            continue;
        };
        let [petiole, blade] = match leaf.bones.as_slice() {
            [petiole, blade, ..] => [petiole.clone(), blade.clone()],
            _ => continue,
        };
        if let Some(&deg) = lean.up_deg.get(&petiole).filter(|d| finite(d)) {
            out.up.push((petiole.clone(), deg, lift));
        }
        let pose = droop.and_then(|pose| pose.get(name));
        out.droop.push(pose.map_or(glam::Vec3::ZERO, |p| {
            glam::Vec3::new(p.lift, p.swing, p.roll)
        }));
        out.leaves.push(Leaf {
            petiole,
            blade,
            lift,
            swing,
            roll,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_clip_has_a_name_and_comes_back_from_it() {
        for id in ClipId::ALL.into_iter().filter(|id| !id.is_own()) {
            assert_eq!(ClipId::from_name(id.name()), Some(id));
        }
        assert_eq!(ClipId::from_name("nope"), None);
        // A slot is never found by its stand-in name.
        assert!(
            ClipId::OWN
                .iter()
                .all(|&id| id.is_own() && ClipId::from_name(id.name()).is_none())
        );
        assert_eq!(ClipId::OWN.len() + 167, CLIPS);
    }

    #[test]
    fn a_kinds_own_clips_take_the_slots_in_its_metas_order() {
        let meta = Meta::parse(
            r#"{"clips": [
                {"name": "idle_breathe", "frames": 91},
                {"name": "ball_spin", "frames": 48, "events": {"grab": 6, "bat": 30}},
                {"name": "ball_header", "frames": 40, "loop": false},
                {"name": "ball_spin", "frames": 12}
            ]}"#,
        )
        .unwrap();
        assert_eq!(meta.own, ["ball_spin", "ball_header"]);
        assert_eq!(meta.find("ball_spin"), Some(ClipId::Own0));
        assert_eq!(meta.find("ball_header"), Some(ClipId::Own1));
        assert_eq!(meta.find("idle_breathe"), Some(ClipId::IdleBreathe));
        assert_eq!(meta.find("ball_kick"), None);
        assert_eq!(meta.name_of(ClipId::Own1), "ball_header");
        assert_eq!(meta.name_of(ClipId::Own2), "");
        assert_eq!(meta.name_of(ClipId::Shaka), "shaka");
        let spin = meta.clip(ClipId::Own0);
        assert_eq!(spin.frames, 48);
        assert_eq!(spin.events, [(Event::Bat, 30.0)]);
        assert_eq!(meta.clip(ClipId::IdleBreathe).frames, 91);
        // The jelly's has none.
        assert!(Meta::default().own.is_empty());
    }

    #[test]
    fn layers_parse_strings_and_lists() {
        let l = Layers::parse("L S Q F B");
        assert!(l.has(Layers::L) && l.has(Layers::B) && !l.has(Layers::M));
        assert_eq!(Layers::parse("L(slow) B"), Layers(Layers::L | Layers::B));
        let list = Layers::from_value(&serde_json::json!(["S", "Q"])).unwrap();
        assert_eq!(list, Layers(Layers::S | Layers::Q));
    }

    #[test]
    fn a_dance_is_a_whole_phrase() {
        let dance = ClipId::DanceLoop;
        for frames in [30, 60, 120, 240] {
            assert!(dance.keeps_length(frames, 30), "{frames}");
        }
        for frames in [0, 15, 45, 90, 225, 480] {
            assert!(!dance.keeps_length(frames, 30), "{frames}");
        }
        assert!(ClipId::IdleBreathe.keeps_length(90, 90));
        assert!(!ClipId::IdleBreathe.keeps_length(240, 90));
    }

    #[test]
    fn defaults_follow_the_reference() {
        let meta = Meta::default();
        assert!(meta.clip(ClipId::IdleBreathe).looping);
        assert!(!meta.clip(ClipId::LandBounce).looping);
        assert!(meta.clip(ClipId::SadDroop).hold_last);
        let knocks = &meta.clip(ClipId::NudgeKnock).events;
        assert_eq!(knocks, &[(Event::Knock, 15.0), (Event::Knock, 19.0)]);
        assert_eq!(meta.simulation_owned.len(), 7);
    }

    #[test]
    fn the_file_overrides_what_it_says_and_keeps_the_rest() {
        let meta = Meta::parse(
            r#"{"version": 1, "fps": 30, "future": {"x": 1},
                "clips": [{"name": "dizzy", "frames": 50, "loop": true, "priority": 2,
                           "layers": ["S"], "events": {"shake_2": 10}},
                          {"name": "unknown_clip", "frames": 3}],
                "bones": [{"name": "antenna_loop", "tail": [0, 0, 1.0]}],
                "squash": {"limits": [0.8, 1.2]}}"#,
        )
        .unwrap();
        let dizzy = meta.clip(ClipId::Dizzy);
        assert_eq!((dizzy.frames, dizzy.looping), (50, true));
        assert_eq!(dizzy.layers, Layers(Layers::S));
        assert_eq!(dizzy.events, vec![(Event::Shake, 10.0)]);
        assert_eq!(meta.clip(ClipId::WalkWaddle).frames, 24);
        assert_eq!(meta.tails["antenna_loop"], glam::Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(meta.squash_limits, (0.8, 1.2));
        assert!(Meta::parse("not json").is_err());
    }

    #[test]
    fn the_built_creatures_meta_reads() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/jelly/jelly.meta.json");
        if !path.is_file() {
            return;
        }
        let meta = Meta::load(&path).unwrap();
        assert_eq!(meta.fps, 30.0);
        assert!(meta.clip(ClipId::SadDroop).hold_last);
        assert!(meta.tails.contains_key("antenna_loop"));
        assert!(
            meta.clip(ClipId::ChaseHoopJump)
                .events
                .iter()
                .any(|e| e.0 == Event::ThroughHoop)
        );
        // The built asset and the table agree on every clip.
        let table = Meta::default();
        for id in ClipId::ALL {
            let (built, documented) = (meta.clip(id), table.clip(id));
            assert!(
                id.keeps_length(built.frames, documented.frames),
                "{}: {}",
                id.name(),
                built.frames
            );
            assert_eq!(built.looping, documented.looping, "{}", id.name());
            assert_eq!(built.layers, documented.layers, "{}", id.name());
        }
    }

    #[test]
    fn the_caillous_meta_reads() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/creatures/caillou/caillou.meta.json");
        if !path.is_file() {
            return;
        }
        let meta = Meta::load(&path).unwrap();
        assert!(meta.rigid);
        assert_eq!(meta.squash_limits, (0.97, 1.03));
        assert_eq!((meta.hole_counter, meta.eye_counter), (0.0, 0.0));
        assert!(meta.simulation_owned.is_empty());
        assert!((meta.roll_radius - 0.30).abs() < 1e-6);
        // The built asset and the table agree on every clip, its own too (the
        // slots hold its play's clips, docs/caillou.md, "Its play").
        let table = Meta::default();
        for id in ClipId::ALL.into_iter().filter(|id| !id.is_own()) {
            let (built, documented) = (meta.clip(id), table.clip(id));
            assert!(
                id.keeps_length(built.frames, documented.frames),
                "{}: {}",
                id.name(),
                built.frames
            );
            assert_eq!(built.looping, documented.looping, "{}", id.name());
            assert_eq!(built.layers, documented.layers, "{}", id.name());
        }
        let sorted = |events: &[(Event, f32)]| {
            let mut events: Vec<_> = events.iter().map(|(e, t)| (*t, format!("{e:?}"))).collect();
            events.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            events
        };
        for id in ClipId::ALL
            .into_iter()
            .filter(|id| !id.shared() && !id.is_own())
        {
            let (built, documented) = (&meta.clip(id).events, &table.clip(id).events);
            assert_eq!(sorted(built), sorted(documented), "{}", id.name());
        }
        let pats = meta.clip(ClipId::DustOff).events.iter();
        assert_eq!(pats.filter(|e| e.0 == Event::Pat).count(), 3);
        let jelly = Meta::default();
        assert!(!jelly.rigid);
        assert_eq!(jelly.roll_radius, ROLL_RADIUS);
    }

    #[test]
    fn the_tiggys_meta_reads() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/tiggy/tiggy.meta.json");
        if !path.is_file() {
            return;
        }
        let meta = Meta::load(&path).unwrap();
        assert!(!meta.rigid);
        assert_eq!(meta.squash_limits, (0.86, 1.14));
        assert!(meta.simulation_owned.is_empty());
        assert!((meta.roll_radius - 0.32).abs() < 1e-6);
        assert!((meta.walk_speed - 0.25).abs() < 1e-6);
        // The built asset and the table agree on every clip, its own too
        // (its play's clips in the slots, tests/tiggy_asset.rs).
        let table = Meta::default();
        for id in ClipId::ALL.into_iter().filter(|id| !id.is_own()) {
            let (built, documented) = (meta.clip(id), table.clip(id));
            assert!(
                id.keeps_length(built.frames, documented.frames),
                "{}: {}",
                id.name(),
                built.frames
            );
            assert_eq!(built.looping, documented.looping, "{}", id.name());
            assert_eq!(built.layers, documented.layers, "{}", id.name());
            assert_eq!(built.gait_speed, documented.gait_speed, "{}", id.name());
        }
        let sorted = |events: &[(Event, f32)]| {
            let mut events: Vec<_> = events.iter().map(|(e, t)| (*t, format!("{e:?}"))).collect();
            events.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            events
        };
        let own = ClipId::ALL
            .into_iter()
            .filter(|id| id.index() >= ClipId::StalkCrouch.index() && !id.is_own());
        for id in own {
            let (built, documented) = (&meta.clip(id).events, &table.clip(id).events);
            assert_eq!(sorted(built), sorted(documented), "{}", id.name());
        }
        assert!(meta.clip(ClipId::FallBrace).hold_last);
        let snores = meta.clip(ClipId::SleepLoop).events.iter();
        assert_eq!(snores.filter(|e| e.0 == Event::Snore).count(), 2);
        let tail = meta.tail.expect("its tail");
        assert_eq!(tail.bones.len(), 5);
        assert_eq!(tail.bones[0], "tail_01");
        assert!((tail.hz - 2.6).abs() < 1e-6 && (tail.damping - 0.32).abs() < 1e-6);
        assert!((tail.phase_step - 0.9).abs() < 1e-6);
        assert_eq!(Meta::default().tail, None);
    }

    #[test]
    fn every_antic_lasts_as_long_as_its_clip() {
        use crate::creature::scene::Antic;
        let meta = Meta::default();
        let all = Antic::IDLE.iter().copied().chain([Antic::Tada]);
        for antic in all {
            let clip = super::super::director::antic_clip(antic);
            let seconds = meta.clip(clip).frames as f64 / f64::from(meta.fps);
            assert!((seconds - antic.seconds()).abs() < 1e-9, "{antic:?}");
            // A kind's own act for it lasts as long.
            let owns = super::super::director::OWN_ANTICS.iter();
            for &(_, own) in owns.filter(|(a, _)| *a == antic) {
                let seconds = meta.clip(own).frames as f64 / f64::from(meta.fps);
                assert!((seconds - antic.seconds()).abs() < 1e-9, "{own:?}");
            }
        }
    }

    #[test]
    fn the_melows_meta_reads() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/melow/melow.meta.json");
        if !path.is_file() {
            return;
        }
        let meta = Meta::load(&path).unwrap();
        assert!(!meta.rigid);
        assert_eq!(meta.squash_limits, (0.88, 1.12));
        assert!(meta.simulation_owned.is_empty());
        assert!((meta.roll_radius - 0.31).abs() < 1e-6);
        // Its stroll: two steps of 0.12 m a 24-frame loop.
        assert!((meta.walk_speed - 0.3).abs() < 1e-6);
        // The built asset and the table agree on every clip, its own too
        // (not the slots of its play's clips: their lengths are its own).
        let table = Meta::default();
        for id in ClipId::ALL.into_iter().filter(|id| !id.is_own()) {
            let (built, documented) = (meta.clip(id), table.clip(id));
            assert!(
                id.keeps_length(built.frames, documented.frames),
                "{}: {}",
                id.name(),
                built.frames
            );
            assert_eq!(built.looping, documented.looping, "{}", id.name());
            assert_eq!(built.layers, documented.layers, "{}", id.name());
            assert_eq!(built.gait_speed, documented.gait_speed, "{}", id.name());
        }
        let sorted = |events: &[(Event, f32)]| {
            let mut events: Vec<_> = events.iter().map(|(e, t)| (*t, format!("{e:?}"))).collect();
            events.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            events
        };
        let own = ClipId::ALL
            .into_iter()
            .filter(|id| id.index() >= ClipId::WalkStart.index() && !id.is_own());
        for id in own {
            let (built, documented) = (&meta.clip(id).events, &table.clip(id).events);
            assert_eq!(sorted(built), sorted(documented), "{}", id.name());
        }
        assert!(meta.clip(ClipId::FallBrace).hold_last);
        let tings = meta.clip(ClipId::LandCool).events.iter();
        assert_eq!(tings.filter(|e| e.0 == Event::Ting).count(), 1);
        // No tail; its stem, its leaf last, sways on the meta's spring.
        assert_eq!(meta.tail, None);
        let stem = meta.stem.expect("its stem");
        assert_eq!(stem.bones, ["stem_01", "stem_02", "stem_03", "leaf"]);
        assert!((stem.hz - 3.4).abs() < 1e-6 && (stem.damping - 0.3).abs() < 1e-6);
        assert_eq!(Meta::default().stem, None);
    }
}
