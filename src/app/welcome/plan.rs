//! The welcome's steps, pure: the pocket chosen and what it turns on,
//! the permissions its cards need, the steps that follow from it, where
//! the user is among them, and what is saved so a welcome left half-way
//! starts again where it stopped.

use serde::{Deserialize, Serialize};

use crate::modules::access::Permission;

/// The helpers the pocket's step decides, by module id, alphabetical: the
/// modules of the "For you" group with a switch. The senses (calls,
/// music, Focus, presence...) are the creature's own reactions and stay
/// as they are; the brain is never turned on here.
pub const HELPERS: [&str; 11] = [
    "agenda",
    "agents",
    "battery",
    "clipboard",
    "disk",
    "keep_awake",
    "network",
    "note",
    "reminders",
    "system",
    "timer",
];

/// A card the pocket's step offers: its id, its helper, and the
/// permission that helper needs, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offered {
    pub card: &'static str,
    pub module: &'static str,
    pub need: Option<Need>,
}

const fn offered(card: &'static str, module: &'static str, need: Option<Need>) -> Offered {
    Offered { card, module, need }
}

/// The cards the pocket's step lists, in its order: a card per helper,
/// the everyday ones first.
pub const CARDS: [Offered; 11] = [
    offered("battery/battery", "battery", None),
    offered("timer/timer", "timer", None),
    offered("note/note", "note", None),
    offered("system/cpu", "system", None),
    offered("keep_awake/keep_awake", "keep_awake", None),
    offered("agenda/agenda", "agenda", Some(Need::Calendars)),
    offered("reminders/reminders", "reminders", Some(Need::Reminders)),
    offered("clipboard/clipboard", "clipboard", Some(Need::Clipboard)),
    offered("network/network", "network", None),
    offered("disk/disk", "disk", None),
    offered("agents/claude", "agents", None),
];

/// The cards the step lists on this Mac, in [`CARDS`]'s order: all of
/// them, less the battery's on a Mac without one (Keep awake stands in).
pub fn listed(battery: bool) -> Vec<Offered> {
    CARDS
        .iter()
        .copied()
        .filter(|offered| battery || offered.module != "battery")
        .collect()
}

/// The id the tile kept for what matters now goes by among the tiles.
pub const URGENT: &str = "urgent";

/// The most tiles the pocket's step puts in the pocket, the one for what
/// matters now counted: all a pocket holds ([`Grid::MOST`], five by four),
/// more than the step lists, so every card can go in.
///
/// [`Grid::MOST`]: crate::module::pocket::Grid::MOST
pub const MOST: usize = 20;

/// A quick way to fill the pocket, at the top of its step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chip {
    /// The creature alone: no helper, an empty pocket.
    Creature,
    /// Three everyday cards that need no permission, and what matters now.
    Essentials,
    /// Every helper on, the pocket full, each permission asked at its own
    /// step.
    Everything,
}

impl Chip {
    pub const ALL: [Chip; 3] = [Chip::Creature, Chip::Essentials, Chip::Everything];

    /// Its id, as the welcome's modes were saved before it ("sidekick"
    /// for the essentials): a welcome left half-way resumes on it.
    pub fn id(self) -> &'static str {
        match self {
            Chip::Creature => "creature",
            Chip::Essentials => "sidekick",
            Chip::Everything => "everything",
        }
    }

    pub fn from_id(id: &str) -> Option<Chip> {
        Chip::ALL.into_iter().find(|chip| chip.id() == id)
    }

    /// The cards it puts in the pocket, row by row, before the tile for
    /// what matters now; `battery`: this Mac has one (else Keep awake
    /// stands in for it).
    fn cards(self, battery: bool) -> Vec<&'static str> {
        let power = if battery {
            "battery/battery"
        } else {
            "keep_awake/keep_awake"
        };
        match self {
            Chip::Creature => Vec::new(),
            Chip::Essentials => vec![power, "timer/timer", "note/note"],
            // Every card this Mac lists: "Everything" means all of them.
            Chip::Everything => listed(battery).iter().map(|o| o.card).collect(),
        }
    }
}

/// What the pocket's step chose: the cards in the pocket, in order, and
/// whether the last cell is kept for what matters now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pick {
    /// Card ids among [`CARDS`], in the pocket's order.
    pub cards: Vec<&'static str>,
    pub urgent: bool,
    /// Every helper turned on, even those whose card is not in the pocket
    /// ([`Chip::Everything`]).
    pub every: bool,
    /// Changed on the step: a welcome run again changes nothing until
    /// then.
    pub touched: bool,
}

impl Pick {
    /// What `chip` picks.
    pub fn chip(chip: Chip, battery: bool) -> Pick {
        Pick {
            cards: chip.cards(battery),
            urgent: chip != Chip::Creature,
            every: chip == Chip::Everything,
            touched: true,
        }
    }

    /// The pocket as it is: its cards among [`CARDS`] (`held`, in its
    /// order), and whether it keeps a tile for what matters now. Nothing
    /// changes unless the step is touched.
    pub fn kept(held: &[String], urgent: bool) -> Pick {
        let mut cards: Vec<&'static str> = held
            .iter()
            .filter_map(|id| CARDS.iter().find(|o| o.card == id).map(|o| o.card))
            .collect();
        cards.dedup();
        cards.truncate(MOST - usize::from(urgent));
        Pick {
            cards,
            urgent,
            every: false,
            touched: false,
        }
    }

    /// The chip it is, if one: what the chips' row shows chosen.
    pub fn chip_of(&self, battery: bool) -> Option<Chip> {
        Chip::ALL.into_iter().find(|chip| {
            let other = Pick::chip(*chip, battery);
            other.urgent == self.urgent
                && other.every == self.every
                && other.cards.len() == self.cards.len()
                && other.cards.iter().all(|card| self.cards.contains(card))
        })
    }

    /// How many cells it fills.
    pub fn tiles(&self) -> usize {
        self.cards.len() + usize::from(self.urgent)
    }

    /// Whether another tile has room.
    pub fn room(&self) -> bool {
        self.tiles() < MOST
    }

    /// `card` in or out of the pocket (in at the end); false when the
    /// pocket is full (nothing changes then) or the card is unknown.
    pub fn toggle(&mut self, card: &str) -> bool {
        if let Some(at) = self.cards.iter().position(|c| *c == card) {
            self.cards.remove(at);
        } else {
            let Some(known) = CARDS.iter().find(|o| o.card == card) else {
                return false;
            };
            if !self.room() {
                return false;
            }
            self.cards.push(known.card);
        }
        self.touched = true;
        true
    }

    /// The tile for what matters now kept or not; false when the pocket
    /// is full.
    pub fn toggle_urgent(&mut self) -> bool {
        if !self.urgent && !self.room() {
            return false;
        }
        self.urgent = !self.urgent;
        self.touched = true;
        true
    }

    /// The tiles row by row: its cards, then [`URGENT`].
    pub fn tiles_held(&self) -> Vec<&'static str> {
        let mut tiles = self.cards.clone();
        if self.urgent {
            tiles.push(URGENT);
        }
        tiles
    }

    /// The columns its pocket has, as the pocket lays that many tiles
    /// out ([`crate::module::pocket::columns_for`]).
    pub fn columns(&self) -> usize {
        usize::from(crate::module::pocket::columns_for(self.tiles()))
    }

    /// The permissions its helpers need, each at its own step, in
    /// [`Need::ALL`]'s order: never one shipped off by default.
    pub fn needs(&self) -> Vec<Need> {
        self.needs_but(crate::modules::OFF_BY_DEFAULT)
    }

    fn needs_but(&self, off: &[&str]) -> Vec<Need> {
        Need::ALL
            .into_iter()
            .filter(|need| !off.contains(&need.module()))
            .filter(|need| self.every || self.holds_module(need.module()))
            .collect()
    }

    fn holds_module(&self, module: &str) -> bool {
        self.cards
            .iter()
            .any(|card| card.split('/').next() == Some(module))
    }

    /// Every helper's switch as it sets them: on for those whose card is
    /// in the pocket (all with [`Pick::every`]), off for the others; one
    /// whose permission it asks for is left alone (its step turns it on).
    /// Never one shipped off by default.
    pub fn switches(&self) -> Vec<(&'static str, bool)> {
        self.switches_but(crate::modules::OFF_BY_DEFAULT)
    }

    fn switches_but(&self, off: &[&str]) -> Vec<(&'static str, bool)> {
        let needed: Vec<&str> = self
            .needs_but(off)
            .iter()
            .map(|need| need.module())
            .collect();
        HELPERS
            .iter()
            .filter(|id| !needed.contains(id))
            .map(|id| {
                let on = (self.every || self.holds_module(id)) && !off.contains(id);
                (*id, on)
            })
            .collect()
    }

    /// As saved.
    fn saved(&self) -> SavedPick {
        SavedPick {
            cards: self.cards.iter().map(|c| c.to_string()).collect(),
            urgent: self.urgent,
            every: self.every,
            touched: self.touched,
        }
    }

    /// Read back from `saved`: the cards this build knows.
    fn from_saved(saved: &SavedPick) -> Pick {
        Pick {
            touched: saved.touched,
            every: saved.every,
            ..Pick::kept(&saved.cards, saved.urgent)
        }
    }
}

/// A helper that needs macOS's permission, and its step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Need {
    Calendars,
    Reminders,
    Clipboard,
}

impl Need {
    pub const ALL: [Need; 3] = [Need::Calendars, Need::Reminders, Need::Clipboard];

    pub fn module(self) -> &'static str {
        match self {
            Need::Calendars => "agenda",
            Need::Reminders => "reminders",
            Need::Clipboard => "clipboard",
        }
    }

    pub fn permission(self) -> Permission {
        match self {
            Need::Calendars => Permission::Calendars,
            Need::Reminders => Permission::Reminders,
            Need::Clipboard => Permission::Pasteboard,
        }
    }

    /// Whether its button asks macOS itself (the calendar, the
    /// reminders: one question, the helper turned on once allowed), or
    /// turns the helper on, macOS asking when it first reads (the
    /// clipboard: "Paste from Other Apps", asked each time until always
    /// allowed in System Settings).
    pub fn asks_first(self) -> bool {
        !matches!(self, Need::Clipboard)
    }
}

/// One step of the welcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    /// The egg hatches.
    Hello,
    /// Which wibble: only where more than one kind is there to choose.
    Kind,
    Name,
    /// "Tu" or "vous": in French only.
    Address,
    Colour,
    /// The pocket: its cards, seen above the wibble.
    Pocket,
    /// Whether it gets a brain, and who answers.
    Brain,
    /// A permission a card of the pocket needs.
    Allow(Need),
    /// Whether Wibble opens at login: only where macOS can (the app in
    /// Applications).
    Login,
    /// How it works: click, right click, the shortcut.
    Tips,
}

impl Step {
    pub fn id(self) -> &'static str {
        match self {
            Step::Hello => "hello",
            Step::Kind => "kind",
            Step::Name => "name",
            Step::Address => "address",
            Step::Colour => "colour",
            Step::Pocket => "pocket",
            Step::Brain => "brain",
            Step::Allow(Need::Calendars) => "calendars",
            Step::Allow(Need::Reminders) => "reminders",
            Step::Allow(Need::Clipboard) => "clipboard",
            Step::Login => "login",
            Step::Tips => "tips",
        }
    }

    pub fn from_id(id: &str) -> Option<Step> {
        let all = [
            Step::Hello,
            Step::Kind,
            Step::Name,
            Step::Address,
            Step::Colour,
            Step::Pocket,
            Step::Brain,
            Step::Allow(Need::Calendars),
            Step::Allow(Need::Reminders),
            Step::Allow(Need::Clipboard),
            Step::Login,
            Step::Tips,
        ];
        // The pocket's step was the mode's before it.
        let id = if id == "mode" { "pocket" } else { id };
        all.into_iter().find(|step| step.id() == id)
    }
}

/// The steps offered whatever the pocket, as this Mac and this Wibble
/// allow them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    /// Wibble speaks French: it asks whether it says "tu" or "vous"
    /// right after the name.
    pub french: bool,
    /// macOS can open this app at login: offered right before the tips.
    pub login: bool,
    /// More than one kind of wibble is there: which one, right after
    /// the egg hatched (its name, its voice and its colours follow).
    pub kinds: bool,
    /// The brain is there to give: right after the pocket.
    pub brain: bool,
    /// This Mac has no battery: Keep awake stands in for its card.
    pub no_battery: bool,
}

/// The steps for a pocket whose cards need `needs` (or for a welcome run
/// again and left as it is, those of the helpers already on that are not
/// allowed yet), and those `offer` allows.
pub fn steps(needs: &[Need], offer: Offer) -> Vec<Step> {
    let mut steps = vec![Step::Hello];
    if offer.kinds {
        steps.push(Step::Kind);
    }
    steps.push(Step::Name);
    if offer.french {
        steps.push(Step::Address);
    }
    steps.extend([Step::Colour, Step::Pocket]);
    if offer.brain {
        steps.push(Step::Brain);
    }
    steps.extend(needs.iter().map(|need| Step::Allow(*need)));
    if offer.login {
        steps.push(Step::Login);
    }
    steps.push(Step::Tips);
    steps
}

/// Where the user is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The pocket chosen on its step.
    pub pick: Pick,
    /// The welcome runs again (from Settings): nothing changes unless
    /// asked.
    pub again: bool,
    /// The steps offered whatever the pocket.
    offer: Offer,
    /// Run again: the helpers on that macOS does not allow yet.
    keep_needs: Vec<Need>,
    steps: Vec<Step>,
    at: usize,
}

impl Plan {
    /// A new welcome, on its first step, with the steps `offer` allows:
    /// a first one picks the essentials; one run again starts from
    /// `kept`, the pocket as it is, and changes nothing unless asked.
    pub fn new(again: bool, kept: Pick, keep_needs: &[Need], offer: Offer) -> Plan {
        let pick = if again {
            kept
        } else {
            Pick::chip(Chip::Essentials, !offer.no_battery)
        };
        let mut plan = Plan {
            pick,
            again,
            offer,
            keep_needs: keep_needs.to_vec(),
            steps: Vec::new(),
            at: 0,
        };
        plan.steps = steps(&plan.needs(), offer);
        plan
    }

    /// A welcome left at `saved`, on that step (the step after the
    /// last one there is when it is no longer among the pocket's).
    pub fn resumed(saved: &Saved, kept: Pick, keep_needs: &[Need], offer: Offer) -> Plan {
        let mut plan = Plan::new(saved.again, kept, keep_needs, offer);
        // Saved now: the pocket chosen; saved by an older welcome: the mode
        // chosen then, as the chip it became.
        let pick = match (&saved.pick, Chip::from_id(&saved.mode)) {
            (Some(pick), _) => Some(Pick::from_saved(pick)),
            (None, Some(chip)) => Some(Pick::chip(chip, !offer.no_battery)),
            (None, None) => None,
        };
        if let Some(pick) = pick {
            plan.choose(pick);
        }
        let step = Step::from_id(&saved.step).unwrap_or(Step::Hello);
        let at = |wanted: Step| plan.steps.iter().position(|s| *s == wanted);
        plan.at = at(step).unwrap_or_else(|| match step {
            // A permission the pocket no longer needs, or the login item
            // macOS no longer offers: the tips.
            Step::Allow(_) | Step::Login => plan.steps.len() - 1,
            // Tu or vous, left in French, back in English: the colour.
            Step::Address => at(Step::Colour).unwrap_or(0),
            // A single kind left: its name.
            Step::Kind => at(Step::Name).unwrap_or(0),
            // No brain to give any more: what follows the pocket.
            Step::Brain => at(Step::Pocket).map_or(0, |pocket| pocket + 1),
            _ => 0,
        });
        plan
    }

    /// The permission steps: those of the helpers on, for a welcome run
    /// again whose pocket is left as it is; else those of its cards.
    fn needs(&self) -> Vec<Need> {
        if self.again && !self.pick.touched {
            self.keep_needs.clone()
        } else {
            self.pick.needs()
        }
    }

    /// `pick` chosen: the permission steps follow it.
    pub fn choose(&mut self, pick: Pick) {
        let step = self.step();
        self.pick = pick;
        self.steps = steps(&self.needs(), self.offer);
        self.at = self.steps.iter().position(|s| *s == step).unwrap_or(0);
    }

    /// The pocket left as it is (the step skipped): nothing changes, no
    /// permission asked but those the helpers on lack.
    pub fn keep(&mut self, kept: Pick) {
        self.again = true;
        self.choose(Pick {
            touched: false,
            ..kept
        });
    }

    /// Whether this Mac has a battery.
    pub fn battery(&self) -> bool {
        !self.offer.no_battery
    }

    pub fn step(&self) -> Step {
        self.steps[self.at]
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// Its place among the steps, from 0, and how many there are.
    pub fn progress(&self) -> (usize, usize) {
        (self.at, self.steps.len())
    }

    pub fn is_last(&self) -> bool {
        self.at + 1 == self.steps.len()
    }

    /// On to the next step; false on the last one.
    pub fn next(&mut self) -> bool {
        if self.is_last() {
            return false;
        }
        self.at += 1;
        true
    }

    /// Back one step; false on the first.
    pub fn back(&mut self) -> bool {
        if self.at == 0 {
            return false;
        }
        self.at -= 1;
        true
    }

    /// What is saved now.
    pub fn saved(&self) -> Saved {
        Saved {
            running: true,
            done: false,
            step: self.step().id().to_string(),
            mode: self
                .pick
                .chip_of(self.battery())
                .map_or(String::new(), |chip| chip.id().to_string()),
            again: self.again,
            pick: Some(self.pick.saved()),
        }
    }
}

/// Whether "open at login" starts chosen on its step: yes on a first
/// welcome (the user's Continue is the yes); run again, as it is now.
pub fn login_first(again: bool, on: bool) -> bool {
    !again || on
}

/// What leaving the login step does to macOS's login item, `on` now:
/// the state to set, or nothing when the choice is what it is already.
pub fn login_change(on: bool, chosen: bool) -> Option<bool> {
    (on != chosen).then_some(chosen)
}

/// The welcome in `settings.json` (under `welcome`): whether one is
/// under way and where, or whether it was ever finished.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    /// Under way: the next launch starts it again at `step`.
    pub running: bool,
    /// Finished (or skipped) at least once.
    pub done: bool,
    pub step: String,
    /// The chip the pocket was (the mode, for a welcome saved before the
    /// pocket's step): read only when `pick` is not there.
    pub mode: String,
    pub again: bool,
    /// The pocket chosen so far.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pick: Option<SavedPick>,
}

/// The pocket chosen, as saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedPick {
    pub cards: Vec<String>,
    pub urgent: bool,
    pub every: bool,
    pub touched: bool,
}

impl Saved {
    /// Finished: the next launch goes straight to the creature.
    pub fn finished() -> Saved {
        Saved {
            done: true,
            ..Saved::default()
        }
    }
}

/// What a launch does with the welcome: `fresh` when Wibble never ran on
/// this Mac (no settings at all, and none unreadable), `saved` what the
/// last run left. A first launch starts it; one left half-way resumes;
/// anyone else (an update from before the welcome, a welcome finished)
/// never sees it unless asked.
pub fn at_launch(fresh: bool, saved: &Saved) -> Option<Option<Saved>> {
    if saved.running && !saved.done {
        return Some(Some(saved.clone()));
    }
    if fresh && !saved.done {
        return Some(None);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steps offered but the kind and the brain: French, login.
    fn offer(french: bool, login: bool) -> Offer {
        Offer {
            french,
            login,
            ..Offer::default()
        }
    }

    fn new(again: bool, offer: Offer) -> Plan {
        Plan::new(again, Pick::default(), &[], offer)
    }

    fn resumed(saved: &Saved, offer: Offer) -> Plan {
        Plan::resumed(saved, Pick::default(), &[], offer)
    }

    #[test]
    fn each_chip_fills_the_pocket_and_sets_every_helper() {
        let essentials = Pick::chip(Chip::Essentials, true);
        assert_eq!(
            essentials.tiles_held(),
            ["battery/battery", "timer/timer", "note/note", URGENT]
        );
        assert_eq!(essentials.tiles(), 4, "four items, a pocket of two by two");
        assert_eq!(essentials.columns(), 2);
        assert!(essentials.needs().is_empty(), "nothing asked");
        let switches = essentials.switches();
        assert!(switches.contains(&("timer", true)));
        assert!(switches.contains(&("battery", true)));
        assert!(switches.contains(&("disk", false)));
        assert!(switches.contains(&("system", false)));
        // None of its cards asks a permission: those helpers go off.
        assert!(switches.contains(&("agenda", false)));
        assert_eq!(switches.len(), HELPERS.len());
        // Without a battery, Keep awake stands in.
        let no_battery = Pick::chip(Chip::Essentials, false);
        assert_eq!(no_battery.cards[0], "keep_awake/keep_awake");
        // The creature alone: an empty pocket, every helper off.
        let creature = Pick::chip(Chip::Creature, true);
        assert!(creature.tiles_held().is_empty());
        assert!(creature.switches().iter().all(|(_, on)| !on));
        assert!(creature.needs().is_empty());
        // Everything: every card listed and the tile for what matters
        // now, every helper and permission.
        let everything = Pick::chip(Chip::Everything, true);
        assert_eq!(everything.tiles(), listed(true).len() + 1);
        assert!(everything.columns() >= 3);
        assert!(everything.switches().iter().all(|(_, on)| *on));
        // Those it asks a permission for are left to their step.
        assert_eq!(everything.switches().len(), HELPERS.len() - 3);
        assert_eq!(everything.needs(), Need::ALL);
        // Each card offered once, each of a helper.
        for card in CARDS {
            assert!(HELPERS.contains(&card.module), "{}", card.card);
            assert_eq!(card.card.split('/').next(), Some(card.module));
            assert_eq!(
                card.need,
                Need::ALL
                    .into_iter()
                    .find(|need| need.module() == card.module)
            );
            assert_eq!(CARDS.iter().filter(|c| c.card == card.card).count(), 1);
        }
        for chip in Chip::ALL {
            for card in Pick::chip(chip, true).cards {
                assert!(CARDS.iter().any(|c| c.card == card), "{card}");
            }
            assert_eq!(Pick::chip(chip, true).chip_of(true), Some(chip));
            assert_eq!(Chip::from_id(chip.id()), Some(chip));
        }
    }

    #[test]
    fn a_card_toggled_turns_its_helper_and_its_permission_on_or_off() {
        let mut pick = Pick::chip(Chip::Creature, true);
        assert!(pick.toggle("agenda/agenda"));
        assert_eq!(pick.needs(), [Need::Calendars]);
        assert!(pick.toggle("disk/disk"));
        assert!(pick.switches().contains(&("disk", true)));
        assert!(pick.switches().contains(&("timer", false)));
        assert_eq!(pick.chip_of(true), None, "no chip any more");
        assert!(pick.toggle("agenda/agenda"));
        assert!(pick.needs().is_empty());
        assert!(!pick.toggle("moon/moon"), "an unknown card");
        assert!(pick.touched);
    }

    #[test]
    fn every_card_can_go_in_the_columns_growing_with_them() {
        let mut pick = Pick::chip(Chip::Everything, true);
        assert!(pick.room());
        for card in CARDS {
            if !pick.cards.contains(&card.card) {
                assert!(pick.toggle(card.card), "{}", card.card);
            }
        }
        // Every card the step lists, and the tile for what matters now:
        // all fit in a pocket, which holds more.
        assert_eq!(pick.tiles(), CARDS.len() + 1);
        assert!(pick.tiles() <= MOST);
        assert!(pick.room());
        assert_eq!(pick.columns(), 4);
        assert!(pick.toggle("timer/timer"), "out always works");
        assert!(pick.toggle_urgent() && pick.toggle_urgent());
        // Fewer, narrower.
        let mut few = Pick::chip(Chip::Essentials, true);
        assert_eq!(few.columns(), 2);
        assert!(few.toggle("disk/disk"));
        assert_eq!(few.columns(), 3, "three columns from the fifth");
        // As many as a pocket holds at most: full, nothing more comes in.
        assert_eq!(
            MOST,
            crate::module::pocket::Grid::MOST.cells(),
            "the step offers what a pocket holds"
        );
        // A Mac without a battery lists none: Keep awake stands in.
        assert!(!listed(false).iter().any(|o| o.module == "battery"));
        assert!(listed(false).iter().any(|o| o.module == "keep_awake"));
        assert_eq!(listed(true).len(), CARDS.len());
        let mut full = Pick {
            cards: CARDS.iter().map(|c| c.card).collect(),
            urgent: true,
            ..Pick::default()
        };
        assert!(full.tiles() <= MOST);
        full.urgent = false;
        assert!(full.toggle_urgent());
    }

    #[test]
    fn the_pocket_as_it_is_is_kept_until_touched() {
        let held = [
            "timer/timer".to_string(),
            "pocket/choice".to_string(),
            "shelf/shelf".to_string(),
            "agenda/agenda".to_string(),
        ];
        let kept = Pick::kept(&held, true);
        assert_eq!(kept.cards, ["timer/timer", "agenda/agenda"]);
        assert!(kept.urgent && !kept.touched);
        let plan = Plan::new(true, kept.clone(), &[Need::Reminders], offer(false, false));
        assert_eq!(plan.pick, kept);
        // Run again and untouched: only what the helpers on lack.
        assert!(plan.steps().contains(&Step::Allow(Need::Reminders)));
        assert!(!plan.steps().contains(&Step::Allow(Need::Calendars)));
        // Touched: its cards' permissions.
        let mut touched = plan.clone();
        let mut pick = kept.clone();
        pick.toggle("note/note");
        touched.choose(pick);
        assert!(touched.steps().contains(&Step::Allow(Need::Calendars)));
        assert!(!touched.steps().contains(&Step::Allow(Need::Reminders)));
        // Skipped on a first welcome: as it is.
        let mut first = new(false, offer(false, false));
        first.keep(kept.clone());
        assert!(first.again && !first.pick.touched);
    }

    #[test]
    fn the_steps_follow_the_pocket_chosen() {
        let mut plan = new(false, offer(false, false));
        assert_eq!(plan.pick, Pick::chip(Chip::Essentials, true));
        assert_eq!(
            plan.steps(),
            [
                Step::Hello,
                Step::Name,
                Step::Colour,
                Step::Pocket,
                Step::Tips,
            ]
        );
        for _ in 0..3 {
            assert!(plan.next());
        }
        assert_eq!(plan.step(), Step::Pocket);
        plan.choose(Pick::chip(Chip::Creature, true));
        assert_eq!(plan.step(), Step::Pocket, "it stays on the step");
        assert!(plan.next());
        assert_eq!(plan.step(), Step::Tips);
        assert!(plan.is_last() && !plan.next());
        assert!(plan.back() && plan.back());
        assert_eq!(plan.step(), Step::Colour);
        plan.choose(Pick::chip(Chip::Everything, true));
        assert_eq!(plan.progress(), (2, 8));
    }

    #[test]
    fn a_welcome_left_half_way_starts_again_where_it_stopped() {
        let mut plan = new(false, offer(false, false));
        let mut pick = Pick::chip(Chip::Everything, true);
        pick.toggle("note/note");
        pick.toggle("disk/disk");
        plan.choose(pick.clone());
        while plan.step() != Step::Allow(Need::Clipboard) {
            assert!(plan.next());
        }
        let saved = plan.saved();
        assert_eq!(saved.step, "clipboard");
        assert_eq!(saved.mode, "", "no chip any more");
        let back = resumed(&saved, offer(false, false));
        assert_eq!(back, plan);
        assert_eq!(back.pick, pick);
        // Saved on a step the pocket no longer has: the tips.
        let odd = Saved {
            pick: Some(Pick::chip(Chip::Creature, true).saved()),
            ..saved.clone()
        };
        assert_eq!(resumed(&odd, offer(false, false)).step(), Step::Tips);
        // Anything unknown: from the start, as a first welcome.
        let unknown = Saved {
            running: true,
            step: "moon".into(),
            mode: "jazz".into(),
            ..Saved::default()
        };
        let plan = resumed(&unknown, offer(false, false));
        assert_eq!(
            (plan.step(), plan.pick.clone()),
            (Step::Hello, Pick::chip(Chip::Essentials, true))
        );
    }

    #[test]
    fn a_welcome_saved_on_the_mode_resumes_on_the_pocket_with_its_chip() {
        let old: Saved = serde_json::from_value(serde_json::json!({
            "running": true,
            "step": "mode",
            "mode": "everything",
            "again": false
        }))
        .expect("an older welcome reads");
        let plan = resumed(&old, offer(false, false));
        assert_eq!(plan.step(), Step::Pocket);
        assert_eq!(plan.pick, Pick::chip(Chip::Everything, true));
        let old = Saved {
            step: "calendars".into(),
            ..old
        };
        assert_eq!(
            resumed(&old, offer(false, false)).step(),
            Step::Allow(Need::Calendars)
        );
    }

    #[test]
    fn only_a_first_launch_or_a_welcome_left_half_way_shows_it() {
        let none = Saved::default();
        assert_eq!(at_launch(true, &none), Some(None));
        assert_eq!(at_launch(false, &none), None, "an update never sees it");
        let left = new(false, offer(false, false)).saved();
        assert_eq!(at_launch(false, &left), Some(Some(left.clone())));
        assert_eq!(at_launch(false, &Saved::finished()), None);
        assert_eq!(at_launch(true, &Saved::finished()), None);
    }

    #[test]
    fn every_step_reads_back_from_its_id() {
        for need in Need::ALL {
            let step = Step::Allow(need);
            assert_eq!(Step::from_id(step.id()), Some(step));
        }
        for step in [
            Step::Hello,
            Step::Kind,
            Step::Name,
            Step::Address,
            Step::Colour,
            Step::Pocket,
            Step::Brain,
            Step::Login,
            Step::Tips,
        ] {
            assert_eq!(Step::from_id(step.id()), Some(step));
        }
        assert_eq!(Step::from_id("mode"), Some(Step::Pocket));
    }

    #[test]
    fn in_french_tu_or_vous_comes_right_after_the_name() {
        let mut plan = new(false, offer(true, false));
        assert_eq!(
            plan.steps()[..4],
            [Step::Hello, Step::Name, Step::Address, Step::Colour]
        );
        assert_eq!(plan.progress(), (0, 6));
        plan.next();
        plan.next();
        assert_eq!(plan.step(), Step::Address);
        // A pocket chosen later keeps it.
        plan.choose(Pick::chip(Chip::Creature, true));
        assert_eq!(plan.step(), Step::Address);
        assert!(plan.steps().contains(&Step::Address));
        assert!(
            !new(false, offer(false, false))
                .steps()
                .contains(&Step::Address)
        );
        assert!(!steps(&[], offer(false, false)).contains(&Step::Address));
        // Left there, it starts again there in French; in English, on the
        // step after it.
        let saved = plan.saved();
        assert_eq!(saved.step, "address");
        assert_eq!(resumed(&saved, offer(true, false)).step(), Step::Address);
        assert_eq!(resumed(&saved, offer(false, false)).step(), Step::Colour);
    }

    #[test]
    fn opening_at_login_is_offered_right_before_the_tips_where_macos_can() {
        let mut plan = new(false, offer(false, true));
        let steps = plan.steps().to_vec();
        assert_eq!(steps[steps.len() - 2..], [Step::Login, Step::Tips]);
        assert_eq!(plan.progress(), (0, 6));
        // Whatever the pocket, and run again too.
        plan.choose(Pick::chip(Chip::Creature, true));
        assert_eq!(
            plan.steps(),
            [
                Step::Hello,
                Step::Name,
                Step::Colour,
                Step::Pocket,
                Step::Login,
                Step::Tips
            ]
        );
        assert!(new(true, offer(true, true)).steps().contains(&Step::Login));
        // Not where macOS cannot open this app at login.
        assert!(
            !new(false, offer(false, false))
                .steps()
                .contains(&Step::Login)
        );
        // Left there, it starts again there; without the offer, on the tips.
        while plan.step() != Step::Login {
            assert!(plan.next());
        }
        let saved = plan.saved();
        assert_eq!(saved.step, "login");
        assert_eq!(resumed(&saved, offer(false, true)).step(), Step::Login);
        assert_eq!(resumed(&saved, offer(false, false)).step(), Step::Tips);
    }

    #[test]
    fn open_at_login_is_chosen_at_first_and_only_a_change_reaches_macos() {
        assert!(login_first(false, false), "a first welcome proposes it");
        assert!(login_first(true, true));
        assert!(!login_first(true, false), "run again: as it is now");
        assert_eq!(login_change(false, true), Some(true));
        assert_eq!(login_change(false, false), None, "not now: nothing");
        assert_eq!(login_change(true, true), None, "already on: nothing");
        assert_eq!(login_change(true, false), Some(false));
    }

    #[test]
    fn the_kind_comes_right_after_the_egg_and_the_brain_right_after_the_pocket() {
        let every = Offer {
            french: true,
            login: true,
            kinds: true,
            brain: true,
            no_battery: false,
        };
        let mut plan = new(false, every);
        assert_eq!(
            plan.steps(),
            [
                Step::Hello,
                Step::Kind,
                Step::Name,
                Step::Address,
                Step::Colour,
                Step::Pocket,
                Step::Brain,
                Step::Login,
                Step::Tips,
            ]
        );
        // The permissions its cards ask for come after the brain.
        plan.choose(Pick::chip(Chip::Everything, true));
        let at = |step: Step| plan.steps().iter().position(|s| *s == step).unwrap();
        assert_eq!(at(Step::Brain) + 1, at(Step::Allow(Need::Calendars)));
        // Run again from Settings: the same two steps.
        let again = new(true, every);
        assert!(again.steps().contains(&Step::Kind));
        assert!(again.steps().contains(&Step::Brain));
        // A single kind there, no brain to give: neither.
        let none = new(false, offer(false, false));
        assert!(!none.steps().contains(&Step::Kind));
        assert!(!none.steps().contains(&Step::Brain));
    }

    #[test]
    fn left_on_the_kind_or_the_brain_it_starts_again_there_or_right_after() {
        let every = Offer {
            kinds: true,
            brain: true,
            ..Offer::default()
        };
        let mut plan = new(false, every);
        assert!(plan.next());
        assert_eq!(plan.step(), Step::Kind);
        let saved = plan.saved();
        assert_eq!(saved.step, "kind");
        assert_eq!(resumed(&saved, every).step(), Step::Kind);
        // A single kind left since: on to its name.
        assert_eq!(resumed(&saved, offer(false, false)).step(), Step::Name);
        while plan.step() != Step::Brain {
            assert!(plan.next());
        }
        let saved = plan.saved();
        assert_eq!(saved.step, "brain");
        assert_eq!(resumed(&saved, every).step(), Step::Brain);
        // No brain to give any more: what follows the pocket.
        let without = Offer {
            brain: false,
            ..every
        };
        assert_eq!(resumed(&saved, without).step(), Step::Tips);
        let everything = Saved {
            pick: Some(Pick::chip(Chip::Everything, true).saved()),
            ..saved
        };
        assert_eq!(
            resumed(&everything, without).step(),
            Step::Allow(Need::Calendars)
        );
    }

    #[test]
    fn a_helper_shipped_off_by_default_is_never_turned_on_nor_asked_for() {
        let everything = Pick::chip(Chip::Everything, true);
        let off = ["agenda", "timer"];
        assert_eq!(
            everything.needs_but(&off),
            [Need::Reminders, Need::Clipboard]
        );
        assert!(everything.switches_but(&off).contains(&("timer", false)));
        assert!(everything.switches_but(&off).contains(&("battery", true)));
        assert_eq!(everything.needs_but(&[]), Need::ALL);
    }
}
