//! A new kind of wibble chosen in Settings (docs/creature.md, "Kinds"):
//! never a cut. The wibble on the desktop leaves the way it hides, a
//! burrow into the floor where it stands (a fade with Reduce Motion);
//! underground, the new kind's asset and motion meta are loaded in its
//! place (the old one's renderer and buffers let go), the windows
//! cross-fade into its habitat, and it comes up out of the floor with its
//! ta-da, where the other one was. The portraits the chooser asks for
//! (`ui::portraits`) are taken in here too, each tick.
//!
//! The steps are pure ([`Swap::advance`]); the core does what each says.

use crate::creature::kind::{self, Kind};
use crate::creature::scene::{HideEdge, HidePhase};
use crate::ui;
use crate::ui::design::{habitat, motion, palette};

use super::core::Core;

/// Where a swap is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// The one on the desktop is to leave, or leaving (`asked`: its burrow
    /// started).
    Leaving { asked: bool },
    /// Underground, the new one loaded: its renderer compiles.
    Loading,
    /// The new one comes up, until it has landed.
    Arriving,
}

/// What the core does on this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Nothing,
    /// Ask it to burrow into the floor.
    Leave,
    /// Put the new kind on stage, the windows in its habitat.
    Load,
    /// Call it back up.
    Arrive,
    /// It is over.
    Done,
}

/// What a kind chosen while the wibble waits backstage (the welcome)
/// does on this tick: no burrow and no way back up there, it is out of
/// sight already; it goes in once all out of sight (not while it burrows
/// away first, nor in the middle of a peek, which is asked to duck), or
/// at once when `now` (the welcome over: the one that comes is the one
/// chosen).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InPlace {
    Nothing,
    /// A peek under way ducks; the kind goes in once it is away.
    Wait,
    Load,
}

/// [`InPlace`] for a kind `wanted` other than the one on stage, the
/// wibble all out of sight or not.
pub(crate) fn in_place(other: bool, away: bool, now: bool) -> InPlace {
    match (other, away || now) {
        (false, _) => InPlace::Nothing,
        (true, true) => InPlace::Load,
        (true, false) => InPlace::Wait,
    }
}

/// A swap under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Swap {
    pub stage: Stage,
}

impl Swap {
    pub fn new() -> Swap {
        Swap {
            stage: Stage::Leaving { asked: false },
        }
    }

    /// One tick: how the creature hides now (`None`: it does not), whether
    /// the new kind's renderer is ready, and whether it may leave now (on
    /// the floor: not while it is carried, falls, flies or hangs; it waits
    /// for its landing as for the end of a carry).
    pub fn advance(&mut self, hiding: Option<HidePhase>, ready: bool, may_leave: bool) -> Act {
        match self.stage {
            Stage::Leaving { asked } => match hiding {
                // Out of sight (or hidden already): the new one goes in.
                Some(HidePhase::Peeking) => {
                    self.stage = Stage::Loading;
                    Act::Load
                }
                Some(HidePhase::Leaving) => Act::Nothing,
                // Not gone yet (or brought back before it was gone).
                _ if may_leave && !(asked && hiding.is_some()) => {
                    self.stage = Stage::Leaving { asked: true };
                    Act::Leave
                }
                _ => Act::Nothing,
            },
            Stage::Loading if ready => {
                self.stage = Stage::Arriving;
                Act::Arrive
            }
            Stage::Loading => Act::Nothing,
            Stage::Arriving if hiding.is_none() => Act::Done,
            Stage::Arriving => Act::Nothing,
        }
    }
}

impl Core {
    /// The kind the setup asks for differs from the one shown: a swap
    /// starts (once; one under way follows the last choice).
    pub(crate) fn want_kind(&mut self, wanted: &'static Kind) {
        // Backstage (the welcome), it goes in where it waits instead
        // (`Core::kind_backstage`).
        if self.creature.is_backstage() {
            return;
        }
        if self.swap.is_none() && wanted != self.kind {
            self.swap = Some(Swap::new());
        }
    }

    /// Shows `kind` at once, without a swap: at launch, for the kind saved.
    pub(crate) fn show_kind(&mut self, kind: &'static Kind, theme: usize) {
        self.kind = kind;
        self.fit_kind();
        let variant = kind.variant(theme);
        self.stage.load(kind, variant.palette);
        self.release_old_kind();
        habitat::set_current(kind.id);
        palette::set_theme(variant.id);
        self.take_habitat(false);
    }

    /// The creature takes its kind's temperament, toys and own play, and it and its
    /// windows its footprint, at the size it has.
    fn fit_kind(&mut self) {
        self.creature.set_temperament(self.kind.temperament);
        self.creature.set_toys(self.kind.toys);
        self.creature.set_own_play(self.kind.own_play());
        // Its toys in the Play menu.
        self.refresh_menu();
        let size = self.creature.footprint().size;
        super::setup::resize(self, size);
    }

    /// Every creature window lets the old kind's renderer and buffers go
    /// now, the hidden ones too.
    fn release_old_kind(&self) {
        let generation = self.stage.generation();
        for window in self.windows.all() {
            window.release_live(generation);
        }
    }

    /// The windows take the habitat on screen: drawn anew, cross-fading
    /// when `fade`.
    fn take_habitat(&mut self, fade: bool) {
        self.detail.take_habitat(fade);
        self.pocket.take_habitat(fade);
        let name = self.tr.name().to_string();
        let who = super::setup::Who {
            name: &name,
            ..super::setup::Who::of(&self.tr)
        };
        super::setup::restring(self, &who);
    }

    /// `wanted` on stage in place of the one there, its windows taking
    /// its habitat (cross-fading when `fade`).
    fn load_kind(&mut self, wanted: &'static Kind, fade: bool) {
        self.kind = wanted;
        self.fit_kind();
        let variant = wanted.variant(self.setup.theme);
        self.stage.load(wanted, variant.palette);
        self.release_old_kind();
        let changed = habitat::set_current(wanted.id);
        palette::set_theme(variant.id);
        if changed {
            self.take_habitat(fade);
        }
    }

    /// While the wibble waits backstage (the welcome): the kind chosen
    /// goes in where it waits, once it is all out of sight (`now`: at
    /// once), with its own reach at the edges. Many chosen in a row: the
    /// last one, once.
    pub(crate) fn kind_backstage(&mut self, now: bool) {
        if !self.creature.is_backstage() {
            return;
        }
        let wanted = kind::of(self.setup.kind).unwrap_or(&kind::JELLY);
        let away = self.creature.is_away_backstage();
        match in_place(wanted != self.kind, away, now) {
            InPlace::Nothing => {}
            InPlace::Wait => self.creature.duck(),
            InPlace::Load => {
                self.swap = None;
                self.load_kind(wanted, true);
                self.go_backstage(false);
                // Its page draws the new one, its egg hatching anew.
                self.welcome_changed();
            }
        }
    }

    /// After the behaviour's steps: the swap's next step, and the
    /// portraits as they come in.
    pub(crate) fn tend_swap(&mut self) {
        ui::portraits::collect();
        self.kind_backstage(false);
        let Some(mut swap) = self.swap else {
            return;
        };
        let wanted = kind::of(self.setup.kind).unwrap_or(&kind::JELLY);
        let hiding = self.creature.hiding().map(|(_, phase)| phase);
        let act = swap.advance(hiding, self.stage.ready(), self.creature.is_on_floor());
        self.swap = Some(swap);
        match act {
            Act::Nothing => {}
            Act::Leave => {
                // A bow into the floor where it stands: it keeps its place.
                self.creature.hide(HideEdge::Bottom, motion::reduced());
            }
            Act::Load => {
                if wanted != self.kind {
                    self.load_kind(wanted, true);
                }
            }
            Act::Arrive => self.creature.come_back(),
            Act::Done => {
                self.swap = None;
                // Another kind chosen while this one came: again.
                self.want_kind(wanted);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leaves_loads_underground_then_comes_back() {
        let mut swap = Swap::new();
        assert_eq!(swap.advance(None, false, true), Act::Leave);
        assert_eq!(
            swap.advance(Some(HidePhase::Leaving), false, true),
            Act::Nothing
        );
        assert_eq!(
            swap.advance(Some(HidePhase::Peeking), false, true),
            Act::Load
        );
        assert_eq!(
            swap.advance(Some(HidePhase::Peeking), false, true),
            Act::Nothing
        );
        assert_eq!(
            swap.advance(Some(HidePhase::Peeking), true, true),
            Act::Arrive
        );
        assert_eq!(
            swap.advance(Some(HidePhase::Returning), true, true),
            Act::Nothing
        );
        assert_eq!(swap.advance(None, true, true), Act::Done);
    }

    #[test]
    fn carried_it_waits_and_hidden_it_swaps_at_once() {
        let mut swap = Swap::new();
        assert_eq!(swap.advance(None, true, false), Act::Nothing);
        assert_eq!(swap.advance(None, true, true), Act::Leave);
        let mut hidden = Swap::new();
        assert_eq!(
            hidden.advance(Some(HidePhase::Peeking), true, true),
            Act::Load
        );
    }

    #[test]
    fn brought_back_before_it_was_gone_it_waits_to_land_then_leaves_again() {
        let mut swap = Swap::new();
        assert_eq!(swap.advance(None, false, true), Act::Leave);
        assert_eq!(
            swap.advance(Some(HidePhase::Returning), false, true),
            Act::Nothing
        );
        assert_eq!(swap.advance(None, false, true), Act::Leave);
    }

    #[test]
    fn backstage_a_kind_goes_in_once_out_of_sight_never_half_seen() {
        assert_eq!(in_place(false, true, false), InPlace::Nothing);
        assert_eq!(in_place(false, false, true), InPlace::Nothing);
        // Burrowing away first, or peeking: it waits (the peek ducks).
        assert_eq!(in_place(true, false, false), InPlace::Wait);
        assert_eq!(in_place(true, true, false), InPlace::Load);
        // The welcome over: in at once, the one that comes is the one
        // chosen.
        assert_eq!(in_place(true, false, true), InPlace::Load);
    }
}
