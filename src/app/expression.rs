//! What the creature tells of what the modules notice, and what it says of
//! its own: one thing over its head at a time, a pebble or a bubble, never
//! both, and nothing because the pointer is on it.
//!
//! Each module may offer a glance (`Module::glance`, asked again after
//! `changed(Part::Glance)`); the core keeps the last one of each and tells
//! each once (`glance`, pure), the way `Setup::tell` says: its words in
//! the speech bubble (`Tell::Bubble`), its pebble for a few seconds
//! (`Tell::Pill`), or nothing (`Tell::Never`). VoiceOver hears what is
//! told as it is told, and reads the words of the best glance as the
//! creature's value. What was told is kept in the settings file (`told`),
//! so a new launch does not tell it once more. Modules may also make remarks (`Host::remark`); the
//! core says one in the speech bubble when the gate lets it (`remark`,
//! pure), and with `Tell::Bubble` muses about a reading now and then.
//! Nothing shows while the creature is carried, asleep, in a call, or
//! while its pocket, its window or its menu is open.
//!
//! An alert a module holds (`Host::alert`: what the user asked to be told
//! happened) comes before all of that and after an answer: its bubble
//! stays until the user saw it (`alert`, pure), and while one is held no
//! remark, no notice, no musing and no pebble shows: they wait their turn
//! by their own rules.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use objc2::MainThreadMarker;
use objc2_foundation::{NSPoint, NSRect};

use crate::creature::reaction::Reaction;
use crate::creature::scene::SceneActivity;
use crate::i18n::Tr;
use crate::module::{Alert, ControlKey, Glance, Input, Remark, Tell, Value};
use crate::ui::design::thought::Badge;
use crate::ui::speech::{Choice, SpeechBubble};

use super::alert::{self, Held, Step, Tending};
use super::core::Core;
use super::glance::{self, Kept, Teller};
use super::owed::{self, Owed};
use super::remark::{self, Gate, Moment, Verdict};
use super::signals::{Post, Signal};

/// How long a remark waits for the voice to say it in its own words,
/// seconds: then it is said as it was.
pub(crate) const REWORD_WAIT: f64 = 12.0;

/// Where the settings file keeps what was told, per module id.
const TOLD: &str = "told";

/// A module's glance, and the pebble drawn for it.
pub(crate) struct Offered {
    glance: Glance,
    badge: Rc<Badge>,
}

impl AsRef<Glance> for Offered {
    fn as_ref(&self) -> &Glance {
        &self.glance
    }
}

impl Offered {
    fn new(glance: Glance) -> Offered {
        let badge = Rc::new(Badge {
            icon: glance.icon,
            figure: glance.figure.clone(),
            urgent: glance.priority == crate::module::Priority::Soon,
        });
        Offered { glance, badge }
    }
}

/// An answer for the bubble: its words, the button under them (to the
/// big window), and whether VoiceOver is still to hear it (once, as it
/// first shows).
struct Said {
    text: String,
    button: Option<Choice>,
    announce: bool,
}

/// An answer on its way for the bubble: what is being done meanwhile, if
/// there is something to say (a web search), and what VoiceOver reads of
/// the dots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Typing {
    pub note: Option<String>,
    pub label: String,
}

/// What the speech bubble says.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Speaking {
    Nothing,
    /// Three dots while an answer is on its way, until it comes.
    Typing,
    /// Something of its own (a remark, the words of what a module
    /// notices, a reading), until then (seconds since launch).
    Remark {
        until: f64,
    },
    /// An answer to what the user asked, until it was seen (`owed`).
    Answer,
    /// A question waiting for the user's yes or no, with its buttons.
    Confirm,
    /// An alert a module holds, until the user saw it.
    Alert,
}

impl Speaking {
    /// The bubble is out: no pebble shows under it.
    fn says(self) -> bool {
        self != Speaking::Nothing
    }
}

pub(crate) struct Expression {
    /// Each module's glance, in registry order.
    offered: Vec<Option<Offered>>,
    teller: Teller,
    gate: Gate,
    /// What the modules said since the last tick, and who said it.
    pub remarks: Vec<(&'static str, Remark)>,
    /// The remark waiting for the creature to be free, who said it, and
    /// since when.
    waiting: Option<(&'static str, Remark, f64)>,
    /// The module that says remarks again in its own words, and where it
    /// hears them.
    voice: Option<(&'static str, ControlKey)>,
    /// The remark the voice is saying again, since when.
    rewording: Option<(Remark, f64)>,
    /// A remark already let through the gate, to say once the creature is
    /// free, since when.
    ready: Option<(Remark, f64)>,
    /// What the bubble owes the user who asked: the dots of the answer
    /// on its way, then the answer, until it was seen.
    owed: Owed<Typing, Said>,
    /// When the bubble was last tended (seconds since launch): the time
    /// an answer was out is counted from it.
    tended: f64,
    pub bubble: SpeechBubble,
    speaking: Speaking,
    /// The module whose glance shows as a pebble now, and what it is about.
    shown: Option<(usize, ControlKey)>,
    /// What VoiceOver reads now after the creature's name.
    value: String,
    /// Where the alert a module holds stands.
    alert: Tending,
    /// The words of the alert out.
    alert_text: String,
    born: Instant,
}

impl Expression {
    pub(crate) fn new(mtm: MainThreadMarker, modules: usize, post: &Post) -> Expression {
        let post = post.clone();
        Expression {
            offered: (0..modules).map(|_| None).collect(),
            teller: Teller::default(),
            gate: Gate::default(),
            remarks: Vec::new(),
            waiting: None,
            voice: None,
            rewording: None,
            ready: None,
            owed: Owed::Nothing,
            tended: 0.0,
            bubble: SpeechBubble::new(mtm, Rc::new(move || post.send(Signal::Hush))),
            speaking: Speaking::Nothing,
            shown: None,
            value: String::new(),
            alert: Tending::default(),
            alert_text: String::new(),
            born: Instant::now(),
        }
    }

    /// Seconds since launch.
    fn now(&self) -> f64 {
        self.born.elapsed().as_secs_f64()
    }

    /// A click on the bubble: a remark or an answer goes away, seen. The
    /// dots of an answer coming take no click: the answer still comes.
    pub(crate) fn hush(&mut self) {
        if matches!(self.speaking, Speaking::Remark { .. } | Speaking::Answer) {
            if self.speaking == Speaking::Answer {
                self.owed.clear();
            }
            // Put away by the user: what it told was seen.
            self.teller.hushed(&self.offered);
            self.speaking = Speaking::Nothing;
            self.bubble.hide();
        }
    }

    /// Something of Wibble's opens over the creature's head (the pocket,
    /// the big window, a sheet), or it goes out of sight: the bubble goes
    /// back in at once. What it owes the user is kept, and shows again as
    /// soon as it can; a remark cut short is told again later.
    pub(crate) fn put_away(&mut self) {
        if self.speaking != Speaking::Alert {
            self.speaking = Speaking::Nothing;
        }
        self.bubble.hide();
    }

    /// The conversation shows where it is read whole (the big window on
    /// Talk, the pocket's chat): the answer it owed is seen there.
    pub(crate) fn seen_elsewhere(&mut self) {
        if self.owed.answer().is_some() {
            self.owed.clear();
        }
    }

    /// An alert is out over the creature's head, waiting to be seen.
    pub(crate) fn alert_out(&self) -> bool {
        self.speaking == Speaking::Alert && self.alert.is_out()
    }

    /// The alert out was seen: its bubble goes.
    fn alert_seen(&mut self) {
        self.alert.seen();
        if self.speaking == Speaking::Alert {
            self.speaking = Speaking::Nothing;
            self.bubble.hide();
        }
    }

    /// A new question (or a yes, a no): what the bubble owed for the one
    /// before is let go, its answer may show.
    pub(crate) fn listen(&mut self) {
        self.owed.clear();
    }

    /// An answer for the bubble, shown from the next tick until it was
    /// seen.
    pub(crate) fn answer(&mut self, text: &str) {
        let said = Said {
            text: text.to_string(),
            button: None,
            announce: true,
        };
        self.owed.came(said, owed::reading_time(text));
    }

    /// Whether an answer waits to be seen.
    pub(crate) fn has_answer(&self) -> bool {
        self.owed.answer().is_some()
    }

    /// The start of a long answer, with a button to read it all.
    pub(crate) fn answer_offering(&mut self, text: &str, button: Choice) {
        let said = Said {
            text: text.to_string(),
            button: Some(button),
            announce: true,
        };
        self.owed.came(said, owed::reading_time(text));
    }

    /// An answer on its way for the bubble (its dots show until it
    /// comes), or none (an answer come still waits to be seen).
    pub(crate) fn set_typing(&mut self, typing: Option<Typing>) {
        self.owed.set_coming(typing);
    }

    /// Whether the bubble shows the dots of an answer on its way: the
    /// creature's own dots over its head make way for them.
    pub(crate) fn is_typing(&self) -> bool {
        self.speaking == Speaking::Typing
    }

    /// The module that says remarks in its own words, if any.
    pub(crate) fn set_voice(&mut self, voice: Option<(&'static str, ControlKey)>) {
        if voice.is_none()
            && let Some((remark, since)) = self.rewording.take()
        {
            self.ready = Some((remark, since));
        }
        self.voice = voice;
    }
}

/// What the creature is up to, for what it may show.
pub(crate) struct Stage {
    /// It can show a glance or speak: on its feet, awake, not in a call,
    /// nothing of Wibble's open over it.
    pub free: bool,
    /// Nothing of the creature's own over its head (hearts, z's, dots, `!`).
    pub head_clear: bool,
    /// Its head on screen (the bottom of its overhead pebble's tail).
    pub head: NSPoint,
    /// The visible frame of its display.
    pub screen: NSRect,
    /// It can show an answer to the user: not carried, nothing of
    /// Wibble's open over it (in a call too: the user asked).
    pub can_answer: bool,
    /// It can show an alert a module holds: as an answer (napping,
    /// through a Focus, whatever it tells otherwise). Whether the user
    /// is there is its module's to say: it lets go of the alert.
    pub can_alert: bool,
}

impl Core {
    /// The modules whose glance changed are asked again.
    pub(crate) fn refresh_glances(&mut self) {
        let Core {
            slots,
            expression,
            tr,
            ..
        } = self;
        for (slot, offered) in slots.iter_mut().zip(expression.offered.iter_mut()) {
            if !slot.dirty.glance {
                continue;
            }
            slot.dirty.glance = false;
            let glance = slot.module.glance(tr);
            let same = match (&glance, offered.as_ref()) {
                (Some(new), Some(old)) => *new == old.glance,
                (None, None) => true,
                _ => false,
            };
            if !same {
                *offered = glance.map(Offered::new);
            }
        }
    }

    /// Whether the agenda says a meeting starts soon (its glance is about
    /// one to come, within the hour): the creature may look at the time.
    pub(crate) fn meeting_soon(&self) -> bool {
        self.slots
            .iter()
            .zip(&self.expression.offered)
            .any(|(slot, offered)| {
                slot.module.id() == "agenda"
                    && offered
                        .as_ref()
                        .is_some_and(|o| o.glance.priority >= crate::module::Priority::Notice)
            })
    }

    /// Whether the creature may show something now, by what it does and
    /// what is open.
    pub(crate) fn stage_free(&self, activity: SceneActivity) -> bool {
        let busy = matches!(
            activity,
            SceneActivity::Held
                | SceneActivity::Falling
                | SceneActivity::Clinging
                | SceneActivity::Sleeping
                | SceneActivity::Hiding
        );
        !busy
            && !self.creature.is_carried()
            && !self.creature.is_backstage()
            && !self.creature.is_arriving()
            && !self.stances.is_quiet()
            && !self.stances.is_away()
            && !self.pocket.is_visible()
            && !self.detail.is_visible()
            && !self.menu.is_open()
    }

    /// The glance's pebble to draw over the creature's head this tick, if
    /// any: with `Tell::Pill` only, the one glance being told, for its few
    /// seconds, never while the bubble is out. Where the pointer is does
    /// not come into it.
    pub(crate) fn glance_badge(&mut self, stage: &Stage) -> Option<Rc<Badge>> {
        let now = self.expression.now();
        // An alert held and not seen yet: the pebbles wait.
        let alert = self.slots.iter().any(|slot| slot.alert.is_some());
        let expression = &mut self.expression;
        expression.teller.heed(&expression.offered, now);
        let before = expression.shown;
        let slot = if self.setup.tell == Tell::Pill {
            let room = alert::room(alert, stage.can_alert, false, false, stage.free);
            let free = room.ordinary && pebble_free(expression.speaking, stage);
            expression.teller.pill(&expression.offered, free, now)
        } else {
            expression.teller.drop_pill();
            None
        };
        let offered = slot.and_then(|slot| expression.offered[slot].as_ref());
        expression.shown = slot.zip(offered.map(|offered| offered.glance.key));
        let offered = offered?;
        if expression.shown != before {
            // A pebble says nothing: VoiceOver hears its words as it shows.
            crate::ui::speech::announce(self.windows.body.host_view(), &offered.glance.words);
        }
        Some(Rc::clone(&offered.badge))
    }

    /// The remarks said, the answers and the question waiting for a yes
    /// or no, what the modules notice told in the bubble, the bubble
    /// following the head, VoiceOver's words: after the creature is drawn.
    pub(crate) fn speak(&mut self, stage: &Stage) {
        let now = self.expression.now();
        let elapsed = now - std::mem::replace(&mut self.expression.tended, now);
        let before = self.expression.speaking;
        let held = self.held_alert();
        // Hidden with an alert to show, it comes back: the user asked to
        // be told (not in a call, nor while they are away).
        if held.is_some()
            && self.creature.is_hidden()
            && !self.stances.is_quiet()
            && !self.stances.is_away()
        {
            self.come_back();
        }
        let confirm = if stage.can_answer {
            self.confirm_buttons()
        } else {
            None
        };
        let moment = Moment {
            now,
            wall: wall_clock(),
            met_at: self.setup.met_at,
            tell: self.setup.tell,
            talk: self.setup.talk,
            hushed: self.stances.is_hushed(),
            busy: self.stances.is_quiet() || self.stances.is_away(),
        };
        let expression = &mut self.expression;
        for (who, remark) in expression.remarks.drain(..) {
            // The voice's words for the remark it was given.
            if expression.rewording.is_some() && expression.voice.is_some_and(|(v, _)| v == who) {
                expression.rewording = None;
                expression.ready = Some((remark, now));
                continue;
            }
            // The newest waits, but a waiting hello is not pushed out.
            if !expression
                .waiting
                .as_ref()
                .is_some_and(|(_, waiting, _)| waiting.welcome)
            {
                expression.waiting = Some((who, remark, now));
            }
        }
        if let Some((_, since)) = &expression.rewording
            && now - since >= REWORD_WAIT
        {
            // The voice said nothing in time: as it was.
            expression.ready = expression.rewording.take();
        }
        let head = stage.head;
        let tip = NSPoint::new(head.x, head.y + 2.0);
        let ends = match expression.speaking {
            Speaking::Remark { until } => now >= until || !stage.free,
            // Covered, it waits to be shown again; seen, it goes.
            Speaking::Answer => !stage.can_answer || expression.owed.answer().is_none(),
            // The answer, come, grows out of the dots: they stay for it.
            Speaking::Typing => typing_ends(
                expression.owed.coming().is_some(),
                expression.owed.answer().is_some(),
                stage.can_answer,
            ),
            Speaking::Confirm => confirm.is_none(),
            // Never by itself: `alert` says when.
            Speaking::Alert | Speaking::Nothing => false,
        };
        if ends {
            expression.speaking = Speaking::Nothing;
            expression.bubble.hide();
        }
        // The alert a module holds: after a question and an answer, before
        // anything of its own, and until it is seen.
        // An answer owed (its dots, or come and not seen yet) goes first.
        let answering = expression.owed.is_owed();
        let room = alert::room(
            held.is_some(),
            stage.can_alert,
            confirm.is_some(),
            answering,
            stage.free,
        );
        let showable = room.alert;
        // Its one button says "seen", as a click on the creature does.
        let got_it: Choice = {
            let post = self.post.clone();
            (
                self.tr.get("core.alert.seen").to_string(),
                Rc::new(move || post.send(Signal::Hush)),
            )
        };
        let reads = held.as_ref().map(|alert| Held {
            serial: alert.serial,
            call: alert.call,
            renudge: alert.renudge,
        });
        match (expression.alert.step(reads, showable, now), &held) {
            (Step::Show(call), Some(alert)) => {
                expression.say_alert(&alert.text, tip, stage.screen, &got_it);
                self.creature.react(alert::first_beat(call));
            }
            (Step::Reshow, Some(alert)) => {
                expression.say_alert(&alert.text, tip, stage.screen, &got_it);
            }
            (Step::Hide, _) => {
                if expression.speaking == Speaking::Alert {
                    expression.speaking = Speaking::Nothing;
                    expression.bubble.hide();
                }
            }
            (Step::Beat(call), _) => self.creature.react(alert::second_beat(call)),
            (Step::Nudge, _) => self.creature.react(Reaction::Nudge),
            _ => {}
        }
        // Still out, its words follow what its module says now.
        if expression.speaking == Speaking::Alert
            && let Some(alert) = &held
            && expression.alert_text != alert.text
        {
            expression.say_alert(&alert.text, tip, stage.screen, &got_it);
        }
        // Held, nothing ordinary takes its place: it all waits.
        let free = room.ordinary;
        if !matches!(expression.speaking, Speaking::Remark { .. }) {
            expression.cut_short();
        }

        // A question waiting for a yes or no comes first, under the answer
        // it follows when that one was not seen yet: a proposal never takes
        // the place of what was said before it.
        if let Some((question, buttons)) = confirm {
            let text = asking(
                expression.owed.answer().map(|said| said.text.as_str()),
                &question,
            );
            if expression.speaking != Speaking::Confirm || expression.bubble.text() != text {
                expression.bubble.ask(&text, tip, stage.screen, &buttons);
                expression.speaking = Speaking::Confirm;
                expression.shown = None;
            } else {
                expression.bubble.follow(tip, stage.screen);
            }
            self.tell_voiceover();
            return;
        }
        // An answer waits while it cannot be shown (carried, hidden, a
        // window over it), never dropped, and shows again as soon as it
        // can until it was seen.
        if stage.can_answer && expression.owed.answer().is_some() {
            // Out already, unless it is a new one (not yet told).
            let out = expression.speaking == Speaking::Answer && expression.bubble.is_shown();
            if let Some(said) = expression.owed.answer_mut()
                && (!out || said.announce)
            {
                let announce = std::mem::take(&mut said.announce);
                match &said.button {
                    Some(button) => {
                        expression.bubble.offer(
                            &said.text,
                            tip,
                            stage.screen,
                            std::slice::from_ref(button),
                            announce,
                        );
                    }
                    None => {
                        expression
                            .bubble
                            .say(&said.text, tip, stage.screen, true, false);
                        if announce {
                            expression.bubble.tell(&said.text);
                        }
                    }
                }
                expression.speaking = Speaking::Answer;
                expression.shown = None;
            }
            // Seen once out long enough with the user at the Mac.
            let present =
                crate::modules::presence::idle_seconds().is_none_or(|idle| idle < owed::PRESENT);
            if expression.owed.step(true, present, elapsed) {
                expression.speaking = Speaking::Nothing;
                expression.bubble.hide();
            }
        }
        // An answer on its way: its dots, until it comes (an alert or a
        // question out keeps the bubble; a remark makes way).
        if let Some(typing) = expression.owed.coming()
            && shows_typing(expression.speaking, stage.can_answer)
        {
            expression
                .bubble
                .typing(typing.note.as_deref(), &typing.label, tip, stage.screen);
            expression.speaking = Speaking::Typing;
            expression.shown = None;
        }

        let saying = expression.speaking.says();
        if let Some((remark, since)) = expression.ready.take() {
            if free && !saying {
                expression.say_own(&remark.text, tip, stage.screen, now);
            } else if now - since < remark::WAIT {
                expression.ready = Some((remark, since));
            }
        }
        let saying = expression.speaking.says();
        if let Some((who, remark, since)) = expression.waiting.take() {
            let free = free && !saying && expression.rewording.is_none();
            let slot = self.slots.iter().position(|s| s.module.id() == who);
            // What its module notices was told and still holds: its remark
            // about it (a Mac sprinting, told busy) would say it twice.
            let twice = !remark.welcome
                && !remark.asked
                && slot.is_some_and(|slot| expression.teller.holds(&expression.offered, slot));
            let verdict = if twice {
                Verdict::Drop
            } else {
                expression.gate.verdict(&remark, moment, free)
            };
            match verdict {
                Verdict::Say => {
                    expression.gate.said(now);
                    // What its module notices is told by this remark (a
                    // timer's end): not once more after it.
                    if let Some(slot) = slot {
                        expression.teller.told(&expression.offered, slot);
                    }
                    match expression.voice {
                        // The voice says it again in its own words first.
                        Some((voice, key)) if !remark.welcome && who != voice => {
                            self.requests.acts.push((
                                voice,
                                Input {
                                    key,
                                    value: Value::Text(remark.text.clone()),
                                },
                            ));
                            expression.rewording = Some((remark, now));
                        }
                        _ => expression.say_own(&remark.text, tip, stage.screen, now),
                    }
                }
                // The hello waits for the user however long they are away.
                Verdict::Wait
                    if remark.welcome
                        || now - since < remark::WAIT
                        || (remark.asked && now - since < remark::ASKED_WAIT) =>
                {
                    expression.waiting = Some((who, remark, since));
                }
                Verdict::Wait | Verdict::Drop => {}
            }
        }
        // An answer or a question took the bubble: what it was telling
        // was cut short. Still out, what it tells is seen after a moment.
        if matches!(expression.speaking, Speaking::Remark { .. }) {
            expression.teller.heard(&expression.offered, now);
        } else {
            expression.cut_short();
        }
        // What the modules notice, each told once in the bubble: what
        // cannot wait at once, the rest under the remarks' spacing; and
        // after a long silence, a reading.
        let quiet = expression.speaking == Speaking::Nothing
            && expression.rewording.is_none()
            && expression.ready.is_none();
        if quiet && self.setup.tell == Tell::Bubble {
            match expression.teller.due(&expression.offered) {
                Some(due) => {
                    let words = expression.offered[due.slot]
                        .as_ref()
                        .map(|offered| offered.glance.words.clone());
                    let verdict = expression.gate.notice(due.urgent, moment, free);
                    if let (Verdict::Say, Some(words)) = (verdict, words) {
                        expression.gate.said(now);
                        // Told once it was seen, not as it shows.
                        expression.teller.say(&expression.offered, due.slot, now);
                        expression.say_own(&words, tip, stage.screen, now);
                    }
                }
                None if expression.gate.muses(moment, free) => {
                    let reading = expression
                        .teller
                        .muse(&expression.offered)
                        .and_then(|slot| expression.offered[slot].as_ref())
                        .map(|offered| mused(&self.tr, &offered.glance.words));
                    if let Some(reading) = reading {
                        expression.gate.mused(now);
                        expression.say_own(&reading, tip, stage.screen, now);
                    }
                }
                None => {}
            }
        }
        if expression.speaking.says() && expression.bubble.is_shown() {
            expression.bubble.follow(tip, stage.screen);
        }
        // A remark of its own just showed: it glances up at it and nods.
        if remark_shown(before, self.expression.speaking) {
            self.creature.react(Reaction::Remark);
        }
        self.keep_told();
        self.tell_voiceover();
    }

    /// The alert held now: the first module's that holds one.
    fn held_alert(&self) -> Option<Alert> {
        self.slots.iter().find_map(|slot| slot.alert.clone())
    }

    /// The user saw the alert out over the creature's head (a click on
    /// the creature or on its bubble): the bubble goes, its module is
    /// told as a press on `Alert::seen` and holds it no more.
    pub(crate) fn alert_seen(&mut self) {
        self.expression.alert_seen();
        let alerts = self.slots.iter_mut().map(|slot| &mut slot.alert);
        if let Some((slot, press)) = alert::take_seen(alerts) {
            let module = self.slots[slot].module.id();
            self.requests.acts.push((module, press));
        }
    }

    /// A click on the bubble: an alert is seen, a remark or an answer
    /// goes away.
    pub(crate) fn hush(&mut self) {
        if self.expression.alert_out() {
            self.alert_seen();
        } else {
            self.expression.hush();
        }
    }

    /// What each module told before this launch, from the settings file.
    pub(crate) fn recall_told(&mut self) {
        let (saved, _) = self.prefs.read::<BTreeMap<String, Kept>>(TOLD);
        let modules = self.slots.len();
        for (slot, module) in self.slots.iter().enumerate() {
            if let Some(kept) = saved.get(module.module.id()) {
                self.expression.teller.recall(modules, slot, kept.clone());
            }
        }
    }

    /// What was told is saved when it changed.
    fn keep_told(&mut self) {
        let Some(kept) = self.expression.teller.keep() else {
            return;
        };
        let saved: BTreeMap<&str, Kept> = self
            .slots
            .iter()
            .zip(kept)
            .filter_map(|(slot, kept)| Some((slot.module.id(), kept?)))
            .collect();
        if let Err(why) = self.prefs.write(TOLD, &saved) {
            crate::log::warning!("what was told is not saved: {why}");
        }
    }

    /// The creature's accessibility value: the best glance's words, unless
    /// nothing is told.
    fn tell_voiceover(&mut self) {
        let expression = &mut self.expression;
        // An alert out: its words, and what a press on the creature does.
        let alert = (expression.speaking == Speaking::Alert)
            .then(|| alert_value(&expression.alert_text, self.tr.get("core.alert.hint")));
        let words = match &alert {
            Some(words) => words.as_str(),
            None => glance::best(&expression.offered, self.setup.tell != Tell::Never)
                .and_then(|slot| expression.offered[slot].as_ref())
                .map_or("", |offered| offered.glance.words.as_str()),
        };
        if words != expression.value {
            expression.value = words.to_string();
            self.windows.body.set_value(words);
        }
    }
}

impl Expression {
    /// The hello waiting since the first launch goes (the welcome ended:
    /// it is said again once the wibble is in, with the name given).
    pub(crate) fn drop_waiting_welcome(&mut self) {
        self.remarks.retain(|(_, remark)| !remark.welcome);
        if self
            .waiting
            .as_ref()
            .is_some_and(|(_, remark, _)| remark.welcome)
        {
            self.waiting = None;
        }
    }

    /// The hello waiting, if any, says `text` now (the name given since).
    pub(crate) fn restring_waiting_welcome(&mut self, text: String) {
        let waiting = self.waiting.iter_mut().map(|(_, remark, _)| remark);
        for remark in self.remarks.iter_mut().map(|(_, r)| r).chain(waiting) {
            if remark.welcome {
                remark.text.clone_from(&text);
            }
        }
    }

    /// The bubble is away, or says something else: what it was telling,
    /// if it was not seen, is still to tell and did not take its turn.
    fn cut_short(&mut self) {
        if self.teller.cut_short() {
            self.gate.unsaid();
        }
    }

    /// The alert's `text` in the bubble, until it is seen, with the one
    /// button that says so (`got_it`): what tells it from a remark, which
    /// goes by itself. VoiceOver hears it when its words are new, not
    /// when it only comes back.
    fn say_alert(&mut self, text: &str, tip: NSPoint, screen: NSRect, got_it: &Choice) {
        self.bubble
            .ask(text, tip, screen, std::slice::from_ref(got_it));
        self.speaking = Speaking::Alert;
        self.alert_text = text.to_string();
        self.shown = None;
    }

    /// `text` of its own in the bubble now (a remark, what a module
    /// notices), for as long as its length asks, announced to VoiceOver.
    fn say_own(&mut self, text: &str, tip: NSPoint, screen: NSRect, now: f64) {
        self.bubble.say(text, tip, screen, true, true);
        self.speaking = Speaking::Remark {
            until: now + remark::showing_for(text),
        };
        // What showed over its head makes room.
        self.shown = None;
    }
}

/// A reading the creature muses about, in its own voice: the reading,
/// then a word of its own.
fn mused(tr: &Tr, reading: &str) -> String {
    let reading = reading.trim_end_matches(['.', '\u{a0}', ' ']);
    tr.with("creature.muse", &[("reading", reading)])
}

/// Whether a pebble may show over the head: the creature free, nothing
/// of its own there, and the bubble away (an answer, a question): one
/// thing at a time.
fn pebble_free(speaking: Speaking, stage: &Stage) -> bool {
    stage.free && stage.head_clear && !speaking.says()
}

/// What VoiceOver reads of the creature while an alert is out: its
/// words, then what a press does.
fn alert_value(text: &str, hint: &str) -> String {
    format!("{text} {hint}")
}

/// What the bubble asks: `question`, under the `answer` it follows when
/// that one is owed still (come, not seen yet), a paragraph apart.
fn asking(answer: Option<&str>, question: &str) -> String {
    match answer.map(str::trim).filter(|answer| !answer.is_empty()) {
        Some(answer) => format!("{answer}\n\n{question}"),
        None => question.to_string(),
    }
}

/// Whether the dots of an answer on its way go: no answer is on its way
/// any more and none came to grow out of them, or the answer cannot show
/// now (carried, a window over it: they come back after).
fn typing_ends(coming: bool, came: bool, can_answer: bool) -> bool {
    !can_answer || (!coming && !came)
}

/// Whether the bubble shows the dots of an answer on its way, as it
/// `speaking` now: never over an alert, a question or an answer.
fn shows_typing(speaking: Speaking, can_answer: bool) -> bool {
    can_answer
        && matches!(
            speaking,
            Speaking::Nothing | Speaking::Typing | Speaking::Remark { .. }
        )
}

/// Whether a remark showed in the bubble between `before` and `now`.
fn remark_shown(before: Speaking, now: Speaking) -> bool {
    matches!(now, Speaking::Remark { .. }) && now != before
}

/// Seconds since 1970, by the wall clock.
fn wall_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proposal_shows_under_the_answer_it_follows() {
        assert_eq!(
            asking(Some("It is 18 degrees.  "), "Start a 25 min timer?"),
            "It is 18 degrees.\n\nStart a 25 min timer?"
        );
        // Seen already, or none: the question alone.
        assert_eq!(
            asking(None, "Start a 25 min timer?"),
            "Start a 25 min timer?"
        );
        assert_eq!(asking(Some(" "), "Start?"), "Start?");
    }

    #[test]
    fn never_a_pebble_under_a_bubble() {
        let stage = |free, head_clear| Stage {
            free,
            head_clear,
            head: NSPoint::new(0.0, 0.0),
            screen: NSRect::ZERO,
            can_answer: true,
            can_alert: true,
        };
        let clear = stage(true, true);
        assert!(pebble_free(Speaking::Nothing, &clear));
        for speaking in [
            Speaking::Typing,
            Speaking::Remark { until: 9.0 },
            Speaking::Answer,
            Speaking::Confirm,
            Speaking::Alert,
        ] {
            assert!(!pebble_free(speaking, &clear), "{speaking:?}");
        }
        // Nor while it is carried, or has hearts or dots of its own there.
        assert!(!pebble_free(Speaking::Nothing, &stage(false, true)));
        assert!(!pebble_free(Speaking::Nothing, &stage(true, false)));
    }

    #[test]
    fn a_remark_that_shows_is_seen_once() {
        let remark = Speaking::Remark { until: 9.0 };
        assert!(remark_shown(Speaking::Nothing, remark));
        assert!(remark_shown(Speaking::Confirm, remark));
        assert!(!remark_shown(remark, remark));
        assert!(remark_shown(remark, Speaking::Remark { until: 14.0 }));
        assert!(!remark_shown(Speaking::Nothing, Speaking::Answer));
        assert!(!remark_shown(remark, Speaking::Nothing));
        // An alert is not a remark of its own: no glance up, no nod.
        assert!(!remark_shown(Speaking::Nothing, Speaking::Alert));
    }

    #[test]
    fn the_dots_stay_until_the_answer_grows_out_of_them() {
        // On its way: they stay.
        assert!(!typing_ends(true, false, true));
        // Come: the answer grows out of them, they are not put away first.
        assert!(!typing_ends(false, true, true));
        // Stopped, failed with nothing to say, or offline with nothing:
        // they go cleanly.
        assert!(typing_ends(false, false, true));
        // The creature carried or covered: they go, and come back after.
        assert!(typing_ends(true, false, false));
    }

    #[test]
    fn the_dots_never_cover_an_alert_a_question_or_an_answer() {
        assert!(shows_typing(Speaking::Nothing, true));
        assert!(shows_typing(Speaking::Typing, true));
        // A remark makes way for the answer coming.
        assert!(shows_typing(Speaking::Remark { until: 9.0 }, true));
        for speaking in [Speaking::Answer, Speaking::Confirm, Speaking::Alert] {
            assert!(!shows_typing(speaking, true), "{speaking:?}");
        }
        assert!(!shows_typing(Speaking::Nothing, false), "covered");
    }

    #[test]
    fn voiceover_reads_the_alert_and_how_to_say_it_seen() {
        assert_eq!(
            alert_value("The battery is at 80%.", "Press to say you saw it."),
            "The battery is at 80%. Press to say you saw it."
        );
    }
}
