//! What the motion engine gets each tick: the activity each `Doing` shows,
//! and the whole [`CreatureScene`].

use glam::Vec2;

use super::doing::Doing;
use super::{Attention, Creature};
use crate::creature::scene::{
    ActiveReaction, Cling, CreatureScene, Held, HideEdge, Mood, SceneActivity, SceneHide,
};

impl Creature {
    /// The activity the scene shows now (the live check's trace).
    pub fn activity(&self) -> SceneActivity {
        match self.doing {
            Doing::Rest(_) => SceneActivity::Idle,
            Doing::Stroll(_) => SceneActivity::Walking,
            Doing::Doze(_) => SceneActivity::Sleeping,
            Doing::Carried(_) => SceneActivity::Held,
            Doing::Airborne(_) => SceneActivity::Falling,
            Doing::Hang(_) => SceneActivity::Clinging,
            // On its way to the dish, it waddles.
            Doing::Eat(_) if self.is_going_to_dish() => SceneActivity::Walking,
            Doing::Eat(_) => SceneActivity::Eating,
            Doing::Chase(_) => SceneActivity::Chasing,
            Doing::Play(_) => SceneActivity::Playing,
            Doing::Own(own) => own.activity(),
            Doing::Hiccup(_) => SceneActivity::Hiccuping,
            Doing::Roll(_) => SceneActivity::Rolling,
            Doing::Leap(_) => SceneActivity::ChasingHoop,
            Doing::Hunt(_) => SceneActivity::Hunting,
            Doing::Antic(_) => SceneActivity::Idle,
            Doing::Hide(_) | Doing::Backstage(_) => SceneActivity::Hiding,
            Doing::Entrance(e) => e.activity(&self.body.footprint),
        }
    }

    /// The state the motion engine animates. Its `roll` stays 0: the
    /// engine spins the jelly itself from its speed and its own tumble.
    pub fn scene(&self, attention: Attention) -> CreatureScene {
        let fp = &self.body.footprint;
        let origin = self.body.origin();
        let point = |p: glam::DVec2| Vec2::new(p.x as f32, p.y as f32);
        let activity = self.activity();
        let held = match self.doing {
            Doing::Carried(carried) => Some(Held {
                swing: carried.swing as f32,
                swing_velocity: carried.swing_rate as f32,
                kicking: carried.since < self.temperament.kick,
                time: carried.since as f32,
            }),
            _ => None,
        };
        let cling = match self.doing {
            Doing::Hang(hang) => Some(Cling {
                side: hang.cling_side(),
                slide_speed: hang.slide as f32,
                time: hang.since as f32,
            }),
            _ => None,
        };
        let mood = Mood {
            night: attention.night,
            ..Mood::new(
                attention.working,
                false,
                attention.waiting,
                attention.panel_open,
                self.reactions.modes(),
            )
        };
        CreatureScene {
            activity,
            activity_time: if activity == self.scene_seen.0 {
                self.scene_seen.1 as f32
            } else {
                0.0
            },
            position: point(origin),
            velocity: point(self.measured),
            facing: self.body.turn as f32,
            // Upside down at the top of the screen (a peek of the
            // welcome's): the engine turns it about `backstage::top_pivot`.
            roll: if self.cut_edge() == Some(HideEdge::Top)
                && matches!(self.doing, Doing::Backstage(_))
            {
                std::f32::consts::PI
            } else {
                0.0
            },
            pointer: self.pointer.at().map(|p| point(p - origin)),
            held,
            cling,
            petting: self.fondness.glow(),
            reaction: self
                .reactions
                .current()
                .map(|(reaction, age)| ActiveReaction {
                    reaction,
                    age: age as f32,
                }),
            mood,
            size: fp.size as f32,
            toy: self.scene_toy(origin),
            tick: self.ticks,
            antic: self.antic(),
            hide: match self.doing {
                Doing::Hide(hidden) => Some(SceneHide {
                    edge: hidden.edge,
                    phase: hidden.phase,
                    time: hidden.since as f32,
                    peek: hidden.peek as f32,
                    quiet: self.hushed(),
                }),
                Doing::Backstage(b) => {
                    let (edge, phase, time, peek) = b.scene_hide();
                    Some(SceneHide {
                        edge,
                        phase,
                        time: time as f32,
                        peek: peek as f32,
                        quiet: false,
                    })
                }
                _ => None,
            },
            caught: self.caught.is_some(),
        }
    }
}
