//! Which of the modules' glances the creature tells, and when: each one
//! once, one at a time, and again only when it really changes. Pure.
//!
//! What is worth telling is a glance of [`Priority::Notice`] or
//! [`Priority::Soon`]; an ambient one (a reading: the battery at 76%) is
//! never told as a pebble, and only mused about in a bubble now and then
//! ([`Teller::muse`]). A glance is new, so told, when:
//! - its module told nothing so far, or it is about something else
//!   (another key: the next meeting, a timer's end);
//! - it went further than what was told: a higher priority (a battery
//!   under 20% then under 10%) or a higher stage (a disk under 10% free
//!   then under 5%), never a figure that drifts;
//! - it just happened again (`fresh`: a timer that rang once more);
//! - it was gone for [`RETELL`] seconds at least and is back, counted
//!   from when it went, not from when it was told.
//!
//! Gone and back sooner (a level that hovers at its line, a charger
//! plugged and pulled), it is not told again, however long ago it was
//! told. Nothing here knows where the pointer is: pointing at the
//! creature never tells anything.
//!
//! As a pebble ([`Teller::pill`]) a glance stays [`PILL_FOR`] seconds
//! ([`URGENT_PILL_FOR`] when it cannot wait) then goes, whatever it says.
//! A pebble or a bubble ([`Teller::say`]) cut short before [`SEEN`]
//! seconds (the creature picked up, its pocket opened) was not told: it
//! comes back once the creature is free.
//!
//! What was told is kept from one launch to the next ([`Kept`]): what
//! still holds when Wibble starts again is not told once more.

use serde::{Deserialize, Serialize};

use crate::module::{ControlKey, Glance, Priority};

/// How long a pebble stays over the head, seconds.
pub const PILL_FOR: f64 = 6.0;
/// How long the pebble of what cannot wait stays, seconds.
pub const URGENT_PILL_FOR: f64 = 8.0;
/// A pebble or a bubble shown this long was seen: it does not come back.
pub const SEEN: f64 = 2.0;
/// Gone this long, seconds, a glance that comes back is told again.
pub const RETELL: f64 = 20.0 * 60.0;

/// How far a glance went: its priority, then its stage.
type Level = (Priority, u8);

fn level(glance: &Glance) -> Level {
    (glance.priority, glance.stage)
}

/// Whether a glance is worth telling at all.
fn notable(glance: &Glance) -> bool {
    glance.priority >= Priority::Notice
}

/// What a module's glance said when it was last told.
#[derive(Clone, Copy, Debug)]
struct Told {
    key: ControlKey,
    /// The furthest it went since, while it stayed.
    level: Level,
    /// It was fresh news then, and has been since.
    fresh: bool,
    /// Since when it is not offered any more (or only as a reading).
    gone: Option<f64>,
}

/// What a module's glance said when it was last told, as it is saved: a
/// glance with this key that Wibble finds when it starts again was told.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// The glance key's id and item.
    pub key: String,
    #[serde(default)]
    pub item: u32,
    /// 1 for [`Priority::Notice`], 2 for [`Priority::Soon`].
    #[serde(default)]
    pub priority: u8,
    #[serde(default)]
    pub stage: u8,
    #[serde(default)]
    pub fresh: bool,
}

fn rank(priority: Priority) -> u8 {
    match priority {
        Priority::Ambient => 0,
        Priority::Notice => 1,
        Priority::Soon => 2,
    }
}

fn ranked(rank: u8) -> Priority {
    match rank {
        0 => Priority::Ambient,
        1 => Priority::Notice,
        _ => Priority::Soon,
    }
}

/// The glance said in the bubble now.
#[derive(Clone, Copy, Debug)]
struct Saying {
    slot: usize,
    key: ControlKey,
    since: f64,
}

/// The pebble over the head now.
#[derive(Clone, Copy, Debug)]
struct Pill {
    slot: usize,
    key: ControlKey,
    since: f64,
    until: f64,
    /// Shown long enough to count as told.
    counted: bool,
}

/// A glance to tell: its module's place in the registry, and whether it
/// cannot wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Due {
    pub slot: usize,
    pub urgent: bool,
}

#[derive(Debug, Default)]
pub struct Teller {
    /// Per module, what it last told. Grows once to the registry's length.
    told: Vec<Option<Told>>,
    pill: Option<Pill>,
    saying: Option<Saying>,
    /// The module whose reading was last mused about.
    mused: Option<usize>,
    /// Per module, what it told before this launch, until its glance is
    /// found again or [`RETELL`] seconds passed.
    kept: Vec<Option<Kept>>,
    /// What was told changed since [`Teller::keep`].
    changed: bool,
}

/// The glance among `offered` (one per module, in registry order) VoiceOver
/// reads as the creature's value: the highest priority, a fresh one before
/// its equals, the first of a tie, readings included. `None` when `on` is
/// false (nothing is told) or when no module offers one.
pub fn best<G: AsRef<Glance>>(offered: &[Option<G>], on: bool) -> Option<usize> {
    if !on {
        return None;
    }
    let mut best: Option<(usize, (Priority, bool))> = None;
    for (slot, glance) in offered.iter().enumerate() {
        let Some(glance) = glance else { continue };
        let glance = glance.as_ref();
        let rank = (glance.priority, glance.fresh);
        if best.is_none_or(|(_, top)| rank > top) {
            best = Some((slot, rank));
        }
    }
    best.map(|(slot, _)| slot)
}

fn at<G: AsRef<Glance>>(offered: &[Option<G>], slot: usize) -> Option<&Glance> {
    offered
        .get(slot)
        .and_then(|g| g.as_ref())
        .map(AsRef::as_ref)
}

impl Teller {
    /// Looks at what every module offers at `now` (seconds): what is gone
    /// is noted with the time it went, what is back after long enough is
    /// forgotten, so it is told again, and what was told before this
    /// launch and still holds is remembered. Once a tick, before anything
    /// else here. Allocates nothing once the registry's length is known.
    pub fn heed<G: AsRef<Glance>>(&mut self, offered: &[Option<G>], now: f64) {
        self.fit(offered.len());
        for (slot, memory) in self.told.iter_mut().enumerate() {
            let Some(told) = memory else {
                let Some(kept) = &self.kept[slot] else {
                    continue;
                };
                if now >= RETELL {
                    self.kept[slot] = None;
                    self.changed = true;
                } else if let Some(glance) = at(offered, slot)
                    .filter(|g| notable(g) && g.key.id == kept.key && g.key.item == kept.item)
                {
                    *memory = Some(Told {
                        key: glance.key,
                        level: (ranked(kept.priority), kept.stage),
                        fresh: kept.fresh,
                        gone: None,
                    });
                    self.kept[slot] = None;
                }
                continue;
            };
            match at(offered, slot).filter(|g| notable(g) && g.key == told.key) {
                Some(glance) => {
                    if let Some(since) = told.gone {
                        if now - since >= RETELL {
                            *memory = None;
                            self.changed = true;
                            continue;
                        }
                        // Back soon: not told again, and how far it went
                        // starts over from here.
                        told.gone = None;
                        told.level = level(glance);
                    }
                    if !glance.fresh {
                        told.fresh = false;
                    }
                }
                None => {
                    told.gone.get_or_insert(now);
                    told.fresh = false;
                }
            }
        }
    }

    fn fit(&mut self, modules: usize) {
        if self.told.len() != modules {
            self.told.resize(modules, None);
            self.kept.resize(modules, None);
        }
    }

    /// What the module at `slot` told before this launch, as it was saved.
    /// Before the first [`Teller::heed`].
    pub fn recall(&mut self, modules: usize, slot: usize, kept: Kept) {
        self.fit(modules);
        if let Some(place) = self.kept.get_mut(slot) {
            *place = Some(kept);
        }
    }

    /// What to save, per module, when what was told changed since the last
    /// time this was asked: `None` otherwise.
    pub fn keep(&mut self) -> Option<Vec<Option<Kept>>> {
        if !std::mem::take(&mut self.changed) {
            return None;
        }
        let kept = self.told.iter().zip(&self.kept).map(|(told, kept)| {
            told.map(|told| Kept {
                key: told.key.id.to_string(),
                item: told.key.item,
                priority: rank(told.level.0),
                stage: told.level.1,
                fresh: told.fresh,
            })
            .or_else(|| kept.clone())
        });
        Some(kept.collect())
    }

    /// Whether `glance`, from the module at `slot`, has not been told as
    /// it is now.
    fn is_new(&self, slot: usize, glance: &Glance) -> bool {
        if !notable(glance) {
            return false;
        }
        match self.told.get(slot).copied().flatten() {
            Some(told) if told.key == glance.key => {
                level(glance) > told.level || (glance.fresh && !told.fresh)
            }
            _ => true,
        }
    }

    /// The glance to tell next, if any: among the new ones the highest
    /// priority, a fresh one before its equals, the first of a tie.
    pub fn due<G: AsRef<Glance>>(&self, offered: &[Option<G>]) -> Option<Due> {
        let mut best: Option<(usize, (Priority, bool))> = None;
        for slot in 0..offered.len() {
            let Some(glance) = at(offered, slot).filter(|g| self.is_new(slot, g)) else {
                continue;
            };
            let rank = (glance.priority, glance.fresh);
            if best.is_none_or(|(_, top)| rank > top) {
                best = Some((slot, rank));
            }
        }
        best.map(|(slot, (priority, _))| Due {
            slot,
            urgent: priority == Priority::Soon,
        })
    }

    /// The glance of the module at `slot` was told (seen as a pebble or in
    /// a bubble, or by a remark of its module that says as much).
    pub fn told<G: AsRef<Glance>>(&mut self, offered: &[Option<G>], slot: usize) {
        let Some(glance) = at(offered, slot).filter(|g| notable(g)) else {
            return;
        };
        self.fit(offered.len());
        let before = self.told[slot].filter(|told| told.key == glance.key && told.gone.is_none());
        self.told[slot] = Some(Told {
            key: glance.key,
            level: before.map_or(level(glance), |told| told.level.max(level(glance))),
            fresh: glance.fresh,
            gone: None,
        });
        self.kept[slot] = None;
        self.changed = true;
    }

    /// Whether the module at `slot` offers a glance that was told and
    /// still holds: a remark of its own about it would say it twice.
    pub fn holds<G: AsRef<Glance>>(&self, offered: &[Option<G>], slot: usize) -> bool {
        let told = self.told.get(slot).copied().flatten();
        at(offered, slot).is_some_and(|glance| {
            notable(glance)
                && told.is_some_and(|told| told.key == glance.key)
                && !self.is_new(slot, glance)
        })
    }

    /// The glance of the module at `slot` shows in a bubble from `now`: it
    /// is told once it stayed [`SEEN`] seconds ([`Teller::heard`]).
    pub fn say<G: AsRef<Glance>>(&mut self, offered: &[Option<G>], slot: usize, now: f64) {
        self.saying = at(offered, slot)
            .filter(|g| notable(g))
            .map(|glance| Saying {
                slot,
                key: glance.key,
                since: now,
            });
    }

    /// The bubble of [`Teller::say`] is still out at `now`: seen long
    /// enough, its glance is told.
    pub fn heard<G: AsRef<Glance>>(&mut self, offered: &[Option<G>], now: f64) {
        if self.saying.is_some_and(|saying| now - saying.since >= SEEN) {
            self.hushed(offered);
        }
    }

    /// The user put the bubble of [`Teller::say`] away: its glance is
    /// told, however short it showed.
    pub fn hushed<G: AsRef<Glance>>(&mut self, offered: &[Option<G>]) {
        if let Some(saying) = self.saying.take()
            && at(offered, saying.slot).is_some_and(|g| g.key == saying.key)
        {
            self.told(offered, saying.slot);
        }
    }

    /// The bubble is away. `true` when it was cut short before its glance
    /// was told (the creature picked up): the glance is still to tell.
    pub fn cut_short(&mut self) -> bool {
        self.saying.take().is_some()
    }

    /// The module whose glance shows as a pebble at `now`, after
    /// [`Teller::heed`]: the one showing until its time is up, else the
    /// next to tell. `free` is whether the creature can show one now;
    /// while it cannot, none shows and what was not seen waits.
    pub fn pill<G: AsRef<Glance>>(
        &mut self,
        offered: &[Option<G>],
        free: bool,
        now: f64,
    ) -> Option<usize> {
        if let Some(mut pill) = self.pill.take() {
            let still = at(offered, pill.slot).is_some_and(|g| notable(g) && g.key == pill.key);
            if still && !pill.counted && now - pill.since >= SEEN {
                pill.counted = true;
                self.told(offered, pill.slot);
            }
            if still && free && now < pill.until {
                self.pill = Some(pill);
                return Some(pill.slot);
            }
        }
        if !free {
            return None;
        }
        let due = self.due(offered)?;
        let glance = at(offered, due.slot)?;
        let stays = if due.urgent {
            URGENT_PILL_FOR
        } else {
            PILL_FOR
        };
        self.pill = Some(Pill {
            slot: due.slot,
            key: glance.key,
            since: now,
            until: now + stays,
            counted: false,
        });
        Some(due.slot)
    }

    /// No pebble shows (another way of telling was chosen): the one that
    /// showed, if any, is taken down.
    pub fn drop_pill(&mut self) {
        self.pill = None;
    }

    /// The module whose reading the creature may muse about now: the next
    /// one after the last (never the same twice in a row while another
    /// offers one), among the ambient glances. Remembered as mused about.
    pub fn muse<G: AsRef<Glance>>(&mut self, offered: &[Option<G>]) -> Option<usize> {
        let modules = offered.len();
        let from = self.mused.unwrap_or(modules.saturating_sub(1));
        let slot = (1..=modules)
            .map(|step| (from + step) % modules)
            .find(|&slot| at(offered, slot).is_some_and(|g| !notable(g)))?;
        self.mused = Some(slot);
        Some(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::Icon;

    type Offer = Option<Box<Glance>>;

    fn glance(key: &'static str, priority: Priority) -> Glance {
        Glance {
            key: ControlKey::new(key),
            icon: Icon::Battery,
            figure: "1".into(),
            words: key.into(),
            priority,
            fresh: false,
            stage: 0,
        }
    }

    fn ambient(key: &'static str) -> Offer {
        Some(Box::new(glance(key, Priority::Ambient)))
    }

    fn notice(key: &'static str) -> Offer {
        Some(Box::new(glance(key, Priority::Notice)))
    }

    fn soon(key: &'static str) -> Offer {
        Some(Box::new(glance(key, Priority::Soon)))
    }

    fn staged(key: &'static str, stage: u8) -> Offer {
        let mut glance = glance(key, Priority::Notice);
        glance.stage = stage;
        Some(Box::new(glance))
    }

    fn fresh(key: &'static str) -> Offer {
        let mut glance = glance(key, Priority::Notice);
        glance.fresh = true;
        Some(Box::new(glance))
    }

    /// The pebble at `now`, the creature free.
    fn pill(teller: &mut Teller, offered: &[Offer], now: f64) -> Option<usize> {
        teller.heed(offered, now);
        teller.pill(offered, true, now)
    }

    /// What a bubble would tell at `now`, told at once.
    fn bubble(teller: &mut Teller, offered: &[Offer], now: f64) -> Option<Due> {
        teller.heed(offered, now);
        let due = teller.due(offered)?;
        teller.told(offered, due.slot);
        Some(due)
    }

    #[test]
    fn a_pebble_shows_a_few_seconds_once_then_goes_for_good() {
        let offered = [notice("disk")];
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &offered, 0.0), Some(0));
        assert_eq!(pill(&mut teller, &offered, PILL_FOR - 0.1), Some(0));
        assert_eq!(pill(&mut teller, &offered, PILL_FOR), None);
        // Still true hours later: said once, not again.
        for hour in 1..=48 {
            let now = f64::from(hour) * 3600.0;
            assert_eq!(pill(&mut teller, &offered, now), None, "hour {hour}");
        }
    }

    #[test]
    fn what_cannot_wait_stays_a_little_longer_and_goes_too() {
        let offered = [soon("meeting")];
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &offered, 0.0), Some(0));
        assert_eq!(pill(&mut teller, &offered, PILL_FOR + 1.0), Some(0));
        assert_eq!(pill(&mut teller, &offered, URGENT_PILL_FOR), None);
        assert_eq!(pill(&mut teller, &offered, 3600.0), None);
        const { assert!(PILL_FOR >= 5.0 && URGENT_PILL_FOR <= 8.0) };
    }

    #[test]
    fn a_reading_is_never_a_pebble() {
        let offered = [ambient("battery"), ambient("cpu"), None];
        let mut teller = Teller::default();
        for second in 0..600 {
            assert_eq!(pill(&mut teller, &offered, f64::from(second)), None);
        }
        assert_eq!(bubble(&mut teller, &offered, 601.0), None);
    }

    #[test]
    fn a_figure_that_drifts_is_not_told_again() {
        let mut teller = Teller::default();
        let mut disk = glance("disk", Priority::Notice);
        disk.figure = "43 GB".into();
        let first = [Some(Box::new(disk.clone()))];
        assert_eq!(pill(&mut teller, &first, 0.0), Some(0));
        disk.figure = "42 GB".into();
        disk.words = "42 GB left".into();
        let offered = [Some(Box::new(disk))];
        assert_eq!(pill(&mut teller, &offered, 3.0), Some(0), "the same pebble");
        assert_eq!(pill(&mut teller, &offered, 10.0), None);
        assert_eq!(pill(&mut teller, &offered, 500.0), None);
        assert_eq!(bubble(&mut teller, &offered, 600.0), None);
    }

    #[test]
    fn a_threshold_crossed_is_told_again_and_not_on_the_way_back() {
        let mut teller = Teller::default();
        // The disk under 10% free, then under 5%.
        assert_eq!(pill(&mut teller, &[staged("disk", 0)], 0.0), Some(0));
        assert_eq!(pill(&mut teller, &[staged("disk", 0)], 60.0), None);
        assert_eq!(pill(&mut teller, &[staged("disk", 1)], 120.0), Some(0));
        assert_eq!(pill(&mut teller, &[staged("disk", 1)], 130.0), None);
        // Back over 5%, then under again: it hovers at the line, told once.
        assert_eq!(pill(&mut teller, &[staged("disk", 0)], 200.0), None);
        assert_eq!(pill(&mut teller, &[staged("disk", 1)], 260.0), None);
        // The battery under 20%, then under 10%: a higher priority.
        let mut teller = Teller::default();
        let low = [notice("battery")];
        let very_low = [soon("battery")];
        let due = |urgent| Some(Due { slot: 0, urgent });
        assert_eq!(bubble(&mut teller, &low, 0.0), due(false));
        assert_eq!(bubble(&mut teller, &low, 600.0), None);
        assert_eq!(bubble(&mut teller, &very_low, 900.0), due(true));
        assert_eq!(bubble(&mut teller, &very_low, 1000.0), None);
        assert_eq!(bubble(&mut teller, &low, 1100.0), None, "charging a little");
    }

    #[test]
    fn gone_and_back_soon_is_not_told_again_but_after_a_while_is() {
        let offered = [notice("network")];
        let none: [Offer; 1] = [None];
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &offered, 0.0), Some(0));
        assert_eq!(pill(&mut teller, &offered, 10.0), None);
        assert_eq!(pill(&mut teller, &none, 60.0), None);
        // Back two minutes later: the same story.
        assert_eq!(pill(&mut teller, &offered, 180.0), None);
        // As a reading meanwhile (a battery charging): gone as well.
        assert_eq!(pill(&mut teller, &[ambient("network")], 240.0), None);
        // Back before it was gone long enough, however long ago it was
        // told: the same story still.
        assert_eq!(pill(&mut teller, &offered, RETELL), None);
        assert_eq!(pill(&mut teller, &none, RETELL + 60.0), None);
        // Gone long enough, then back: news again.
        assert_eq!(pill(&mut teller, &offered, 2.0 * RETELL + 60.0), Some(0));
        // Having hovered, it may still go further.
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &[soon("battery")], 0.0), Some(0));
        assert_eq!(pill(&mut teller, &[soon("battery")], 3.0), Some(0));
        assert_eq!(pill(&mut teller, &none, 30.0), None);
        assert_eq!(pill(&mut teller, &[notice("battery")], 60.0), None);
        assert_eq!(pill(&mut teller, &[soon("battery")], 90.0), Some(0));
    }

    #[test]
    fn a_level_that_hovers_at_its_line_for_hours_is_told_once() {
        // A disk at 9.9% free, over the line for one reading every half
        // hour, all day: told once, as a pebble (no spacing there) and in
        // a bubble.
        let offered = [notice("disk")];
        let none: [Offer; 1] = [None];
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &offered, 0.0), Some(0));
        assert_eq!(pill(&mut teller, &offered, 3.0), Some(0));
        for half_hour in 1..=48 {
            let now = f64::from(half_hour) * 1800.0;
            assert_eq!(pill(&mut teller, &none, now), None);
            assert_eq!(pill(&mut teller, &offered, now + 5.0), None, "{now}");
            assert_eq!(teller.due(&offered), None, "{now}");
        }
        // A charger in for five seconds, three hours after "18%".
        let mut teller = Teller::default();
        assert!(bubble(&mut teller, &[notice("battery")], 0.0).is_some());
        assert_eq!(bubble(&mut teller, &[ambient("battery")], 10_800.0), None);
        assert_eq!(bubble(&mut teller, &[notice("battery")], 10_805.0), None);
    }

    #[test]
    fn a_bubble_cut_short_is_still_to_tell_and_one_seen_is_not() {
        let offered = [soon("meeting")];
        let mut teller = Teller::default();
        teller.heed(&offered, 0.0);
        let due = teller.due(&offered).unwrap();
        teller.say(&offered, due.slot, 0.0);
        // Picked up a third of a second later: the bubble goes, not told.
        teller.heard(&offered, 0.3);
        assert!(teller.cut_short());
        assert_eq!(teller.due(&offered), Some(due));
        // Said again, and seen this time.
        teller.say(&offered, due.slot, 10.0);
        teller.heard(&offered, 10.0 + SEEN);
        assert!(!teller.cut_short());
        assert_eq!(teller.due(&offered), None);
        // Put away by a click at once: the user saw it.
        let mut teller = Teller::default();
        teller.say(&offered, 0, 0.0);
        teller.hushed(&offered);
        assert!(!teller.cut_short());
        assert_eq!(teller.due(&offered), None);
        // A reading said in a bubble is nothing to tell.
        let mut teller = Teller::default();
        teller.say(&[ambient("cpu")], 0, 0.0);
        assert!(!teller.cut_short());
    }

    #[test]
    fn what_was_told_and_holds_is_not_said_again_by_its_module() {
        let offered = [notice("cpu"), notice("disk"), ambient("battery")];
        let mut teller = Teller::default();
        assert!(!teller.holds(&offered, 0));
        teller.heed(&offered, 0.0);
        teller.told(&offered, 0);
        assert!(teller.holds(&offered, 0));
        assert!(!teller.holds(&offered, 1), "not told yet");
        assert!(!teller.holds(&offered, 2), "a reading");
        assert!(!teller.holds(&offered, 9));
        // Gone, or gone further than what was told: no longer the same.
        assert!(!teller.holds(&[ambient("cpu")], 0));
        assert!(!teller.holds(&[soon("cpu")], 0));
    }

    #[test]
    fn what_was_told_before_this_launch_and_holds_is_not_told_again() {
        let offered = [notice("disk"), soon("battery"), notice("network")];
        let mut teller = Teller::default();
        assert_eq!(teller.keep(), None, "nothing changed");
        teller.heed(&offered, 0.0);
        teller.told(&offered, 0);
        teller.told(&offered, 1);
        let kept = teller.keep().unwrap();
        assert_eq!(teller.keep(), None);
        assert_eq!(kept[0].as_ref().unwrap().key, "disk");
        assert_eq!(kept[1].as_ref().unwrap().priority, 2);
        assert_eq!(kept[2], None);

        // The next launch: the same disk and battery, a network gone since.
        let mut teller = Teller::default();
        for (slot, kept) in kept.iter().enumerate() {
            if let Some(kept) = kept {
                teller.recall(offered.len(), slot, kept.clone());
            }
        }
        // The modules have read nothing yet, then they have.
        let nothing: [Offer; 3] = [None, None, None];
        assert_eq!(pill(&mut teller, &nothing, 1.0), None);
        assert_eq!(
            pill(&mut teller, &offered, 5.0),
            Some(2),
            "the one not told"
        );
        assert_eq!(pill(&mut teller, &offered, 20.0), None);
        // Saved again, it still knows all three.
        let again = teller.keep().unwrap();
        assert!(again.iter().all(Option::is_some));
        // A threshold further than what was kept is told.
        let further = [staged("disk", 1), soon("battery"), notice("network")];
        assert_eq!(pill(&mut teller, &further, 30.0), Some(0));

        // What was kept and is not found for a while is forgotten: it is
        // told when it comes.
        let mut teller = Teller::default();
        teller.recall(3, 0, kept[0].clone().unwrap());
        assert_eq!(pill(&mut teller, &nothing, RETELL), None);
        assert_eq!(pill(&mut teller, &offered, RETELL + 60.0), Some(1));
        assert_eq!(pill(&mut teller, &offered, RETELL + 70.0), Some(0));
        // Another thing than what was kept is told at once.
        let mut teller = Teller::default();
        teller.recall(1, 0, kept[0].clone().unwrap());
        assert_eq!(pill(&mut teller, &[soon("meeting")], 2.0), Some(0));
    }

    #[test]
    fn another_key_is_another_thing_to_tell() {
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &[soon("meeting_9")], 0.0), Some(0));
        assert_eq!(pill(&mut teller, &[soon("meeting_9")], 20.0), None);
        // The next meeting, minutes later.
        assert_eq!(pill(&mut teller, &[soon("meeting_10")], 60.0), Some(0));
    }

    #[test]
    fn what_just_happened_again_is_told_again() {
        let none: [Offer; 1] = [None];
        let mut teller = Teller::default();
        // A timer rings, is put away, and another rings five minutes later.
        assert_eq!(pill(&mut teller, &[fresh("done")], 0.0), Some(0));
        assert_eq!(pill(&mut teller, &[fresh("done")], 30.0), None);
        assert_eq!(pill(&mut teller, &none, 40.0), None);
        assert_eq!(pill(&mut teller, &[fresh("done")], 300.0), Some(0));
        // No longer fresh, then fresh once more while it stayed.
        assert_eq!(pill(&mut teller, &[notice("done")], 320.0), None);
        assert_eq!(pill(&mut teller, &[fresh("done")], 340.0), Some(0));
    }

    #[test]
    fn one_at_a_time_the_most_pressing_first() {
        let offered = [
            notice("disk"),
            ambient("battery"),
            soon("meeting"),
            fresh("done"),
        ];
        let mut teller = Teller::default();
        let mut seen = Vec::new();
        for second in 0..40 {
            let slot = pill(&mut teller, &offered, f64::from(second));
            if seen.last() != Some(&slot) {
                seen.push(slot);
            }
        }
        // One slot or none at each instant, each once, then nothing.
        assert_eq!(seen, [Some(2), Some(3), Some(0), None]);
    }

    #[test]
    fn a_pebble_cut_short_comes_back_and_one_seen_does_not() {
        let offered = [notice("disk")];
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &offered, 0.0), Some(0));
        // Picked up after a second: not seen.
        teller.heed(&offered, 1.0);
        assert_eq!(teller.pill(&offered, false, 1.0), None);
        teller.heed(&offered, 500.0);
        assert_eq!(teller.pill(&offered, false, 500.0), None, "it waits");
        assert_eq!(pill(&mut teller, &offered, 501.0), Some(0));
        assert_eq!(pill(&mut teller, &offered, 504.0), Some(0));
        // Picked up after three seconds: seen, it does not come back.
        teller.heed(&offered, 504.5);
        assert_eq!(teller.pill(&offered, false, 504.5), None);
        assert_eq!(pill(&mut teller, &offered, 520.0), None);
    }

    #[test]
    fn a_glance_gone_takes_its_pebble_with_it() {
        let none: [Offer; 1] = [None];
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &[notice("network")], 0.0), Some(0));
        assert_eq!(pill(&mut teller, &none, 1.0), None);
    }

    #[test]
    fn nothing_new_nothing_shows_whatever_the_time() {
        // No pointer comes into it: with nothing new to tell, no pebble
        // and no bubble, at any instant.
        let offered = [notice("disk"), ambient("battery"), ambient("cpu")];
        let mut teller = Teller::default();
        assert!(bubble(&mut teller, &offered, 0.0).is_some());
        for tick in 1..2000 {
            let now = f64::from(tick) * 0.5;
            assert_eq!(pill(&mut teller, &offered, now), None);
            assert_eq!(teller.due(&offered), None);
        }
    }

    #[test]
    fn told_in_a_bubble_it_is_not_a_pebble_later_and_the_other_way() {
        let offered = [notice("disk")];
        let mut teller = Teller::default();
        assert!(bubble(&mut teller, &offered, 0.0).is_some());
        assert_eq!(pill(&mut teller, &offered, 10.0), None);
        let mut teller = Teller::default();
        assert_eq!(pill(&mut teller, &offered, 0.0), Some(0));
        assert_eq!(pill(&mut teller, &offered, 3.0), Some(0));
        teller.drop_pill();
        assert_eq!(bubble(&mut teller, &offered, 4.0), None);
    }

    #[test]
    fn readings_are_mused_about_in_turn_never_twice_in_a_row() {
        let offered = [ambient("battery"), notice("disk"), ambient("cpu"), None];
        let mut teller = Teller::default();
        let seen: Vec<_> = (0..4).map(|_| teller.muse(&offered)).collect();
        assert_eq!(seen, [Some(0), Some(2), Some(0), Some(2)]);
        // Alone, it is the only one to say.
        assert_eq!(teller.muse(&[None, None, ambient("cpu")]), Some(2));
        assert_eq!(teller.muse(&[notice("disk"), None]), None);
        assert_eq!(teller.muse::<Box<Glance>>(&[]), None);
    }

    #[test]
    fn voiceover_reads_the_best_even_a_reading() {
        let offered = [ambient("battery"), notice("timer"), notice("cpu")];
        assert_eq!(best(&offered, true), Some(1));
        assert_eq!(best(&[ambient("battery")], true), Some(0));
        assert_eq!(best(&offered, false), None);
        assert_eq!(best::<Box<Glance>>(&[None, None], true), None);
    }
}
