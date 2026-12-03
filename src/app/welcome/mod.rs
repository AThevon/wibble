//! The welcome as the core runs it: when it shows (a first launch, a
//! welcome left half-way, Settings asking for it again), what each step
//! does to the creature and its helpers, the permissions read live
//! through a [`Gate`], and the page drawn from all of it
//! (`ui::welcome`). The steps themselves are pure, in [`plan`].
//!
//! It lives in the detail view, alone there while it runs: losing the
//! keyboard (to macOS's question, to System Settings) never closes it,
//! the window only steps back under the other apps until it is used
//! again; the pocket's shortcut brings it back. Closed (its close
//! pebble, Esc), it is put aside: the next launch opens it again where
//! it was, and Settings can too. Finished or skipped, never again unless
//! asked.
//!
//! The wibble is not on the desktop meanwhile: it waits out of sight
//! (backstage, `behavior::backstage`) where it will arrive, under the
//! welcome's window, and now and then peeks at an edge of that screen
//! ([`peeks`]). Finished or put aside, the window goes back toward that
//! spot and the wibble comes in its own way (`behavior::entrance`);
//! finished, it then says hello in the words of its kind.

mod peeks;
mod plan;
mod stage;

use std::time::{Duration, Instant};

use objc2_foundation::{NSPoint, NSRect};

use crate::behavior::{World, arrival_of, peek_reach};
use crate::creature::Reaction;
use crate::i18n::{Address, Lang, Tr};
use crate::module::pocket::{Pocket, PocketEdit};
use crate::module::{Control, ControlKey, Input, KindOption, Remark, Section, Value};
use crate::modules::access::{self, Access, Gate, Permission};
use crate::modules::login;
use crate::prefs::Prefs;
use crate::ui::design::{Icon, motion};
use crate::ui::detail::flow::Place;
use crate::ui::displays;
use crate::ui::welcome::{
    Act, CardRow, Choice, Page, Sample, Screen, Standing, Tip, WelcomeHandlers, Words,
};

use super::core::Core;
use super::signals::Signal;
use peeks::Peeks;
use plan::{CARDS, Chip, MOST, Need, Offer, Pick, Plan, Saved, Step, URGENT};
use stage::Stage;

/// Where the welcome is kept in `settings.json`.
const KEY: &str = "welcome";
/// The pocket the welcome's step chose: the profile in use holding its
/// tiles, every other profile as it is. It turns nothing on: the helpers
/// are set on their own, a permission's at its step.
fn chosen_pocket(pick: &Pick, pocket: &Pocket) -> PocketEdit {
    let mut profiles = pocket.profiles.clone();
    let at = pocket.active_index();
    let profile = std::mem::take(&mut profiles[at]);
    profiles[at] = profile.holding(&pick.tiles_held());
    PocketEdit::Restore {
        profiles,
        active: pocket.active.clone(),
    }
}

/// The pocket in use as the welcome's step offers it: its cards among
/// those the step lists, in reading order, and whether it keeps a tile
/// for what matters now.
fn kept_pick(pocket: &Pocket) -> Pick {
    let profile = pocket.profile(None);
    let mut slots: Vec<_> = profile.slots.iter().collect();
    slots.sort_by_key(|slot| slot.at.map(|at| (at.row, at.column)));
    let cards: Vec<String> = slots.iter().map(|slot| slot.card.0.clone()).collect();
    Pick::kept(&cards, profile.slots.iter().any(|slot| slot.urgent))
}

/// The creature's control that runs it again, from Settings.
pub(crate) const AGAIN: ControlKey = ControlKey::new("welcome_again");
/// How long after launch it opens, from where the wibble will arrive.
const AFTER_LAUNCH: Duration = Duration::from_millis(1200);
/// How often macOS is asked again what it allows.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// The module that opens Wibble at login.
const LOGIN: &str = "login";
/// The brain, and its control that says who answers (`Value::Pick`, in
/// the brain's order: a local model, an API key, Claude Code).
const BRAIN: &str = "brain";
const ENGINE: ControlKey = ControlKey::new("engine");
/// The creature's control that picks the kind (`Value::Pick`).
const KIND: ControlKey = ControlKey::new("kind");

/// Who answers on the brain's step, after its first option (no brain
/// now, or the brain as it is): in the brain's own order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answers {
    Local,
    Key,
    Claude,
}

impl Answers {
    const ALL: [Answers; 3] = [Answers::Local, Answers::Key, Answers::Claude];

    /// The one at `index` among the brain step's options (the first
    /// is none).
    fn at(index: usize) -> Option<Answers> {
        index
            .checked_sub(1)
            .and_then(|i| Answers::ALL.get(i).copied())
    }

    /// Its place in the brain's own choice of who answers.
    fn engine(self) -> usize {
        Answers::ALL.iter().position(|a| *a == self).unwrap_or(0)
    }
}

/// What this Mac has for the brain, by name only (nothing is opened,
/// run or asked): Ollama's app or command, Claude Code's command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub ollama: bool,
    pub claude: bool,
}

/// "Tu" and "vous", in the order the creature's setting offers them.
const ADDRESSES: [Address; 2] = [Address::Tu, Address::Vous];

/// A welcome under way.
pub(crate) struct Welcome {
    plan: Plan,
    gate: Box<dyn Gate>,
    /// What macOS said of each permission at the last look.
    seen: Vec<(Permission, Access)>,
    looked: Option<Instant>,
    /// When it opens, while it waits for the creature to be on screen.
    opens_at: Option<Instant>,
    /// The permissions whose button was pressed (macOS asking).
    asked: Vec<Need>,
    /// Whether Wibble opens at login now, where macOS can (`None`: it
    /// cannot here, the step is not offered), and what is chosen on its
    /// step: nothing reaches macOS before the step is left with it.
    login: Option<bool>,
    login_chosen: bool,
    /// Who answers, as chosen on the brain's step (0: no brain now, or
    /// the brain as it is): nothing changes before the step is left with
    /// it. What this Mac has for it, looked at once.
    brain_chosen: usize,
    found: Found,
    /// Something it shows changed: drawn again on the next tick.
    dirty: bool,
    /// The wibble's peeks while it waits out of sight, and the clock they
    /// go by.
    peeks: Peeks,
    started: Instant,
    /// The real wibble on the last step's drawing ([`stage`]).
    stage: Stage,
}

/// The wibble on its way in after the welcome.
pub(crate) struct Arriving {
    /// The welcome ended (not put aside): it says hello once in.
    greet: bool,
    /// Once in, its pocket shows itself, until then: it closes by itself,
    /// and the wibble says it was its pocket.
    showing: Option<Instant>,
    /// It still fades out on the last step's drawing (this one): its way
    /// in sets off once it is out of sight.
    from_stage: Option<crate::ui::welcome::StageSpot>,
}

/// How long the pocket shows itself once the wibble is in.
const POCKET_SHOWS: Duration = Duration::from_secs(5);

impl Welcome {
    fn new(plan: Plan, gate: Box<dyn Gate>, login: Option<bool>) -> Welcome {
        let login_chosen = login.is_some_and(|on| plan::login_first(plan.again, on));
        Welcome {
            plan,
            gate,
            seen: Vec::new(),
            looked: None,
            opens_at: None,
            asked: Vec::new(),
            login,
            login_chosen,
            brain_chosen: 0,
            found: Found::default(),
            dirty: true,
            peeks: Peeks::new(seed()),
            started: Instant::now(),
            stage: Stage::Off,
        }
    }

    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// macOS is asking its question on this step.
    fn asking(&self) -> bool {
        matches!(self.plan.step(), Step::Allow(need)
            if self.asked.contains(&need) && self.access(need.permission()) == Access::NotYet)
    }

    fn access(&self, permission: Permission) -> Access {
        self.seen
            .iter()
            .find(|(p, _)| *p == permission)
            .map_or(Access::NotYet, |(_, access)| *access)
    }
}

/// A seed for the peeks' dice.
fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(7, |d| d.as_nanos() as u64)
}

/// Whether Wibble never ran on this Mac: no settings at all, and none
/// unreadable. Read before any module writes its own.
pub(crate) fn fresh(prefs: &mut Prefs) -> bool {
    prefs.trouble().is_none() && !prefs.for_module(KEY).any_saved()
}

/// The main switch of a module's sections and whether it is on.
fn main_switch(sections: &[Section]) -> Option<(ControlKey, bool)> {
    sections.iter().find_map(Section::main_switch)
}

impl Core {
    /// At launch, once the modules started: the welcome on a first
    /// launch (`fresh`), or where it was left.
    pub(crate) fn welcome_at_launch(&mut self, fresh: bool) {
        let (saved, _) = self.prefs.read::<Saved>(KEY);
        let Some(left) = plan::at_launch(fresh, &saved) else {
            return;
        };
        let offer = self.welcome_offer();
        let plan = match left {
            Some(saved) => Plan::resumed(
                &saved,
                kept_pick(&self.setup.pocket),
                &self.keep_needs(),
                offer,
            ),
            None => Plan::new(false, Pick::default(), &[], offer),
        };
        self.begin_welcome(plan, Box::new(access::System::default()));
        if let Some(welcome) = self.welcome.as_mut() {
            welcome.opens_at = Some(Instant::now() + AFTER_LAUNCH);
        }
        // Never seen before it arrives: out of sight at once, under where
        // the window will open.
        self.go_backstage(false);
    }

    /// Settings' "Run the welcome again": the one left half-way, else a
    /// new one that keeps everything as it is unless asked. At once.
    pub(crate) fn run_welcome(&mut self) {
        if self.welcome.is_none() {
            let (saved, _) = self.prefs.read::<Saved>(KEY);
            let needs = self.keep_needs();
            let offer = self.welcome_offer();
            let kept = kept_pick(&self.setup.pocket);
            let plan = if saved.running && !saved.done {
                Plan::resumed(&saved, kept, &needs, offer)
            } else {
                Plan::new(true, kept, &needs, offer)
            };
            self.detail.welcome().rewind();
            self.begin_welcome(plan, Box::new(access::System::default()));
            // Out of the wibble's head as ever, then it burrows out of
            // sight.
            self.open_welcome();
            self.go_backstage(true);
            return;
        }
        self.open_welcome();
    }

    /// Starts `plan` with `gate`, saved as under way.
    fn begin_welcome(&mut self, plan: Plan, gate: Box<dyn Gate>) {
        let post = self.post.clone();
        self.detail.set_welcome_handlers(WelcomeHandlers {
            act: std::rc::Rc::new(move |act| post.send(Signal::Welcome(act))),
        });
        let login = self.login_switch();
        let mut welcome = Welcome::new(plan, gate, login);
        let (ollama, claude) = crate::modules::brain::found_here();
        welcome.found = Found { ollama, claude };
        self.welcome = Some(welcome);
        self.save_welcome();
    }

    /// The steps this Wibble and this Mac allow whatever the pocket.
    fn welcome_offer(&self) -> Offer {
        Offer {
            french: self.tr.lang() == Lang::Fr,
            login: self.login_switch().is_some(),
            kinds: self.kinds_offered().is_some(),
            brain: self.slots.iter().any(|slot| slot.module.id() == BRAIN),
            no_battery: !crate::modules::creature::has_battery(),
        }
    }

    /// The kinds the `creature` module offers and the one chosen, as its
    /// Settings show them: `None` with a single one there.
    fn kinds_offered(&self) -> Option<(Vec<KindOption>, usize)> {
        let sections = self
            .slots
            .iter()
            .find(|slot| slot.module.id() == "creature")
            .map(|slot| slot.module.settings(&self.tr))?;
        sections
            .iter()
            .flat_map(|section| section.all_controls())
            .find_map(|control| match control {
                Control::Kinds {
                    key,
                    options,
                    chosen,
                    ..
                } if *key == KIND && options.len() >= 2 => {
                    Some((options.clone(), chosen.unwrap_or(0)))
                }
                _ => None,
            })
    }

    /// The `login` module's switch and whether it is on: `None` where
    /// macOS cannot open this app at login (it shows no switch then).
    fn login_switch(&self) -> Option<bool> {
        let sections = self
            .slots
            .iter()
            .find(|slot| slot.module.id() == LOGIN)
            .map(|slot| slot.module.settings(&self.tr))?;
        sections
            .iter()
            .flat_map(|section| section.all_controls())
            .find_map(|control| match control {
                Control::Switch { key, on, .. } if *key == login::OPEN => Some(*on),
                _ => None,
            })
    }

    /// The welcome out of the creature's head, alone in the window.
    fn open_welcome(&mut self) {
        let Some(welcome) = self.welcome.as_mut() else {
            return;
        };
        welcome.opens_at = None;
        welcome.dirty = true;
        self.pocket.hide();
        self.expression.put_away();
        self.detail.set_places(&[Place::Welcome], &self.tr);
        self.look_at_permissions(true);
        self.render_welcome();
        // From where the wibble will arrive while it waits out of sight,
        // else out of its head.
        let anchor = if self.creature.is_backstage() {
            self.arrival_head()
        } else {
            self.head()
        };
        self.detail.set_lowered(false);
        self.detail.show(Place::Welcome, anchor);
    }

    /// Where the wibble's head will be once it arrives (its spot backstage).
    fn arrival_head(&self) -> NSPoint {
        let over = self.creature.footprint().opening();
        let at = self.creature.position();
        NSPoint::new(at.x + over.x, self.floor + over.y)
    }

    /// The screen the wibble waits on: the welcome's window's while it
    /// shows, else the pointer's. The floor becomes that screen's; its
    /// spot there (its window origin's x, under the window's middle, or
    /// the screen's), and the room.
    fn backstage_place(&mut self) -> Option<(f64, World, NSRect)> {
        let (spot, world, visible) = self.backstage_area()?;
        let floor = visible.origin.y;
        if floor != self.floor {
            self.creature.shift_ground(floor - self.floor);
            self.floor = floor;
        }
        Some((spot, world, visible))
    }

    /// [`Core::backstage_place`] without moving the ground: its spot, the
    /// room there and the screen's visible area.
    fn backstage_area(&mut self) -> Option<(f64, World, NSRect)> {
        let shown = self.detail.is_visible() && self.detail.place() == Place::Welcome;
        let window = shown.then(|| self.detail.case_on_screen());
        let at = window.map_or_else(crate::ui::cursor::location, |w| {
            NSPoint::new(
                w.origin.x + w.size.width / 2.0,
                w.origin.y + w.size.height / 2.0,
            )
        });
        let all = self.displays();
        let home = displays::home_of(at, &all)?;
        let visible = home.visible;
        let fp = *self.creature.footprint();
        let world = World::for_area(
            visible.origin.x,
            visible.origin.x + visible.size.width,
            visible.size.height,
            &fp,
        )
        .with_openings(displays::bare_seams(&home, &all));
        let middle = window.map_or(visible.origin.x + visible.size.width / 2.0, |w| {
            w.origin.x + w.size.width / 2.0
        });
        let spot = (middle - fp.body.center_x()).clamp(world.left, world.right);
        Some((spot, world, visible))
    }

    /// Out of sight while the welcome runs; `leave`: it is on the
    /// desktop and burrows away first. Again while it waits there (its
    /// kind changed): it keeps where it is, its reach at the edges its
    /// new kind's.
    pub(crate) fn go_backstage(&mut self, leave: bool) {
        let Some((spot, _, _)) = self.backstage_place() else {
            return;
        };
        self.pocket.hide();
        self.expression.put_away();
        let reach = peek_reach(self.kind.id);
        self.creature
            .go_backstage(spot, reach, leave, motion::reduced());
    }

    /// While the welcome shows: the wibble waits under it (on its screen,
    /// if it was moved) and peeks when its time comes.
    fn tend_backstage(&mut self) {
        if !self.creature.is_backstage() {
            return;
        }
        // Fading out on the last step's drawing: it stays on its floor.
        if self
            .welcome
            .as_ref()
            .is_some_and(|w| w.stage.spot().is_some())
        {
            return;
        }
        let Some((spot, world, _)) = self.backstage_place() else {
            return;
        };
        self.creature.set_backstage_home(spot);
        let case = self.detail.case_on_screen();
        let window = crate::creature::footprint::Rect::new(
            case.origin.x,
            case.origin.y - self.floor,
            case.size.width,
            case.size.height,
        );
        let fp = *self.creature.footprint();
        let lowered = self.detail.is_lowered();
        let staged = self.detail.welcome().stage_on_screen().is_some();
        let Some(welcome) = self.welcome.as_mut() else {
            return;
        };
        let now = welcome.now();
        welcome.peeks.on_step(welcome.plan.step().id(), now);
        let asking = welcome.asking();
        // Not while the user is in another app (macOS's question, System
        // Settings), nor while it is still on its way out of sight; nor
        // on the last step, where it comes on the drawing instead.
        if lowered || (welcome.plan.step() == Step::Tips && staged) {
            return;
        }
        if let Some((edge, along)) = welcome.peeks.next(now, &world, window, &fp, asking) {
            self.creature.peek_from(edge, along, motion::reduced());
        }
    }

    /// The welcome is over (`greet`: finished, not put aside): the
    /// window goes back toward the wibble's spot and it comes in its own
    /// way. Finished, the hello waiting since its first launch goes: it
    /// says it once in, with the name it was given.
    fn arrive(&mut self, greet: bool, stage: Stage) {
        match stage {
            // On the last step's drawing: it fades out there first, its
            // way in once out of sight (`tend_arrival`).
            Stage::On(spot) | Stage::Going(spot) => {
                if let Stage::On(_) = stage {
                    self.leave_stage();
                }
                self.arriving = Some(Arriving {
                    greet,
                    showing: None,
                    from_stage: Some(spot),
                });
            }
            // Carried off onto the desktop: it is in already.
            Stage::Out => {
                self.raise_windows(false);
                self.arriving = Some(Arriving {
                    greet,
                    showing: None,
                    from_stage: None,
                });
            }
            Stage::Off => {
                if !self.creature.is_backstage() {
                    return;
                }
                self.come_in(greet);
            }
        }
        if greet {
            self.expression.drop_waiting_welcome();
        } else {
            // Its hello, if one waits, says the name it has now.
            let text = self.tr.with("creature.welcome", &[]);
            self.expression.restring_waiting_welcome(text);
        }
    }

    /// Out of sight, it comes onto the desktop its own way, from its spot
    /// backstage.
    fn come_in(&mut self, greet: bool) {
        let Some((_, world, _)) = self.backstage_place() else {
            return;
        };
        // A kind chosen and not in yet (a peek under way): in now, so
        // the one that comes is the one chosen.
        self.kind_backstage(true);
        // Its spot backstage, even in the middle of a peek.
        let spot = self.creature.home_point().x - self.creature.footprint().body.center_x();
        self.creature
            .enter(spot, arrival_of(self.kind.id), &world, motion::reduced());
        self.arriving = Some(Arriving {
            greet,
            showing: None,
            from_stage: None,
        });
    }

    /// Once in (or its way in cut short: a swap of kind) after a welcome
    /// finished: its pocket shows itself a few seconds (there is one to
    /// show), then it says so; with an empty pocket it says hello.
    fn tend_arrival(&mut self) {
        if self
            .arriving
            .as_ref()
            .is_some_and(|a| a.from_stage.is_some())
        {
            if !self.creature.is_away_backstage() {
                return;
            }
            let greet = self.arriving.take().is_some_and(|a| a.greet);
            self.raise_windows(false);
            self.come_in(greet);
            return;
        }
        if let Some(until) = self.arriving.as_ref().and_then(|a| a.showing) {
            // Closed by the user, or long enough: the word after it. Never
            // closed under the user's hands (its edit mode opened).
            if self.pocket.is_editing() {
                self.arriving = None;
                return;
            }
            if self.pocket.is_visible() && Instant::now() < until {
                return;
            }
            if self.pocket.is_visible() {
                self.pocket.hide();
            }
            self.arriving = None;
            let text = self.tr.with("creature.welcome_pocket", &[]);
            self.expression.remarks.push((
                super::host::SETUP_MODULE,
                Remark {
                    text,
                    welcome: true,
                    asked: false,
                },
            ));
            return;
        }
        let arrived = self.creature.just_arrived();
        let cut_short = !self.creature.is_arriving() && !arrived;
        if self.arriving.is_none() || !(arrived || cut_short) {
            return;
        }
        let Some(arriving) = self.arriving.take() else {
            return;
        };
        let has_cards = !self.setup.pocket.profile(None).slots.is_empty();
        if arriving.greet && has_cards && !self.pocket.is_visible() {
            self.open_pocket(super::core::Opening::Cards);
            self.arriving = Some(Arriving {
                greet: true,
                showing: Some(Instant::now() + POCKET_SHOWS),
                from_stage: None,
            });
            return;
        }
        if arriving.greet {
            let text = self.tr.with("creature.welcome", &[]);
            self.expression.remarks.push((
                super::host::SETUP_MODULE,
                Remark {
                    text,
                    welcome: true,
                    asked: false,
                },
            ));
        }
    }

    /// Every tick: opens it once the creature is out, reads what macOS
    /// allows once a second while it shows, turns on the helpers it
    /// allowed, and draws it again if anything changed.
    pub(crate) fn tend_welcome(&mut self) {
        self.tend_arrival();
        let Some(welcome) = self.welcome.as_ref() else {
            return;
        };
        if let Some(at) = welcome.opens_at {
            if Instant::now() >= at && self.windows.body.is_shown() {
                self.open_welcome();
            }
            return;
        }
        self.tend_stage();
        if !self.detail.is_visible() || self.detail.place() != Place::Welcome {
            return;
        }
        if self.detail.is_lowered() && self.detail.is_key() {
            self.detail.set_lowered(false);
        }
        self.tend_backstage();
        self.look_at_permissions(false);
        let dirty = self.welcome.as_ref().is_some_and(|w| w.dirty);
        if dirty {
            self.render_welcome();
        }
    }

    /// What macOS allows, asked again when a second has passed (or now
    /// with `now`); a helper whose permission came is turned on.
    fn look_at_permissions(&mut self, now: bool) {
        let Some(welcome) = self.welcome.as_mut() else {
            return;
        };
        if !now && welcome.looked.is_some_and(|at| at.elapsed() < LOOK_EVERY) {
            return;
        }
        welcome.looked = Some(Instant::now());
        let needs: Vec<Need> = welcome
            .plan
            .steps()
            .iter()
            .filter_map(|step| match step {
                Step::Allow(need) => Some(*need),
                _ => None,
            })
            .collect();
        for need in &needs {
            let permission = need.permission();
            let access = welcome.gate.access(permission);
            if welcome.access(permission) != access {
                welcome.seen.retain(|(p, _)| *p != permission);
                welcome.seen.push((permission, access));
                welcome.dirty = true;
            }
        }
        // Only the step on screen turns its helper on by itself, once
        // macOS allows it: never one the user has not reached yet.
        let mut allowed = Vec::new();
        if let Step::Allow(need) = welcome.plan.step()
            && need.asks_first()
            && welcome.access(need.permission()) == Access::Granted
        {
            allowed.push(need);
        }
        for need in allowed {
            if !self.module_on(need.module()) {
                self.set_module(need.module(), true);
                self.creature.react(Reaction::Delighted);
            }
        }
    }

    /// Something the welcome shows changed outside it (the kind on
    /// stage): drawn again on the next tick.
    pub(crate) fn welcome_changed(&mut self) {
        if let Some(welcome) = self.welcome.as_mut() {
            welcome.dirty = true;
        }
    }

    /// What the welcome page sent.
    pub(crate) fn welcome_act(&mut self, act: Act) {
        let Some(welcome) = self.welcome.as_mut() else {
            return;
        };
        // A key typed: no peek for a moment, and one under way ducks
        // (the page stays as it is).
        if act == Act::Typing {
            let now = welcome.now();
            welcome.peeks.typed(now);
            self.creature.duck();
            return;
        }
        welcome.dirty = true;
        let step = welcome.plan.step();
        match act {
            Act::Next => self.welcome_next(step),
            Act::Back => {
                if let Some(welcome) = self.welcome.as_mut() {
                    welcome.plan.back();
                }
                self.save_welcome();
            }
            Act::Skip => {
                if step == Step::Pocket {
                    // The pocket and the helpers as they are: no permission
                    // asked but those the helpers on lack.
                    let kept = kept_pick(&self.setup.pocket);
                    if let Some(welcome) = self.welcome.as_mut() {
                        welcome.plan.keep(kept);
                    }
                }
                self.advance();
            }
            Act::SkipAll => self.finish_welcome(),
            Act::Typing => {}
            // The creature keeps it tidied, and changes nothing when it is
            // the name it has.
            Act::Name(text) => self.input(
                "creature",
                Input {
                    key: ControlKey::new("name"),
                    value: Value::Text(text),
                },
            ),
            // The page is said again in the register chosen.
            Act::Address(index) => {
                let Some(address) = ADDRESSES.get(index).copied() else {
                    return;
                };
                if address != self.setup.address {
                    self.input(
                        "creature",
                        Input {
                            key: ControlKey::new("address"),
                            value: Value::Pick(index),
                        },
                    );
                    self.creature.react(Reaction::Curious);
                }
            }
            // The creature keeps it; the one on stage changes as soon as
            // it is out of sight (`Core::kind_backstage`), and the page
            // hatches it again.
            Act::Kind(index) => {
                let now = welcome.now();
                welcome.peeks.nudge(now);
                self.creature.duck();
                self.input(
                    "creature",
                    Input {
                        key: KIND,
                        value: Value::Pick(index),
                    },
                );
            }
            Act::Theme(index) => {
                let now = welcome.now();
                welcome.peeks.nudge(now);
                if index != self.setup.theme {
                    self.input(
                        "creature",
                        Input {
                            key: ControlKey::new("theme"),
                            value: Value::Pick(index),
                        },
                    );
                    self.creature.react(Reaction::Delighted);
                }
            }
            Act::Chip(index) => {
                let Some(chip) = Chip::ALL.get(index).copied() else {
                    return;
                };
                let pick = Pick::chip(chip, welcome.plan.battery());
                if welcome.plan.pick != pick {
                    welcome.plan.choose(pick);
                    self.creature.react(Reaction::Curious);
                }
                self.save_welcome();
            }
            // A card in or out, the row as listed on this Mac (the pocket
            // full: nothing more comes in).
            Act::Card(index) => {
                let mut pick = welcome.plan.pick.clone();
                let listed = plan::listed(welcome.plan.battery());
                let changed = match listed.get(index) {
                    Some(offered) => pick.toggle(offered.card),
                    None if index == listed.len() => pick.toggle_urgent(),
                    None => false,
                };
                if changed {
                    welcome.plan.choose(pick);
                }
                self.save_welcome();
            }
            // Chosen only: macOS hears of it when the step is left.
            Act::Login(index) => {
                welcome.login_chosen = index == 0;
            }
            // Chosen only: the brain hears of it when the step is left.
            Act::Brain(index) => {
                if index <= Answers::ALL.len() {
                    welcome.brain_chosen = index;
                }
            }
            Act::Allow => {
                let Step::Allow(need) = step else {
                    return;
                };
                if need.asks_first() {
                    if let Some(welcome) = self.welcome.as_mut() {
                        welcome.gate.ask(need.permission());
                        if !welcome.asked.contains(&need) {
                            welcome.asked.push(need);
                        }
                    }
                } else {
                    // The helper reads at once: macOS asks then.
                    self.set_module(need.module(), true);
                    self.creature.react(Reaction::Delighted);
                }
                self.look_at_permissions(true);
            }
            Act::Open => {
                if let Step::Allow(need) = step
                    && let Some(welcome) = self.welcome.as_ref()
                {
                    welcome.gate.open(need.permission());
                }
            }
        }
    }

    /// The main button: what the step decided is done, then the next
    /// step (or the end).
    fn welcome_next(&mut self, step: Step) {
        match step {
            Step::Name => self.creature.react(Reaction::Delighted),
            // The pocket chosen: its helpers on, the others off (one whose
            // permission is asked turns on at its step), and the pocket
            // holding its cards. Run again and untouched: nothing changes.
            Step::Pocket => {
                let chosen = self
                    .welcome
                    .as_ref()
                    .map(|w| w.plan.pick.clone())
                    .filter(|pick| pick.touched);
                if let Some(pick) = chosen {
                    for (module, on) in pick.switches() {
                        if self.module_on(module) != on {
                            self.set_module(module, on);
                        }
                    }
                    let edit = chosen_pocket(&pick, &self.setup.pocket);
                    self.input("creature", edit.input());
                    self.creature.react(Reaction::Delighted);
                }
            }
            // Who answers chosen: the brain on, that one answering, as
            // the user would set it in Settings › AI (where what is left
            // to do is shown). None: the brain as it is.
            Step::Brain => {
                let chosen = self.welcome.as_ref().map_or(0, |w| w.brain_chosen);
                if let Some(answers) = Answers::at(chosen) {
                    if !self.module_on(BRAIN) {
                        self.set_module(BRAIN, true);
                    }
                    self.input(
                        BRAIN,
                        Input {
                            key: ENGINE,
                            value: Value::Pick(answers.engine()),
                        },
                    );
                    self.creature.react(Reaction::Delighted);
                }
            }
            // The user's yes (or no): macOS's login item follows now.
            Step::Login => {
                let change = self.welcome.as_ref().and_then(|w| {
                    let on = w.login?;
                    plan::login_change(on, w.login_chosen)
                });
                if let Some(on) = change {
                    self.input(
                        LOGIN,
                        Input {
                            key: login::OPEN,
                            value: Value::Set(on),
                        },
                    );
                    let now = self.login_switch();
                    if let Some(welcome) = self.welcome.as_mut() {
                        welcome.login = now;
                    }
                    if on {
                        self.creature.react(Reaction::Delighted);
                    }
                }
            }
            _ => {}
        }
        self.advance();
    }

    /// On to the next step, or the end after the last.
    fn advance(&mut self) {
        let moved = self.welcome.as_mut().is_some_and(|w| w.plan.next());
        if moved {
            self.save_welcome();
            self.look_at_permissions(true);
        } else {
            self.finish_welcome();
        }
    }

    /// Done: never again unless asked; the window goes back toward the
    /// wibble's spot and it comes in, then says hello.
    pub(crate) fn finish_welcome(&mut self) {
        let Some(welcome) = self.welcome.take() else {
            return;
        };
        if let Err(why) = self.prefs.write(KEY, &Saved::finished()) {
            crate::log::warning!("the welcome's end was not saved: {why}");
        }
        self.detail.set_lowered(false);
        // Its places come back as the window next opens, not while it
        // goes back.
        self.arrive(true, welcome.stage);
        self.detail.hide();
    }

    /// Closed half-way (its close pebble, Esc, Settings opened over it):
    /// it is kept as it is for the next launch or for Settings, and the
    /// wibble comes in all the same (never left off the desktop).
    pub(crate) fn pause_welcome(&mut self) {
        let Some(welcome) = self.welcome.take() else {
            return;
        };
        self.detail.set_lowered(false);
        self.arrive(false, welcome.stage);
    }

    /// The window lost the keyboard: while the welcome shows it stays,
    /// stepping back under the app the user went to. True when it did.
    pub(crate) fn welcome_keeps_window(&mut self) -> bool {
        if self.welcome.is_none() || self.detail.place() != Place::Welcome {
            return false;
        }
        // The wibble's own pocket or menu took the keyboard (the last
        // step, tried on the real wibble): the window stays over all.
        let its_own = self.pocket.is_visible() || self.menu.is_open();
        if !its_own && !self.detail.is_key() && self.detail.is_visible() {
            self.detail.set_lowered(true);
        }
        true
    }

    /// The pocket's shortcut (or a click that reaches the wibble) while
    /// the welcome runs: the window back over everything (the wibble is
    /// out of sight: there is no pocket yet). True when it was the
    /// welcome's.
    pub(crate) fn welcome_tap(&mut self) -> bool {
        if self.welcome.is_none() {
            return false;
        }
        if !self.detail.is_visible() || self.detail.is_lowered() || !self.detail.is_key() {
            self.open_welcome();
        }
        true
    }

    fn save_welcome(&mut self) {
        let Some(saved) = self.welcome.as_ref().map(|w| w.plan.saved()) else {
            return;
        };
        if let Err(why) = self.prefs.write(KEY, &saved) {
            crate::log::warning!("the welcome's step was not saved: {why}");
        }
    }

    /// Whether the module `id` is on, by its main switch (one without
    /// any counts as on).
    fn module_on(&self, id: &str) -> bool {
        self.slots
            .iter()
            .find(|slot| slot.module.id() == id)
            .map(|slot| slot.module.settings(&self.tr))
            .and_then(|sections| main_switch(&sections))
            .is_none_or(|(_, on)| on)
    }

    /// Turns the module `id` on or off by its main switch, as the user
    /// would in Settings.
    fn set_module(&mut self, id: &'static str, on: bool) {
        let key = self
            .slots
            .iter()
            .find(|slot| slot.module.id() == id)
            .map(|slot| slot.module.settings(&self.tr))
            .and_then(|sections| main_switch(&sections))
            .map(|(key, _)| key);
        if let Some(key) = key {
            self.input(
                id,
                Input {
                    key,
                    value: Value::Set(on),
                },
            );
        }
    }

    /// For a welcome that keeps the helpers: those on that need a
    /// permission macOS does not give yet.
    fn keep_needs(&self) -> Vec<Need> {
        let gate = access::System::default();
        Need::ALL
            .into_iter()
            .filter(|need| self.module_on(need.module()))
            .filter(|need| gate.access(need.permission()) != Access::Granted)
            .collect()
    }

    /// The page drawn again from the plan, the creature and what macOS says.
    fn render_welcome(&mut self) {
        let Some(welcome) = self.welcome.as_mut() else {
            return;
        };
        welcome.dirty = false;
        let shortcut = self.setup.pocket.shortcut;
        let module_on = |id: &str| {
            self.slots
                .iter()
                .find(|slot| slot.module.id() == id)
                .map(|slot| slot.module.settings(&self.tr))
                .and_then(|sections| main_switch(&sections))
                .is_none_or(|(_, on)| on)
        };
        let names: Vec<(&'static str, String)> = self
            .slots
            .iter()
            .map(|slot| (slot.module.id(), slot.module.name(&self.tr)))
            .collect();
        let kinds = self.kinds_offered().unwrap_or_default();
        let welcome = self.welcome.as_ref().expect("checked above");
        let screen = screen(
            welcome,
            &self.tr,
            &Live {
                theme: self.setup.theme,
                names: &names,
                module_on: &module_on,
                shortcut: shortcut
                    .on
                    .then(|| shortcut.keys.label(self.tr.get("core.pocket.space"))),
                kinds: &kinds.0,
                kind: kinds.1,
                on_screen: self.kind.id,
            },
        );
        self.detail.welcome().render(&screen);
    }
}

/// What the page shows of the app as it is now.
struct Live<'a> {
    /// The creature's theme.
    theme: usize,
    /// Each module's name.
    names: &'a [(&'static str, String)],
    module_on: &'a dyn Fn(&str) -> bool,
    /// The pocket's shortcut, as drawn, when it is on.
    shortcut: Option<String>,
    /// The kinds offered, and the place of the one chosen among them.
    kinds: &'a [KindOption],
    kind: usize,
    /// The kind on stage (the one chosen, once it is in).
    on_screen: &'static str,
}

/// The page for where `welcome` is, in `tr`'s language.
fn screen(welcome: &Welcome, tr: &Tr, live: &Live<'_>) -> Screen {
    let Live {
        theme,
        names,
        module_on,
        ..
    } = *live;
    let shortcut = live.shortcut.clone();
    let plan = &welcome.plan;
    let (at, of) = plan.progress();
    let step = plan.step();
    let last = plan.is_last();
    let next = match step {
        Step::Hello => tr.get("welcome.begin"),
        _ if last => tr.get("welcome.finish"),
        _ => tr.get("welcome.next"),
    };
    let key =
        |cap: &'static str, does: &'static str| (tr.get(cap).to_string(), tr.get(does).to_string());
    let words = Words {
        back: tr.get("welcome.back").to_string(),
        skip: tr.get("welcome.skip").to_string(),
        next: next.to_string(),
        progress: tr.with(
            "welcome.progress",
            &[("at", &(at + 1).to_string()), ("of", &of.to_string())],
        ),
        keys_title: tr.get("welcome.keys").to_string(),
        keys: vec![
            key("welcome.key.return", "welcome.keys.return"),
            key("welcome.key.tab", "welcome.keys.tab"),
            key("welcome.key.escape", "welcome.keys.escape"),
            key("welcome.key.help", "welcome.keys.help"),
        ],
        keys_hint: tr.get("welcome.keys_hint").to_string(),
        more: tr.get("welcome.more").to_string(),
    };
    let name_of = |id: &str| {
        // "Your Mac" speaks to the user: said "tu", the welcome says it so.
        if id == "system" {
            return tr.get("welcome.pocket.system").to_string();
        }
        names
            .iter()
            .find(|(each, _)| *each == id)
            .map_or_else(|| id.to_string(), |(_, name)| name.clone())
    };
    // The wibble on screen: its colours (its words come from `tr`).
    let wibble = crate::creature::kind::of(crate::ui::design::habitat::current().creature)
        .unwrap_or(&crate::creature::kind::JELLY);
    let page = match step {
        Step::Hello => {
            // The body speaks of the kind speaking (`Tr` has its words).
            let (title, body) = if plan.again {
                ("welcome.again.title", "welcome.again.body")
            } else {
                ("welcome.hello.title", "welcome.hello.body")
            };
            Page::Hello {
                title: tr.with(title, &[]),
                body: tr.with(body, &[]),
                skip_all: tr.get("welcome.skip_all").to_string(),
            }
        }
        Step::Kind => Page::Kind {
            title: tr.with("welcome.kind.title", &[]),
            body: String::new(),
            options: live
                .kinds
                .iter()
                .map(|kind| Choice {
                    title: kind.name.clone(),
                    note: Some(kind.character.clone()),
                    state: None,
                })
                .collect(),
            chosen: live.kind,
        },
        Step::Name => {
            let name = tr.name();
            Page::Name {
                title: tr.with("welcome.name.title", &[]),
                body: String::new(),
                value: if name == crate::i18n::DEFAULT_NAME {
                    String::new()
                } else {
                    name.to_string()
                },
                hint: crate::i18n::DEFAULT_NAME.to_string(),
                ideas: tr
                    .get("welcome.name.ideas")
                    .split('|')
                    .map(str::to_string)
                    .collect(),
                label: tr.get("welcome.name.label").to_string(),
            }
        }
        Step::Address => Page::Address {
            title: tr.with("welcome.address.title", &[]),
            body: String::new(),
            options: ADDRESSES
                .iter()
                .map(|address| {
                    let title = match address {
                        Address::Tu => "creature.address_tu",
                        Address::Vous => "creature.address_vous",
                    };
                    Choice {
                        title: tr.with(title, &[]),
                        // A line of the wibble's, in that register (short:
                        // a note keeps to one line).
                        note: Some(tr.with_as(*address, "welcome.address.line", &[])),
                        state: None,
                    }
                })
                .collect(),
            chosen: ADDRESSES
                .iter()
                .position(|a| *a == tr.address())
                .unwrap_or(0),
        },
        Step::Colour => Page::Colour {
            title: tr.with("welcome.colour.title", &[]),
            body: String::new(),
            themes: wibble
                .variants
                .iter()
                .map(|variant| tr.get(variant.name).to_string())
                .collect(),
            chosen: theme,
        },
        Step::Pocket => pocket_page(plan, tr, &name_of),
        Step::Brain => brain_page(welcome, tr, module_on(BRAIN)),
        Step::Allow(need) => allow_page(welcome, tr, need, module_on(need.module())),
        Step::Login => {
            let on = welcome.login.unwrap_or(false);
            let chosen = welcome.login_chosen;
            let option = |title: &'static str, note: Option<&'static str>| Choice {
                title: tr.get(title).to_string(),
                note: note.map(|note| tr.with(note, &[])),
                state: None,
            };
            // A line only for what the options do not say: that it is on
            // already, or about to be taken off.
            let detail = match (on, chosen) {
                (false, _) => None,
                (true, true) => Some("welcome.login.detail_already"),
                (true, false) => Some("welcome.login.detail_remove"),
            };
            Page::Login {
                title: tr.with("welcome.login.title", &[]),
                body: String::new(),
                options: vec![
                    option("welcome.login.yes", Some("welcome.login.yes_note")),
                    option("welcome.login.no", None),
                ],
                chosen: usize::from(!chosen),
                detail: detail.map(|key| tr.with(key, &[])).unwrap_or_default(),
            }
        }
        Step::Tips => {
            let mut rows = vec![
                Tip {
                    icon: Icon::Day,
                    gesture: tr.with("welcome.tips.click", &[]),
                    does: tr.with("welcome.tips.click_does", &[]),
                },
                Tip {
                    icon: Icon::Settings,
                    gesture: tr.get("welcome.tips.right").to_string(),
                    does: tr.with("welcome.tips.right_does", &[]),
                },
                Tip {
                    icon: Icon::Chevron,
                    gesture: tr.get("welcome.tips.drag").to_string(),
                    // How this kind lands, in its own words.
                    does: tr.with("welcome.tips.drag_does", &[]),
                },
            ];
            rows.push(match shortcut {
                Some(keys) => Tip {
                    icon: Icon::Bolt,
                    gesture: keys,
                    does: tr.with("welcome.tips.shortcut_does", &[]),
                },
                None => Tip {
                    icon: Icon::Bolt,
                    gesture: tr.get("welcome.tips.no_shortcut").to_string(),
                    does: tr.with("welcome.tips.no_shortcut_does", &[]),
                },
            });
            rows.push(Tip {
                icon: Icon::Pocket,
                gesture: tr.with("welcome.tips.edit", &[]),
                does: tr.with("welcome.tips.edit_does", &[]),
            });
            // With a brain: where to ask it (and to finish setting it
            // up); without: where to give it one.
            let talk = if module_on(BRAIN) {
                "welcome.tips.talk_on_does"
            } else {
                "welcome.tips.talk_does"
            };
            rows.push(Tip {
                icon: Icon::Chat,
                gesture: tr.with("welcome.tips.talk", &[]),
                does: tr.with(talk, &[]),
            });
            Page::Tips {
                title: tr.with("welcome.tips.title", &[]),
                body: tr.with("welcome.tips.body", &[]),
                rows,
            }
        }
    };
    Screen {
        id: step.id(),
        page,
        at,
        of,
        theme,
        name: tr.name().to_string(),
        kind: live.on_screen,
        words,
    }
}

/// The brain's step: no brain now (or as it is), or who answers, each
/// with what this Mac has of it, and what the one chosen gives.
fn brain_page(welcome: &Welcome, tr: &Tr, on: bool) -> Page {
    let found = welcome.found;
    let option = |title: &'static str, note: &'static str, state: Option<&'static str>| Choice {
        title: tr.with(title, &[]),
        note: Some(tr.with(note, &[])),
        state: state.map(|key| tr.get(key).to_string()),
    };
    // "As it is now" says it all; "Not now" says where to find it later.
    let first = if on {
        Choice {
            title: tr.with("welcome.brain.keep", &[]),
            note: None,
            state: None,
        }
    } else {
        option("welcome.brain.none", "welcome.brain.none_note", None)
    };
    let mut options = vec![first];
    for answers in Answers::ALL {
        options.push(match answers {
            Answers::Local => option(
                "welcome.brain.local",
                "welcome.brain.local_note",
                Some(if found.ollama {
                    "welcome.brain.ollama_here"
                } else {
                    "welcome.brain.ollama_absent"
                }),
            ),
            Answers::Key => option("welcome.brain.key", "welcome.brain.key_note", None),
            Answers::Claude => option(
                "welcome.brain.claude",
                "welcome.brain.claude_note",
                Some(if found.claude {
                    "welcome.brain.claude_here"
                } else {
                    "welcome.brain.claude_absent"
                }),
            ),
        });
    }
    let chosen = welcome.brain_chosen.min(Answers::ALL.len());
    // A line only when something is left to do (or to know, for Claude
    // Code): nothing under "Not now" or "As it is now", their notes say it.
    let detail = match Answers::at(chosen) {
        None => None,
        Some(Answers::Local) if found.ollama => Some("welcome.brain.local_detail"),
        Some(Answers::Local) => Some("welcome.brain.local_absent_detail"),
        Some(Answers::Key) => Some("welcome.brain.key_detail"),
        Some(Answers::Claude) if found.claude => Some("welcome.brain.claude_detail"),
        Some(Answers::Claude) => Some("welcome.brain.claude_absent_detail"),
    };
    Page::Brain {
        title: tr.with("welcome.brain.title", &[]),
        body: tr.with("welcome.brain.body", &[]),
        options,
        chosen,
        detail: detail.map(|key| tr.with(key, &[])).unwrap_or_default(),
    }
}

/// What macOS asks for `need`, as the welcome says it ("your calendar"):
/// its own words, said "tu" or "vous" as the wibble says it, where
/// Settings keep "vous".
/// The made-up reading of `module`'s card in the pocket's drawing.
fn sample_of(module: &str) -> &'static str {
    match module {
        "agenda" => "welcome.pocket.sample.agenda",
        "agents" => "welcome.pocket.sample.agents",
        "battery" => "welcome.pocket.sample.battery",
        "clipboard" => "welcome.pocket.sample.clipboard",
        "disk" => "welcome.pocket.sample.disk",
        "keep_awake" => "welcome.pocket.sample.keep_awake",
        "network" => "welcome.pocket.sample.network",
        "note" => "welcome.pocket.sample.note",
        "reminders" => "welcome.pocket.sample.reminders",
        "system" => "welcome.pocket.sample.system",
        "timer" => "welcome.pocket.sample.timer",
        _ => "welcome.pocket.sample.urgent",
    }
}

/// The pocket's step: the chips, each card with its switch and what it
/// will ask, the tile for what matters now last; the pocket as it will
/// show, with made-up readings.
fn pocket_page(plan: &Plan, tr: &Tr, name_of: &dyn Fn(&str) -> String) -> Page {
    let pick = &plan.pick;
    let chip_key = |chip: Chip| match chip {
        Chip::Creature => "welcome.pocket.chip.creature",
        Chip::Essentials => "welcome.pocket.chip.essentials",
        Chip::Everything => "welcome.pocket.chip.everything",
    };
    let need_key = |need: Need| match need {
        Need::Calendars => "welcome.pocket.needs.calendars",
        Need::Reminders => "welcome.pocket.needs.reminders",
        Need::Clipboard => "welcome.pocket.needs.clipboard",
    };
    let module_of = |card: &str| card.split('/').next().unwrap_or_default().to_string();
    // A Mac without a battery lists no battery (Keep awake stands in).
    let mut rows: Vec<CardRow> = plan::listed(plan.battery())
        .iter()
        .map(|offered| {
            let on = pick.cards.contains(&offered.card);
            CardRow {
                icon: super::pocket::icon_of(offered.module),
                title: name_of(offered.module),
                note: offered.need.map(|need| tr.with(need_key(need), &[])),
                on,
                enabled: on || pick.room(),
            }
        })
        .collect();
    rows.push(CardRow {
        icon: Icon::Day,
        title: tr.get("welcome.pocket.urgent").to_string(),
        note: Some(tr.get("welcome.pocket.urgent_note").to_string()),
        on: pick.urgent,
        enabled: pick.urgent || pick.room(),
    });
    let detail = if pick.tiles() == 0 {
        tr.with("welcome.pocket.empty", &[])
    } else if !pick.room() {
        tr.with("welcome.pocket.full", &[("most", &MOST.to_string())])
    } else {
        String::new()
    };
    let preview = pick
        .tiles_held()
        .iter()
        .map(|tile| {
            if *tile == URGENT {
                Sample {
                    icon: Icon::Day,
                    title: tr.get("welcome.pocket.urgent").to_string(),
                    reading: tr.get("welcome.pocket.sample.urgent").to_string(),
                    urgent: true,
                }
            } else {
                let module = module_of(tile);
                Sample {
                    icon: super::pocket::icon_of(&module),
                    title: name_of(&module),
                    reading: tr.get(sample_of(&module)).to_string(),
                    urgent: false,
                }
            }
        })
        .collect();
    Page::Pocket {
        title: tr.with("welcome.pocket.title", &[]),
        body: String::new(),
        chips_label: tr.get("welcome.pocket.chips").to_string(),
        chips: Chip::ALL
            .iter()
            .map(|chip| tr.with(chip_key(*chip), &[]))
            .collect(),
        chip: pick
            .chip_of(plan.battery())
            .and_then(|chip| Chip::ALL.iter().position(|c| *c == chip)),
        rows_label: tr.get("welcome.pocket.cards").to_string(),
        rows,
        detail,
        preview,
        columns: pick.columns(),
    }
}

/// A permission's step: why, where it stands, its button and its link.
fn allow_page(welcome: &Welcome, tr: &Tr, need: Need, on: bool) -> Page {
    let permission = need.permission();
    let access = welcome.access(permission);
    let asked = welcome.asked.contains(&need);
    let (title, why, icon) = match need {
        Need::Calendars => (
            "welcome.calendars.title",
            "welcome.calendars.why",
            Icon::Calendar,
        ),
        Need::Reminders => (
            "welcome.reminders.title",
            "welcome.reminders.why",
            Icon::Todo,
        ),
        Need::Clipboard => (
            "welcome.clipboard.title",
            "welcome.clipboard.why",
            Icon::Attach,
        ),
    };
    let place = permission.place(tr);
    let refused = || tr.with("welcome.state.denied", &[("place", &place)]);
    let asking = need.asks_first() && asked && matches!(access, Access::NotYet);
    let (state, line, allow) = if need.asks_first() {
        match access {
            Access::Granted => (
                Standing::Granted,
                // What Wibble may do now, in plain words.
                tr.get(match need {
                    Need::Reminders => "welcome.state.granted.reminders",
                    _ => "welcome.state.granted.calendars",
                })
                .to_string(),
                None,
            ),
            Access::Denied => (Standing::Refused, refused(), None),
            Access::Unavailable => (
                Standing::Refused,
                tr.get("welcome.state.unavailable").to_string(),
                None,
            ),
            Access::NotYet if asked => (
                Standing::Waiting,
                tr.get("welcome.state.asking").to_string(),
                Some(tr.get("welcome.allow").to_string()),
            ),
            Access::NotYet => (
                Standing::Waiting,
                tr.get("welcome.state.not_yet").to_string(),
                Some(tr.get("welcome.allow").to_string()),
            ),
        }
    } else {
        match (access, on) {
            (Access::Denied, _) => (Standing::Refused, refused(), None),
            (Access::Granted, true) => (
                Standing::Granted,
                tr.get("welcome.state.clipboard_allowed").to_string(),
                None,
            ),
            (_, true) => (
                Standing::Granted,
                tr.get("welcome.state.clipboard_on").to_string(),
                None,
            ),
            (_, false) => (
                Standing::Waiting,
                tr.get("welcome.state.clipboard_off").to_string(),
                Some(tr.get("welcome.turn_on").to_string()),
            ),
        }
    };
    // System Settings only where it helps: to change a refusal, or for
    // the clipboard to stop macOS asking each time.
    let useful = matches!(access, Access::Denied)
        || (!need.asks_first() && on && !matches!(access, Access::Granted));
    Page::Allow {
        icon,
        title: tr.get(title).to_string(),
        why: tr.with(why, &[]),
        state,
        state_line: line,
        allow,
        asking,
        open: useful.then(|| tr.get("core.access.open").to_string()),
    }
}

/// A page of the welcome as it would show, from made-up answers: for
/// the snapshots (nothing of this Mac is read).
pub struct Preview<'a> {
    /// Run again from Settings.
    pub again: bool,
    /// The chip the pocket is ("creature", "sidekick", "everything"; any
    /// other: the pocket as `on` makes it, the welcome run again) and the
    /// step shown, by id ("pocket", "calendars").
    pub mode: &'a str,
    pub step: &'a str,
    /// What macOS says of each permission.
    pub access: &'a [(Permission, Access)],
    /// The permission's button was pressed.
    pub asked: bool,
    /// The modules on.
    pub on: &'a [&'a str],
    /// The pocket's shortcut, as drawn, when it is on.
    pub shortcut: Option<String>,
    pub theme: usize,
    /// Opening at login, where macOS can: whether it is on now, and
    /// whether it is chosen on its step. `None`: not offered.
    pub login: Option<(bool, bool)>,
    /// The kinds offered (their step is there with two or more) and the
    /// place of the one chosen.
    pub kinds: &'a [KindOption],
    pub kind: usize,
    /// Who answers chosen on the brain's step (0: none, or as it is),
    /// and what this Mac has for the brain.
    pub brain: usize,
    pub found: Found,
}

/// The page `preview` describes, in `tr`'s language; `names` each
/// module's name.
pub fn preview(preview: &Preview<'_>, tr: &Tr, names: &[(&'static str, String)]) -> Screen {
    let saved = Saved {
        running: true,
        done: false,
        step: preview.step.to_string(),
        mode: preview.mode.to_string(),
        again: preview.again,
        pick: None,
    };
    let gate = access::Fake::default();
    for (permission, access) in preview.access {
        gate.set(*permission, *access);
    }
    let offer = Offer {
        french: tr.lang() == Lang::Fr,
        login: preview.login.is_some(),
        kinds: preview.kinds.len() >= 2,
        brain: true,
        no_battery: false,
    };
    // Run again: the pocket of the helpers on, kept.
    let held: Vec<String> = CARDS
        .iter()
        .filter(|offered| preview.on.contains(&offered.module))
        .map(|offered| offered.card.to_string())
        .collect();
    let plan = Plan::resumed(&saved, Pick::kept(&held, true), &[], offer);
    let mut welcome = Welcome::new(
        plan,
        Box::new(gate.clone()),
        preview.login.map(|(on, _)| on),
    );
    if let Some((_, chosen)) = preview.login {
        welcome.login_chosen = chosen;
    }
    welcome.brain_chosen = preview.brain;
    welcome.found = preview.found;
    welcome.seen = preview.access.to_vec();
    if preview.asked
        && let Step::Allow(need) = welcome.plan.step()
    {
        welcome.asked.push(need);
    }
    let on = |id: &str| preview.on.contains(&id);
    let on_screen = crate::creature::kind::of(crate::ui::design::habitat::current().creature)
        .unwrap_or(&crate::creature::kind::JELLY)
        .id;
    screen(
        &welcome,
        tr,
        &Live {
            theme: preview.theme,
            names,
            module_on: &on,
            shortcut: preview.shortcut.clone(),
            kinds: preview.kinds,
            kind: preview.kind,
            on_screen,
        },
    )
}

/// Every kind there, as the `creature` module offers them, in `tr`'s
/// language: for previews.
pub fn every_kind(tr: &Tr) -> Vec<KindOption> {
    crate::creature::kind::KINDS
        .iter()
        .map(|kind| KindOption {
            kind: kind.id,
            name: tr.get(kind.name).to_string(),
            character: tr.with(kind.character, &[]),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(lang: crate::i18n::Lang) -> Tr {
        let mut tables = vec![&crate::i18n::core::STRINGS, &crate::i18n::welcome::STRINGS];
        tables.extend(crate::modules::all().iter().map(|m| m.strings()));
        Tr::new(lang, &tables)
    }

    fn page(
        tr: &Tr,
        mode: &str,
        step: &str,
        access: &[(Permission, Access)],
        on: &[&str],
    ) -> Screen {
        brain_page_with(tr, mode, step, access, on, 0, Found::default())
    }

    /// [`page`] with who answers chosen on the brain's step, and what
    /// this Mac has for it.
    fn brain_page_with(
        tr: &Tr,
        mode: &str,
        step: &str,
        access: &[(Permission, Access)],
        on: &[&str],
        brain: usize,
        found: Found,
    ) -> Screen {
        let names: Vec<_> = crate::modules::all()
            .iter()
            .map(|m| (m.id(), m.name(tr)))
            .collect();
        let kinds = every_kind(tr);
        preview(
            &Preview {
                again: false,
                mode,
                step,
                access,
                asked: false,
                on,
                shortcut: None,
                theme: 0,
                login: Some((false, true)),
                kinds: &kinds,
                kind: 0,
                brain,
                found,
            },
            tr,
            &names,
        )
    }

    #[test]
    fn every_step_reads_whole_in_both_languages() {
        let steps = [
            "hello",
            "kind",
            "name",
            "address",
            "colour",
            "pocket",
            "brain",
            "calendars",
            "reminders",
            "clipboard",
            "login",
            "tips",
        ];
        for lang in [crate::i18n::Lang::En, crate::i18n::Lang::Fr] {
            let tr = tr(lang);
            for mode in ["creature", "sidekick", "everything"] {
                for step in steps {
                    let screen = page(&tr, mode, step, &[], &[]);
                    let text = format!("{screen:?}");
                    assert!(
                        !text.contains("welcome.") && !text.contains("core."),
                        "{text}"
                    );
                    // No placeholder left unfilled: "{name}", "{list}".
                    let open = text.match_indices('{').any(|(at, _)| {
                        let rest = &text[at + 1..];
                        let word: String = rest
                            .chars()
                            .take_while(|c| c.is_ascii_lowercase() || *c == '_')
                            .collect();
                        !word.is_empty() && rest[word.len()..].starts_with('}')
                    });
                    assert!(!open, "{text}");
                    assert!(!text.contains('\u{2014}'), "{text}");
                }
            }
        }
    }

    #[test]
    fn the_welcome_speaks_of_the_wibble_on_screen() {
        for (kind, colours) in [
            ("jelly", ["Pervenche", "Matcha", "Abricot", "Minuit"]),
            (
                "caillou",
                ["Améthyste", "Citrine", "Aigue-marine", "Quartz rose"],
            ),
            ("tiggy", ["Ambre", "Neige", "Doré", "Minuit"]),
            (
                "melow",
                ["Melon miel", "Pastèque", "Cantaloup", "Melon jaune"],
            ),
            (
                "sprig",
                ["Terre cuite", "Céramique", "Mousse", "Crépuscule"],
            ),
        ] {
            crate::ui::design::habitat::set_current(kind);
            let mut tr = tr(crate::i18n::Lang::Fr);
            tr.set_kind(kind);
            let Page::Colour { themes, .. } = page(&tr, "sidekick", "colour", &[], &[]).page else {
                panic!("the colour step");
            };
            assert_eq!(themes, colours, "{kind}");
            let Page::Hello { body, .. } = page(&tr, "sidekick", "hello", &[], &[]).page else {
                panic!("the hello step");
            };
            assert_eq!(body.contains("caillou"), kind == "caillou", "{body}");
            assert_eq!(body.contains("tigre"), kind == "tiggy", "{body}");
            assert_eq!(body.contains("lunettes"), kind == "melow", "{body}");
            assert_eq!(body.contains("plante"), kind == "sprig", "{body}");
            let Page::Tips { rows, .. } = page(&tr, "sidekick", "tips", &[], &[]).page else {
                panic!("the tips step");
            };
            // How it lands when thrown: its own words, no other kind's.
            let landing = |kind: &str| {
                let voice = crate::i18n::voices::ALL.iter().find(|v| v.kind == kind);
                voice
                    .and_then(|v| {
                        v.lines
                            .iter()
                            .find(|(key, _)| *key == "welcome.tips.drag_does")
                    })
                    .map(|(_, said)| said.tu)
                    .expect("every kind says how it lands")
            };
            for other in crate::i18n::voices::KINDS {
                assert_eq!(
                    rows.iter().any(|tip| tip.does == landing(other)),
                    other == kind,
                    "{kind}: {other}'s landing"
                );
            }
        }
        crate::ui::design::habitat::set_current("jelly");
    }

    /// In French, every step but the one that shows both says it the way
    /// chosen, whatever the kind: tu, the whole welcome says tu, down to
    /// what macOS asks for; vous, it says vous.
    #[test]
    fn the_whole_welcome_says_tu_or_vous_as_chosen() {
        use crate::i18n::voices;
        let steps = [
            "hello",
            "kind",
            "name",
            "colour",
            "pocket",
            "brain",
            "calendars",
            "reminders",
            "clipboard",
            "login",
            "tips",
        ];
        for kind in voices::KINDS {
            for address in [Address::Tu, Address::Vous] {
                let mut tr = tr(crate::i18n::Lang::Fr);
                tr.set_kind(kind);
                tr.set_address(address);
                for step in steps {
                    let text = format!("{:?}", page(&tr, "everything", step, &[], &[]).page);
                    let wrong = match address {
                        Address::Tu => voices::says_vous(&text),
                        Address::Vous => voices::says_tu(&text),
                    };
                    assert!(!wrong, "{kind}, {address:?}, {step}: {text}");
                }
                // Every choice of the brain's step, and the tips with a
                // brain on.
                for brain in 0..=Answers::ALL.len() {
                    for found in [
                        Found::default(),
                        Found {
                            ollama: true,
                            claude: true,
                        },
                    ] {
                        let text = format!(
                            "{:?}",
                            brain_page_with(&tr, "everything", "brain", &[], &[], brain, found)
                                .page
                        );
                        let wrong = match address {
                            Address::Tu => voices::says_vous(&text),
                            Address::Vous => voices::says_tu(&text),
                        };
                        assert!(!wrong, "{kind}, {address:?}, brain {brain}: {text}");
                    }
                }
                let text = format!(
                    "{:?}",
                    page(&tr, "everything", "tips", &[], &["brain"]).page
                );
                let wrong = match address {
                    Address::Tu => voices::says_vous(&text),
                    Address::Vous => voices::says_tu(&text),
                };
                assert!(!wrong, "{kind}, {address:?}, tips with a brain: {text}");
            }
        }
    }

    #[test]
    fn tu_or_vous_shows_each_way_in_the_voice_of_the_wibble_after_the_name() {
        use crate::i18n::voices;
        for kind in voices::KINDS {
            let mut tr = tr(crate::i18n::Lang::Fr);
            tr.set_kind(kind);
            tr.set_name("Oscar");
            let screen = page(&tr, "sidekick", "address", &[], &[]);
            assert_eq!(screen.id, "address");
            assert_eq!(screen.at, 3, "right after the name");
            let Page::Address {
                title,
                body,
                options,
                chosen,
            } = screen.page
            else {
                panic!("the tu or vous step");
            };
            assert_eq!(title, "Tu ou vous\u{a0}?");
            assert_eq!(chosen, 0, "tu as it comes");
            assert!(body.is_empty(), "the title says it all: {body}");
            assert_eq!(options[0].title, "Oscar tutoie");
            assert_eq!(options[1].title, "Oscar vouvoie");
            let tu = options[0].note.clone().unwrap_or_default();
            let vous = options[1].note.clone().unwrap_or_default();
            assert!(
                voices::says_tu(&tu) && !voices::says_vous(&tu),
                "{kind}: {tu}"
            );
            assert!(
                voices::says_vous(&vous) && !voices::says_tu(&vous),
                "{kind}: {vous}"
            );
            let said = voices::ALL.iter().find(|v| v.kind == kind).unwrap();
            let line = said
                .lines
                .iter()
                .find(|(key, _)| *key == "welcome.address.line")
                .map(|(_, said)| said)
                .expect("its line for this step");
            assert_eq!((tu.as_str(), vous.as_str()), (line.tu, line.vous));
            assert!(tu.chars().count() <= 52, "one line: {tu}");
            assert!(vous.chars().count() <= 52, "one line: {vous}");
            // Vous chosen: the page says vous.
            tr.set_address(Address::Vous);
            let Page::Address { body, chosen, .. } =
                page(&tr, "sidekick", "address", &[], &[]).page
            else {
                panic!("the tu or vous step");
            };
            assert_eq!(chosen, 1);
            assert!(body.is_empty(), "{body}");
        }
        // Not in English: on to the colour.
        let english = page(&tr(crate::i18n::Lang::En), "sidekick", "address", &[], &[]);
        assert_eq!(english.id, "colour");
    }

    #[test]
    fn a_permission_step_follows_what_macos_says() {
        let tr = tr(crate::i18n::Lang::En);
        let state = |access: &[(Permission, Access)], on: &[&str], step: &str| match page(
            &tr,
            "everything",
            step,
            access,
            on,
        )
        .page
        {
            Page::Allow { state, allow, .. } => (state, allow.is_some()),
            other => panic!("{other:?}"),
        };
        assert_eq!(state(&[], &[], "calendars"), (Standing::Waiting, true));
        let granted = [(Permission::Calendars, Access::Granted)];
        assert_eq!(
            state(&granted, &[], "calendars"),
            (Standing::Granted, false)
        );
        let denied = [(Permission::Calendars, Access::Denied)];
        assert_eq!(state(&denied, &[], "calendars"), (Standing::Refused, false));
        // The clipboard: on is done, whatever macOS asks each time.
        assert_eq!(state(&[], &[], "clipboard"), (Standing::Waiting, true));
        assert_eq!(
            state(&[], &["clipboard"], "clipboard"),
            (Standing::Granted, false)
        );
        let refused = [(Permission::Pasteboard, Access::Denied)];
        assert_eq!(
            state(&refused, &[], "clipboard"),
            (Standing::Refused, false)
        );
    }

    #[test]
    fn the_pocket_chosen_is_the_pocket_in_use_and_nothing_else() {
        let off = crate::modules::OFF_BY_DEFAULT;
        let fresh = Pocket::fresh(true, off);
        let pick = Pick::chip(Chip::Everything, true);
        let mut pocket = fresh.clone();
        assert!(chosen_pocket(&pick, &pocket).apply(&mut pocket));
        let everyday = pocket.profile(None);
        let ids: Vec<&str> = everyday.slots.iter().map(|s| s.card.as_str()).collect();
        // Every card listed, in the step's order, then what matters now.
        let listed: Vec<&str> = crate::app::welcome::plan::listed(true)
            .iter()
            .map(|o| o.card)
            .collect();
        assert_eq!(ids[..listed.len()], listed[..]);
        assert!(
            everyday.slots[listed.len()].urgent,
            "what matters now, last"
        );
        let tiles = listed.len() as u8 + 1;
        let columns = crate::module::pocket::columns_for(tiles as usize);
        assert_eq!(
            everyday.grid,
            crate::module::pocket::Grid::any(columns, tiles.div_ceil(columns))
        );
        // The other pockets as they were.
        assert_eq!(pocket.profiles[1..], fresh.profiles[1..]);
        // Just the creature: an empty pocket, nothing slips into it.
        let mut empty = fresh.clone();
        let creature = Pick::chip(Chip::Creature, true);
        assert!(chosen_pocket(&creature, &empty).apply(&mut empty));
        assert!(empty.profile(None).slots.is_empty());
        // Read back as the step offers it.
        let kept = kept_pick(&pocket);
        assert_eq!(kept.cards, pick.cards);
        assert!(kept.urgent && !kept.touched);
        // The essentials are the pocket a first launch has.
        let essentials = kept_pick(&fresh);
        assert_eq!(essentials.cards, Pick::chip(Chip::Essentials, true).cards);
    }

    #[test]
    fn the_pocket_step_shows_its_cards_their_permissions_and_the_pocket_to_come() {
        let tr = tr(crate::i18n::Lang::En);
        let Page::Pocket {
            chips,
            chip,
            rows,
            preview,
            columns,
            detail,
            ..
        } = page(&tr, "sidekick", "pocket", &[], &[]).page
        else {
            panic!("the pocket's step");
        };
        assert_eq!(chips.len(), 3);
        assert_eq!(chip, Some(1), "the essentials, at first");
        assert_eq!(
            rows.len(),
            CARDS.len() + 1,
            "the cards, then what matters now"
        );
        let on: Vec<&str> = rows
            .iter()
            .filter(|r| r.on)
            .map(|r| r.title.as_str())
            .collect();
        assert_eq!(on.len(), 4, "{on:?}");
        assert!(rows.last().is_some_and(|r| r.on && r.note.is_some()));
        let agenda = CARDS.iter().position(|c| c.module == "agenda").unwrap();
        assert_eq!(
            rows[agenda].note.as_deref(),
            Some("Will ask for your calendar")
        );
        assert!(rows.iter().all(|r| r.enabled), "room for more");
        assert_eq!(columns, 2);
        assert_eq!(preview.len(), 4);
        assert_eq!(preview[0].reading, "82\u{a0}%");
        assert!(preview[3].urgent && !preview[0].urgent);
        assert!(detail.is_empty());
        // Everything: every card in, nothing capped.
        let Page::Pocket {
            rows,
            columns,
            detail,
            chip,
            ..
        } = page(&tr, "everything", "pocket", &[], &[]).page
        else {
            panic!("the pocket's step");
        };
        assert_eq!(chip, Some(2));
        assert!(columns >= 3);
        assert!(rows.iter().all(|r| r.enabled), "nothing capped");
        assert!(detail.is_empty(), "{detail}");
        // Just the creature: an empty pocket, said so.
        let Page::Pocket {
            preview, detail, ..
        } = page(&tr, "creature", "pocket", &[], &[]).page
        else {
            panic!("the pocket's step");
        };
        assert!(preview.is_empty());
        assert!(detail.contains("Edit the pocket"), "{detail}");
    }

    /// The page of the login step with the item `on` now and `chosen`.
    fn login_page(tr: &Tr, again: bool, login: Option<(bool, bool)>) -> Screen {
        let names: Vec<_> = crate::modules::all()
            .iter()
            .map(|m| (m.id(), m.name(tr)))
            .collect();
        let kinds = every_kind(tr);
        preview(
            &Preview {
                again,
                mode: if again { "keep" } else { "creature" },
                step: "login",
                access: &[],
                asked: false,
                on: &[],
                shortcut: None,
                theme: 0,
                login,
                kinds: &kinds,
                kind: 0,
                brain: 0,
                found: Found::default(),
            },
            tr,
            &names,
        )
    }

    #[test]
    fn the_login_step_proposes_it_and_says_what_continuing_does() {
        let tr = tr(crate::i18n::Lang::En);
        let screen = login_page(&tr, false, Some((false, true)));
        assert_eq!(screen.id, "login");
        assert_eq!(screen.at + 2, screen.of, "right before the tips");
        let Page::Login {
            title,
            options,
            chosen,
            detail,
            ..
        } = screen.page
        else {
            panic!("the login step");
        };
        assert_eq!(title, "Open Wibble at login?");
        assert_eq!(
            options.iter().map(|o| o.title.as_str()).collect::<Vec<_>>(),
            ["Open at login", "Not now"]
        );
        assert_eq!(chosen, 0, "proposed: yes");
        assert!(detail.is_empty(), "the options say it: {detail}");
        // "Not now" chosen: nothing to add either.
        let Page::Login { chosen, detail, .. } = login_page(&tr, false, Some((false, false))).page
        else {
            panic!("the login step");
        };
        assert_eq!(chosen, 1);
        assert!(detail.is_empty(), "{detail}");
        // Already on (run again): it says so, or that it will be taken off.
        let Page::Login { detail, .. } = login_page(&tr, true, Some((true, true))).page else {
            panic!("the login step");
        };
        assert_eq!(detail, "Wibble already opens at login.");
        let Page::Login { detail, .. } = login_page(&tr, true, Some((true, false))).page else {
            panic!("the login step");
        };
        assert!(detail.contains("no longer open"), "{detail}");
    }

    #[test]
    fn where_macos_cannot_open_it_at_login_the_step_is_not_there() {
        let tr = tr(crate::i18n::Lang::En);
        let screen = login_page(&tr, false, None);
        assert_eq!(screen.id, "tips", "left out: on to the tips");
    }

    #[test]
    fn a_welcome_starts_with_the_login_item_as_it_proposes_it() {
        let gate = || Box::new(access::Fake::default());
        // A first welcome proposes it; nothing is on yet.
        let first = Welcome::new(
            Plan::new(
                false,
                Pick::default(),
                &[],
                Offer {
                    login: true,
                    ..Offer::default()
                },
            ),
            gate(),
            Some(false),
        );
        assert!(first.login_chosen);
        // Run again: as it is now.
        let again = Welcome::new(
            Plan::new(
                true,
                Pick::default(),
                &[],
                Offer {
                    login: true,
                    ..Offer::default()
                },
            ),
            gate(),
            Some(false),
        );
        assert!(!again.login_chosen);
        let kept = Welcome::new(
            Plan::new(
                true,
                Pick::default(),
                &[],
                Offer {
                    login: true,
                    ..Offer::default()
                },
            ),
            gate(),
            Some(true),
        );
        assert!(kept.login_chosen);
        // Not offered: never chosen.
        let none = Welcome::new(
            Plan::new(
                false,
                Pick::default(),
                &[],
                Offer {
                    login: false,
                    ..Offer::default()
                },
            ),
            gate(),
            None,
        );
        assert!(!none.login_chosen);
    }

    #[test]
    fn the_kind_comes_right_after_the_egg_each_with_its_character() {
        let tr = tr(crate::i18n::Lang::En);
        let screen = page(&tr, "sidekick", "kind", &[], &[]);
        assert_eq!((screen.id, screen.at), ("kind", 1));
        let Page::Kind {
            options, chosen, ..
        } = screen.page
        else {
            panic!("the kind's step");
        };
        assert_eq!(chosen, 0);
        let names: Vec<_> = options.iter().map(|o| o.title.as_str()).collect();
        assert_eq!(names, ["Jelly", "Caillou", "Melow", "Sprig", "Tiggy"]);
        assert_eq!(options[0].note.as_deref(), Some("Curious and playful"));
        // A single kind there: no such step.
        let names: Vec<_> = crate::modules::all()
            .iter()
            .map(|m| (m.id(), m.name(&tr)))
            .collect();
        let one = every_kind(&tr)[..1].to_vec();
        let screen = preview(
            &Preview {
                again: false,
                mode: "sidekick",
                step: "kind",
                access: &[],
                asked: false,
                on: &[],
                shortcut: None,
                theme: 0,
                login: None,
                kinds: &one,
                kind: 0,
                brain: 0,
                found: Found::default(),
            },
            &tr,
            &names,
        );
        assert_eq!(screen.id, "name");
    }

    #[test]
    fn the_brain_is_offered_after_the_mode_with_what_this_mac_has() {
        let tr = tr(crate::i18n::Lang::En);
        let screen = page(&tr, "sidekick", "brain", &[], &[]);
        assert_eq!(screen.id, "brain");
        let Page::Brain {
            options,
            chosen,
            detail,
            ..
        } = screen.page
        else {
            panic!("the brain's step");
        };
        let titles: Vec<_> = options.iter().map(|o| o.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Not now", "A local model", "An API key", "Claude Code"]
        );
        assert_eq!(chosen, 0, "no brain unless chosen");
        assert!(detail.is_empty(), "nothing to do: {detail}");
        assert_eq!(options[1].state.as_deref(), Some("Ollama to install"));
        assert_eq!(options[3].state.as_deref(), Some("Not found on this Mac"));
        let found = Found {
            ollama: true,
            claude: true,
        };
        let state = |brain: usize, found: Found| match brain_page_with(
            &tr,
            "sidekick",
            "brain",
            &[],
            &[],
            brain,
            found,
        )
        .page
        {
            Page::Brain {
                options, detail, ..
            } => (options, detail),
            other => panic!("{other:?}"),
        };
        let (options, detail) = state(1, found);
        assert_eq!(options[1].state.as_deref(), Some("Ollama found"));
        assert_eq!(options[3].state.as_deref(), Some("Found on this Mac"));
        assert!(detail.contains("downloads it"), "{detail}");
        assert!(state(1, Found::default()).1.contains("Install Ollama"));
        assert!(state(2, found).1.contains("Paste your key"));
        assert!(state(3, found).1.contains("not affiliated with Anthropic"));
        assert!(state(3, Found::default()).1.contains("Install Claude Code"));
        assert!(state(0, found).1.is_empty(), "nothing to do: no line");
        // The brain on already (run again): as it is, first.
        let Page::Brain {
            options, detail, ..
        } = page(&tr, "keep", "brain", &[], &["brain"]).page
        else {
            panic!("the brain's step");
        };
        assert_eq!(options[0].title, "As it is now");
        assert!(detail.is_empty(), "its note says it: {detail}");
    }

    #[test]
    fn who_answers_is_the_brains_own_choice_after_none() {
        assert_eq!(Answers::at(0), None);
        assert_eq!(Answers::at(1), Some(Answers::Local));
        assert_eq!(Answers::at(3), Some(Answers::Claude));
        assert_eq!(Answers::at(4), None);
        // The brain's order: a local model, an API key, Claude Code.
        let engines: Vec<_> = Answers::ALL.iter().map(|a| a.engine()).collect();
        assert_eq!(engines, [0, 1, 2]);
    }

    #[test]
    fn the_tips_say_how_to_edit_the_pocket_and_where_to_talk() {
        let tr = tr(crate::i18n::Lang::En);
        let rows = |on: &[&str]| match page(&tr, "creature", "tips", &[], on).page {
            Page::Tips { rows, .. } => rows,
            other => panic!("{other:?}"),
        };
        let off = rows(&[]);
        assert!(off.iter().any(|tip| tip.does.contains("Edit the pocket")));
        assert!(off.iter().any(|tip| tip.does.contains("Give me a brain")));
        // With a brain, even with no card in the pocket: where to ask.
        let on = rows(&["brain"]);
        assert!(
            on.iter()
                .any(|tip| tip.does.contains("right click › Talk with")),
            "{on:?}"
        );
        assert!(!on.iter().any(|tip| tip.does.contains("Give me a brain")));
    }
}
