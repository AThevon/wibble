//! Another kind of wibble chosen in Settings, in one window that stays
//! open, drawn offscreen: Wibble > Looks before, then for each kind chosen
//! in turn the page right after the click (the wibble on the desktop still
//! leaves: the old habitat, the new kind's portrait, line and words) and
//! once the new kind is in (its habitat), in light and dark. The name's
//! box has the keyboard at each click, as it may in the app: the page
//! follows all the same (`tests/kind_swap.rs`).
//!
//! The steps are the core's: what the page sends goes to the creature
//! module, the texts are said again as the kind chosen
//! (`app::setup::apply`), the page is drawn again unless a text box is
//! being edited (`Core::redraw`), then the habitat is taken as the swap's
//! load does (`app::swap`).
//!
//! `cargo run --release --example kind_swap_snapshot -- <out dir>`
//! (default target/kind-swap-snapshots). A safe boot: nothing is asked of
//! macOS.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::creature::kind::{self, Kind};
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{Input, Module, Page, Section};
use wibble::modules::{self, testing::TestHost};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{self, Mode};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::portraits;
use wibble::ui::settings_page::{self, EntryId, Given};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);
/// The kinds chosen in turn, from the jelly.
const SWITCHES: [&Kind; 3] = [&kind::CAILLOU, &kind::TIGGY, &kind::MELOW];

type Sent = Rc<RefCell<Vec<(&'static str, Input)>>>;

struct Scene {
    window: DetailWindow,
    look: Box<dyn Module>,
    host: TestHost,
    tr: Tr,
    sent: Sent,
}

impl Scene {
    /// The Looks page drawn again from the module.
    fn render(&self) {
        let sections: Vec<Section> = self
            .look
            .settings(&self.tr)
            .into_iter()
            .filter(|s| s.page == Page::Looks)
            .collect();
        let given = [Given {
            module: "creature",
            problem: None,
            sections: &sections,
        }];
        let groups = settings_page::arrange(&given, &self.tr);
        let sent = self.sent.clone();
        self.window.settings().render(
            &groups,
            Rc::new(move |module, input| sent.borrow_mut().push((module, input))),
        );
    }

    /// Every text said again as `kind`.
    fn restring(&mut self, kind: &'static str) {
        self.tr.set_kind(kind);
        self.window.restring(&self.tr);
        self.window.settings().restring(&self.tr);
    }

    /// The tick after a click; the kind the setup now asks for.
    fn tick(&mut self) -> &'static Kind {
        let inputs: Vec<(&'static str, Input)> = self.sent.borrow_mut().drain(..).collect();
        for (_, input) in inputs {
            self.look.input(input, &mut self.host);
        }
        let setup = self.host.setups.last().expect("a setup");
        let wanted = kind::of(setup.kind).expect("a kind");
        if self.tr.kind() != wanted.id {
            self.restring(wanted.id);
        }
        if self.window.settings().is_editing() {
            println!("  (a text box is being edited: the page waits)");
        } else {
            self.render();
        }
        wanted
    }

    /// The swap's load: the windows in `kind`'s habitat and colour.
    fn load(&mut self, kind: &'static Kind) {
        let theme = self.host.setups.last().expect("a setup").theme;
        habitat::set_current(kind.id);
        palette::set_theme(kind.variant(theme).id);
        self.window.take_habitat(true);
        self.restring(kind.id);
        if !self.window.settings().is_editing() {
            self.render();
        }
    }

    fn write(&self, dir: &Path, name: &str) {
        let png = detail::png(self.window.view()).expect("draw the window");
        let path = dir.join(format!("{name}.png"));
        std::fs::write(&path, png).expect("write the snapshot");
        println!(
            "{}  {:?}",
            path.display(),
            self.window.settings().kind_shown()
        );
    }
}

fn main() {
    wibble::safe_boot::force();
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/kind-swap-snapshots".into()),
    );
    std::fs::create_dir_all(&out).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    motion::force(Some(false));
    let offered = kind::offered();
    for kind in &offered {
        let still = portraits::draw(kind)
            .expect("draw a portrait")
            .expect("its asset");
        portraits::set(kind.id, &still);
    }

    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(Lang::Fr, &tables);
    tr.set_kind(kind::JELLY.id);
    let mut look: Box<dyn Module> = Box::new(modules::creature::Look::new());
    let mut host = TestHost::new(look.id()).french();
    look.start(&mut host);
    look.poll(&mut host, Instant::now());
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let window = DetailWindow::new(
        mtm,
        &tr,
        DetailHandlers {
            close: nothing.clone(),
            escape: nothing.clone(),
            resigned: nothing,
            talk: wibble::ui::talk_page::TalkHandlers {
                send: Rc::new(|_| {}),
                press: Rc::new(|_| {}),
            },
        },
    );
    window.pin_sky(Some(SkyPhase::Day));
    window.present_at(CREATURE, SCREEN);
    let mut scene = Scene {
        window,
        look,
        host,
        tr,
        sent: Rc::new(RefCell::new(Vec::new())),
    };
    scene.load(&kind::JELLY);
    scene.window.settings().select(EntryId::page(Page::Looks));

    let place = |kind: &Kind| {
        offered
            .iter()
            .position(|k| k.id == kind.id)
            .expect("the kind is offered")
    };
    for mode in Mode::ALL {
        scene.window.set_appearance(mode.appearance().as_deref());
        scene.write(&out, &format!("{}-0-jelly-before", mode.name()));
        for (step, to) in SWITCHES.into_iter().enumerate() {
            let step = step + 1;
            // The name's box has the keyboard when the kind is clicked.
            scene.window.settings().focus_text();
            scene.window.settings().pick_kind(place(to));
            let wanted = scene.tick();
            assert_eq!(wanted.id, to.id);
            scene.write(&out, &format!("{}-{step}-{}-picked", mode.name(), to.id));
            scene.load(wanted);
            scene.write(&out, &format!("{}-{step}-{}-in", mode.name(), to.id));
        }
        // Back to the jelly for the next round, the same way.
        scene.window.settings().pick_kind(place(&kind::JELLY));
        let wanted = scene.tick();
        scene.load(wanted);
    }
}
