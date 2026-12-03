//! The clip graph: which clip the body plays for what the behaviour does
//! (the base), and which reaction plays over it (the overlay).
//!
//! The base is a small state machine. Physics wins at once (picked up,
//! falling, clinging); everything else respects clip ends: a landing plays
//! out, a fidget finishes its glance, a walk stops on a foot-down phase, and
//! sleep is entered and left through `sleep_enter` (backwards at 1.5x to
//! wake). At rest the clip follows the mood (thinking, music, a call, focus,
//! petting), and an idle creature fidgets every 20 to 60 seconds so it never
//! looks looped.
//!
//! A kind's own clips (Caillou's, docs/caillou.md) take over where its asset
//! has them, and only then (`Library::has`). Among its fidgets every kind
//! has idle scenes of its own (`IDLES`): half of its fidgets, each scene
//! once before any again, never the same twice in a row. A caillou tucks in before a roll and
//! pops out after it, stumbles now and then on a long walk, lands heavy and
//! dusts itself off, panics when carried fast, stirs in its sleep, blushes
//! when petted and glows after, polishes a crystal or rocks onto its back
//! when idle, plays shy with a pointer that lingers: a peek, its face
//! hidden, then a dared touch, takes turns in two antic slots with acts of
//! its own (a juggle, a roll for fun), and glances at its wrist when a
//! meeting is near.
//!
//! A tiggy (docs/tiggy.md, "In the app") walks upright and gallops on all
//! fours in a hurry, where the jelly rolls: it drops onto its front paws,
//! bounds, and rises back onto its hind legs as it slows down, or skids to
//! a stop and gets up; it struts when pleased and prowls round a pointer near it, stalks a
//! jiggled pointer belly low, wiggles its rear and pounces, lands on its
//! feet in a superhero pose (and now and then overdoes it), plays it cool
//! when held and flails when carried fast, curls up in its sleep, wakes
//! its own way, yawns big when sleepy, grooms among its fidgets, takes
//! turns in six antic slots with acts of its own (a cat stretch, a flex, a
//! tiny roar, a strut lap, a tail chase, a pebble knocked off), swats at
//! the pointer it hunts when it is in reach of a paw, and glances at its
//! wrist when a meeting is near.
//!
//! A melow (docs/melow.md, "In the app") strolls where the jelly walks,
//! nonchalant: it shrugs into its first step from a standstill, strolls
//! (its walk, at the pace of its travel), jogs easy where the jelly would
//! roll, turns round with an easy pivot, and settles onto one hip as it
//! stops. Held it puts its hands
//! behind its head and grabs its glasses only when spun fast, lands a
//! hard fall cool, lounges and stirs in its sleep, wakes its own way,
//! yawns into a stretch, flicks its leaf after a petting, starts a slow
//! dance when the music starts, has rare lounging scenes among its fidgets
//! (hands behind its head, a sunbathe), plays with a pointer that rests
//! near it (finger guns, a shaka, a lazy high five where its hand can
//! reach), takes turns in nine antic slots with acts of its own (a cool
//! yawn and stretch, a shaka, a snap and a nod, a moonwalk lap, a leaf
//! flick, a slow dance, an air guitar, a sip of juice, a look over its
//! glasses), says a remark its own way (a glance at its bubble over its
//! glasses, a nod and a point), and glances at its wrist when a meeting is
//! near.
//!
//! A sprig (docs/sprig.md, "In the app") waddles where the jelly walks
//! (its walk's slots are a melow's) and never rolls: in a hurry it
//! waddles fast. Held it hugs its pot's rim, a long fall it rides under
//! its leaves spread as a parachute, a hard landing plops it on its feet
//! with a pat of its soil, let go it shakes its leaves out once it has
//! landed, its leaves fold tighter in its sleep, it takes
//! turns in nine antic slots with acts of its own (a plant's morning
//! stretch, a sneeze of pollen, its leaves shaken out, a wave of a whole
//! leaf, counting its leaves, a dance in a breeze, a ladybug only it sees,
//! a soak in the sun, a proud little bloom), shakes its leaves out after a
//! petting, turns to a pointer that rests near it on its sunny side and
//! basks in it, its eyes closed, as long as it stays, high fives a pointer
//! resting by its leaf and hops up to one over its bud, perks up when the
//! pointer comes back after it was left alone a long while (the engine
//! droops its leaves meanwhile, `light`), points its leaf at its bubble
//! when it says a remark, reads a meeting soon off its leaves as off a
//! clock's hands, and blooms when a task is done.
//!
//! Reactions play on the overlay, on their own clock from when they start
//! so a clip longer than its stage time still ends cleanly; over the whole
//! body at rest, over the upper body while it walks, on the face alone while
//! it flies, hangs or rolls, and not at all in its sleep.

use crate::creature::reaction::Reaction;
use crate::creature::scene::{Antic, HideEdge, HidePhase, Mood, SceneActivity, SceneHide};

use super::meta::ClipId;
use super::mixer::{Library, Mask, Mixer, Play, Track};
use super::rng::Rng;

/// What the body does, each with its clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Rest(Rest),
    Fidget,
    Walk,
    Roll,
    SleepEnter,
    Sleep,
    WakeUp,
    Kick,
    Dangle,
    Fall,
    HopDown,
    SnapDrop,
    Hoop,
    Land,
    Dizzy,
    ClingWall,
    HangTop,
    Eat,
    EatPause,
    Hiccup,
    /// `play_marble`, once each time the behaviour starts a round.
    Play,
    /// A beat of a kind's own play (`creature::play`): its clip once, again
    /// for each new beat (the behaviour's count).
    Beat(ClipId, u32),
    /// An antic, once (`idle_stretch`, `idle_wave`... `come_back_tada`).
    Antic(Antic),
    /// A kind's own act for an antic (Caillou juggles a pebble where the
    /// jelly balances, `own_antic_clip`), once.
    OwnAntic(Antic),
    /// Hiding at a screen edge.
    Hide(HideClip),
    // A kind's own (Caillou's), only where its asset has the clip.
    /// Tucking in before a roll (`roll_start`), popping out after (`roll_stop`).
    RollIn,
    RollOut,
    /// A toe caught mid-walk (`stumble_catch`).
    Stumble,
    /// A hard landing (`land_heavy`), and the pats after it (`dust_off`).
    LandHeavy,
    DustOff,
    /// Carried fast or shaken (`grabbed_panic_loop`).
    Panic,
    /// Stirring in its sleep (`sleep_turn`).
    SleepTurn,
    /// Petted: a blush first (`blush_shy`), a glow after (`happy_glow`).
    Blush,
    Glow,
    /// Shy of a pointer that lingers (`shy_peek`, `shy_hide_loop`,
    /// `dare_touch`).
    Shy(ShyClip),
    /// The floor rushing up at the end of a fall (`fall_brace`).
    Brace,
    // A tiggy's own, only where its asset has the clip.
    /// The gaits: showing off (`strut`), sneaking (`prowl`), in a hurry
    /// on all fours in place of a roll (`gallop`), creeping at a pointer it
    /// hunts (`stalk_crouch`).
    Strut,
    Prowl,
    Gallop,
    Stalk,
    /// Onto all fours from its walk or its rest (`gallop_drop`, ending in
    /// the gallop's [`GALLOP_FROM_DROP`]), back up onto its hind legs as it
    /// slows to a walk (`gallop_rise`, ending in the walk's first frame),
    /// and a skid to a stop from a gallop, then up (`gallop_skid`).
    GallopDrop,
    GallopRise,
    GallopSkid,
    /// Coiled to pounce on the pointer it hunts (`butt_wiggle`), and the
    /// pounce (`pounce`, timed to the leap).
    Wiggle,
    Pounce,
    /// The pounce landed on the pointer it caught (Catch): the proud hold
    /// (`pounce_catch`, from the pounce's landing pose).
    PounceCatch,
    /// A swat at the pointer it hunts, in reach of its paw (`swat`).
    Swat,
    /// A hard landing on its feet (`land_cat`), or overdone (`land_overdo`).
    LandCat,
    Overdo,
    /// A rare idle scene of its own, once (`groom_paw`, `tail_chase`...).
    Scene(ClipId),
    // A melow's own, only where its asset has the clip.
    /// Its stroll (its walk is the jelly's `Walk`): the shrug into its
    /// first step from a standstill (`walk_start`), the easy jog in a
    /// hurry (`jog`), a turn round with an easy pivot (`walk_turn`), the
    /// settle onto one hip as it stops (`walk_stop`, or `walk_stop_right`
    /// from its right foot down).
    WalkStart,
    Jog,
    WalkTurn,
    WalkStop,
    WalkStopRight,
    /// A hard landing taken cool (`land_cool`).
    LandCool,
    // A sprig's own, only where its asset has the clip.
    /// A long fall under its leaves spread wide (`parachute_fall`).
    Parachute,
    /// A hard landing on its feet with a plop (`plop_land`).
    Plop,
}

/// A kind's idle (docs/animations.md, "At rest"): its scenes among its
/// fidgets, and how its other fidgets go.
struct Idle {
    /// Its idle scenes, each with its weight in their draw.
    scenes: &'static [(ClipId, f32)],
    /// Of its fidgets that are no scene, the share of look rounds, then of
    /// film bubbles (the jelly's window); a scratch or a shift the rest.
    look: f32,
    film: f32,
}

/// The idle scenes left out with Reduce Motion: a hop off the floor, a
/// shake or a jolt, a flash. The others are gentle.
const LIVELY_SCENES: [ClipId; 6] = [
    ClipId::AntennaPropeller,
    ClipId::CrabHop,
    ClipId::IdleGrowthSpurt,
    ClipId::IdleRumbleBlame,
    ClipId::JiggleStartle,
    ClipId::MeltPuddle,
];

/// The share of a kind's fidgets that are one of its idle scenes, when its
/// asset has any.
const SCENE_SHARE: f32 = 0.5;

/// The jelly's idle (docs/creature.md, "Idle"), also a kind's whose asset
/// has none of the scenes below: its film bubbles a little rarer than its
/// look rounds, since it pokes a film of its own in `film_poke`.
const JELLY_IDLE: Idle = Idle {
    scenes: &[
        (ClipId::FilmPoke, 1.0),
        (ClipId::SpeckCatch, 1.0),
        (ClipId::AntennaPropeller, 0.8),
        (ClipId::FrecklePiano, 0.8),
        (ClipId::MeltPuddle, 1.0),
        (ClipId::JiggleStartle, 1.0),
    ],
    look: 0.4,
    film: 0.2,
};

/// Every other kind's idle, the first whose asset has one of its scenes
/// (docs/caillou.md, docs/melow.md, docs/sprig.md, docs/tiggy.md, "In the
/// app"). Their bigger scenes are antics (`OWN_ANTICS`), rare and each
/// with its own cooldown.
const IDLES: [Idle; 5] = [
    JELLY_IDLE,
    Idle {
        scenes: &[
            (ClipId::IdlePolish, 1.0),
            (ClipId::IdleRockBack, 1.0),
            (ClipId::IdleCrystalCount, 1.0),
            (ClipId::IdleNodOff, 1.0),
            (ClipId::IdleRumbleBlame, 1.0),
            (ClipId::IdleWaveMistake, 1.0),
            (ClipId::IdleGrowthSpurt, 1.0),
            (ClipId::IdleJustARock, 1.0),
        ],
        look: 0.35,
        film: 0.0,
    },
    Idle {
        scenes: &[
            (ClipId::HandsBehindHead, 1.0),
            (ClipId::Sunbathe, 0.6),
            (ClipId::ShadesPolish, 1.0),
            (ClipId::BellyBongos, 1.0),
            (ClipId::DozeCatch, 1.0),
            (ClipId::AirCoinFlip, 1.0),
            (ClipId::NailBuff, 1.0),
            (ClipId::CloudGaze, 1.0),
        ],
        look: 0.3,
        film: 0.0,
    },
    Idle {
        scenes: &[
            (ClipId::LeafShake, 1.0),
            (ClipId::StemTwirl, 1.0),
            (ClipId::LeafFlop, 1.0),
            (ClipId::SoilCheck, 1.0),
            (ClipId::LeafFan, 1.0),
            (ClipId::BudSniff, 1.0),
            (ClipId::RootWiggle, 1.0),
            (ClipId::LeafPolish, 1.0),
        ],
        look: 0.3,
        film: 0.0,
    },
    Idle {
        scenes: &[
            (ClipId::GroomPaw, 1.0),
            (ClipId::SnubTurn, 1.0),
            (ClipId::SniffStink, 1.0),
            (ClipId::CrabHop, 0.8),
            (ClipId::KneadBiscuits, 1.0),
            (ClipId::FlySnap, 1.0),
            (ClipId::LoafDoze, 0.8),
            (ClipId::TailScold, 1.0),
        ],
        look: 0.3,
        film: 0.0,
    },
];

/// The idle scenes the kind whose asset is `library` plays, in its table's
/// order (the reel shows them one after another).
pub(super) fn idle_scenes(library: &Library) -> impl Iterator<Item = ClipId> + '_ {
    idle_of(library)
        .scenes
        .iter()
        .map(|&(clip, _)| clip)
        .filter(|&clip| library.has(clip))
}

/// The idle of the kind whose asset has its scenes.
fn idle_of(library: &Library) -> &'static Idle {
    IDLES
        .iter()
        .find(|idle| idle.scenes.iter().any(|&(clip, _)| library.has(clip)))
        .unwrap_or(&JELLY_IDLE)
}

/// The clip of a kind's own wake, if it has one (Caillou's shy one,
/// Tiggy's): it plays as made, with no stretch after it.
pub fn own_wake(library: &Library) -> Option<ClipId> {
    [ClipId::WakeShy, ClipId::WakeUp]
        .into_iter()
        .find(|&clip| library.has(clip))
}

/// How fast (m/s) it must be carried to panic: a kind that plays it cool
/// when held keeps its cool longer.
fn panic_speed(library: &Library) -> f32 {
    if library.has(ClipId::GrabbedCool) || library.has(ClipId::GrabbedChill) {
        COOL_PANIC_SPEED
    } else {
        PANIC_SPEED
    }
}

/// The clip that panics when carried fast, if the kind has one.
fn panic_clip(library: &Library) -> Option<ClipId> {
    [
        ClipId::GrabbedPanicLoop,
        ClipId::GrabbedFlail,
        ClipId::GrabbedSpinGrabGlasses,
    ]
    .into_iter()
    .find(|&clip| library.has(clip))
}

/// The clip that stirs in its sleep, if the kind has one.
fn stir_clip(library: &Library) -> Option<ClipId> {
    [
        ClipId::SleepTurn,
        ClipId::SleepCurl,
        ClipId::SleepLounge,
        ClipId::SleepFold,
    ]
    .into_iter()
    .find(|&clip| library.has(clip))
}

/// The clips that carry it along the ground: their weight turns the body
/// into the way it goes.
/// A melow's stop is one of them too: it turns back to you in the clip,
/// its feet where they stood (docs/melow.md, "Its walk").
/// A tiggy's gallop and its ways in and out of it are among them: its skid
/// turns it back to you in the clip as the travel's yaw lets go.
pub const GAIT_CLIPS: [ClipId; 13] = [
    ClipId::WalkWaddle,
    ClipId::Strut,
    ClipId::Prowl,
    ClipId::Gallop,
    ClipId::GallopDrop,
    ClipId::GallopRise,
    ClipId::GallopSkid,
    ClipId::StalkCrouch,
    ClipId::WalkStart,
    ClipId::Jog,
    ClipId::WalkTurn,
    ClipId::WalkStop,
    ClipId::WalkStopRight,
];

/// The behaviour has it going somewhere.
fn travels(activity: SceneActivity) -> bool {
    matches!(
        activity,
        SceneActivity::Walking
            | SceneActivity::Chasing
            | SceneActivity::Hunting
            | SceneActivity::Rolling
            | SceneActivity::ChasingHoop
    )
}

/// The steps of a shy play with the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShyClip {
    Peek,
    Hide,
    Dare,
}

/// The clips of a hide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HideClip {
    /// Into the floor (`hide_burrow`), and out of it (backwards).
    Burrow,
    PopOut,
    /// Off a side (`hide_dive`), and back (backwards).
    Dive,
    LeapOut,
    /// The peeks (`peek_loop`, `peek_side_loop`).
    Peek,
    PeekSide,
}

/// The clip an antic plays.
pub fn antic_clip(antic: Antic) -> ClipId {
    match antic {
        Antic::Stretch => ClipId::IdleStretch,
        Antic::Wave => ClipId::IdleWave,
        Antic::Sneeze => ClipId::IdleSneeze,
        Antic::PeekAround => ClipId::IdlePeek,
        Antic::Hop => ClipId::IdleHop,
        Antic::Hum => ClipId::IdleHum,
        Antic::Trip => ClipId::IdleTrip,
        Antic::Balance => ClipId::IdleBalance,
        Antic::SlowBlink => ClipId::IdleSlowBlink,
        Antic::CheckTime => ClipId::IdleCheckTime,
        Antic::Tada | Antic::Arrive => ClipId::ComeBackTada,
    }
}

/// The clip of a kind's flourish as it arrives after the welcome
/// (`Antic::Arrive`): Caillou hides behind its mittens, Tiggy overdoes its
/// landing, Melow looks over its glasses, Sprig blooms; the jelly's
/// ta-da otherwise.
pub fn arrive_clip(library: &Library) -> ClipId {
    [
        ClipId::ShyPeek,
        ClipId::LandOverdo,
        ClipId::GlassesPeek,
        ClipId::BloomShow,
    ]
    .into_iter()
    .find(|&clip| library.has(clip))
    .unwrap_or(ClipId::ComeBackTada)
}

/// The kinds' own acts for the antics, each of its antic's length so the
/// behaviour's timing holds: Caillou's (docs/caillou.md, "Antics"), then
/// Tiggy's (docs/tiggy.md, "Its antics"), then Melow's (docs/melow.md, "In
/// the app"), then Sprig's (docs/sprig.md, "In the app"). A kind has at
/// most one per antic.
pub const OWN_ANTICS: [(Antic, ClipId); 26] = [
    (Antic::Balance, ClipId::IdleJuggle),
    (Antic::PeekAround, ClipId::IdleRollFun),
    (Antic::Stretch, ClipId::StretchCat),
    (Antic::Wave, ClipId::Flex),
    (Antic::Sneeze, ClipId::TinyRoar),
    (Antic::PeekAround, ClipId::StrutLap),
    (Antic::Trip, ClipId::TailChase),
    (Antic::Balance, ClipId::KnockOff),
    (Antic::Stretch, ClipId::YawnStretchCool),
    (Antic::Wave, ClipId::Shaka),
    (Antic::Sneeze, ClipId::SnapNod),
    (Antic::PeekAround, ClipId::MoonwalkLap),
    (Antic::Hop, ClipId::LeafFlick),
    (Antic::Hum, ClipId::SlowDance),
    (Antic::Trip, ClipId::AirGuitar),
    (Antic::Balance, ClipId::SipJuice),
    (Antic::SlowBlink, ClipId::GlassesPeek),
    (Antic::Stretch, ClipId::MorningStretch),
    (Antic::Sneeze, ClipId::PollenSneeze),
    (Antic::Hop, ClipId::LeafShake),
    (Antic::Wave, ClipId::LeafWave),
    (Antic::Balance, ClipId::LeafCount),
    (Antic::Hum, ClipId::BreezeSway),
    (Antic::PeekAround, ClipId::LadybugPeek),
    (Antic::SlowBlink, ClipId::SunSoak),
    (Antic::Trip, ClipId::BloomShow),
];

/// A kind's own act for an antic, where its asset has one: it plays every
/// other time the behaviour picks that antic.
pub fn own_antic_clip(antic: Antic, library: &Library) -> Option<ClipId> {
    OWN_ANTICS
        .iter()
        .find(|&&(a, clip)| a == antic && library.has(clip))
        .map(|&(_, clip)| clip)
}

impl HideClip {
    /// The clip a hide plays now.
    pub fn of(hide: &SceneHide) -> HideClip {
        // At the top it hangs upside down: the bottom's peek, turned over.
        let bottom = matches!(hide.edge, HideEdge::Bottom | HideEdge::Top);
        match (hide.phase, bottom) {
            (HidePhase::Leaving, true) => HideClip::Burrow,
            (HidePhase::Leaving, false) => HideClip::Dive,
            (HidePhase::Peeking, true) => HideClip::Peek,
            (HidePhase::Peeking, false) => HideClip::PeekSide,
            (HidePhase::Returning, true) => HideClip::PopOut,
            (HidePhase::Returning, false) => HideClip::LeapOut,
        }
    }
}

/// The resting loops, by mood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Idle,
    Think,
    Dance,
    Quiet,
    Focus,
    Pet,
}

impl Base {
    pub fn clip(self, library: &Library) -> (ClipId, Play) {
        use ClipId::*;
        match self {
            Self::Rest(Rest::Idle) | Self::EatPause => (IdleBreathe, Play::Loop),
            Self::Rest(Rest::Think) => (ThinkLoop, Play::Loop),
            Self::Rest(Rest::Dance) => (DanceLoop, Play::Loop),
            Self::Rest(Rest::Quiet) if library.has(QuietCallLoop) => (QuietCallLoop, Play::Loop),
            // Until quiet_call_loop lands (docs/creature.md).
            Self::Rest(Rest::Quiet) | Self::Rest(Rest::Focus) => (FocusLoop, Play::Loop),
            Self::Rest(Rest::Pet) => (PetLoop, Play::Loop),
            Self::Fidget => (IdleLookaround, Play::Once),
            Self::Walk => (WalkWaddle, Play::Loop),
            Self::Roll => (RollLoop, Play::Loop),
            Self::SleepEnter => (SleepEnter, Play::Once),
            Self::Sleep => (SleepLoop, Play::Loop),
            // A kind that wakes its own way (Caillou: shy), else the sit
            // down played backwards.
            Self::WakeUp => match own_wake(library) {
                Some(clip) => (clip, Play::Once),
                None => (SleepEnter, Play::Reverse),
            },
            Self::Kick => (GrabbedKick, Play::Once),
            // Held, a tiggy plays it cool, a melow chills, a sprig hugs
            // its pot's rim.
            Self::Dangle if library.has(GrabbedCool) => (GrabbedCool, Play::Loop),
            Self::Dangle if library.has(GrabbedChill) => (GrabbedChill, Play::Loop),
            Self::Dangle if library.has(HugRim) => (HugRim, Play::Loop),
            Self::Dangle => (GrabbedDangle, Play::Loop),
            Self::Fall => (FallTumble, Play::Loop),
            Self::HopDown => (WallHopDown, Play::Once),
            Self::SnapDrop => (HangSnapDrop, Play::Once),
            Self::Hoop => (ChaseHoopJump, Play::Once),
            Self::Land => (LandBounce, Play::Once),
            Self::Dizzy => (Dizzy, Play::Once),
            Self::ClingWall => (ClingWallLoop, Play::Loop),
            Self::HangTop => (HangTopLoop, Play::Loop),
            Self::Eat => (EatBerry, Play::Once),
            Self::Hiccup => (SudsHiccup, Play::Once),
            Self::Play => (PlayMarble, Play::Once),
            Self::Beat(clip, _) if library.has(clip) => (clip, Play::Once),
            Self::Beat(..) => (IdleBreathe, Play::Loop),
            Self::Antic(Antic::Arrive) => (arrive_clip(library), Play::Once),
            Self::Antic(antic) => (antic_clip(antic), Play::Once),
            Self::OwnAntic(antic) => (
                own_antic_clip(antic, library).unwrap_or(antic_clip(antic)),
                Play::Once,
            ),
            Self::Hide(HideClip::Burrow) => (HideBurrow, Play::Once),
            Self::Hide(HideClip::PopOut) => (HideBurrow, Play::Reverse),
            Self::Hide(HideClip::Dive) => (HideDive, Play::Once),
            Self::Hide(HideClip::LeapOut) => (HideDive, Play::Reverse),
            Self::Hide(HideClip::Peek) => (PeekLoop, Play::Loop),
            Self::Hide(HideClip::PeekSide) => (PeekSideLoop, Play::Loop),
            Self::RollIn => (RollStart, Play::Once),
            Self::RollOut => (RollStop, Play::Once),
            Self::Stumble => (StumbleCatch, Play::Once),
            Self::LandHeavy => (ClipId::LandHeavy, Play::Once),
            Self::DustOff => (ClipId::DustOff, Play::Once),
            Self::Panic => (panic_clip(library).unwrap_or(GrabbedPanicLoop), Play::Loop),
            Self::SleepTurn => (stir_clip(library).unwrap_or(ClipId::SleepTurn), Play::Once),
            Self::Blush => (BlushShy, Play::Once),
            Self::Glow => (HappyGlow, Play::Once),
            Self::Shy(ShyClip::Peek) => (ShyPeek, Play::Once),
            Self::Shy(ShyClip::Hide) => (ShyHideLoop, Play::Loop),
            Self::Shy(ShyClip::Dare) => (DareTouch, Play::Once),
            Self::Brace => (FallBrace, Play::Once),
            Self::Strut => (ClipId::Strut, Play::Loop),
            Self::Prowl => (ClipId::Prowl, Play::Loop),
            Self::Gallop => (ClipId::Gallop, Play::Loop),
            Self::GallopDrop => (ClipId::GallopDrop, Play::Once),
            Self::GallopRise => (ClipId::GallopRise, Play::Once),
            Self::GallopSkid => (ClipId::GallopSkid, Play::Once),
            Self::Stalk => (StalkCrouch, Play::Loop),
            Self::Wiggle => (ButtWiggle, Play::Loop),
            Self::Pounce => (ClipId::Pounce, Play::Once),
            Self::PounceCatch => (ClipId::PounceCatch, Play::Once),
            Self::Swat => (ClipId::Swat, Play::Once),
            Self::LandCat => (ClipId::LandCat, Play::Once),
            Self::Overdo => (LandOverdo, Play::Once),
            Self::Scene(clip) => (clip, Play::Once),
            Self::WalkStart => (ClipId::WalkStart, Play::Once),
            Self::Jog => (ClipId::Jog, Play::Loop),
            Self::WalkTurn => (ClipId::WalkTurn, Play::Once),
            Self::WalkStop => (ClipId::WalkStop, Play::Once),
            Self::WalkStopRight => (ClipId::WalkStopRight, Play::Once),
            Self::LandCool => (ClipId::LandCool, Play::Once),
            Self::Parachute => (ParachuteFall, Play::Loop),
            Self::Plop => (PlopLand, Play::Once),
        }
    }

    /// One of the clips that carry it along the ground, played at the
    /// pace of its travel.
    pub fn is_gait(self) -> bool {
        matches!(
            self,
            Self::Walk | Self::Strut | Self::Prowl | Self::Gallop | Self::Stalk | Self::Jog
        )
    }

    /// A tiggy on all fours, or on its way down onto them.
    pub fn is_gallop(self) -> bool {
        matches!(self, Self::Gallop | Self::GallopDrop)
    }

    /// A melow's stroll: its first step, its walk or jog, its turn round.
    pub fn is_stroll(self) -> bool {
        matches!(
            self,
            Self::WalkStart | Self::Walk | Self::Jog | Self::WalkTurn
        )
    }

    /// Seconds to crossfade into it: quick in for hits (3 to 5 frames),
    /// softer for settling.
    fn fade_in(self, from: Base) -> f32 {
        match (from, self) {
            (
                _,
                Self::Land
                | Self::LandHeavy
                | Self::LandCat
                | Self::Overdo
                | Self::LandCool
                | Self::Plop,
            ) => 0.05,
            // Its leaves open up over it as the fall goes on.
            (_, Self::Parachute) => 0.3,
            (Self::Plop, _) => 0.35,
            // A melow's stroll: its first step ends in the walk's first
            // frame, its stop starts from it; the jog is entered on a
            // foot-down.
            (_, Self::WalkStart) => 0.2,
            (Self::WalkStart, Self::Walk) => 0.12,
            (Self::WalkStart, Self::Jog) => 0.2,
            (Self::Jog, Self::Walk) | (Self::Walk, Self::Jog) => 0.25,
            // Quick enough to be square to the viewer by the time the
            // facing flips (half its 0.34 s turn), so the flip never shows.
            (_, Self::WalkTurn) => 0.12,
            (Self::WalkTurn, _) => 0.2,
            (_, Self::WalkStop | Self::WalkStopRight) => 0.15,
            (Self::WalkStop | Self::WalkStopRight, _) => 0.4,
            (Self::LandCool, _) => 0.35,
            (_, Self::Pounce) => 0.06,
            (Self::Pounce, Self::PounceCatch) => 0.08,
            (_, Self::Swat) => 0.1,
            (Self::Swat, _) => 0.2,
            (_, Self::Wiggle) => 0.15,
            // A tiggy's gallop: its drop ends in the gallop's own frame,
            // its rise in the walk's first; out of a rise or a skid it is
            // still low, back down at once; low already (creeping, coiled),
            // it bounds off from there.
            (Self::GallopDrop, Self::Gallop) => 0.05,
            (Self::GallopRise, Self::Walk | Self::Strut | Self::Prowl) => 0.1,
            // Off from its crouch, quick, but its tail swung up from round
            // its side over a few frames, not whipped through in one.
            (Self::Stalk | Self::Wiggle, Self::Gallop) => 0.16,
            (_, Self::Gallop) => 0.15,
            // From its rest its feet are where the drop's first frame has
            // them: on the drop's ground at once, so they hold as it sets off.
            (Self::Rest(_), Self::GallopDrop) => 0.05,
            (_, Self::GallopDrop) => 0.12,
            (_, Self::GallopRise) => 0.12,
            (_, Self::GallopSkid) => 0.1,
            (Self::GallopSkid, _) => 0.3,
            (Self::Gallop, Self::Stalk) => 0.25,
            (_, Self::Stalk) => 0.2,
            (_, Self::Scene(_)) => 0.3,
            (Self::Beat(..), Self::Beat(..)) => 0.12,
            (_, Self::Beat(..)) | (Self::Beat(..), _) => 0.2,
            (Self::LandCat | Self::Overdo | Self::Pounce | Self::PounceCatch, _) => 0.35,
            (from, Self::Rest(_)) if from.is_gait() && from != Self::Walk => 0.3,
            (_, Self::Strut | Self::Prowl) => 0.25,
            (_, Self::Brace) => 0.08,
            (Self::Kick, Self::Panic) => 0.2,
            (_, Self::Panic) => 0.12,
            (_, Self::RollIn) => 0.12,
            (Self::Roll, Self::RollOut) => 0.08,
            (_, Self::Stumble) => 0.1,
            (_, Self::SleepTurn) => 0.4,
            (_, Self::DustOff | Self::Blush | Self::Glow) => 0.3,
            (_, Self::Shy(_)) => 0.3,
            (Self::LandHeavy | Self::RollOut, _) => 0.35,
            (_, Self::Kick) => 0.08,
            (_, Self::SnapDrop | Self::HopDown | Self::ClingWall) => 0.08,
            (_, Self::Fall | Self::Hoop | Self::HangTop) => 0.12,
            (_, Self::Dizzy) => 0.15,
            (Self::Kick, Self::Dangle) => 0.35,
            (_, Self::Dangle) => 0.15,
            (_, Self::Roll) => 0.15,
            (Self::Walk, Self::Rest(_)) => 0.3,
            (_, Self::Walk) => 0.25,
            (_, Self::WakeUp) => 0.25,
            (Self::SleepEnter, Self::Sleep) => 0.35,
            (_, Self::SleepEnter) => 0.6,
            (_, Self::Hiccup) => 0.2,
            (_, Self::Play) => 0.2,
            (_, Self::Antic(_) | Self::OwnAntic(_)) => 0.25,
            (_, Self::Hide(HideClip::Burrow | HideClip::Dive)) => 0.15,
            (_, Self::Hide(HideClip::PopOut | HideClip::LeapOut)) => 0.1,
            (_, Self::Hide(_)) => 0.3,
            // The music starts: dancing within half a beat, not a beat
            // and a half later.
            (Self::Rest(_), Self::Rest(Rest::Dance)) => 0.25,
            (Self::Rest(_), Self::Rest(_)) => 0.7,
            (Self::Land | Self::Dizzy, _) => 0.35,
            _ => 0.4,
        }
    }

    /// The overlay mask a reaction gets over this base; `None`: no reaction.
    fn reaction_mask(self) -> Option<Mask> {
        match self {
            Self::Rest(_) | Self::Fidget | Self::Land | Self::Dizzy => Some(Mask::Full),
            Self::LandHeavy | Self::DustOff => Some(Mask::Full),
            Self::Blush | Self::Glow | Self::Shy(_) => Some(Mask::Full),
            Self::Walk | Self::Eat | Self::EatPause | Self::Hiccup => Some(Mask::Upper),
            Self::Stumble => Some(Mask::Upper),
            Self::Strut | Self::Prowl | Self::Stalk | Self::Wiggle => Some(Mask::Upper),
            // On all fours its paws are on the floor: only the face reacts.
            Self::Gallop | Self::GallopDrop | Self::GallopRise | Self::GallopSkid => {
                Some(Mask::Face)
            }
            Self::WalkStart | Self::Jog | Self::WalkTurn | Self::WalkStop | Self::WalkStopRight => {
                Some(Mask::Upper)
            }
            Self::LandCool | Self::Plop => Some(Mask::Full),
            Self::Swat => Some(Mask::Face),
            Self::LandCat | Self::Overdo | Self::PounceCatch | Self::Scene(_) => Some(Mask::Full),
            Self::SleepTurn => None,
            // The marble rides its hands, hole and loop: only the face reacts.
            Self::Play => Some(Mask::Face),
            Self::SleepEnter | Self::Sleep | Self::Hide(_) => None,
            Self::Antic(_) | Self::OwnAntic(_) => Some(Mask::Full),
            _ => Some(Mask::Face),
        }
    }

    pub fn is_airborne_clip(self) -> bool {
        matches!(
            self,
            Self::Fall
                | Self::HopDown
                | Self::SnapDrop
                | Self::Hoop
                | Self::Kick
                | Self::Dangle
                | Self::Panic
                | Self::Brace
                | Self::Pounce
                | Self::Parachute
        )
    }
}

type RestKind = Rest;

/// `x` along a table of (x, y) points, linear between them, held past its
/// ends.
fn along(table: &[(f32, f32)], x: f32) -> f32 {
    let (Some(first), Some(last)) = (table.first(), table.last()) else {
        return x;
    };
    if x <= first.0 {
        return first.1;
    }
    for pair in table.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if x <= x1 {
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0).max(1e-6);
        }
    }
    last.1
}
type FidgetKind = Fidget;

/// What the director reads each frame (built by the animator from the scene).
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub activity: SceneActivity,
    /// The activity before the current one.
    pub previous: SceneActivity,
    pub airborne: bool,
    /// Horizontal speed, creature meters per second.
    pub speed: f32,
    pub kicking: bool,
    pub cling_top: bool,
    pub petting: f32,
    pub mood: Mood,
    pub reaction: Option<(Reaction, f32)>,
    /// It touched the ground this frame, this fast (m/s).
    pub landed: Option<f32>,
    /// The pointer went through the hole during this leap.
    pub through_hoop: bool,
    /// The antic the behaviour plays, if any.
    pub antic: Option<Antic>,
    /// The hide, while it hides.
    pub hide: Option<SceneHide>,
    /// How fast it is carried while held (m/s).
    pub carried: f32,
    /// Falling: the seconds left before it reaches the floor, at the speed
    /// and height it has, under gravity.
    pub impact_in: Option<f32>,
    /// The pointer from its feet (creature meters, x either way), and how
    /// fast it moves (m/s), while it is over the screen.
    pub pointer: Option<glam::Vec2>,
    pub pointer_speed: f32,
    /// It holds the pointer it caught.
    pub caught: bool,
    /// It has just started to turn round (the facing left its side).
    pub turning: bool,
    /// The beat of its own play it is in: the clip, the beat's count, and
    /// how far into it the behaviour is (s).
    pub beat: Option<(ClipId, u32, f32)>,
}

/// The last of a fall it braces for the floor (s), for a kind that has
/// `fall_brace`.
pub const BRACE_LEAD: f32 = 0.2;
/// A landing this fast (m/s, about 1500 pt/s at size 1) chains into dizzy.
pub const HARD_LANDING: f32 = 10.0;
/// Above this speed (m/s) a walk is a roll.
pub const ROLL_SPEED: f32 = 1.0;
const UNROLL_SPEED: f32 = 0.6;
/// The longest roll (docs/creature.md, two seconds), with room for the behaviour's
/// longest one (`behavior::roll`, 2 s plus a tick): then it waddles.
pub const MAX_ROLL: f32 = 2.2;
/// The waddle's playback speed range, so its stride matches the travel.
pub const WALK_PLAYBACK: (f32, f32) = (0.2, 4.5);
/// The longest a walk plays on to its next foot-down once stopped (s); a
/// melow's, nearer that foot-down than the last one, up to this.
const STOP_WAIT: f32 = 0.3;
const STOP_WAIT_MOST: f32 = 0.6;

/// A melow stopping `phase` (0 to 1) into its waddle: from its right
/// foot or its left, how far into that stop (a share of the walk), and
/// whether it first waits for that foot to land. Its planted foot is held
/// where it stands, as far off its stop's as the walk is from that
/// foot-down: the nearer foot-down, then, whether still to come (waited
/// for, its stop from the start) or just past (its stop entered as far in
/// as the walk is past it).
pub(crate) fn stop_foot(phase: f32) -> (bool, f32, bool) {
    let next = if phase < 0.07 {
        phase
    } else if phase <= 0.57 {
        0.5
    } else {
        1.0
    };
    let past = phase - if phase >= 0.5 { 0.5 } else { 0.0 };
    if next - phase <= past {
        // On the foot it stops from: now if it has landed, else once it does.
        let past = if next <= phase { past } else { 0.0 };
        (next == 0.5, past, true)
    } else {
        (phase >= 0.5, past, false)
    }
}
/// The slowest a walk counts as moving (m/s).
const MOVING: f32 = 0.03;
/// A tiggy gallops past this speed (m/s), until it slows under
/// [`UNGALLOP_SPEED`] for [`UNGALLOP_HOLD`] seconds; the gallop's playback
/// speed range (its feet on the ground from 0.5 to 2 m/s), and its drop's
/// and its rise's (played at the pace of the travel too).
const GALLOP_SPEED: f32 = 0.55;
const UNGALLOP_SPEED: f32 = 0.4;
const UNGALLOP_HOLD: f32 = 0.2;
const GALLOP_PLAYBACK: (f32, f32) = (0.55, 2.2);
const DROP_PLAYBACK: (f32, f32) = (0.6, 2.0);
const RISE_PLAYBACK: (f32, f32) = (0.6, 1.6);
/// Risen, it stays upright this long (s) before it drops again, unless it
/// is in a real hurry (faster than [`GALLOP_HURRY`], m/s).
const UPRIGHT_HOLD: f32 = 0.35;
const GALLOP_HURRY: f32 = 0.85;
/// Up to this far into its skid, and into its rise (a share of the clip),
/// it is still low on its paws: in a hurry again, it bounds on from there;
/// later, it drops again. Its chest comes up in its rise as its hind feet
/// land: low for its first quarter only.
const STILL_LOW: f32 = 0.35;
const RISE_STILL_LOW: f32 = 0.25;
/// The gallop's frame its drop ends in (at 30 fps): the gallop goes on from
/// there.
pub const GALLOP_FROM_DROP: f32 = 4.0;
/// The gallop's frame with its front paws braced on the floor.
const GALLOP_BRACED: f32 = 9.0;
/// Stopped late in its rise, it ends through its skid's get-up, from the
/// skid's frame with the body where the rise has it (rise frame, skid
/// frame, at 30 fps).
const RISE_TO_SKID: [(f32, f32); 4] = [(5.0, 18.0), (6.0, 20.0), (10.0, 24.0), (20.0, 29.0)];
/// How long a tiggy stays pleased (s), and how near a pointer (m from its
/// feet) and how slow (m/s) has it prowl.
const PLEASED: f32 = 25.0;
const PROWL_NEAR: f32 = 1.2;
const PROWL_SLOW: f32 = 0.6;
/// The pointer a tiggy swats at, from its feet (m): this far ahead, at
/// most this high; and the seconds between two swats.
const SWAT_REACH: (f32, f32, f32) = (0.12, 0.62, 0.7);
const SWAT_COOL: f32 = 0.9;
/// A heavy landing a tiggy overdoes, now and then (always a hard one).
const OVERDO_CHANCE: f32 = 1.0 / 3.0;
/// A landing this fast (m/s) is a heavy one for a kind that has
/// `land_heavy`; a [`HARD_LANDING`] then has it dust itself off.
pub const HEAVY_LANDING: f32 = 6.0;
/// Carried faster than this (m/s) it panics, until it has been carried
/// slower than [`PANIC_CALM`] for [`PANIC_HOLD`] seconds.
pub const PANIC_SPEED: f32 = 0.6;
/// A kind that plays it cool when held (a tiggy, `grabbed_cool`) keeps its
/// cool until it is carried faster than this (m/s).
pub const COOL_PANIC_SPEED: f32 = 1.3;
const PANIC_CALM: f32 = 0.25;
const PANIC_HOLD: f32 = 0.8;
/// Walking this long (s) it may stumble, once in [`STUMBLE_EVERY`] seconds
/// of walk on average.
const STUMBLE_AFTER: f32 = 2.5;
const STUMBLE_EVERY: f32 = 25.0;
/// The pointer this close to its middle (m) and this slow (m/s), for
/// [`SHY_LINGER`] seconds, makes it shy; then it hides its face a while,
/// and dares a touch if the pointer is still there.
const SHY_NEAR: f32 = 0.9;
const SHY_SLOW: f32 = 0.5;
const SHY_LINGER: f32 = 1.2;
const SHY_MIDDLE: f32 = 0.35;
/// Seconds a kind with real arms (the meta's `arms`) fades into its brace,
/// or into clamping its glasses on when carried fast: nine frames, its
/// hand up to the frame and its other arm out, not a pop.
const ARMS_BRACE_FADE: f32 = 0.3;

/// A melow strolls (its walk) up to a brisk pace and jogs past this speed
/// (m/s), until it slows under [`UNJOG_SPEED`]; the jog's playback range
/// (its 1 m/s at 1x: from an easy lope to a hurry, the feet on the ground).
const JOG_SPEED: f32 = 0.62;
const UNJOG_SPEED: f32 = 0.52;
const JOG_PLAYBACK: (f32, f32) = (0.5, 2.0);
/// It shrugs into its first step (`walk_start`) from slower than this (m/s).
const START_FROM: f32 = 0.3;
/// The pointer near a melow (m from its middle) and slow (m/s) this long
/// (s) has it play: finger guns or a shaka, a lazy high five where its hand
/// reaches (sideways and up from its feet, m), and the seconds before the
/// next (a range; the high five's alone).
const COOL_NEAR: f32 = 1.2;
const COOL_SLOW: f32 = 0.4;
const COOL_LINGER: f32 = 1.0;
const HIGH_FIVE_REACH: ((f32, f32), (f32, f32)) = ((0.2, 0.6), (0.3, 0.7));
const COOL_WAIT: (f32, f32) = (14.0, 30.0);
const HIGH_FIVE_WAIT: f32 = 6.0;

/// A sprig opens its leaves over it (`parachute_fall`) once it has fallen
/// this long (s) with at least [`PARACHUTE_ROOM`] seconds still to fall, so
/// the canopy shows before the brace, unless thrown sideways faster than
/// this (m/s): a throw tumbles.
const PARACHUTE_AFTER: f32 = 0.12;
const PARACHUTE_ROOM: f32 = 0.3;
const PARACHUTE_THROWN: f32 = 1.5;
/// The pointer resting near a sprig's leaves (m from its plant, its
/// middle [`SUN_MIDDLE`] over its feet), this slow (m/s), this long (s),
/// on its sunny side (its facing's, or right over it: `x` from its feet
/// no less than this, m), is its sun: it turns to it and basks while it
/// stays; and the seconds before it turns to it again.
const SUN_NEAR: f32 = 0.9;
const SUN_MIDDLE: f32 = 0.6;
const SUN_SLOW: f32 = 0.25;
const SUN_LINGER: f32 = 1.2;
const SUN_SIDE: f32 = -0.15;
const SUN_COOL: f32 = 6.0;
/// The pointer resting this long (s) by a sprig's leaf on its facing's
/// side (sideways and up from its feet, m) has it high five it with that
/// leaf; resting right over its bud (its distance across at most, and up
/// from its feet, m), it hops up to its sun. And the seconds before each
/// comes again.
const SPRIG_PLAY_LINGER: f32 = 0.8;
const LEAF_FIVE_REACH: ((f32, f32), (f32, f32)) = ((0.25, 0.5), (0.45, 0.75));
const SUN_HOP_REACH: (f32, (f32, f32)) = (0.2, (0.95, 1.4));
const LEAF_FIVE_WAIT: f32 = 12.0;
const SUN_HOP_WAIT: f32 = 10.0;
/// Left alone this long (s: no pointer within [`ALONE_NEAR`] of its middle,
/// no petting, no reaction), a sprig droops (the engine's `light`); the
/// pointer back near it, it perks up.
pub const ALONE_AFTER: f32 = 480.0;
const ALONE_NEAR: f32 = 1.6;

/// Seconds asleep before its first stir, then between stirs (a range).
const SLEEP_TURN_FIRST: f32 = 40.0;
const SLEEP_TURN_EVERY: (f32, f32) = (35.0, 80.0);

/// The fidgets an idle creature does without a clip (docs/creature.md,
/// "Idle"); a look round and the idle scenes are clips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fidget {
    FilmBubble,
    Scratch,
    Shift,
}

pub struct Director {
    pub base: Base,
    pub base_time: f32,
    /// Idle fidget timer, and the one the procedural layers should play.
    next_fidget: f32,
    pub procedural_fidget: Option<(Fidget, f32)>,
    /// The idle scenes played since its deck was last full (bits of its
    /// kind's `Idle::scenes`), and the last one: each once before any
    /// again, never the same twice in a row.
    scenes_played: u32,
    last_scene: Option<ClipId>,
    /// Reduce Motion is on: no lively idle scene ([`LIVELY_SCENES`]).
    pub reduced_motion: bool,
    /// An idle scene asked for (the reel): it plays as soon as it rests.
    pub forced_scene: Option<ClipId>,
    hard_landing: bool,
    /// Seconds rolled since the creature last stopped or slowed down.
    roll_time: f32,
    /// The reaction on the overlay, and since when.
    pub reaction: Option<(Reaction, f32)>,
    last_age: f32,
    overlay_mask: Mask,
    /// Last speed while it walked, to stop on a foot-down phase.
    walk_speed: f32,
    pub eaten: u32,
    hiccuped: bool,
    /// This round of play has had its `play_marble`.
    played: bool,
    /// Seconds the next base waits before it fades in (a walk's last step).
    stop_delay: Option<f32>,
    /// Seconds into its clip the next base starts (a tiggy's skid or rise
    /// entered where the other has the body), and its last track frozen
    /// as it fades out (its feet laid on a ground that has stopped).
    start_at: Option<(f32, bool)>,
    /// How far into its beat the behaviour is (a kind's own play), s.
    beat_time: f32,
    /// The idle's laps when its pace last changed.
    laps_seen: u32,
    /// This leap is a hoop chase, not a plain pounce: it plays the clip's
    /// whole tail (film, peek, victory or puzzled tilt).
    pub hoop_chase: bool,
    /// The hoop base has been in the air: before that it is only the crouch,
    /// which a chase given up on the ground leaves.
    hoop_flew: bool,
    /// The droop just ended: the body recovers with a sniff.
    pub sniff: bool,
    /// The antic played for the behaviour's current one: once each.
    antic_played: Option<Antic>,
    /// The antics (bits of `Antic::IDLE`) whose next turn is the kind's own
    /// act (`own_antic_clip`).
    own_turns: u16,
    /// Seconds walked without a stop, and since the last stumble.
    walk_time: f32,
    /// Seconds carried slowly while it panics.
    panic_calm: f32,
    /// Seconds to the next stir in its sleep.
    sleep_turn_in: f32,
    /// This petting has had its blush.
    blushed: bool,
    /// The pointer's linger near it (s), the shy play's cool-down (s), and
    /// how long it keeps its face hidden this time (s).
    shy_linger: f32,
    shy_cool: f32,
    shy_hide: f32,
    /// The landing that started `land_heavy` was a hard one.
    dust_after: bool,
    /// It has been held since it last stood: a sprig let go shakes its
    /// leaves out once it has landed (`shake_after`).
    let_go: bool,
    shake_after: bool,
    /// Seconds it stays pleased (a job done, a delight, a petting): a
    /// tiggy struts on its next walks.
    pleased: f32,
    /// Seconds before a tiggy swats again at the pointer it hunts.
    swat_cool: f32,
    /// Seconds a tiggy on all fours has been slower than its gallop, and
    /// since it last was on them (its rise and skid included).
    slow_for: f32,
    upright: f32,
    /// Whether this music has had a melow's slow dance, the pointer's
    /// linger near it (s), the seconds before its next play with it, and
    /// which act is next.
    grooved: bool,
    cool_linger: f32,
    cool_wait: f32,
    five_wait: f32,
    cool_turn: bool,
    /// A sprig's sun: the pointer's linger near it (s), and the seconds
    /// before it turns to it again.
    sun_linger: f32,
    sun_cool: f32,
    /// A sprig's play with the pointer: its linger at the leaf or over the
    /// bud (s), and the seconds before its next hop.
    sprig_linger: f32,
    hop_wait: f32,
    /// Seconds a sprig has been left alone (the engine droops it).
    pub alone: f32,
}

impl Director {
    pub fn new() -> Self {
        Self {
            base: Base::Rest(Rest::Idle),
            base_time: 0.0,
            next_fidget: 25.0,
            procedural_fidget: None,
            scenes_played: 0,
            last_scene: None,
            reduced_motion: false,
            forced_scene: None,
            hard_landing: false,
            roll_time: 0.0,
            reaction: None,
            last_age: 0.0,
            overlay_mask: Mask::Full,
            walk_speed: 0.25,
            eaten: 0,
            hiccuped: false,
            played: false,
            stop_delay: None,
            start_at: None,
            beat_time: 0.0,
            laps_seen: 0,
            hoop_chase: false,
            hoop_flew: false,
            sniff: false,
            antic_played: None,
            own_turns: 0,
            walk_time: 0.0,
            panic_calm: 0.0,
            sleep_turn_in: SLEEP_TURN_FIRST,
            blushed: false,
            shy_linger: 0.0,
            shy_cool: 0.0,
            shy_hide: 0.0,
            dust_after: false,
            let_go: false,
            shake_after: false,
            pleased: 0.0,
            swat_cool: 0.0,
            slow_for: 0.0,
            upright: f32::INFINITY,
            grooved: false,
            cool_linger: 0.0,
            cool_wait: 0.0,
            five_wait: 0.0,
            cool_turn: false,
            sun_linger: 0.0,
            sun_cool: 0.0,
            sprig_linger: 0.0,
            hop_wait: 0.0,
            alone: 0.0,
        }
    }

    /// Chooses the base and the overlay for this frame and starts the
    /// tracks that change.
    pub fn direct(
        &mut self,
        cue: &Cue,
        library: &Library,
        mixer: &mut Mixer,
        rng: &mut Rng,
        dt: f32,
        walk_speed: f32,
    ) {
        self.base_time += dt;
        if let Some((_, t)) = &mut self.procedural_fidget {
            *t += dt;
        }
        let done = mixer.base.current().is_none_or(|t| t.done(library));
        let next = self.choose(cue, done, library, mixer, rng, dt);
        let restart = next == self.base && matches!(next, Base::Eat) && done;
        if next != self.base || mixer.base.current().is_none() || restart {
            self.enter(next, library, mixer, rng);
        }
        self.tune(cue, library, mixer, walk_speed);
        self.direct_overlay(cue, library, mixer);
    }

    fn enter(&mut self, next: Base, library: &Library, mixer: &mut Mixer, rng: &mut Rng) {
        // The very first clip is there at once: no fade from the bind pose.
        let fade = if mixer.base.tracks.is_empty() {
            0.0
        } else if matches!(next, Base::Brace | Base::Panic) && library.has_arms() {
            // Real arms (a melow's) going from wherever they were (behind its
            // head, held) to its glasses: over the brace, not two frames.
            next.fade_in(self.base).max(ARMS_BRACE_FADE)
        } else {
            next.fade_in(self.base)
        };
        let (clip, play) = next.clip(library);
        let start = match play {
            Play::Reverse => library.duration(clip),
            // Loops start anywhere but rest loops start at a varied point, so
            // two returns to idle never look the same.
            Play::Loop if matches!(next, Base::Rest(Rest::Idle) | Base::EatPause) => {
                rng.range(0.0, library.duration(clip))
            }
            // The gallop goes on from where its drop ends, or from its
            // front paws braced (out of a rise or a skid, or off from low
            // at the pointer).
            Play::Loop if next == Base::Gallop && self.base == Base::GallopDrop => {
                GALLOP_FROM_DROP / 30.0
            }
            Play::Loop
                if next == Base::Gallop
                    && matches!(
                        self.base,
                        Base::GallopRise
                            | Base::GallopSkid
                            | Base::Stalk
                            | Base::Wiggle
                            | Base::Swat
                    ) =>
            {
                GALLOP_BRACED / 30.0
            }
            _ => 0.0,
        };
        let speed = match next {
            // The sit down played backwards goes quicker; a wake of its own
            // plays as made.
            Base::WakeUp if own_wake(library).is_none() => 1.5,
            Base::Hide(HideClip::PopOut | HideClip::LeapOut) => 1.6,
            Base::Rest(Rest::Idle) => rng.range(0.88, 1.08),
            _ => 1.0,
        };
        let delay = self.stop_delay.take().unwrap_or(0.0);
        let start = match self.start_at.take() {
            Some((at, freeze)) => {
                if freeze && let Some(old) = mixer.base.current_mut() {
                    old.speed = 0.0;
                }
                at.clamp(0.0, library.duration(clip))
            }
            None => start,
        };
        // A beat plays on the behaviour's clock, which cues the toy: at
        // once, from where the beat is (it starts as it gets there, the
        // stop of its walk not waited for).
        let (start, delay) = match next {
            Base::Beat(..) => (self.beat_time.clamp(0.0, library.duration(clip)), 0.0),
            _ => (start, delay),
        };
        self.laps_seen = 0;
        mixer
            .base
            .push_after(Track::new(clip, play, speed, start, fade), fade, delay);
        self.base = next;
        self.base_time = 0.0;
    }

    /// Per-frame playback: the walk's speed, the idle's varied pace.
    fn tune(&mut self, cue: &Cue, library: &Library, mixer: &mut Mixer, walk_speed: f32) {
        let Some(track) = mixer.base.current_mut() else {
            return;
        };
        match self.base {
            Base::Walk => {
                if cue.speed > MOVING {
                    self.walk_speed = cue.speed;
                }
                // The feet keep up with the ground from a slow stroll at
                // size 3 (the behaviour's 28 pt/s is 0.06 m/s there) to a
                // pointer chase past its roll (1.1 m/s at size 1).
                track.speed = (self.walk_speed / walk_speed.max(0.01))
                    .clamp(WALK_PLAYBACK.0, WALK_PLAYBACK.1);
            }
            base if base.is_gait() => {
                if cue.speed > MOVING {
                    self.walk_speed = cue.speed;
                }
                // A gait at its own pace (the meta's `gaits`); a scamper
                // never slows to a crawl nor whirs.
                let gait = library.info(track.clip).gait_speed.unwrap_or(walk_speed);
                let (low, high) = match base {
                    Base::Gallop => GALLOP_PLAYBACK,
                    Base::Jog => JOG_PLAYBACK,
                    _ => WALK_PLAYBACK,
                };
                track.speed = (self.walk_speed / gait.max(0.01)).clamp(low, high);
            }
            Base::GallopDrop | Base::GallopRise => {
                // Its way onto all fours and back up, at the pace of the
                // travel too, so its feet hold on the ground.
                if cue.speed > MOVING {
                    self.walk_speed = cue.speed;
                }
                let gait = library.info(track.clip).gait_speed.unwrap_or(walk_speed);
                let (low, high) = if self.base == Base::GallopDrop {
                    DROP_PLAYBACK
                } else {
                    RISE_PLAYBACK
                };
                track.speed = (self.walk_speed / gait.max(0.01)).clamp(low, high);
            }
            Base::Roll => track.speed = (cue.speed / 1.2).clamp(0.7, 2.0),
            Base::Rest(Rest::Dance) => track.speed = dance_speed(cue.mood.music_bpm),
            Base::Rest(Rest::Idle) if track.laps != self.laps_seen => {
                // A new breath cycle, a new pace: no two alike.
                self.laps_seen = track.laps;
                let wobble = ((track.laps as f32 * 2.399).sin() * 0.1) + 0.98;
                track.speed = wobble;
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn choose(
        &mut self,
        cue: &Cue,
        done: bool,
        library: &Library,
        mixer: &Mixer,
        rng: &mut Rng,
        dt: f32,
    ) -> Base {
        use Base::*;
        let current = self.base;
        if current == Hoop && cue.airborne {
            self.hoop_flew = true;
        }
        // Pleased with itself: a job done, a delight, a petting.
        let proud = matches!(
            cue.reaction,
            Some((Reaction::Done | Reaction::Delighted, _))
        );
        if proud || current == Rest(RestKind::Pet) {
            self.pleased = PLEASED;
        }
        self.pleased = (self.pleased - dt).max(0.0);
        self.swat_cool = (self.swat_cool - dt).max(0.0);
        let sleeping = matches!(current, SleepEnter | Sleep);
        if matches!(
            cue.activity,
            SceneActivity::Held | SceneActivity::Clinging | SceneActivity::Sleeping
        ) {
            self.roll_time = 0.0;
        }
        match cue.activity {
            SceneActivity::Held => {
                self.let_go = true;
                if panic_clip(library).is_some() {
                    // Carried fast it panics, and calms down only once it
                    // has been carried slowly a moment.
                    if cue.carried > panic_speed(library) {
                        self.panic_calm = 0.0;
                        if !(current == Kick && !done) {
                            return Panic;
                        }
                    } else if current == Panic {
                        if cue.carried < PANIC_CALM {
                            self.panic_calm += dt;
                        }
                        if self.panic_calm < PANIC_HOLD {
                            return Panic;
                        }
                    }
                }
                return match current {
                    Kick if !done => Kick,
                    Kick | Dangle | Panic => Dangle,
                    _ if cue.kicking && library.has(ClipId::GrabbedKick) => Kick,
                    _ => Dangle,
                };
            }
            SceneActivity::Clinging => {
                self.let_go = false;
                return if cue.cling_top { HangTop } else { ClingWall };
            }
            SceneActivity::Falling => {
                let brace =
                    library.has(ClipId::FallBrace) && cue.impact_in.is_some_and(|t| t < BRACE_LEAD);
                // A sprig's long fall under its leaves, unless thrown.
                let parachute = library.has(ClipId::ParachuteFall)
                    && self.base_time > PARACHUTE_AFTER
                    && cue.impact_in.is_none_or(|t| t > PARACHUTE_ROOM)
                    && cue.speed < PARACHUTE_THROWN;
                return match current {
                    HopDown | SnapDrop | Hoop | Pounce if !done => current,
                    Brace => Brace,
                    Fall | Parachute if brace => Brace,
                    Parachute => Parachute,
                    Fall if parachute => Parachute,
                    Fall | HopDown | SnapDrop | Hoop => Fall,
                    // A pounce whose clip is over flies on as a fall.
                    Pounce => Fall,
                    _ => match cue.previous {
                        SceneActivity::Clinging if self.base_was_top(current) => SnapDrop,
                        SceneActivity::Clinging => HopDown,
                        // A tiggy's pounce on the pointer it hunted.
                        SceneActivity::Hunting if library.has(ClipId::Pounce) => Pounce,
                        SceneActivity::Hunting
                        | SceneActivity::Chasing
                        | SceneActivity::ChasingHoop
                            if library.has(ClipId::ChaseHoopJump) =>
                        {
                            self.hoop_chase = cue.previous == SceneActivity::ChasingHoop;
                            self.hoop_flew = true;
                            Hoop
                        }
                        _ => Fall,
                    },
                };
            }
            SceneActivity::Hiding => {
                if let Some(hide) = cue.hide {
                    let clip = HideClip::of(&hide);
                    let id = Base::Hide(clip).clip(library).0;
                    if library.has(id) {
                        return Base::Hide(clip);
                    }
                }
            }
            _ => {}
        }
        // On the ground (or about to be).
        let moving = cue.speed > MOVING && cue.activity != SceneActivity::Sleeping;
        // Its flourish as it arrives after the welcome: at once, whatever
        // played (Tiggy's lands it, overdone), and once.
        let arrive = crate::creature::scene::Antic::Arrive;
        if cue.antic == Some(arrive) && !cue.airborne {
            if current == Antic(arrive) && !done {
                return current;
            }
            if self.antic_played != Some(arrive) {
                self.antic_played = Some(arrive);
                return Antic(arrive);
            }
        }
        if let Some(impact) = cue.landed {
            self.hard_landing = impact >= HARD_LANDING;
            // A sprig let go shakes its leaves out once it has landed.
            self.shake_after = std::mem::take(&mut self.let_go) && library.has(ClipId::LeafShake);
            // A plain pounce lands like any jump; the hoop chase, or a
            // pounce that caught the pointer in the hole, plays on.
            let hoop_on = self.hoop_chase || cue.through_hoop;
            // A tiggy that landed on the pointer it caught shows it caught it.
            if current == Pounce && cue.caught && library.has(ClipId::PounceCatch) {
                return PounceCatch;
            }
            if !done && (current == HopDown || current == Hoop && hoop_on || current == Pounce) {
                return current;
            }
            if impact >= HEAVY_LANDING && library.has(ClipId::LandHeavy) {
                // A stone: a thud, a big puff, a long rocking settle, and
                // after a hard one it dusts itself off.
                self.dust_after = self.hard_landing && library.has(ClipId::DustOff);
                self.hard_landing = false;
                return LandHeavy;
            }
            if impact >= HEAVY_LANDING && library.has(ClipId::LandCool) {
                // A melow: cool, the glasses slipping and pushed back up.
                self.hard_landing = false;
                return LandCool;
            }
            if impact >= HEAVY_LANDING && library.has(ClipId::PlopLand) {
                // A sprig: on its feet with a plop, crumbs of soil flying,
                // then a pat of its soil.
                self.hard_landing = false;
                return Plop;
            }
            if impact >= HEAVY_LANDING && library.has(ClipId::LandCat) {
                // A cat: on its feet in a superhero pose, now and then (and
                // always from a hard throw) overdone and toppling over.
                let hard = std::mem::take(&mut self.hard_landing);
                let overdo = library.has(ClipId::LandOverdo) && (hard || rng.chance(OVERDO_CHANCE));
                return if overdo { Overdo } else { LandCat };
            }
            return Land;
        }
        if cue.airborne && current.is_airborne_clip() {
            return current;
        }
        // Stopped under the pointer in a hoop chase: the crouch before the
        // leap (`chase_hoop_jump` from its start, held at the crouch until
        // the behaviour launches it).
        if cue.activity == SceneActivity::ChasingHoop
            && !moving
            && !cue.airborne
            && current != Hoop
            && library.has(ClipId::ChaseHoopJump)
        {
            self.hoop_chase = true;
            self.hoop_flew = false;
            return Hoop;
        }
        // A crouch whose leap never came (the chase given up): let it go.
        let abandoned =
            current == Hoop && !self.hoop_flew && cue.activity != SceneActivity::ChasingHoop;
        match current {
            Hoop | HopDown if !(done || abandoned || moving && self.base_time > 0.6) => {
                return current;
            }
            Land if !(done || moving && self.base_time > 0.3) => return Land,
            LandHeavy if !(done || moving && self.base_time > 0.5) => return LandHeavy,
            LandCat | Overdo if !(done || moving && self.base_time > 0.5) => return current,
            LandCool if !(done || moving && self.base_time > 0.8) => return LandCool,
            Plop if !(done || moving && self.base_time > 0.8) => return Plop,
            // Its settle plays out unless it sets off again (the speed it
            // is seen to move at lags a hard stop).
            WalkStop | WalkStopRight if !(done || moving && travels(cue.activity)) => {
                return current;
            }
            Pounce if !(done || moving && self.base_time > 0.6) => return Pounce,
            PounceCatch if !(done || moving && self.base_time > 1.2) => return PounceCatch,
            LandHeavy if self.dust_after && !moving => {
                self.dust_after = false;
                return DustOff;
            }
            DustOff if !done && !moving => return DustOff,
            Land if self.hard_landing && library.has(ClipId::Dizzy) && !moving => {
                self.hard_landing = false;
                return Dizzy;
            }
            Dizzy if !done && !moving => return Dizzy,
            Land | Plop if self.shake_after && !moving => {
                self.shake_after = false;
                return Scene(ClipId::LeafShake);
            }
            _ => {}
        }
        if cue.activity == SceneActivity::Sleeping {
            return match current {
                SleepEnter if !done => SleepEnter,
                SleepTurn if !done => SleepTurn,
                SleepEnter | Sleep | SleepTurn => {
                    if current == Sleep && stir_clip(library).is_some() {
                        self.sleep_turn_in -= dt;
                        if self.sleep_turn_in <= 0.0 {
                            self.sleep_turn_in = rng.range(SLEEP_TURN_EVERY.0, SLEEP_TURN_EVERY.1);
                            return SleepTurn;
                        }
                    }
                    Sleep
                }
                _ => {
                    self.sleep_turn_in = SLEEP_TURN_FIRST;
                    SleepEnter
                }
            };
        }
        if sleeping || current == SleepTurn {
            return WakeUp;
        }
        if current == WakeUp && !done {
            return WakeUp;
        }
        let rolling_activity = cue.activity == SceneActivity::Rolling;
        let travelling = travels(cue.activity);
        // How far into its clip the base is, a share of it.
        let progress = mixer.base.current().map_or(1.0, |t| {
            (t.time / library.duration(t.clip).max(1e-3)).clamp(0.0, 1.0)
        });
        if matches!(current, Gallop | GallopDrop | GallopRise | GallopSkid) {
            self.upright = 0.0;
        } else {
            self.upright += dt;
        }
        if travelling && (moving || rolling_activity) && library.has(ClipId::Gallop) {
            // A tiggy walks upright in its mood's gait, gallops on all
            // fours in a hurry (where the jelly rolls), creeps at a
            // pointer it hunts.
            self.roll_time = 0.0;
            return self.travel_fours(cue, current, done, progress, library, dt);
        }
        if travelling && (moving || rolling_activity) {
            if current == Roll || current == RollIn {
                self.roll_time += dt;
            }
            let fast = if current == Roll {
                cue.speed > UNROLL_SPEED
            } else {
                cue.speed > ROLL_SPEED
            };
            // A slow stretch recharges the roll: the cap is per burst of
            // speed, not per session.
            if current != Roll && cue.speed < UNROLL_SPEED {
                self.roll_time = 0.0;
            }
            // A melow never rolls: in a hurry it jogs, easy.
            let strolls = library.has(ClipId::Jog);
            let roll = (rolling_activity || fast) && library.has(ClipId::RollLoop) && !strolls;
            // The behaviour asking for a roll gets it whole; a fast walk
            // rolls its first `MAX_ROLL` seconds, then waddles.
            if roll && (rolling_activity || self.roll_time < MAX_ROLL) {
                self.walk_time = 0.0;
                if library.has(ClipId::RollStart) {
                    // Tucked in first, then rolled.
                    return match current {
                        RollIn if !done => RollIn,
                        RollIn | Roll => Roll,
                        _ => RollIn,
                    };
                }
                return Roll;
            }
            if matches!(current, Roll | RollIn) && library.has(ClipId::RollStop) {
                return RollOut;
            }
            if current == RollOut && !(done || self.base_time > 0.5) {
                return RollOut;
            }
            if library.has(ClipId::StumbleCatch) {
                if current == Stumble && !done {
                    return Stumble;
                }
                if current == Walk {
                    self.walk_time += dt;
                    let chance = dt.max(0.0) / STUMBLE_EVERY;
                    if self.walk_time > STUMBLE_AFTER && rng.chance(chance.min(1.0)) {
                        self.walk_time = 0.0;
                        return Stumble;
                    }
                }
            }
            if strolls {
                return self.stroll(cue, current, done, rolling_activity, library);
            }
            return Walk;
        }
        if let Some(next) = self.stop_fours(cue, current, done, progress, library) {
            return next;
        }
        self.slow_for = 0.0;
        self.walk_time = 0.0;
        // Stopped: the next fast walk may roll again.
        let rolled = std::mem::take(&mut self.roll_time);
        if matches!(current, Roll | RollIn) && library.has(ClipId::RollStop) {
            // Popped out onto its feet, a clunk and a dizzy blink.
            return RollOut;
        }
        if current == RollOut && !done {
            return RollOut;
        }
        if current == Stumble && !done {
            return Stumble;
        }
        if current == Roll {
            // A long roll ends in a short dizzy wobble, half the time.
            let dizzy = rolled > 1.0 && rng.chance(0.5) && library.has(ClipId::Dizzy);
            return if dizzy { Dizzy } else { self.rest(cue) };
        }
        // A turn round plays out through the turn's standstill.
        if current == WalkTurn && !done {
            return WalkTurn;
        }
        // A melow settles onto one hip as it stops, from its walk's
        // foot-down (the delay below), its feet where they stand; not when
        // it stops for its dish or its ball, which it gets on with.
        let settle = current.is_stroll()
            && library.has(ClipId::WalkStop)
            && matches!(
                cue.activity,
                SceneActivity::Idle
                    | SceneActivity::Walking
                    | SceneActivity::Chasing
                    | SceneActivity::Hunting
            );
        let mut from_right = false;
        if current.is_gait() && current != Gallop {
            // Stop on a foot-down phase (frames 0 and 12 of 24): the walk
            // plays on to the next one, then fades, timed from the frame's
            // end (where the walk will be once this frame plays it), as
            // the fade starts there, at any frame rate.
            if let Some(track) = mixer.base.current() {
                let duration = library.duration(track.clip).max(1e-3);
                let time = track.time + dt.max(0.0) * track.speed.abs();
                let phase = (time / duration).rem_euclid(1.0);
                let next = if phase < 0.07 {
                    phase
                } else if phase <= 0.57 {
                    0.5
                } else {
                    1.0
                };
                let to_next = (next - phase).max(0.0) * duration / track.speed.abs().max(0.1);
                self.stop_delay = Some(to_next.min(STOP_WAIT));
                // A melow stops from the foot last down, its left (frame 0)
                // or its right (12): on it if its step lands in time, else
                // at once from as far into its stop as the walk is past it
                // (the stop's first frames go on as the walk's): it settles
                // from wherever it is, its foot in the air never carried on
                // and then back, nor a step back to catch up.
                if settle && track.clip == ClipId::WalkWaddle && library.has(ClipId::WalkStopRight)
                {
                    let (right, past, waits) = stop_foot(phase);
                    self.stop_delay = Some(if waits {
                        to_next.min(STOP_WAIT_MOST)
                    } else {
                        0.0
                    });
                    from_right = right;
                    if past > 0.0 {
                        self.start_at = Some((past * duration, false));
                    }
                }
            }
        }
        if settle {
            return if from_right { WalkStopRight } else { WalkStop };
        }
        // Coiled at the pointer it hunts, before the pounce (or waiting at
        // a wall with it beyond); a swat at it when it is in reach of a paw.
        if cue.activity == SceneActivity::Hunting && library.has(ClipId::ButtWiggle) {
            if current == Swat && !done {
                return Swat;
            }
            if current == Swat {
                self.swat_cool = SWAT_COOL;
            }
            let in_reach = cue.pointer.is_some_and(|p| {
                (SWAT_REACH.0..=SWAT_REACH.1).contains(&p.x.abs()) && p.y <= SWAT_REACH.2
            });
            if in_reach && self.swat_cool <= 0.0 && library.has(ClipId::Swat) {
                return Swat;
            }
            return Wiggle;
        }
        if let Some((clip, serial, time)) = cue.beat {
            self.beat_time = time;
            return Beat(clip, serial);
        }
        match cue.activity {
            SceneActivity::Eating => {
                return match current {
                    Eat if !done => Eat,
                    Eat => {
                        self.eaten += 1;
                        EatPause
                    }
                    EatPause if self.base_time < 0.7 => EatPause,
                    _ => Eat,
                };
            }
            SceneActivity::Hiccuping => {
                if current == Hiccup && !done {
                    return Hiccup;
                }
                if !self.hiccuped {
                    self.hiccuped = true;
                    return Hiccup;
                }
                return self.rest(cue);
            }
            SceneActivity::Playing => {
                if current == Play && !done {
                    return Play;
                }
                if !self.played {
                    self.played = true;
                    return Play;
                }
                return self.rest(cue);
            }
            _ => {
                self.hiccuped = false;
                self.eaten = 0;
            }
        }
        if cue.activity != SceneActivity::Playing {
            self.played = false;
        }
        if current == Hiccup && !done {
            return Hiccup;
        }
        let rest = self.rest(cue);
        if let Some(next) = self.groove(current, done, rest, library) {
            return next;
        }
        if let Some(next) = self.petted(cue, current, done, rest, library) {
            return next;
        }
        if let Some(next) = self.shy(cue, current, done, rest, library, rng, dt) {
            return next;
        }
        if let Some(next) = self.cool(cue, current, done, rest, library, rng, dt) {
            return next;
        }
        if let Some(next) = self.sunny(cue, current, done, rest, library, dt) {
            return next;
        }
        // An antic, once for each the behaviour starts.
        match cue.antic {
            Some(antic) if rest == Base::Rest(RestKind::Idle) => {
                if (current == Antic(antic) || current == OwnAntic(antic)) && !done {
                    return current;
                }
                if self.antic_played != Some(antic) {
                    // A kind with its own act for this antic takes turns:
                    // the shared clip, then its own, then the shared one.
                    let bit = crate::creature::scene::Antic::IDLE
                        .iter()
                        .position(|a| *a == antic)
                        .map_or(0, |i| 1u16 << i);
                    let has_own = own_antic_clip(antic, library).is_some();
                    let own =
                        has_own && (self.own_turns & bit != 0 || !library.has(antic_clip(antic)));
                    if has_own {
                        self.own_turns ^= bit;
                    }
                    if own {
                        self.antic_played = Some(antic);
                        return OwnAntic(antic);
                    }
                    if library.has(antic_clip(antic)) {
                        self.antic_played = Some(antic);
                        return Antic(antic);
                    }
                }
            }
            Some(_) => {}
            None => self.antic_played = None,
        }
        if current == Fidget && !done && rest == Base::Rest(RestKind::Idle) {
            return Fidget;
        }
        if matches!(current, Scene(_)) && !done && rest == Base::Rest(RestKind::Idle) {
            return current;
        }
        if rest == Base::Rest(RestKind::Idle) && self.reaction.is_none() {
            if let Some(clip) = self.forced_scene.take()
                && library.has(clip)
            {
                return Scene(clip);
            }
            self.next_fidget -= dt;
            if self.next_fidget <= 0.0 {
                self.next_fidget = rng.range(20.0, 60.0);
                let idle = idle_of(library);
                let mut pick = rng.next();
                if idle.scenes.iter().any(|&(clip, _)| library.has(clip)) {
                    if pick < SCENE_SHARE
                        && let Some(clip) = self.idle_scene(idle, library, rng)
                    {
                        return Scene(clip);
                    }
                    pick = ((pick - SCENE_SHARE) / (1.0 - SCENE_SHARE)).clamp(0.0, 1.0);
                }
                if pick < idle.look && library.has(ClipId::IdleLookaround) {
                    return Base::Fidget;
                }
                // A kind with real arms (a melow's: the meta's `arms`) never
                // does the jelly's scratch: its nub's swing up to the side is
                // a two-bone arm flung out for no reason, a glitch; it shifts
                // its weight.
                let left = (pick - idle.look).max(0.0) / (1.0 - idle.look);
                let fidget = if left < idle.film / (1.0 - idle.look) {
                    FidgetKind::FilmBubble
                } else if left < 0.6 && !library.has_arms() {
                    FidgetKind::Scratch
                } else {
                    FidgetKind::Shift
                };
                self.procedural_fidget = Some((fidget, 0.0));
            }
        }
        rest
    }

    /// One of the idle scenes of `idle` its asset has, drawn by weight
    /// among those not played since the deck was last full and never the
    /// last one again, none of the lively ones with Reduce Motion; the deck
    /// refilled once all have played. `None` when it has none but the last.
    fn idle_scene(&mut self, idle: &Idle, library: &Library, rng: &mut Rng) -> Option<ClipId> {
        let last = self.last_scene;
        let calm = self.reduced_motion;
        let open = |played: u32| {
            idle.scenes
                .iter()
                .enumerate()
                .filter(move |&(i, &(clip, _))| {
                    library.has(clip)
                        && played & (1 << i) == 0
                        && Some(clip) != last
                        && !(calm && LIVELY_SCENES.contains(&clip))
                })
                .map(|(i, &(clip, weight))| (i, clip, weight))
        };
        let mut total: f32 = open(self.scenes_played).map(|(_, _, w)| w).sum();
        if total <= 0.0 {
            self.scenes_played = 0;
            total = open(0).map(|(_, _, w)| w).sum();
        }
        if total <= 0.0 {
            return None;
        }
        let mut at = rng.next() * total;
        let mut chosen = None;
        for (i, clip, weight) in open(self.scenes_played) {
            chosen = Some((i, clip));
            at -= weight;
            if at < 0.0 {
                break;
            }
        }
        let (i, clip) = chosen?;
        self.scenes_played |= 1 << i;
        self.last_scene = Some(clip);
        Some(clip)
    }

    /// A tiggy on the move: upright in its walk, on all fours in a hurry
    /// (`gallop`): it drops onto them (`gallop_drop`) and bounds on until it
    /// has been slower than [`UNGALLOP_SPEED`] a moment, then rises back
    /// onto its hind legs and walks on (`gallop_rise`), or creeps on at the
    /// pointer it hunts. In a hurry again while still low in a rise or a
    /// skid it bounds on from there, later it drops again; just risen, it
    /// walks a moment before it drops again, unless in a real hurry.
    fn travel_fours(
        &mut self,
        cue: &Cue,
        current: Base,
        done: bool,
        progress: f32,
        library: &Library,
        dt: f32,
    ) -> Base {
        use Base::*;
        let rolling = cue.activity == SceneActivity::Rolling;
        let on_fours = current.is_gallop();
        let fast = rolling
            || cue.speed
                > if on_fours {
                    UNGALLOP_SPEED
                } else {
                    GALLOP_SPEED
                };
        self.slow_for = if on_fours && !fast {
            self.slow_for + dt
        } else {
            0.0
        };
        let creep = cue.activity == SceneActivity::Hunting && library.has(ClipId::StalkCrouch);
        let next = match current {
            GallopDrop if !done => GallopDrop,
            Gallop | GallopDrop if fast || self.slow_for < UNGALLOP_HOLD => Gallop,
            Gallop | GallopDrop if creep => Stalk,
            Gallop | GallopDrop => GallopRise,
            GallopRise if fast && progress < RISE_STILL_LOW => Gallop,
            GallopSkid if fast && progress < STILL_LOW => Gallop,
            GallopRise | GallopSkid if fast => GallopDrop,
            GallopRise if !done => GallopRise,
            GallopSkid if !done && progress < STILL_LOW => GallopRise,
            // Off again slowly late in its skid, on its way up: the skid
            // held where it is as the walk comes in over its fade (its feet
            // stay put, its body comes up at the fade's pace, not the
            // walk's at once).
            GallopSkid if !done => {
                self.start_at = Some((0.0, true));
                self.gait(cue, current, library)
            }
            // Low already, creeping or coiled at the pointer: off from there.
            Stalk | Wiggle | Swat if fast => Gallop,
            _ if fast && (self.upright >= UPRIGHT_HOLD || rolling || cue.speed > GALLOP_HURRY) => {
                GallopDrop
            }
            _ if creep => Stalk,
            _ => self.gait(cue, current, library),
        };
        // Without its ways down and up (an asset that lacks them) it goes
        // straight to the gallop or the walk.
        match next {
            GallopDrop if !library.has(ClipId::GallopDrop) => Gallop,
            GallopRise if !library.has(ClipId::GallopRise) => {
                self.start_at = None;
                self.gait(cue, current, library)
            }
            next => next,
        }
    }

    /// A tiggy stopped on all fours skids to a stop on its paws and gets up
    /// (`gallop_skid`), unless what it stopped for starts at once (its
    /// toy's beat, its dish, the pounce it coils for).
    fn stop_fours(
        &mut self,
        cue: &Cue,
        current: Base,
        done: bool,
        progress: f32,
        library: &Library,
    ) -> Option<Base> {
        use Base::*;
        if !library.has(ClipId::GallopSkid) {
            return None;
        }
        let busy = cue.beat.is_some()
            || matches!(
                cue.activity,
                SceneActivity::Hunting
                    | SceneActivity::Eating
                    | SceneActivity::Playing
                    | SceneActivity::Hiccuping
            );
        match current {
            // What it stopped for cuts the skid short, with its own fade.
            GallopSkid if !done && !busy => Some(GallopSkid),
            // Its gallop held where it was as it fades: its paws on the
            // floor stay put, never run on under it.
            Gallop | GallopDrop if !busy => {
                self.start_at = Some((0.0, true));
                Some(GallopSkid)
            }
            GallopRise if !done && !busy && progress < RISE_STILL_LOW => Some(GallopSkid),
            // Stopped late in its rise: up through its skid's get-up, from
            // where the rise has it, the rise's feet held where they are.
            GallopRise if !done && !busy => {
                let frame = progress * library.duration(ClipId::GallopRise) * 30.0;
                self.start_at = Some((along(&RISE_TO_SKID, frame) / 30.0, true));
                Some(GallopSkid)
            }
            _ => None,
        }
    }

    /// A tiggy's walk: kept as it started, else strutting when pleased,
    /// prowling round a pointer near it and still, or its everyday walk.
    fn gait(&self, cue: &Cue, current: Base, library: &Library) -> Base {
        if matches!(current, Base::Walk | Base::Strut | Base::Prowl) {
            return current;
        }
        let near =
            cue.pointer.is_some_and(|p| p.length() < PROWL_NEAR) && cue.pointer_speed < PROWL_SLOW;
        if self.pleased > 0.0 && library.has(ClipId::Strut) {
            Base::Strut
        } else if near && library.has(ClipId::Prowl) {
            Base::Prowl
        } else {
            Base::Walk
        }
    }

    /// A melow's travel (it has `jog`): a turn round with a pivot, the
    /// first step from a standstill played out, then its walk, or its easy
    /// jog in a hurry (the behaviour's roll, a chase): it never rolls.
    fn stroll(
        &mut self,
        cue: &Cue,
        current: Base,
        done: bool,
        rolling: bool,
        library: &Library,
    ) -> Base {
        if current == Base::WalkTurn && !done {
            return current;
        }
        let hurry = rolling
            || if current == Base::Jog {
                cue.speed > UNJOG_SPEED
            } else {
                cue.speed > JOG_SPEED
            };
        // Turned round under way it pivots; in a hurry it jogs on round.
        let under_way = matches!(current, Base::Walk | Base::Jog);
        if cue.turning && under_way && !hurry && library.has(ClipId::WalkTurn) {
            return Base::WalkTurn;
        }
        if current == Base::WalkStart && !done && !hurry {
            return current;
        }
        if !current.is_stroll()
            && !hurry
            && cue.speed < START_FROM
            && library.has(ClipId::WalkStart)
        {
            return Base::WalkStart;
        }
        if hurry { Base::Jog } else { Base::Walk }
    }

    /// A melow (it has `slow_dance`) starts the music with a slow dance,
    /// once, then dances.
    fn groove(&mut self, current: Base, done: bool, rest: Base, library: &Library) -> Option<Base> {
        let slow = Base::Scene(ClipId::SlowDance);
        if rest != Base::Rest(Rest::Dance) || !library.has(ClipId::SlowDance) {
            self.grooved = false;
            return None;
        }
        if current == slow && !done {
            return Some(slow);
        }
        if !self.grooved {
            self.grooved = true;
            return Some(slow);
        }
        None
    }

    /// A melow (it has `finger_guns`) plays with a pointer that rests near
    /// it while it rests: a lazy high five where its hand reaches, else
    /// finger guns or a shaka in turn, then a while before the next.
    #[allow(clippy::too_many_arguments)]
    fn cool(
        &mut self,
        cue: &Cue,
        current: Base,
        done: bool,
        rest: Base,
        library: &Library,
        rng: &mut Rng,
        dt: f32,
    ) -> Option<Base> {
        if !library.has(ClipId::FingerGuns) {
            return None;
        }
        self.cool_wait = (self.cool_wait - dt).max(0.0);
        self.five_wait = (self.five_wait - dt).max(0.0);
        let idle = rest == Base::Rest(Rest::Idle);
        if let Base::Scene(ClipId::FingerGuns | ClipId::Shaka | ClipId::LazyHighFive) = current {
            return (idle && !done).then_some(current);
        }
        let calm = idle && cue.antic.is_none() && cue.reaction.is_none();
        let near = cue
            .pointer
            .is_some_and(|p| (p - glam::Vec2::new(0.0, SHY_MIDDLE)).length() < COOL_NEAR);
        let resting = near && cue.pointer_speed < COOL_SLOW && calm;
        self.cool_linger = if resting { self.cool_linger + dt } else { 0.0 };
        if self.cool_linger < COOL_LINGER {
            return None;
        }
        let ((x0, x1), (y0, y1)) = HIGH_FIVE_REACH;
        let five = cue
            .pointer
            .is_some_and(|p| (x0..=x1).contains(&p.x.abs()) && (y0..=y1).contains(&p.y));
        if five && self.five_wait <= 0.0 && library.has(ClipId::LazyHighFive) {
            self.cool_linger = 0.0;
            self.five_wait = HIGH_FIVE_WAIT;
            return Some(Base::Scene(ClipId::LazyHighFive));
        }
        if five || self.cool_wait > 0.0 {
            return None;
        }
        self.cool_linger = 0.0;
        self.cool_turn = !self.cool_turn;
        self.cool_wait = rng.range(COOL_WAIT.0, COOL_WAIT.1);
        let clip = if self.cool_turn || !library.has(ClipId::Shaka) {
            ClipId::FingerGuns
        } else {
            ClipId::Shaka
        };
        Some(Base::Scene(clip))
    }

    /// A sprig (it has `bask_loop`) and its sun: the pointer resting near
    /// its leaves on its sunny side while it rests has it turn to it
    /// (`lean_to_light`, held at its end) and bask in it (`bask_loop`) as
    /// long as it stays; resting by the leaf on its facing's side, a leaf
    /// high five first (`leaf_high_five`); right over its bud, a hop up to
    /// it (`sun_hop`); left alone a long while ([`ALONE_AFTER`]), it perks
    /// up (`perk_up`) when the pointer comes back near it.
    fn sunny(
        &mut self,
        cue: &Cue,
        current: Base,
        done: bool,
        rest: Base,
        library: &Library,
        dt: f32,
    ) -> Option<Base> {
        if !library.has(ClipId::BaskLoop) {
            return None;
        }
        let idle = rest == Base::Rest(Rest::Idle);
        let calm = idle && cue.antic.is_none() && cue.reaction.is_none();
        let near = |reach: f32, middle: f32| {
            cue.pointer
                .is_some_and(|p| (p - glam::Vec2::new(0.0, middle)).length() < reach)
        };
        // Left alone: no pointer near, no petting, nothing to react to.
        let attended = near(ALONE_NEAR, SHY_MIDDLE) || cue.petting > 0.1 || cue.reaction.is_some();
        let alone = std::mem::take(&mut self.alone);
        self.alone = if attended { 0.0 } else { alone + dt };
        if let Base::Scene(ClipId::PerkUp | ClipId::LeafHighFive | ClipId::SunHop) = current {
            return (idle && !done).then_some(current);
        }
        // Another scene or a fidget under way (its leaves shaken out after
        // a petting or a drop, an idle scene) plays out first: the pointer
        // resting by it only counts once it is over, and a long wait alone
        // is kept for then.
        let busy = matches!(current, Base::Fidget)
            || matches!(current, Base::Scene(id) if !matches!(id, ClipId::LeanToLight | ClipId::BaskLoop));
        if busy && idle && !done {
            self.alone = alone;
            self.sprig_linger = 0.0;
            self.sun_linger = 0.0;
            return None;
        }
        if attended && alone >= ALONE_AFTER && calm && cue.speed < MOVING {
            return Some(Base::Scene(ClipId::PerkUp));
        }
        self.sun_cool = (self.sun_cool - dt).max(0.0);
        self.five_wait = (self.five_wait - dt).max(0.0);
        self.hop_wait = (self.hop_wait - dt).max(0.0);
        let ((x0, x1), (y0, y1)) = LEAF_FIVE_REACH;
        let (across, (h0, h1)) = SUN_HOP_REACH;
        let at_leaf = cue
            .pointer
            .is_some_and(|p| (x0..=x1).contains(&p.x) && (y0..=y1).contains(&p.y));
        let over_bud = cue
            .pointer
            .is_some_and(|p| p.x.abs() <= across && (h0..=h1).contains(&p.y));
        let still = cue.pointer_speed < SUN_SLOW && calm && cue.speed < MOVING;
        let basking = matches!(current, Base::Scene(ClipId::LeanToLight | ClipId::BaskLoop));
        let five = at_leaf && self.five_wait <= 0.0 && library.has(ClipId::LeafHighFive);
        let hop = over_bud && self.hop_wait <= 0.0 && library.has(ClipId::SunHop);
        self.sprig_linger = if still && !basking && (five || hop) {
            self.sprig_linger + dt
        } else {
            0.0
        };
        if self.sprig_linger >= SPRIG_PLAY_LINGER {
            self.sprig_linger = 0.0;
            self.sun_linger = 0.0;
            return Some(Base::Scene(if five {
                self.five_wait = LEAF_FIVE_WAIT;
                ClipId::LeafHighFive
            } else {
                self.hop_wait = SUN_HOP_WAIT;
                ClipId::SunHop
            }));
        }
        let sunny = near(SUN_NEAR, SUN_MIDDLE)
            && cue.pointer.is_some_and(|p| p.x >= SUN_SIDE)
            && cue.pointer_speed < SUN_SLOW
            && calm;
        match current {
            Base::Scene(ClipId::LeanToLight) if sunny && !done => return Some(current),
            Base::Scene(ClipId::LeanToLight | ClipId::BaskLoop) if sunny => {
                return Some(Base::Scene(ClipId::BaskLoop));
            }
            // Its sun gone (or something else to do): back to its rest.
            Base::Scene(ClipId::LeanToLight | ClipId::BaskLoop) => {
                self.sun_linger = 0.0;
                self.sun_cool = SUN_COOL;
                return Some(rest);
            }
            _ => {}
        }
        self.sun_linger = if sunny { self.sun_linger + dt } else { 0.0 };
        if self.sun_linger > SUN_LINGER && self.sun_cool <= 0.0 && library.has(ClipId::LeanToLight)
        {
            self.sun_linger = 0.0;
            return Some(Base::Scene(ClipId::LeanToLight));
        }
        None
    }

    /// Petted, a kind with `blush_shy` blushes first, and one with
    /// `happy_glow` glows once the petting is over.
    fn petted(
        &mut self,
        cue: &Cue,
        current: Base,
        done: bool,
        rest: Base,
        library: &Library,
    ) -> Option<Base> {
        let petted = rest == Base::Rest(Rest::Pet);
        if petted && library.has(ClipId::BlushShy) {
            if current == Base::Blush && !done {
                return Some(Base::Blush);
            }
            if !self.blushed && current != Base::Rest(Rest::Pet) {
                self.blushed = true;
                return Some(Base::Blush);
            }
            return None;
        }
        if !petted && cue.petting < 0.1 {
            self.blushed = false;
        }
        let idle = rest == Base::Rest(Rest::Idle);
        if idle && library.has(ClipId::HappyGlow) {
            if current == Base::Glow && !done {
                return Some(Base::Glow);
            }
            if matches!(current, Base::Rest(Rest::Pet) | Base::Blush) {
                return Some(Base::Glow);
            }
        }
        // A melow smooths its leaf back after a petting; a sprig shakes
        // its leaves out.
        if idle && current == Base::Rest(Rest::Pet) && library.has(ClipId::LeafFlick) {
            return Some(Base::Scene(ClipId::LeafFlick));
        }
        if idle && current == Base::Rest(Rest::Pet) && library.has(ClipId::LeafShake) {
            return Some(Base::Scene(ClipId::LeafShake));
        }
        None
    }

    /// A kind with `shy_peek` plays shy with a pointer that lingers near it
    /// while it rests: a peek, its face hidden a while, then a dared touch,
    /// and a long cool-down. The pointer going away ends it.
    #[allow(clippy::too_many_arguments)]
    fn shy(
        &mut self,
        cue: &Cue,
        current: Base,
        done: bool,
        rest: Base,
        library: &Library,
        rng: &mut Rng,
        dt: f32,
    ) -> Option<Base> {
        if !library.has(ClipId::ShyPeek) {
            return None;
        }
        self.shy_cool = (self.shy_cool - dt).max(0.0);
        let near = cue
            .pointer
            .is_some_and(|p| (p - glam::Vec2::new(0.0, SHY_MIDDLE)).length() < SHY_NEAR);
        let calm = rest == Base::Rest(Rest::Idle) && cue.antic.is_none() && cue.reaction.is_none();
        let lingering = near && cue.pointer_speed < SHY_SLOW && calm;
        self.shy_linger = if lingering { self.shy_linger + dt } else { 0.0 };
        let Base::Shy(step) = current else {
            if self.shy_linger > SHY_LINGER && self.shy_cool <= 0.0 {
                self.shy_cool = rng.range(40.0, 90.0);
                return Some(Base::Shy(ShyClip::Peek));
            }
            return None;
        };
        if !calm {
            return None;
        }
        match step {
            ShyClip::Peek if !done => Some(current),
            ShyClip::Peek if near && library.has(ClipId::ShyHideLoop) => {
                self.shy_hide = rng.range(2.0, 4.0);
                Some(Base::Shy(ShyClip::Hide))
            }
            ShyClip::Hide if near && self.base_time < self.shy_hide => Some(current),
            ShyClip::Peek | ShyClip::Hide if near && library.has(ClipId::DareTouch) => {
                Some(Base::Shy(ShyClip::Dare))
            }
            ShyClip::Dare if !done => Some(current),
            _ => None,
        }
    }

    fn base_was_top(&self, current: Base) -> bool {
        current == Base::HangTop
    }

    /// The resting loop the mood asks for.
    fn rest(&self, cue: &Cue) -> Base {
        let mood = &cue.mood;
        Base::Rest(if mood.in_call {
            Rest::Quiet
        } else if mood.focus {
            Rest::Focus
        } else if cue.petting >= 0.35 || (self.base == Base::Rest(Rest::Pet) && cue.petting >= 0.2)
        {
            // A stroke is answered even while it dances: the dance comes back
            // once the hand is gone.
            Rest::Pet
        } else if mood.music_bpm.is_some() {
            Rest::Dance
        } else if mood.thinking {
            Rest::Think
        } else {
            Rest::Idle
        })
    }

    /// The overlay: the reaction playing, if it has a clip and the base
    /// lets it show.
    fn direct_overlay(&mut self, cue: &Cue, library: &Library, mixer: &mut Mixer) {
        let fresh = match (cue.reaction, self.reaction) {
            (Some((r, age)), Some((was, _))) => r != was || age + 1e-4 < self.last_age,
            (Some(_), None) => true,
            _ => false,
        };
        let mask = self.base.reaction_mask();
        if fresh {
            let (reaction, age) = cue.reaction.unwrap_or((Reaction::Calm, 0.0));
            self.reaction = Some((reaction, age));
            match (reaction_clip_in(reaction, library), mask) {
                (Some((clip, play)), Some(mask)) if library.has(clip) => {
                    let fade = if mixer.overlay.is_silent() { 0.1 } else { 0.12 };
                    mixer
                        .overlay
                        .push(Track::new(clip, play, 1.0, age.max(0.0), fade), fade);
                    mixer.mask = mask;
                    self.overlay_mask = mask;
                }
                _ => mixer.overlay.stop(0.35),
            }
        }
        self.last_age = cue.reaction.map_or(0.0, |(_, age)| age);
        let Some(track) = mixer.overlay.current().copied() else {
            if cue.reaction.is_none() {
                self.reaction = None;
            }
            return;
        };
        let still_on =
            cue.reaction.map(|(r, _)| r) == self.reaction.map(|(r, _)| r) && cue.reaction.is_some();
        let narrower = matches!(
            (self.overlay_mask, mask),
            (_, None)
                | (Mask::Full, Some(Mask::Upper | Mask::Face))
                | (Mask::Upper, Some(Mask::Face))
        );
        let ending = if narrower {
            Some(0.15)
        } else if track.play == Play::Loop {
            (!still_on).then_some(0.4)
        } else if self.reaction.map(|(r, _)| r) == Some(Reaction::Expecting) {
            // It waits as its clip left it (a sprig leant to what comes)
            // until the drop, or until the drag goes away. A clip that
            // goes on to end at ease stops where it shows it waiting.
            if still_on
                && expecting_hold(track.clip).is_some_and(|hold| track.time >= hold)
                && let Some(live) = mixer.overlay.current_mut()
            {
                live.speed = 0.0;
            }
            (!still_on).then_some(0.3)
        } else if track.clip == ClipId::SadDroop {
            // The droop holds until the reaction ends (the next one, or the
            // behaviour's cheer up when the pointer comes near); it
            // recovers slowly, with a sniff (docs/creature.md).
            let over = !still_on;
            if over && !mixer.overlay.is_silent() {
                self.sniff = true;
            }
            over.then_some(0.9)
        } else {
            track.done(library).then_some(0.35)
        };
        if let Some(fade) = ending {
            if !mixer.overlay.is_silent() {
                mixer.overlay.stop(fade);
            }
            if !still_on {
                self.reaction = None;
            }
        }
    }

    /// The theme changed: `recolor_wash` plays on the overlay (the film
    /// previews the new colours, pops, the wipe runs, a wet-dog shake),
    /// when the base lets a reaction show.
    pub fn recolor(&mut self, library: &Library, mixer: &mut Mixer) {
        let Some(mask) = self.base.reaction_mask() else {
            return;
        };
        if !library.has(ClipId::RecolorWash) {
            return;
        }
        let fade = if mixer.overlay.is_silent() { 0.1 } else { 0.12 };
        mixer.overlay.push(
            Track::new(ClipId::RecolorWash, Play::Once, 1.0, 0.0, fade),
            fade,
        );
        mixer.mask = mask;
        self.overlay_mask = mask;
    }

    /// The overlay's reaction right now, if it is the one on stage.
    pub fn playing(&self) -> Option<Reaction> {
        self.reaction.map(|(r, _)| r)
    }
}

impl Default for Director {
    fn default() -> Self {
        Self::new()
    }
}

/// The dance's playback speed for the music's tempo: `dance_loop` is
/// written at 120 bpm (15 frames a beat); a tempo far off plays at half or double time so the
/// moves stay readable (60 bpm dances like 120, 200 like 100).
pub fn dance_speed(bpm: Option<f32>) -> f32 {
    let bpm = bpm
        .filter(|b| b.is_finite() && *b > 0.0)
        .unwrap_or(120.0)
        .clamp(30.0, 300.0);
    let mut speed = bpm / 120.0;
    while speed < 0.7 {
        speed *= 2.0;
    }
    while speed > 1.45 {
        speed /= 2.0;
    }
    speed
}

/// The clip a reaction plays on the overlay for this creature: a kind's own
/// where it has one (a caillou's crystals bristle open when it is
/// delighted, `delighted_bristle`; it glances at its wrist when a meeting
/// is near, `watch_glance`), else [`reaction_clip`].
pub fn reaction_clip_in(reaction: Reaction, library: &Library) -> Option<(ClipId, Play)> {
    match reaction {
        Reaction::Delighted if library.has(ClipId::DelightedBristle) => {
            Some((ClipId::DelightedBristle, Play::Once))
        }
        Reaction::MeetingSoon if library.has(ClipId::WatchGlance) => {
            Some((ClipId::WatchGlance, Play::Once))
        }
        // A sprig blooms when a task is done: its bud pops open into a
        // flower, held up proudly, closed again.
        Reaction::Done if library.has(ClipId::Bloom) => Some((ClipId::Bloom, Play::Once)),
        // A melow glances at its bubble over its glasses, nods and points;
        // a sprig points its leaf at its bubble and nods.
        Reaction::Remark if library.has(ClipId::RemarkCool) => {
            Some((ClipId::RemarkCool, Play::Once))
        }
        Reaction::Remark if library.has(ClipId::RemarkLeaf) => {
            Some((ClipId::RemarkLeaf, Play::Once))
        }
        // A tiggy's biggest yawn; a melow's yawn into a stretch.
        Reaction::Sleepy if library.has(ClipId::YawnBig) => Some((ClipId::YawnBig, Play::Once)),
        Reaction::Sleepy if library.has(ClipId::YawnStretchCool) => {
            Some((ClipId::YawnStretchCool, Play::Once))
        }
        // What is brought to it, caught and taken back (docs/animations.md,
        // "Carrying"): each kind's own clips where its asset has them.
        Reaction::Expecting | Reaction::Catch | Reaction::CatchMany | Reaction::Gave => {
            carry_clip(reaction, library)
        }
        _ => reaction_clip(reaction),
    }
}

/// Each moment of a catch and a hand-off, and the clips that act it, the
/// first the asset has: a tiggy's, a melow's, a sprig's, a caillou's, then
/// the shared one every kind has (none while it expects: the code alone).
const CARRY_CLIPS: [(Reaction, &[(ClipId, Play)]); 4] = [
    (
        Reaction::Expecting,
        &[
            (ClipId::ButtWiggle, Play::Loop),
            (ClipId::GlassesPeek, Play::Once),
            (ClipId::LeanToLight, Play::Once),
            (ClipId::ShyPeek, Play::Once),
        ],
    ),
    (
        Reaction::Catch,
        &[
            (ClipId::Swat, Play::Once),
            (ClipId::LazyHighFive, Play::Once),
            (ClipId::LeafHighFive, Play::Once),
            (ClipId::DelightedBristle, Play::Once),
            (ClipId::IdleHop, Play::Once),
        ],
    ),
    (
        Reaction::CatchMany,
        &[
            (ClipId::PounceCatch, Play::Once),
            (ClipId::FingerGuns, Play::Once),
            (ClipId::PerkUp, Play::Once),
            (ClipId::HappyGlow, Play::Once),
            (ClipId::ComeBackTada, Play::Once),
        ],
    ),
    (
        Reaction::Gave,
        &[
            (ClipId::GroomPaw, Play::Once),
            (ClipId::Shaka, Play::Once),
            (ClipId::LeafWave, Play::Once),
            (ClipId::BlushShy, Play::Once),
            (ClipId::IdleWave, Play::Once),
        ],
    ),
];

/// Where a clip played while it expects what is brought to it stops, held
/// until the drop, seconds: a melow's long look over its lowered glasses
/// (before it winks and pushes them back up), a caillou's peek from behind
/// its mittens (before it comes out). None: it holds its last frame, or
/// loops.
pub fn expecting_hold(clip: ClipId) -> Option<f32> {
    match clip {
        ClipId::GlassesPeek => Some(0.8),
        ClipId::ShyPeek => Some(1.2),
        _ => None,
    }
}

/// The clip `reaction` (one of [`CARRY_CLIPS`]) plays for this creature.
pub fn carry_clip(reaction: Reaction, library: &Library) -> Option<(ClipId, Play)> {
    let (_, clips) = CARRY_CLIPS.iter().find(|(r, _)| *r == reaction)?;
    clips.iter().copied().find(|(clip, _)| library.has(*clip))
}

/// The clip a reaction plays on the overlay (docs/creature.md). Wake plays on the
/// base (`sleep_enter` reversed) and Delighted is procedural.
pub fn reaction_clip(reaction: Reaction) -> Option<(ClipId, Play)> {
    use ClipId::*;
    Some(match reaction {
        Reaction::Done => (ProudBubble, Play::Once),
        Reaction::Failed => (SadDroop, Play::Once),
        Reaction::Nudge | Reaction::MeetingSoon => (NudgeKnock, Play::Once),
        Reaction::Surprised => (SurprisedPop, Play::Once),
        Reaction::Sleepy => (SleepyYawn, Play::Once),
        Reaction::Curious => (IdleLookaround, Play::Once),
        Reaction::Thinking => (ThinkLoop, Play::Loop),
        _ => return None,
    })
}
