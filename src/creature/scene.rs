//! What the behaviour hands the animator each tick: the creature's
//! continuous state, built by `behavior::Creature::scene`.
//!
//! Screen quantities are in points, y up, measured from the ground of the
//! screen the creature is on; angles in radians, counter-clockwise as the
//! viewer sees it; times in seconds.

use glam::{Quat, Vec2};

use super::play::{Beat, Cue};
use super::reaction::{Modes, Reaction};

/// What the creature is doing. The behaviour's activities, one for one, and
/// the moves only the jelly has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceneActivity {
    /// Waddling sideways (`walk_waddle`).
    Walking,
    #[default]
    Idle,
    Sleeping,
    /// Hooked on the pointer by its hole, dangling.
    Held,
    /// Dropped or thrown, on its way down.
    Falling,
    /// Holding on to a screen edge (see [`Cling`]).
    Clinging,
    Eating,
    Chasing,
    Hunting,
    /// The mess: a suds hiccup.
    Hiccuping,
    /// Rolling like a wheel for a long way (`roll_loop`).
    Rolling,
    /// Leaping so the pointer goes through its hole (`chase_hoop_jump`).
    ChasingHoop,
    /// Playing with its marble (`play_marble`): batted, threaded through
    /// the hole, balanced on the loop, dropped (see [`SceneToy`]).
    Playing,
    /// Out of the way at a screen edge: going, peeking, coming back (see
    /// [`SceneHide`]).
    Hiding,
}

/// A little act of its own, when nothing happens (docs/creature.md,
/// "Antics"): the scene shows it with `SceneActivity::Idle`, one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Antic {
    /// A big stretch, nubs up, on tiptoe (`idle_stretch`).
    Stretch,
    /// A little wave at the pointer (`idle_wave`).
    Wave,
    /// A sneeze that wobbles the whole jelly (`idle_sneeze`).
    Sneeze,
    /// Peeks one way, then the other, a nub over its eyes (`idle_peek`).
    PeekAround,
    /// A tiny happy hop (`idle_hop`).
    Hop,
    /// Hums with its eyes closed, swaying (`idle_hum`).
    Hum,
    /// Trips over nothing and pretends it did not (`idle_trip`).
    Trip,
    /// Balances on one foot (`idle_balance`).
    Balance,
    /// A slow, fond blink at the user (`idle_slow_blink`).
    SlowBlink,
    /// Looks at its wrist as at a watch: a meeting is near (`idle_check_time`).
    CheckTime,
    /// Ta-da: back from hiding (`come_back_tada`).
    Tada,
    /// Its own flourish as it arrives after the welcome, by kind: the
    /// jelly's ta-da (`come_back_tada`), Caillou hiding behind its mittens
    /// (`shy_peek`), Tiggy overdoing its landing (`land_overdo`), Melow's
    /// look over its glasses (`glasses_peek`), Sprig's bloom
    /// (`bloom_show`). The behaviour times each kind's own clip.
    Arrive,
}

impl Antic {
    /// Every antic the behaviour may pick when nothing happens (not
    /// `Tada`, which follows a return, nor `Arrive`, which ends the
    /// welcome's entrance).
    pub const IDLE: [Antic; 10] = [
        Antic::Stretch,
        Antic::Wave,
        Antic::Sneeze,
        Antic::PeekAround,
        Antic::Hop,
        Antic::Hum,
        Antic::Trip,
        Antic::Balance,
        Antic::SlowBlink,
        Antic::CheckTime,
    ];

    /// How long it lasts, seconds: its clip's length at 30 frames a second
    /// (`Arrive`: the jelly's; each kind's own is its clip's).
    pub fn seconds(self) -> f64 {
        let frames = match self {
            Antic::Stretch => 75,
            Antic::Wave => 60,
            Antic::Sneeze => 66,
            Antic::PeekAround => 84,
            Antic::Hop => 36,
            Antic::Hum => 120,
            Antic::Trip => 78,
            Antic::Balance => 90,
            Antic::SlowBlink => 54,
            Antic::CheckTime => 72,
            Antic::Tada | Antic::Arrive => 40,
        };
        f64::from(frames) / 30.0
    }
}

/// The screen edge it hides at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HideEdge {
    /// Burrowed into the bottom of the screen: its antenna tip shows.
    Bottom,
    /// Off the screen's left edge, peeking round it.
    Left,
    /// Off the screen's right edge, peeking round it.
    Right,
    /// Over the top of the screen's visible area (under the menu bar),
    /// hanging upside down: only the welcome's peeks use it.
    Top,
}

/// Where it is in a hide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HidePhase {
    /// Diving off the edge, or burrowing (`hide_dive`, `hide_burrow`).
    Leaving,
    /// A tiny peek at the edge (`peek_loop`, `peek_side_loop`).
    Peeking,
    /// Coming back with a jump, until it lands.
    Returning,
}

/// A hide, as the scene shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneHide {
    pub edge: HideEdge,
    pub phase: HidePhase,
    /// Seconds in `phase`.
    pub time: f32,
    /// How far it peeks out now, 0 (the least) to 1 (its eyes over the
    /// edge, the pointer near).
    pub peek: f32,
    /// During a call or a Focus: no particles, nothing loud.
    pub quiet: bool,
}

/// What a toy is (docs/creature.md, "Toys"): each kind plays with its
/// own ([`crate::creature::kind::Kind::toys`]), each drawn from its prop
/// ([`ToyLook::prop`]) and played with as the jelly's dish, marble or suds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToyLook {
    /// The jelly's: the bubbleberry dish, the glass marble, the suds pile.
    Bubbleberries,
    Marble,
    Suds,
    /// Caillou's: a slate with three crystal shards, a river pebble.
    Crystals,
    Pebble,
    /// Tiggy's: a ball of yarn, a feather.
    Yarn,
    Feather,
    /// Melow's: a tray with three little juice boxes, a beach ball.
    Juice,
    BeachBall,
    /// Sprig's: a saucer with three tiny watering cans, a dandelion puff.
    WateringCan,
    Dandelion,
}

impl ToyLook {
    /// Its prop: a GLB in its kind's folder (`render::toys`).
    pub fn prop(self) -> &'static str {
        match self {
            Self::Bubbleberries => "prop_dish.glb",
            Self::Marble => "prop_marble.glb",
            Self::Suds => "prop_foam.glb",
            Self::Crystals => "prop_crystals.glb",
            Self::Pebble => "prop_pebble.glb",
            Self::Yarn => "prop_yarn.glb",
            Self::Feather => "prop_feather.glb",
            Self::Juice => "prop_juice.glb",
            Self::BeachBall => "prop_beachball.glb",
            Self::WateringCan => "prop_watering_can.glb",
            Self::Dandelion => "prop_dandelion.glb",
        }
    }

    /// A ball that rolls as it goes (a feather skates along, rocking).
    pub fn rolls(self) -> bool {
        self != Self::Feather
    }

    /// How a ball of this look that has rolled `spin` radians is turned: a
    /// ball rolls; a feather rocks from side to side as it skates.
    pub fn turn(self, spin: f32) -> Quat {
        if self.rolls() {
            Quat::from_rotation_z(spin) * Quat::from_rotation_x(0.6 * spin)
        } else {
            Quat::from_rotation_z(0.22 * (0.8 * spin).sin())
                * Quat::from_rotation_y(0.3 * (0.5 * spin).sin())
        }
    }
}

/// One of its toys (docs/creature.md), as the behaviour has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToyKind {
    /// The dish (or what stands for it: Caillou's crystals), with this many
    /// bites left on it (0 to 3).
    Dish { berries: u8 },
    /// The marble, or a ball that stands for it (`look`).
    Marble { look: ToyLook },
    /// A suds pile on the floor, with this many foam bubbles left.
    Foam { left: u8 },
}

/// The toy the jelly is busy with, and where it is: what it looks at, walks to,
/// eats from or plays with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneToy {
    pub kind: ToyKind,
    /// Its bottom centre relative to the creature's origin, points, y above
    /// the ground.
    pub position: Vec2,
    /// Points per second.
    pub velocity: Vec2,
    /// In the creature's hands: the motion engine draws it (the dish while
    /// it eats, the marble while `play_marble` holds it, a toy of a kind's
    /// own play while it is held or flies within the creature's window);
    /// otherwise its own window does.
    pub held: bool,
    /// The beat of its kind's own play it is in, if any
    /// ([`crate::creature::play`]): the motion engine plays its clip and
    /// draws the toy in its hold.
    pub beat: Option<SceneBeat>,
}

/// A beat of a kind's own play, as the scene shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneBeat {
    pub beat: &'static Beat,
    /// Counts the beats it has played: the same beat again in a row is a
    /// new one (its clip starts over).
    pub serial: u32,
    /// Seconds into it.
    pub time: f32,
    /// The cue that put the toy (a dish: its bite) in its hold, and
    /// seconds since, while it is there.
    pub hold: Option<(&'static Cue, f32)>,
}

/// The pendulum of a held creature.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    /// Swing away from hanging straight down, radians.
    pub swing: f32,
    /// Its rate, radians per second.
    pub swing_velocity: f32,
    /// Just picked up: the feet kick (`grabbed_kick`).
    pub kicking: bool,
    /// Seconds since it was picked up.
    pub time: f32,
}

/// The screen edge a clinging creature holds on to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClingSide {
    /// The screen's left edge (socket `socket_cling_R`).
    Left,
    /// The screen's right edge (socket `socket_cling_L`).
    Right,
    /// The top edge, hooked by the antenna loop (`socket_cling_top`).
    Top,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cling {
    pub side: ClingSide,
    /// Points per second down the edge; 0 while it holds still.
    pub slide_speed: f32,
    /// Seconds since it grabbed the edge.
    pub time: f32,
}

/// What goes on around the creature that colours how it moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// Something works for the user and the `…` shows.
    pub thinking: bool,
    /// Of that, quiet work in the background.
    pub background_busy: bool,
    /// Something waits for the user.
    pub waiting: bool,
    /// The detail view is open over it.
    pub panel_open: bool,
    /// Focus mode (from `Reaction::Focus` until `Reaction::Calm`).
    pub focus: bool,
    /// In a call (from `Reaction::Quiet` until `Reaction::Calm`).
    pub in_call: bool,
    /// Music plays at this tempo (from `Reaction::Dance`).
    pub music_bpm: Option<f32>,
    /// A reply to the user streams in: the mouth runs syllables and the
    /// antenna bobs (docs/creature.md, "Talking").
    pub talking: Option<Talk>,
    /// Late at night on the Mac's clock (21 h to 6 h, the sky's night): a
    /// plant droops a little (docs/sprig.md, "In the app").
    pub night: bool,
}

/// A reply streaming in, from its first text until the request ends.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Talk {
    /// Characters of reply text that arrived this tick; 0 between chunks
    /// (a reply arrives in whole blocks, so the motion engine spreads each
    /// one into syllables at its own pace).
    pub chars_this_tick: u32,
    /// Seconds since the reply's first text arrived.
    pub since: f32,
}

impl Mood {
    /// The mood from the app's flags and the reaction modes, not talking.
    pub fn new(
        thinking: bool,
        background_busy: bool,
        waiting: bool,
        panel_open: bool,
        modes: Modes,
    ) -> Self {
        Self {
            thinking,
            background_busy,
            waiting,
            panel_open,
            focus: modes.focus,
            in_call: modes.in_call,
            music_bpm: modes.music_bpm.map(f32::from),
            talking: None,
            night: false,
        }
    }
}

/// The reaction playing, and for how long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveReaction {
    pub reaction: Reaction,
    pub age: f32,
}

/// The behaviour's state, every tick, for the animator. Fields are added as
/// the creature grows: build one in a test with `..Default::default()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureScene {
    pub activity: SceneActivity,
    /// Seconds since `activity` started.
    pub activity_time: f32,
    /// The creature's origin (on the ground between its feet), in screen
    /// points, y above the ground.
    pub position: Vec2,
    /// Points per second.
    pub velocity: Vec2,
    /// -1 facing left .. 1 facing right, tweened over a quarter second
    /// through 0 when it turns.
    pub facing: f32,
    /// Its spin in the screen plane: rolling, tumbling (radians).
    pub roll: f32,
    /// The pointer relative to `position`, in points, when it is known.
    pub pointer: Option<Vec2>,
    pub held: Option<Held>,
    pub cling: Option<Cling>,
    /// How petted it is right now, 0 .. 1 (1 while it purrs).
    pub petting: f32,
    pub reaction: Option<ActiveReaction>,
    pub mood: Mood,
    /// The user's size factor (1: 1 m = 150 pt).
    pub size: f32,
    /// The toy it is busy with (the jelly only), if any.
    pub toy: Option<SceneToy>,
    /// Advances by one each behaviour tick: seed random choices with it so a
    /// replayed scene gives the same frame.
    pub tick: u64,
    /// The antic it plays while `activity` is `Idle`, if any.
    pub antic: Option<Antic>,
    /// The hide while `activity` is `Hiding`.
    pub hide: Option<SceneHide>,
    /// It holds the system pointer it caught (`PointerPlay::Catch`).
    pub caught: bool,
}

impl Default for CreatureScene {
    fn default() -> Self {
        Self {
            activity: SceneActivity::Idle,
            activity_time: 0.0,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            facing: 1.0,
            roll: 0.0,
            pointer: None,
            held: None,
            cling: None,
            petting: 0.0,
            reaction: None,
            mood: Mood::default(),
            size: 1.0,
            toy: None,
            tick: 0,
            antic: None,
            hide: None,
            caught: false,
        }
    }
}
