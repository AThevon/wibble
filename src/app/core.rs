//! The core: what the app holds while it runs, how it starts and quits.
//!
//! It lives in a thread-local on the main thread. The tick (`ticker`)
//! borrows it; AppKit callbacks never do, they post a [`Signal`] instead (see
//! `signals`), so a callback that runs while the tick holds the core
//! cannot find it borrowed.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Instant, UNIX_EPOCH};

use objc2::MainThreadMarker;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::behavior::{self, Temperament};
use crate::creature::footprint::Footprint;
use crate::i18n::{self, Lang, Strings, Tr};
use crate::module::{Gesture, Host, Input, Module, Setup};
use crate::modules;
use crate::prefs::Prefs;
use crate::ui;
use crate::ui::creature_menu::CreatureMenu;
use crate::ui::creature_view::CreatureStage;
use crate::ui::creature_window::{CreatureWindow, Handlers, Role, prop_footprint};
use crate::ui::detail::{DetailHandlers, DetailWindow, flow::Place};
use crate::ui::main_menu::{self, MainMenuActions};
use crate::ui::pocket::{PocketHandlers, PocketLook, PocketWindow};
use crate::ui::settings_page::SendInput;

use super::cadence::Cadence;
use super::expression::Expression;
use super::host::{ModuleHost, Requests, Slot};
use super::signals::{Inbox, Post, Signal};
use super::stances::Stances;
use super::talk::Talking;
use super::ticker::Ticker;

thread_local! {
    pub(crate) static CORE: RefCell<Option<Core>> = const { RefCell::new(None) };
}

pub(crate) struct Core {
    /// The main thread, where all of it lives.
    pub main_thread: MainThreadMarker,
    pub inbox: Inbox,
    pub post: Post,
    pub last_tick: Instant,
    /// When the frame of the last tick was to show, if the display's frames
    /// called it (`CACurrentMediaTime`'s clock).
    pub last_frame: Option<f64>,
    /// What calls the tick, and how often.
    pub ticker: Ticker,
    /// Seconds since the creature last moved (`cadence::Pace::moving`).
    pub still_for: f64,
    /// Seconds since it was last in the user's hand (`tick::in_hand`).
    pub free_for: f64,
    /// The toys out at the last tick: one that changed since moves.
    pub last_props: Vec<behavior::ToyView>,
    pub creature: behavior::Creature,
    pub stage: CreatureStage,
    pub windows: Windows,
    /// Screen y of the ground it stands on.
    pub floor: f64,
    /// The displays as last asked, and when: asked again once a second at
    /// most, since asking every tick is a good part of a sleeping tick.
    pub displays: Option<(Instant, Rc<[ui::displays::Display]>)>,
    pub cursor_hold: ui::cursor::Hold,
    pub menu: CreatureMenu,
    pub menu_signature: String,
    /// Its icon in the menu bar (`app::menu_bar`).
    pub menu_bar: super::menu_bar::MenuBar,
    /// The report's sheet, once opened (`app::report`).
    pub report: Option<crate::ui::report_sheet::ReportSheet>,
    pub detail: DetailWindow,
    /// The cards that come out of the creature on a left click.
    pub pocket: PocketWindow,
    /// What the Settings page's controls call.
    pub send: SendInput,
    pub slots: Vec<Slot>,
    pub prefs: Prefs,
    /// Every string table, to build `tr` again in another language.
    pub tables: Vec<&'static Strings>,
    pub tr: Tr,
    pub stances: Stances,
    pub gestures: Vec<Gesture>,
    /// What it shows of what the modules notice, and says of its own.
    pub expression: Expression,
    /// What the modules asked of the core since it last served them.
    pub requests: Requests,
    /// The survey of every module gathered last, for the one that asked.
    pub survey: Option<crate::module::Survey>,
    /// The conversation the brain holds, and what serves it.
    pub talking: Talking,
    /// The setup applied last.
    pub setup: Setup,
    /// One the `creature` module set since, applied on the next tick.
    pub pending_setup: Option<Setup>,
    /// `quit` ran: the ticker ends the app once the tick lets go of the core.
    pub quitting: bool,
    /// The welcome, while it runs (`app::welcome`).
    pub welcome: Option<super::welcome::Welcome>,
    /// The wibble on its way in after it.
    pub arriving: Option<super::welcome::Arriving>,
    /// Its hiding: the time it hides for.
    pub hiding: super::hiding::Hiding,
    /// The kind of wibble on stage (`creature::kind`).
    pub kind: &'static crate::creature::kind::Kind,
    /// A swap to another kind under way (`app::swap`).
    pub swap: Option<super::swap::Swap>,
}

pub(crate) struct Windows {
    /// `Role::Body`.
    pub body: CreatureWindow,
    /// `Role::Spill`, the part over the next display.
    pub spill: CreatureWindow,
    /// `Role::Prop`, a free dish or marble.
    pub prop: CreatureWindow,
    /// `Role::Suds`, the pile (takes the mouse).
    pub suds: CreatureWindow,
    /// The floor the suds pile was laid on: it stays there if the creature
    /// crosses to a display whose floor is elsewhere.
    pub suds_floor: f64,
}

impl Windows {
    pub fn all(&self) -> [&CreatureWindow; 4] {
        [&self.body, &self.spill, &self.prop, &self.suds]
    }
}

/// How the pocket comes out: on its cards, or in its edit mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Opening {
    Cards,
    Edit,
}

/// What a module's cards are for the pocket's page and its edit mode:
/// every card offered now, every card each module can offer, each
/// module's icon, its shelf, the macOS access it needs.
struct Catalogue {
    offers: Vec<crate::ui::pocket_editor::Offer>,
    available: Vec<crate::module::pocket::Available>,
    icons: Vec<(&'static str, crate::ui::design::Icon)>,
    shelves: Vec<(&'static str, crate::module::Shelf)>,
    permissions: Vec<(&'static str, String)>,
}

/// Where the creature starts when no display is known.
const FALLBACK_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 900.0));

impl Core {
    pub(crate) fn start(mtm: MainThreadMarker) -> Core {
        let prefs = Prefs::default_path()
            .map_or_else(Prefs::in_memory, Prefs::open)
            .shipping_off(crate::modules::OFF_BY_DEFAULT);
        let slots: Vec<Slot> = modules::all().into_iter().map(Slot::new).collect();
        let mut tables = vec![&i18n::core::STRINGS, &i18n::welcome::STRINGS];
        tables.extend(slots.iter().map(|slot| slot.module.strings()));
        let tr = Tr::new(Lang::system(), &tables);
        if let Err(error) = ui::design::start(mtm) {
            crate::log::warning!("design: {error}");
        }
        let (inbox, post) = Inbox::new();

        let screen = ui::displays::current(mtm)
            .first()
            .map_or(FALLBACK_SCREEN, |display| display.visible);
        let footprint = Footprint::jelly(1.0);
        let floor = screen.origin.y;
        let x = screen.origin.x + screen.size.width / 2.0 - footprint.window.x / 2.0;

        let menu = CreatureMenu::new(mtm, poster(&post, || Signal::FocusLost));
        let windows = Windows {
            body: CreatureWindow::new(
                mtm,
                Role::Body,
                &footprint,
                Some(body_handlers(&post, &menu)),
            ),
            spill: CreatureWindow::new(mtm, Role::Spill, &footprint, None),
            prop: CreatureWindow::new(mtm, Role::Prop, &prop_footprint(1.0), None),
            suds: CreatureWindow::new(
                mtm,
                Role::Suds,
                &prop_footprint(1.0),
                Some(Handlers {
                    touch: touch_poster(&post),
                    menu: Rc::new(|_, _| {}),
                    drag: Rc::new(|_| {}),
                }),
            ),
            suds_floor: floor,
        };
        let detail = DetailWindow::new(
            mtm,
            &tr,
            DetailHandlers {
                close: poster(&post, || Signal::CloseDetail),
                escape: poster(&post, || Signal::Escape),
                resigned: poster(&post, || Signal::FocusLost),
                talk: crate::ui::talk_page::TalkHandlers {
                    send: {
                        let post = post.clone();
                        Rc::new(move |text| post.send(Signal::Ask(text)))
                    },
                    press: {
                        let post = post.clone();
                        Rc::new(move |key| post.send(Signal::Reply(key)))
                    },
                },
            },
        );
        detail.settings().restring(&tr);
        let pocket = PocketWindow::new(
            mtm,
            &tr,
            PocketHandlers {
                escape: poster(&post, || Signal::Escape),
                resigned: poster(&post, || Signal::FocusLost),
                see_all: poster(&post, || Signal::OpenDetail(Place::Settings)),
                settings: {
                    let post = post.clone();
                    Rc::new(move |module| post.send(Signal::OpenSettingsOf(module)))
                },
                ask: {
                    let post = post.clone();
                    Rc::new(move |text| post.send(Signal::Ask(text)))
                },
                press: {
                    let post = post.clone();
                    Rc::new(move |key| post.send(Signal::Reply(key)))
                },
                talk: poster(&post, || Signal::OpenDetail(Place::Talk)),
            },
        );
        pocket.set_hide({
            let post = post.clone();
            Rc::new(move || post.send(Signal::Hide(None)))
        });
        // "Edit the pocket": the edit mode's own key, as the creature's
        // menu sends it.
        pocket.set_edit({
            let post = post.clone();
            Rc::new(move || {
                post.send(Signal::Module {
                    module: super::host::SETUP_MODULE,
                    input: Input {
                        key: crate::module::ControlKey::new(
                            crate::module::pocket::edit::key::EDIT_MODE,
                        ),
                        value: crate::module::Value::Press,
                    },
                })
            })
        });
        windows.body.set_label(&tr.with("core.creature.label", &[]));
        install_main_menu(mtm, &tr, &post);
        let send: SendInput = {
            let post = post.clone();
            Rc::new(move |module, input: Input| post.send(Signal::Module { module, input }))
        };

        let expression = Expression::new(mtm, slots.len(), &post);
        let creature = behavior::Creature::new(x, footprint, &Temperament::JELLY, seed_from_time());
        // Awake and seen until the first tick says otherwise.
        let cadence = Cadence::Timer { hz: 30.0 };
        let born = Instant::now();
        let mut core = Core {
            main_thread: mtm,
            inbox,
            post,
            last_tick: born,
            last_frame: None,
            ticker: Ticker::start(cadence),
            still_for: f64::INFINITY,
            free_for: f64::INFINITY,
            last_props: Vec::new(),
            creature,
            stage: CreatureStage::empty(),
            windows,
            floor,
            displays: None,
            cursor_hold: ui::cursor::Hold::default(),
            menu,
            menu_signature: String::new(),
            menu_bar: super::menu_bar::MenuBar::default(),
            report: None,
            detail,
            pocket,
            send,
            slots,
            prefs,
            tables,
            tr,
            stances: Stances::default(),
            gestures: Vec::new(),
            expression,
            requests: Requests::default(),
            survey: None,
            talking: Talking::default(),
            setup: Setup::default(),
            pending_setup: None,
            quitting: false,
            welcome: None,
            arriving: None,
            hiding: super::hiding::Hiding::new(),
            kind: &crate::creature::kind::JELLY,
            swap: None,
        };
        // Read before any module saves its own settings.
        let fresh = super::welcome::fresh(&mut core.prefs);
        core.each_module(|module, host| module.start(host));
        core.recall_told();
        // A pocket never saved takes the keys only from a user who had them
        // before: the brain on with its shortcut.
        let (creature, _) = core
            .prefs
            .read::<serde_json::Value>(super::host::SETUP_MODULE);
        let (brain, _) = core.prefs.read::<serde_json::Value>("brain");
        if let Some(on) = super::pocket::first_shortcut(&creature, &brain) {
            core.input(
                super::host::SETUP_MODULE,
                crate::module::pocket::PocketEdit::Shortcut(on).input(),
            );
        }
        // Theme, size and language right before the first frame, and the
        // shield on every window from the start.
        let setup = core
            .pending_setup
            .take()
            .unwrap_or_else(|| core.setup.clone());
        // The kind saved, at once (a swap is for a kind chosen later): the
        // stage starts empty, so only that one is loaded and compiled.
        let kind = crate::creature::kind::of(setup.kind).unwrap_or(&crate::creature::kind::JELLY);
        if kind != core.kind {
            core.show_kind(kind, setup.theme);
        } else {
            core.stage.load(kind, kind.variant(setup.theme).palette);
        }
        super::setup::apply(&mut core, setup);
        core.refresh_menu();
        core.pin_pocket();
        core.welcome_at_launch(fresh);
        core
    }

    /// A pocket saved by an older Wibble: its plain tiles "Wibble's
    /// choice" made the cards they would show, once (the helpers on, in
    /// pocket order: each module's first card).
    fn pin_pocket(&mut self) {
        if !self.setup.pocket.unpinned() {
            return;
        }
        let modules: Vec<(&'static str, (Option<crate::module::ControlKey>, bool))> = self
            .slots
            .iter()
            .map(|slot| {
                let module = slot.module.as_ref();
                let first = module.catalogue(&self.tr).first().map(|info| info.key);
                let on = super::pocket::is_on(&module.settings(&self.tr));
                (module.id(), (first, on))
            })
            .collect();
        let cards: Vec<crate::module::pocket::CardId> = super::pocket::in_pocket_order(modules)
            .into_iter()
            .filter_map(|(id, (first, on))| {
                Some(crate::module::pocket::CardId::new(
                    id,
                    first.filter(|_| on)?,
                ))
            })
            .collect();
        let edit = crate::module::pocket::edit::PocketEdit::Pin(cards);
        self.input(super::host::SETUP_MODULE, edit.input());
    }

    /// Runs `f` on every module in registry order, each with its own host.
    pub(crate) fn each_module(&mut self, mut f: impl FnMut(&mut dyn Module, &mut dyn Host)) {
        let open_panel = self.pocket.open_panel();
        let catcher = self.catcher();
        let page_shown = match self.detail.place() {
            Place::Page(page) if self.detail.is_visible() => Some(page),
            _ => None,
        };
        let Core {
            slots,
            prefs,
            tr,
            stances,
            gestures,
            pending_setup,
            expression,
            survey,
            requests,
            ..
        } = self;
        for slot in slots.iter_mut() {
            let Slot {
                module,
                problem,
                alert,
                dirty,
            } = slot;
            let mut host = ModuleHost {
                id: module.id(),
                prefs: &mut *prefs,
                tr: &*tr,
                stances: &mut *stances,
                gestures: &mut *gestures,
                setup: &mut *pending_setup,
                remarks: &mut expression.remarks,
                problem,
                alert,
                dirty,
                survey: survey.as_ref(),
                requests: &mut *requests,
                panel_open: open_panel == Some(module.id()),
                page_shown,
                catches: catcher == Some(module.id()),
            };
            f(module.as_mut(), &mut host);
        }
    }

    /// The module that takes what is dropped on the creature: the first
    /// that says it does.
    pub(crate) fn catcher(&self) -> Option<&'static str> {
        self.slots
            .iter()
            .find(|slot| slot.module.catcher().is_some())
            .map(|slot| slot.module.id())
    }

    /// Hands `input` to the module `id`, if there is one.
    pub(crate) fn input(&mut self, id: &str, input: Input) {
        let mut input = Some(input);
        self.each_module(|module, host| {
            if module.id() == id
                && let Some(input) = input.take()
            {
                module.input(input, host);
            }
        });
    }

    /// The creature menu built again; set on the menu only when it differs.
    pub(crate) fn refresh_menu(&mut self) {
        let offered: Vec<super::menu::Offered> = self
            .slots
            .iter()
            .map(|slot| {
                (
                    slot.module.id(),
                    slot.module.name(&self.tr),
                    slot.module.menu(&self.tr),
                )
            })
            .collect();
        let hidden = self.creature.is_hidden();
        let (items, signature) = super::menu::creature_items(
            &self.tr,
            self.kind.toys,
            &offered,
            &self.post,
            hidden,
            self.setup.hide_whole,
        );
        if signature != self.menu_signature {
            self.menu.set_items(items, signature.clone());
            self.menu_signature = signature;
        }
        // The menu bar's menu repeats some of it.
        self.menu_bar.restring();
        for slot in &mut self.slots {
            slot.dirty.menu = false;
        }
    }

    /// The Settings page drawn again from every module's sections.
    pub(crate) fn render_settings(&mut self) {
        let sections: Vec<Vec<crate::module::Section>> = self
            .slots
            .iter()
            .map(|slot| slot.module.settings(&self.tr))
            .collect();
        let groups = super::settings::arrange(&self.slots, &sections, &self.tr);
        self.detail
            .settings()
            .render(&groups, Rc::clone(&self.send));
        for slot in &mut self.slots {
            slot.dirty.settings = false;
        }
        self.render_pocket_editor(&sections);
    }

    /// The pocket's page drawn again (`sections`: every module's, in
    /// registry order): the pocket, every card on offer now and every
    /// card any module can offer, the brain, the screen's room.
    pub(crate) fn render_pocket_editor(&mut self, sections: &[Vec<crate::module::Section>]) {
        use crate::ui::pocket_editor::{EditorData, EditorHandlers, Words};
        let offered: Vec<(&'static str, Vec<crate::module::Card>)> = self
            .slots
            .iter()
            .map(|slot| (slot.module.id(), slot.module.cards(&self.tr)))
            .collect();
        let pocket = self.setup.pocket.clone();
        let catalogue = self.catalogue(&offered, sections, pocket.in_use(None));
        let conversation = self.talking.conversation();
        let data = EditorData {
            names: pocket.profiles.iter().map(|p| p.name(&self.tr)).collect(),
            pocket,
            chat: self.talking.held.is_some(),
            shortcut_asks: conversation.is_some_and(|c| c.shortcut),
            shortcut_taken: self.talking.shortcut_taken(),
            offers: catalogue.offers,
            available: catalogue.available,
            words: Rc::new(Words::new(&self.tr)),
        };
        let edit = self.pocket_edit_sender();
        // The switch of the shortcut opening the Ask field: the
        // conversation's own setting, sent to the module holding it.
        let ask = self.talking.held.as_ref().and_then(|(owner, c)| {
            let (owner, key) = (*owner, c.shortcut_switch?);
            let post = self.post.clone();
            let ask: Rc<dyn Fn(bool)> = Rc::new(move |on| {
                post.send(Signal::Module {
                    module: owner,
                    input: crate::module::Input {
                        key,
                        value: crate::module::Value::Set(on),
                    },
                })
            });
            Some(ask)
        });
        // "Edit the pocket": the edit mode's own key, as the creature's
        // menu sends it (the big window closes as it opens).
        let post = self.post.clone();
        let begin: Rc<dyn Fn()> = Rc::new(move || {
            post.send(Signal::Module {
                module: super::host::SETUP_MODULE,
                input: crate::module::Input {
                    key: crate::module::ControlKey::new(
                        crate::module::pocket::edit::key::EDIT_MODE,
                    ),
                    value: crate::module::Value::Press,
                },
            })
        });
        self.detail
            .settings()
            .pocket_editor()
            .render(data, EditorHandlers { edit, begin, ask });
    }

    /// What sends a change of the pocket to the `creature` module, which
    /// saves it.
    fn pocket_edit_sender(&self) -> Rc<dyn Fn(crate::module::pocket::PocketEdit)> {
        let post = self.post.clone();
        Rc::new(move |edit: crate::module::pocket::PocketEdit| {
            post.send(Signal::Module {
                module: super::host::SETUP_MODULE,
                input: edit.input(),
            })
        })
    }

    /// Every module's cards for the pocket's page and its edit mode
    /// (`offered`: every module's cards now; `sections`: every module's,
    /// in registry order), marked with whether `profile` holds them.
    fn catalogue(
        &self,
        offered: &[(&'static str, Vec<crate::module::Card>)],
        sections: &[Vec<crate::module::Section>],
        profile: usize,
    ) -> Catalogue {
        let pocket = &self.setup.pocket;
        let modules: Vec<_> = self
            .slots
            .iter()
            .zip(sections)
            .map(|(slot, sections)| {
                let module = slot.module.as_ref();
                (
                    module.id(),
                    (
                        module.name(&self.tr),
                        module.catalogue(&self.tr),
                        super::pocket::is_on(sections),
                    ),
                )
            })
            .filter(|(_, (_, catalogue, _))| !catalogue.is_empty())
            .collect();
        let modules: Vec<_> = super::pocket::in_pocket_order(modules)
            .into_iter()
            .map(|(id, (name, catalogue, on))| (id, name, catalogue, on))
            .collect();
        let last = pocket.profiles.len().saturating_sub(1);
        let available =
            crate::module::pocket::available(&modules, &pocket.profiles[profile.min(last)]);
        Catalogue {
            offers: super::pocket::offers(offered),
            available,
            icons: self
                .slots
                .iter()
                .map(|slot| {
                    let id = slot.module.id();
                    (id, super::pocket::icon_of(id))
                })
                .collect(),
            shelves: self
                .slots
                .iter()
                .zip(sections)
                .filter_map(|(slot, sections)| {
                    let shelf = sections.iter().find_map(|s| s.tile.as_ref())?.shelf;
                    Some((slot.module.id(), shelf))
                })
                .collect(),
            permissions: self
                .slots
                .iter()
                .zip(sections)
                .filter_map(|(slot, sections)| {
                    let what = sections
                        .iter()
                        .find_map(|s| s.tile.as_ref())?
                        .permission
                        .clone()?;
                    Some((slot.module.id(), what))
                })
                .collect(),
        }
    }

    /// What the pocket's edit mode draws from, the pocket drawn as
    /// `picked` says (`offered`: every module's cards now); before it is
    /// drawn, its names and catalogue (in the room of the largest grid).
    fn edit_data(
        &self,
        offered: &[(&'static str, Vec<crate::module::Card>)],
        picked: Option<&super::pocket::Picked>,
    ) -> crate::ui::pocket::edit::EditData {
        let sections: Vec<Vec<crate::module::Section>> = self
            .slots
            .iter()
            .map(|slot| slot.module.settings(&self.tr))
            .collect();
        let pocket = self.setup.pocket.clone();
        let profile = pocket.in_use(self.focus_name());
        let catalogue = self.catalogue(offered, &sections, profile);
        let switches = self
            .slots
            .iter()
            .zip(&sections)
            .filter_map(|(slot, sections)| {
                let (key, _) = sections
                    .iter()
                    .find_map(crate::module::Section::main_switch)?;
                Some((slot.module.id(), key))
            })
            .collect();
        let mut data = crate::ui::pocket::edit::EditData {
            names: pocket.profiles.iter().map(|p| p.name(&self.tr)).collect(),
            pocket,
            profile,
            solved: picked.map(|p| p.solved.clone()).unwrap_or_default(),
            room: picked.map_or(crate::module::pocket::Grid::MOST, |p| p.room),
            fitted: None,
            brain: self.talking.held.is_some(),
            offers: catalogue.offers,
            available: catalogue.available,
            shelves: catalogue.shelves,
            icons: catalogue.icons,
            permissions: catalogue.permissions,
            switches,
        };
        data.refit();
        data
    }

    /// What the pocket's edit mode calls: a change to the `creature`
    /// module; its end back to the core (the pocket drawn as it shows);
    /// a helper's settings in the big window.
    fn edit_handlers(&self) -> crate::ui::pocket::edit::EditHandlers {
        let post = self.post.clone();
        let settings = self.post.clone();
        let inputs = self.post.clone();
        crate::ui::pocket::edit::EditHandlers {
            input: Rc::new(move |module, input| inputs.send(Signal::Module { module, input })),
            edit: self.pocket_edit_sender(),
            done: Rc::new(move || {
                post.send(Signal::Module {
                    module: super::host::SETUP_MODULE,
                    input: Input {
                        key: crate::module::ControlKey::new(
                            crate::module::pocket::edit::key::EDIT_MODE,
                        ),
                        value: crate::module::Value::Set(false),
                    },
                })
            }),
            settings_of: Rc::new(move |module| settings.send(Signal::OpenSettingsOf(module))),
        }
    }

    /// The creature's head on screen, where the detail view and the pocket
    /// open from: just over the top of what it shows, as near for every
    /// kind as for the jelly (`Footprint::opening`).
    pub(crate) fn head(&self) -> NSPoint {
        let body = &self.windows.body;
        let corner = body.frame().origin;
        let shift = body.shift();
        let at = body.footprint().opening();
        NSPoint::new(corner.x + shift.0 + at.x, corner.y + shift.1 + at.y)
    }

    /// The pocket drawn again from every module's cards, placed in the
    /// grid of the profile in use, with the panels of the modules shown.
    /// What it showed, for the card to open with it.
    pub(crate) fn render_pocket(&mut self) -> super::pocket::Picked {
        let offered: Vec<(&'static str, Vec<crate::module::Card>)> = self
            .slots
            .iter()
            .map(|slot| (slot.module.id(), slot.module.cards(&self.tr)))
            .collect();
        self.pocket
            .set_body(Some(self.windows.body.body_on_screen()));
        let head = self.head();
        let stand_ins = self.stand_ins(&offered);
        let slots = &self.slots;
        let tr = &self.tr;
        let picked = super::pocket::draw_with(
            &self.pocket,
            &offered,
            &stand_ins,
            &self.setup.pocket,
            self.talking.held.is_some(),
            self.focus_name(),
            |window| window.grid_room(head),
            |shown| {
                slots
                    .iter()
                    .filter(|slot| shown.iter().any(|(module, _)| *module == slot.module.id()))
                    .filter_map(|slot| Some((slot.module.id(), slot.module.panel(tr)?)))
                    .collect()
            },
            |module, key| {
                slots
                    .iter()
                    .find(|slot| slot.module.id() == module)
                    .map(|slot| slot.module.card_more(key, tr))
                    .unwrap_or_default()
            },
            &self.send,
        );
        for slot in &mut self.slots {
            slot.dirty.cards = false;
        }
        if self.pocket.is_editing() {
            let data = self.edit_data(&offered, Some(&picked));
            self.pocket.update_edit(data);
        }
        picked
    }

    /// The stand-ins of the cards the profile in use holds that their
    /// module does not offer now (`offered`): why, and the one button that
    /// fixes it ([`super::pocket::stand_in`]). Only those modules' settings
    /// are read, and only when such a card is there.
    fn stand_ins(
        &self,
        offered: &[(&'static str, Vec<crate::module::Card>)],
    ) -> Vec<super::pocket::StandIn> {
        use crate::module::pocket::{CardId, Tile};
        let profile = self.setup.pocket.profile(self.focus_name());
        let is_offered = |card: &CardId| {
            offered.iter().any(|(module, cards)| {
                cards
                    .iter()
                    .any(|each| CardId::new(module, each.key) == *card)
            })
        };
        let mut stand_ins = Vec::new();
        for (index, slot) in profile.slots.iter().enumerate() {
            if slot.tile() != Tile::Card || is_offered(&slot.card) {
                continue;
            }
            let Some(owner) = self
                .slots
                .iter()
                .find(|each| each.module.id() == slot.card.module())
            else {
                // A module this Wibble no longer has: its cells stay empty.
                continue;
            };
            let module = owner.module.id();
            // The card's own key and title, from its module's catalogue: a
            // repeated card ("agents/claude#1") by its first one's.
            let catalogue = owner.module.catalogue(&self.tr);
            let base = slot.card.as_str().split('#').next().unwrap_or_default();
            let item = slot
                .card
                .as_str()
                .split_once('#')
                .and_then(|(_, n)| n.parse::<u32>().ok())
                .unwrap_or(0);
            let Some(info) = catalogue
                .iter()
                .find(|info| CardId::new(module, info.key).as_str() == base)
            else {
                continue;
            };
            let sections = owner.module.settings(&self.tr);
            let tile = sections.iter().find_map(|s| s.tile.as_ref());
            let state = super::pocket::Missing {
                on: super::pocket::is_on(&sections),
                permission: tile.is_some_and(|t| t.permission.is_some()),
                waiting: tile.is_some_and(|t| t.status == crate::module::Status::Waiting),
            };
            let card = super::pocket::stand_in(
                module,
                info.key.item(item),
                &info.title,
                state,
                index,
                &self.tr,
            );
            stand_ins.push((slot.card.clone(), module, card));
        }
        stand_ins
    }

    /// A stand-in's button (`key`, from a card of `module`): its helper
    /// turned on (asking macOS when it needs a permission), its page in
    /// Settings, or the card taken out of the profile in use.
    pub(crate) fn fix_card(&mut self, module: &'static str, key: crate::module::ControlKey) {
        use super::pocket::fix;
        match key.id {
            fix::ON => {
                let sections = self
                    .slots
                    .iter()
                    .find(|slot| slot.module.id() == module)
                    .map(|slot| slot.module.settings(&self.tr));
                if let Some(input) = sections.as_deref().and_then(super::pocket::switch_on) {
                    self.input(module, input);
                }
            }
            fix::SETTINGS => self.open_settings_of(module),
            fix::REMOVE => {
                let profile = self.setup.pocket.in_use(self.focus_name());
                let edit = crate::module::pocket::PocketEdit::RemoveCard {
                    profile,
                    slot: key.item as usize,
                };
                self.input(super::host::SETUP_MODULE, edit.input());
            }
            _ => {}
        }
    }

    /// How the pocket shows, from the profile in use and whether a
    /// conversation is held.
    pub(crate) fn pocket_look(&self) -> PocketLook {
        let profile = self.setup.pocket.profile(self.focus_name());
        super::pocket::look_of(profile, self.talking.held.is_some())
    }

    /// The pocket, out of the creature's head: on its cards, with the
    /// panel of the card the profile opens with, if it shows and has one;
    /// or in its edit mode (the detail view put away first, so one editor
    /// at a time), its tiles and the creature shivering as it begins.
    pub(crate) fn open_pocket(&mut self, opening: Opening) {
        self.expression.put_away();
        self.set_ask();
        if opening == Opening::Edit {
            if self.pocket.is_editing() {
                return;
            }
            // From the real wibble on the welcome's last step, the welcome
            // stays under it; otherwise one editor at a time.
            if !self.out_in_welcome() {
                self.pause_welcome();
                self.detail.hide();
            }
            let offered: Vec<(&'static str, Vec<crate::module::Card>)> = self
                .slots
                .iter()
                .map(|slot| (slot.module.id(), slot.module.cards(&self.tr)))
                .collect();
            let data = self.edit_data(&offered, None);
            self.pocket.begin_edit(data, self.edit_handlers());
        }
        let picked = self.render_pocket();
        let head = self.head();
        self.pocket.show(head);
        if opening == Opening::Edit {
            // Said once it shows, its name known; the creature shivers
            // with the tiles, once they are out.
            self.pocket.announce_edit();
            let wait = self.pocket.shiver();
            self.windows.body.shiver(wait);
        } else if let Some(index) = picked.open {
            self.pocket.open_card(index);
        }
    }

    /// Every module whose card the user just added (`cards`) turned on by
    /// its main switch, when it is off.
    pub(crate) fn turn_on_modules_of(&mut self, cards: &[crate::module::pocket::CardId]) {
        let mut inputs: Vec<(&'static str, Input)> = Vec::new();
        for slot in &self.slots {
            let id = slot.module.id();
            if !cards.iter().any(|card| card.module() == id) {
                continue;
            }
            let sections = slot.module.settings(&self.tr);
            if let Some(input) = super::pocket::switch_on(&sections) {
                inputs.push((id, input));
            }
        }
        for (module, input) in inputs {
            self.input(module, input);
        }
    }

    /// The detail view on `place`, over the creature's head; the pocket
    /// goes back in.
    pub(crate) fn open_detail(&mut self, place: Place) {
        // Hidden, it comes back first: nothing opens over its hiding place.
        self.come_back();
        // Talk only while a module holds a conversation.
        let place = if place == Place::Talk && self.talking.held.is_none() {
            Place::Settings
        } else {
            place
        };
        // Settings asked over the welcome: the welcome waits for later.
        if place != Place::Welcome {
            self.pause_welcome();
            self.set_places();
        }
        self.pocket.hide();
        self.expression.put_away();
        self.render_settings();
        let head = self.head();
        self.detail.show(place, head);
    }

    /// Settings over the creature's head, on the first page of `module`.
    pub(crate) fn open_settings_of(&mut self, module: &'static str) {
        self.open_detail(Place::Settings);
        self.detail.settings().select_module(module);
    }

    /// The main menu (again, after a language change).
    pub(crate) fn install_main_menu(&self) {
        install_main_menu(self.main_thread, &self.tr, &self.post);
    }

    /// Every module's `quit`, the pointer freed; the app ends once the
    /// tick lets go of the core.
    pub(crate) fn quit(&mut self) {
        if self.quitting {
            return;
        }
        self.each_module(|module, host| module.quit(host));
        crate::log::note("quit");
        self.cursor_hold.free();
        self.ticker.stop();
        self.quitting = true;
    }
}

/// A closure that posts what `signal` makes.
fn poster(post: &Post, signal: impl Fn() -> Signal + 'static) -> Rc<dyn Fn()> {
    let post = post.clone();
    Rc::new(move || post.send(signal()))
}

fn touch_poster(post: &Post) -> Rc<dyn Fn(ui::touch::Touch)> {
    let post = post.clone();
    Rc::new(move |touch| post.send(Signal::Touch(touch)))
}

/// The body's handlers: touches go to the tick, a right click opens the
/// menu at once (it reads nothing of the core).
fn body_handlers(post: &Post, menu: &CreatureMenu) -> Handlers {
    let menu = menu.clone();
    let drags = post.clone();
    Handlers {
        touch: touch_poster(post),
        menu: Rc::new(move |body, pointer| menu.open(body, pointer)),
        drag: Rc::new(move |event| drags.send(Signal::Drag(event))),
    }
}

fn install_main_menu(mtm: MainThreadMarker, tr: &Tr, post: &Post) {
    main_menu::install(
        mtm,
        tr,
        MainMenuActions {
            settings: poster(post, || Signal::OpenDetail(Place::Settings)),
            new_talk: poster(post, || Signal::NewTalk),
            close: poster(post, || Signal::CloseDetail),
            escape: poster(post, || Signal::Escape),
            quit: poster(post, || Signal::Quit),
        },
    );
}

/// A different seed each launch, so no two days start alike.
fn seed_from_time() -> u64 {
    UNIX_EPOCH
        .elapsed()
        .map_or(0x5eed, |since| since.as_nanos() as u64)
}
