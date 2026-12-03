//! The detail view: the terrarium window that opens above the creature's
//! head, holding one place at a time: Talk, a page of the settings, or the
//! welcome.
//!
//! It is a key panel floating over everything: the case (a rounded pebble
//! with its soft halo and crisp step shadow) holds the sky by the hour, the
//! habitat's decor, the ground, the top band (the creature's name and the
//! close pebble), and the sheet: the nav column on its left (every group
//! with its icon, the pages of the group shown under it,
//! `terrarium::nav`), a hairline, and the page across the rest, under its
//! header for Talk. A page chosen in the nav replaces the one shown at
//! once. It comes out of the creature's head and goes back in (or fades,
//! with Reduce Motion), and lets clicks through everywhere outside the
//! case. The keyboard: Tab goes through the nav and the page, the arrows
//! walk the nav, Esc closes a choice's sheet, then goes back from a page
//! reached in place, then closes the window (the core's).

pub mod flow;

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSBitmapImageFileType, NSColorRenderingIntent,
    NSColorSpace, NSEvent, NSScreen, NSView, NSWindow,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_foundation::{NSTimer, NSValue};
use objc2_quartz_core::{CABasicAnimation, CAKeyframeAnimation, CALayer, CAMediaTiming};
use objc2_quartz_core::{
    CAShapeLayer, CATransaction, CATransform3D, NSValueCATransform3DAdditions,
};

use crate::i18n::Tr;
use crate::module::{Group, Page};
use crate::ui::cursor;
use crate::ui::design::elevation::{Elevation, window as shadow};
use crate::ui::design::habitat;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::sky::SkyPhase;
use crate::ui::design::space;
use crate::ui::design::spring::REDUCED_FADE;
use crate::ui::design::views::{Pebble, skin};
use crate::ui::floating::{self, FloatStyle};
use crate::ui::key_panel::KeyPanel;
use crate::ui::privacy;
use crate::ui::settings_page::SettingsPage;
use crate::ui::talk_page::{TalkHandlers, TalkPage};
use crate::ui::terrarium::band::Band;
use crate::ui::terrarium::header::{self, Header};
use crate::ui::terrarium::layout::{self, Layout, hill, layout, rect};
use crate::ui::terrarium::nav::{Nav, Titled};
use crate::ui::terrarium::opening::{self, Placement};
use crate::ui::terrarium::scenery::{self, DecorLayers, Ground, Sky};
use crate::ui::top_down::TopDownView;
use crate::ui::welcome::{WelcomeHandlers, WelcomePage};
use crate::ui::window_watch::WindowWatch;
use flow::{NavGroup, Place};

/// The case's size, made smaller only to fit the screen.
const SIZE: NSSize = NSSize::new(860.0, 620.0);
/// The header's top in the sheet, and the page's under it (a page with
/// headings of its own starts at the sheet's top).
const HEADER_TOP: f64 = 14.0;
const PAGE_TOP: f64 = HEADER_TOP + header::HEIGHT + 12.0;
/// What the case keeps clear of the screen's visible edges.
const SCREEN_MARGIN: f64 = 8.0;
/// How often the sky checks the hour while open, and how late it may be.
const SKY_CHECK: f64 = 60.0;
const SKY_TOLERANCE: f64 = 10.0;

pub struct DetailHandlers {
    /// The close pebble.
    pub close: Rc<dyn Fn()>,
    /// Esc in the panel.
    pub escape: Rc<dyn Fn()>,
    /// The panel lost key.
    pub resigned: Rc<dyn Fn()>,
    /// The Talk place's field and buttons.
    pub talk: TalkHandlers,
}

pub struct DetailWindow {
    shell: Rc<Shell>,
}

/// Everything the window is made of.
struct Shell {
    mtm: MainThreadMarker,
    panel: Retained<KeyPanel>,
    /// Hears the panel lose the keyboard; the panel holds it weakly.
    _watch: Retained<WindowWatch>,
    /// The panel's content: the case and its shadows.
    stage: Retained<NSView>,
    /// What the opening scales about the creature's head.
    whole: Retained<NSView>,
    /// Carries the soft halo, and the crisp step shadow as a sublayer.
    halo: Retained<NSView>,
    step: Retained<CAShapeLayer>,
    case: Retained<TopDownView>,
    sky: Sky,
    decor: RefCell<DecorLayers>,
    ground: Ground,
    band: Band,
    nav: Nav,
    sheet: Retained<Pebble>,
    /// The sheet's contents, clipped to its rounded shape.
    sheet_inner: Retained<TopDownView>,
    /// Between the nav and the page.
    hairline: Retained<NSView>,
    header: Header,
    content: Retained<TopDownView>,
    settings: SettingsPage,
    talk: TalkPage,
    welcome: WelcomePage,
    /// Out of the way at the windows' usual level, while the welcome
    /// waits for the user elsewhere (macOS's question, System Settings).
    lowered: Cell<bool>,
    /// The nav's places, and the one shown (`Place::Settings` for every
    /// page of the settings, which knows its page).
    entries: RefCell<Vec<Place>>,
    place: Cell<Place>,
    /// Talk's title in the language last given (the nav's and the
    /// header's), and the creature's name.
    talk_title: RefCell<String>,
    name: RefCell<String>,
    /// The creature's head, in the panel (y up).
    anchor: Cell<NSPoint>,
    /// Counts openings and closings: a closing only finishes if nothing
    /// started since.
    motion: Cell<u64>,
    closing: Cell<bool>,
    timer: RefCell<Option<Retained<NSTimer>>>,
    /// The creature's mark for snapshots of the opening.
    mark: RefCell<Option<Retained<TopDownView>>>,
}

impl DetailWindow {
    pub fn new(mtm: MainThreadMarker, tr: &Tr, handlers: DetailHandlers) -> Self {
        let shell = Rc::new(Shell::new(mtm, handlers));
        shell.restring(tr);
        Shell::watch(&shell);
        // A line of the nav shows its page; the settings tell when their
        // pages or the page shown change, and the nav follows.
        let weak = Rc::downgrade(&shell);
        shell.nav.set_on_pick(Rc::new(move |page| {
            if let Some(shell) = weak.upgrade() {
                shell.pick(page);
            }
        }));
        let weak = Rc::downgrade(&shell);
        shell.settings.set_changed(Rc::new(move || {
            if let Some(shell) = weak.upgrade() {
                shell.refresh_nav();
            }
        }));
        // The keys no view took go to the welcome while it shows.
        let weak = Rc::downgrade(&shell);
        shell.panel.set_on_key(Rc::new(move |event| {
            weak.upgrade().is_some_and(|shell| {
                shell.place.get() == Place::Welcome && shell.welcome.key(event)
            })
        }));
        let visible = shell.visible_at(NSPoint::new(0.0, 0.0));
        let head = NSPoint::new(
            visible.origin.x + visible.size.width / 2.0,
            visible.origin.y,
        );
        shell.place_over(head, visible);
        shell.restyle();
        Self { shell }
    }

    pub fn settings(&self) -> &SettingsPage {
        &self.shell.settings
    }

    pub fn talk(&self) -> &TalkPage {
        &self.shell.talk
    }

    pub fn welcome(&self) -> &WelcomePage {
        &self.shell.welcome
    }

    /// Sends the welcome page's acts to `handlers` from now on.
    pub fn set_welcome_handlers(&self, handlers: WelcomeHandlers) {
        self.shell.welcome.set_handlers(handlers);
    }

    /// Puts the window at the usual level of windows, under the app the
    /// user went to (macOS's question, System Settings), or back over
    /// everything. Only while it shows the welcome, which waits for them.
    pub fn set_lowered(&self, lowered: bool) {
        if self.shell.lowered.replace(lowered) == lowered {
            return;
        }
        let level = if lowered {
            objc2_app_kit::NSNormalWindowLevel
        } else {
            objc2_app_kit::NSStatusWindowLevel
        };
        self.shell.panel.setLevel(level);
    }

    pub fn is_lowered(&self) -> bool {
        self.shell.lowered.get()
    }

    /// The places the nav offers, in order; the place shown stays when
    /// it is still one of them, else the first is shown.
    pub fn set_places(&self, places: &[Place], tr: &Tr) {
        let shell = &self.shell;
        if *shell.entries.borrow() == places {
            return;
        }
        shell.entries.replace(places.to_vec());
        if !places.contains(&shell.place.get()) {
            shell
                .place
                .set(places.first().copied().unwrap_or(Place::Settings));
        }
        shell.restring(tr);
        shell.layout();
        shell.refresh_nav();
    }

    /// Opens over `anchor` (the creature's head) with the habitat's
    /// emergence, or switches page if already open.
    pub fn show(&self, place: Place, anchor: NSPoint) {
        let shell = &self.shell;
        let reopening = self.is_visible();
        shell.show_place(place);
        shell.place_over(anchor, shell.visible_at(anchor));
        shell.closing.set(false);
        if !reopening {
            // Its first frame is the opening's, never the open window.
            shell.play_opening();
            CATransaction::flush();
            Shell::start_clock(shell);
        }
        shell.panel.makeKeyAndOrderFront(None);
        if place == Place::Talk {
            shell.talk.focus();
        }
        if place == Place::Welcome {
            shell.welcome.focus();
        }
    }

    /// The closing animation, generation-guarded.
    pub fn hide(&self) {
        if self.is_visible() {
            // What has the keyboard lets it go: a text box saves, the
            // shortcut's recorder stops listening.
            self.shell.panel.makeFirstResponder(None);
            Shell::play_closing(&self.shell);
        }
    }

    /// Whether it consumed Esc: the welcome's keys overlay goes first, a
    /// choice's sheet over the settings too, then the way back from a
    /// page reached in place.
    pub fn escape(&self) -> bool {
        match self.shell.place.get() {
            Place::Welcome => self.shell.welcome.escape(),
            Place::Settings | Place::Page(_) => self.shell.settings.escape(),
            Place::Talk => false,
        }
    }

    /// On screen and not on its way back into the creature.
    pub fn is_visible(&self) -> bool {
        self.shell.panel.isVisible() && !self.shell.closing.get()
    }

    pub fn is_key(&self) -> bool {
        self.shell.panel.isKeyWindow()
    }

    /// The place shown: Talk, the welcome, or the page of the settings
    /// on view (`Place::Settings` before they have one).
    pub fn place(&self) -> Place {
        let shell = &self.shell;
        match shell.place.get() {
            Place::Settings => shell.settings.page().map_or(Place::Settings, Place::Page),
            other => other,
        }
    }

    /// Marks `place` in the nav as holding something new (an answer that
    /// came while another page was up), until it is shown.
    pub fn set_waiting(&self, place: Place, waiting: bool) {
        if place == Place::Talk {
            self.shell.nav.set_waiting(Page::Talk, waiting);
        }
    }

    /// Lets the clicks outside the case through to what is under the panel
    /// (its shadow and the room it keeps for its overshoot) and to the
    /// creature under its bottom edge: called each tick.
    pub fn follow_pointer(&self) {
        let shell = &self.shell;
        if !shell.panel.isVisible() {
            return;
        }
        let corner = shell.panel.frame().origin;
        let case = shell.case.frame();
        let at = cursor::location();
        let (x, y) = (at.x - corner.x, at.y - corner.y);
        let over_case = !shell.closing.get()
            && x >= case.origin.x
            && x <= case.origin.x + case.size.width
            && y >= case.origin.y
            && y <= case.origin.y + case.size.height;
        let passes = shell.panel.ignoresMouseEvents();
        // A drag that began on the case keeps the window until it ends.
        if !passes && NSEvent::pressedMouseButtons() != 0 {
            return;
        }
        if over_case == passes {
            shell.panel.setIgnoresMouseEvents(!over_case);
        }
    }

    pub fn set_shielded(&self, on: bool) {
        privacy::shield(&self.shell.panel, on);
    }

    /// The case on screen (its shadow and the room it keeps for its
    /// overshoot left out): what the welcome's peeks keep clear of.
    pub fn case_on_screen(&self) -> NSRect {
        let shell = &self.shell;
        let corner = shell.panel.frame().origin;
        let case = shell.case.frame();
        NSRect::new(
            NSPoint::new(corner.x + case.origin.x, corner.y + case.origin.y),
            case.size,
        )
    }

    /// The band's name, the close hint, the nav labels, the header's title.
    pub fn restring(&self, tr: &Tr) {
        self.shell.restring(tr);
        self.shell.restyle();
    }

    pub fn panel(&self) -> &NSWindow {
        &self.shell.panel
    }

    /// The habitat on screen changed (`habitat::set_current`): the window
    /// takes it, cross-fading when `fade` (its decor, forms, type and
    /// colours; the pages are drawn anew at their next render after a
    /// `restring`).
    pub fn take_habitat(&self, fade: bool) {
        self.shell.take_habitat(fade);
    }
}

/// What `examples/window_snapshot.rs` asks of the window.
impl DetailWindow {
    /// Draws the window in `appearance` rather than the system's.
    pub fn set_appearance(&self, appearance: Option<&NSAppearance>) {
        self.shell.panel.setAppearance(appearance);
        self.shell.restyle();
    }

    /// Lays the window out for a creature at `anchor` on a screen whose
    /// visible frame is `visible`, without showing it.
    pub fn present_at(&self, anchor: NSPoint, visible: NSRect) {
        self.shell.place_over(anchor, visible);
    }

    /// Shows `place`'s page without opening the window.
    pub fn present_place(&self, place: Place) {
        self.shell.show_place(place);
    }

    /// Draws the window `t` seconds into its opening, or open with `None`.
    pub fn show_opening_at(&self, t: Option<f64>) {
        let emergence = &habitat::current().emergence;
        let scale = t.map_or((1.0, 1.0), |t| opening::opening_at(emergence, t));
        self.shell.set_transform(scale);
    }

    /// Shows the sky at `phase` and keeps it, or follows the clock again
    /// with `None`.
    pub fn pin_sky(&self, phase: Option<SkyPhase>) {
        let palette = self.shell.palette();
        self.shell.sky.pin(phase, &palette);
        self.shell.band.paint(&palette, self.shell.sky.phase());
    }

    /// Marks where the creature's head is, over everything (snapshots of
    /// the opening), or takes the mark away.
    pub fn mark_creature(&self, shown: bool) {
        self.shell.mark_creature(shown);
    }

    /// The window's content: the case and its shadows.
    pub fn view(&self) -> &NSView {
        &self.shell.stage
    }
}

/// `view` drawn into a PNG, in sRGB so its pixels read as the tokens' hex.
pub fn png(view: &NSView) -> Option<Vec<u8>> {
    let area = view.bounds();
    view.displayIfNeeded();
    let drawn = view.bitmapImageRepForCachingDisplayInRect(area)?;
    view.cacheDisplayInRect_toBitmapImageRep(area, &drawn);
    let rep = drawn
        .bitmapImageRepByConvertingToColorSpace_renderingIntent(
            &NSColorSpace::sRGBColorSpace(),
            NSColorRenderingIntent::Default,
        )
        .unwrap_or(drawn);
    let no_options = NSDictionary::new();
    // SAFETY: PNG output takes an empty dictionary of properties.
    let bytes =
        unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &no_options) }?;
    Some(bytes.to_vec())
}

fn cg(frame: NSRect) -> CGRect {
    CGRect::new(
        CGPoint::new(frame.origin.x, frame.origin.y),
        CGSize::new(frame.size.width, frame.size.height),
    )
}

/// A view that only hosts layers.
fn layer_host(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSView> {
    let host = NSView::initWithFrame(NSView::alloc(mtm), frame);
    host.setWantsLayer(true);
    host
}

/// Clips the case's layer to the window's `corners`: round ones by its
/// corner radius (the jelly's), others by a mask of their pebble, laid out
/// for the layer's bounds as they are.
fn clip_case(layer: &CALayer, corners: Radii) {
    let radius = corners.0[0].0;
    if corners == Radii::uniform(radius) {
        // SAFETY: the case's layer is a live layer with no other mask.
        unsafe { layer.setMask(None) };
        layer.setCornerRadius(radius);
        layer.setMasksToBounds(true);
        return;
    }
    layer.setCornerRadius(0.0);
    layer.setMasksToBounds(false);
    let bounds = layer.bounds();
    let [tl, tr, br, bl] = corners.0;
    // A flipped view's layer turns its mask upside down: so do its corners.
    let corners = if layer.isGeometryFlipped() {
        Radii([bl, br, tr, tl], corners.1)
    } else {
        corners
    };
    let mask = CAShapeLayer::new();
    mask.setFrame(bounds);
    mask.setPath(Some(&pebble::path(bounds, corners)));
    // SAFETY: the mask is a new layer, not in any layer tree.
    unsafe { layer.setMask(Some(&mask)) };
}

impl Shell {
    fn new(mtm: MainThreadMarker, handlers: DetailHandlers) -> Shell {
        let habitat = habitat::current();
        let whole_frame = rect(0.0, 0.0, SIZE.width, SIZE.height);
        let panel = KeyPanel::new(mtm, whole_frame, Rc::clone(&handlers.escape));
        floating::dress(&panel, FloatStyle::Detail);
        let watch = WindowWatch::watch(&panel, Rc::clone(&handlers.resigned));

        let stage = layer_host(mtm, whole_frame);
        panel.setContentView(Some(&stage));
        let whole = layer_host(mtm, stage.bounds());
        stage.addSubview(&whole);
        let halo = layer_host(mtm, whole.bounds());
        whole.addSubview(&halo);
        let step = CAShapeLayer::new();
        if let Some(layer) = halo.layer() {
            layer.addSublayer(&step);
        }
        let case = TopDownView::new(mtm, whole_frame);
        case.setWantsLayer(true);
        if let Some(layer) = case.layer() {
            clip_case(&layer, space::window_corners());
        }
        whole.addSubview(&case);

        let entries = flow::entries();
        let l = layout(SIZE, flow::shows_nav(&entries));
        // Tab goes from the nav to the page, as they lie.
        panel.setAutorecalculatesKeyViewLoop(true);
        let sky = Sky::new(mtm, case.bounds());
        case.addSubview(&sky.view);
        let decor = DecorLayers::new(mtm, case.bounds(), habitat.decor);
        case.addSubview(&decor.view);
        let ground = Ground::new(mtm, ground_frame(&l));
        case.addSubview(&ground.view);
        // The reeds stand on the ground's edge, behind the nav and the
        // sheet, so they never cross a control.
        case.addSubview(&decor.front);

        let sheet = Pebble::new(
            mtm,
            l.sheet,
            PebbleSize::L,
            Variant::A,
            Token::Paper,
            Elevation::Sheet,
        );
        case.addSubview(&sheet);
        let sheet_inner = TopDownView::new(mtm, sheet.bounds());
        sheet.addSubview(&sheet_inner);
        sheet_inner.setWantsLayer(true);
        if let Some(layer) = sheet_inner.layer() {
            // SAFETY: a fresh shape layer, owned by the view's layer from now on.
            unsafe { layer.setMask(Some(&CAShapeLayer::new())) };
        }
        let nav = Nav::new(mtm, l.nav);
        sheet_inner.addSubview(nav.view());
        let hairline = NSView::initWithFrame(NSView::alloc(mtm), l.nav);
        hairline.setWantsLayer(true);
        sheet_inner.addSubview(&hairline);
        let header = Header::new(mtm, rect(0.0, 0.0, 10.0, header::HEIGHT));
        sheet_inner.addSubview(header.view());
        let content = TopDownView::new(mtm, rect(0.0, PAGE_TOP, l.sheet.size.width, 100.0));
        sheet_inner.addSubview(&content);
        let settings = SettingsPage::new(mtm, rect(0.0, 0.0, l.sheet.size.width, 100.0));
        content.addSubview(settings.view());
        let talk = TalkPage::new(
            mtm,
            rect(0.0, 0.0, l.sheet.size.width, 100.0),
            handlers.talk,
        );
        content.addSubview(talk.view());
        let welcome = WelcomePage::new(
            mtm,
            rect(0.0, 0.0, l.sheet.size.width, 100.0),
            WelcomeHandlers {
                act: Rc::new(|_| {}),
            },
        );
        content.addSubview(welcome.view());

        let band = Band::new(mtm, l.band, Rc::clone(&handlers.close));
        case.addSubview(band.view());

        let shell = Shell {
            mtm,
            panel,
            _watch: watch,
            stage,
            whole,
            halo,
            step,
            case,
            sky,
            decor: RefCell::new(decor),
            ground,
            band,
            nav,
            sheet,
            sheet_inner,
            hairline,
            header,
            content,
            settings,
            talk,
            welcome,
            lowered: Cell::new(false),
            place: Cell::new(entries.first().copied().unwrap_or(Place::Settings)),
            entries: RefCell::new(entries),
            talk_title: RefCell::new(String::new()),
            name: RefCell::new(String::new()),
            anchor: Cell::new(NSPoint::new(SIZE.width / 2.0, -10.0)),
            motion: Cell::new(0),
            closing: Cell::new(false),
            timer: RefCell::new(None),
            mark: RefCell::new(None),
        };
        // `arrange` lays out again only when the case changes size, and the
        // case is born at its full size: lay it out once here.
        shell.layout();
        shell
    }

    fn palette(&self) -> Palette {
        palette::for_view(&self.case)
    }

    fn nav_shown(&self) -> bool {
        flow::shows_nav(&self.entries.borrow())
    }

    /// Follows the palette (theme, light and dark) and Reduce Motion.
    fn watch(shell: &Rc<Shell>) {
        let weak = Rc::downgrade(shell);
        palette::on_change(shell.mtm, move || match weak.upgrade() {
            Some(shell) => {
                shell.restyle();
                true
            }
            None => false,
        });
        let weak = Rc::downgrade(shell);
        motion::on_change(shell.mtm, move |_| match weak.upgrade() {
            Some(shell) => {
                shell.decor.borrow().animate();
                shell.ground.animate();
                shell.band.animate();
                true
            }
            None => false,
        });
    }

    /// The texts in `tr`'s language: the name on the sky, the close hint,
    /// the nav's name and Talk's title.
    fn restring(&self, tr: &Tr) {
        self.name.replace(tr.name().to_string());
        self.band.set_close_hint(tr.get("core.detail.close"));
        self.nav.set_label(tr.get("core.detail.nav"));
        self.nav
            .set_waiting_words(tr.get("core.detail.nav_waiting"));
        self.talk_title
            .replace(tr.with(Group::Talk.title_key(), &[]));
        self.show_place(self.place.get());
    }

    /// Whether `view` or a view in it has the keyboard.
    fn has_keyboard(&self, view: &NSView) -> bool {
        self.panel
            .firstResponder()
            .and_then(|first| first.downcast::<NSView>().ok())
            .is_some_and(|first| first.isDescendantOf(view))
    }

    /// The nav picked `page`: Talk, or a page of the settings, shown at
    /// once. Talk takes the keyboard to its field unless the nav has it
    /// (the arrows walking through).
    fn pick(&self, page: Page) {
        if page == Page::Talk {
            if !self.entries.borrow().contains(&Place::Talk) {
                return;
            }
            let walking = self.nav.has_focus();
            self.show_place(Place::Talk);
            if !walking {
                self.talk.focus();
            }
        } else {
            self.show_place(Place::Page(page));
        }
    }

    /// The nav's groups (Talk first while it is a place) and its page on
    /// view, from the settings' pages.
    fn refresh_nav(&self) {
        let entries = self.entries.borrow().clone();
        let mut groups = Vec::new();
        if entries.contains(&Place::Talk) {
            let title = self.talk_title.borrow().clone();
            groups.push(Titled {
                nav: NavGroup {
                    group: Group::Talk,
                    pages: vec![Page::Talk],
                },
                title: title.clone(),
                pages: vec![title],
            });
        }
        for item in self.settings.nav() {
            groups.push(Titled {
                nav: NavGroup {
                    group: item.group,
                    pages: item.pages.iter().map(|(page, _)| *page).collect(),
                },
                title: item.title,
                pages: item.pages.into_iter().map(|(_, title)| title).collect(),
            });
        }
        self.nav.set_groups(groups);
        let at = match self.place.get() {
            Place::Talk => Some(Page::Talk),
            _ => self.settings.page(),
        };
        if let Some(at) = at {
            self.nav.select(at);
        }
    }

    /// Shows `place`'s page (a page of the settings at once, at its top)
    /// and, over Talk, its title.
    fn show_place(&self, place: Place) {
        let place = match place {
            Place::Page(Page::Talk) => Place::Talk,
            Place::Page(page) => {
                self.settings.select_page(page);
                Place::Settings
            }
            other => other,
        };
        self.place.set(place);
        if place == Place::Talk {
            // What waited there is seen now.
            self.nav.set_waiting(Page::Talk, false);
        }
        let title = if place == Place::Talk {
            self.talk_title.borrow().clone()
        } else {
            String::new()
        };
        self.header.show(&title, None, &self.palette());
        let header = flow::has_header(place);
        // On the sky, the creature's name: the pages bring their own
        // headings, the nav its groups.
        self.band.set_name(&self.name.borrow());
        self.band.paint(&self.palette(), self.sky.phase());
        let had = !self.header.view().isHidden();
        self.header.view().setHidden(!header);
        // A page that goes lets the keyboard go first. Hidden with it,
        // AppKit hands it to the next view that takes one, and during a
        // click (the nav's) that is the first text box of the page shown:
        // from Talk's field to the name's box on Looks, which then held
        // the page's renders back as if the user were typing in it.
        let going = [
            (self.settings.view(), Place::Settings),
            (self.talk.view(), Place::Talk),
            (self.welcome.view(), Place::Welcome),
        ];
        if going
            .iter()
            .any(|(view, of)| *of != place && self.has_keyboard(view))
        {
            self.panel.makeFirstResponder(None);
        }
        self.settings.view().setHidden(place != Place::Settings);
        self.talk.view().setHidden(place != Place::Talk);
        self.welcome.view().setHidden(place != Place::Welcome);
        let nav = self.nav_shown() && place != Place::Welcome;
        let nav_was = !self.nav.view().isHidden();
        self.nav.view().setHidden(!nav);
        self.hairline.setHidden(!nav);
        if had != header || nav != nav_was {
            // The page moves up to the sheet's top, or back under the
            // header; across the sheet, or beside the nav.
            self.layout();
        }
        self.refresh_nav();
    }

    /// Follows the hour while the window is open: the sky now, at once,
    /// then a check a minute (the timer stops when the window closes).
    fn start_clock(shell: &Rc<Shell>) {
        let palette = shell.palette();
        if shell.sky.catch_up(&palette) {
            shell.band.paint(&palette, shell.sky.phase());
        }
        if shell.timer.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(shell);
        let check = RcBlock::new(move |_timer: NonNull<NSTimer>| {
            if let Some(shell) = weak.upgrade() {
                let palette = shell.palette();
                if shell.sky.follow_clock(&palette) {
                    shell.band.paint(&palette, shell.sky.phase());
                }
            }
        });
        // SAFETY: the block reaches the shell only weakly, on the main thread.
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_repeats_block(SKY_CHECK, true, &check)
        };
        timer.setTolerance(SKY_TOLERANCE);
        shell.timer.replace(Some(timer));
    }

    fn stop_clock(&self) {
        if let Some(timer) = self.timer.take() {
            timer.invalidate();
        }
    }

    /// Recolors everything from the palette now.
    fn restyle(&self) {
        let colors = self.palette();
        self.sky.paint(&colors);
        self.decor.borrow().paint(&colors);
        self.ground.paint(&colors);
        self.band.paint(&colors, self.sky.phase());
        self.header.paint(&colors);
        if let Some(layer) = self.hairline.layer() {
            let paper2 = colors.cg(Token::Paper2);
            skin::quietly(|| layer.setBackgroundColor(Some(&paper2)));
        }
        let cast = colors.cg(Token::Cast);
        skin::quietly(|| {
            self.step.setFillColor(Some(&cast));
            if let Some(halo) = self.halo.layer() {
                halo.setShadowColor(Some(&cast));
            }
        });
        redraw(&self.case);
    }

    /// The case fitted to `visible` (a screen's visible frame), above the
    /// creature's head at `anchor`, laid out.
    fn place_over(&self, anchor: NSPoint, visible: NSRect) {
        let inner = NSRect::new(
            NSPoint::new(
                visible.origin.x + SCREEN_MARGIN,
                visible.origin.y + SCREEN_MARGIN,
            ),
            NSSize::new(
                (visible.size.width - 2.0 * SCREEN_MARGIN).max(0.0),
                (visible.size.height - 2.0 * SCREEN_MARGIN).max(0.0),
            ),
        );
        let fitted = NSSize::new(
            SIZE.width.min(inner.size.width).max(layout::MIN_SIZE.width),
            SIZE.height
                .min(inner.size.height)
                .max(layout::MIN_SIZE.height),
        );
        let placement = opening::place(fitted, anchor, inner, &habitat::current().emergence);
        self.arrange(&placement);
    }

    fn arrange(&self, placement: &Placement) {
        self.panel.setFrame_display(placement.panel, false);
        let size = placement.panel.size;
        let bounds = rect(0.0, 0.0, size.width, size.height);
        self.stage.setFrame(bounds);
        self.whole.setFrame(bounds);
        self.halo.setFrame(bounds);
        self.anchor.set(placement.anchor);
        let case = placement.case;
        let resized = self.case.frame().size != case.size;
        self.case.setFrame(case);
        self.shape_case(case);
        skin::quietly(|| {
            if let Some(layer) = self.whole.layer() {
                layer.setTransform(identity());
            }
        });
        if resized {
            self.layout();
        }
    }

    /// The case's frame `case` in the habitat's forms: its corners, its
    /// crisp step and its halo.
    fn shape_case(&self, case: NSRect) {
        let corners = space::window_corners();
        skin::quietly(|| {
            if let Some(layer) = self.case.layer() {
                clip_case(&layer, corners);
            }
            let mut under = cg(case);
            under.origin.y -= shadow::offset();
            self.step.setPath(Some(&pebble::path(under, corners)));
            if let Some(halo) = self.halo.layer() {
                halo.setShadowPath(Some(&pebble::path(cg(case), corners)));
                halo.setShadowOpacity(shadow::HALO_OPACITY as f32);
                halo.setShadowRadius(shadow::HALO_BLUR / 2.0);
                halo.setShadowOffset(CGSize::new(0.0, -shadow::HALO_OFFSET));
            }
        });
    }

    /// The habitat on screen changed: the window cross-fades into it, its
    /// decor, forms and colours made anew.
    fn take_habitat(&self, fade: bool) {
        if fade {
            motion::crossfade(&self.stage, motion::HABITAT_FADE);
        }
        self.decor
            .borrow_mut()
            .set_decor(crate::ui::design::habitat::current().decor);
        self.shape_case(self.case.frame());
        self.ground.layout();
        self.layout();
        self.restyle();
        self.nav.retake();
    }

    /// Lays the case's parts out for its size.
    fn layout(&self) {
        let size = self.case.frame().size;
        let nav_shown = self.nav_shown() && self.place.get() != Place::Welcome;
        let l = layout(size, nav_shown);
        let bounds = rect(0.0, 0.0, size.width, size.height);
        self.sky.view.setFrame(bounds);
        self.sky.layout();
        self.decor.borrow().view.setFrame(bounds);
        self.ground.view.setFrame(ground_frame(&l));
        self.ground.layout();
        // The bubbles rise from the pond left of the sheet, in the margin.
        let (pond, ceiling) = ((0.0, l.sheet.origin.x), l.sheet.origin.y);
        self.decor.borrow().layout(l.ground.origin.y, pond, ceiling);
        self.sheet.setFrame(l.sheet);
        let sheet_size = l.sheet.size;
        self.sheet_inner
            .setFrame(rect(0.0, 0.0, sheet_size.width, sheet_size.height));
        self.clip_to_sheet();
        self.nav.set_frame(l.nav);
        self.hairline.setFrame(rect(
            l.nav.size.width,
            0.0,
            layout::HAIRLINE,
            sheet_size.height,
        ));
        let page = l.page;
        let header_width = (page.size.width - 2.0 * space::PAGE_SIDE).max(0.0);
        self.header.view().setFrame(rect(
            page.origin.x + space::PAGE_SIDE,
            HEADER_TOP,
            header_width,
            header::HEIGHT,
        ));
        self.header.layout();
        let page_top = if flow::has_header(self.place.get()) {
            PAGE_TOP
        } else {
            0.0
        };
        let page_height = (sheet_size.height - page_top).max(0.0);
        self.content
            .setFrame(rect(page.origin.x, page_top, page.size.width, page_height));
        self.settings
            .set_frame(rect(0.0, 0.0, page.size.width, page_height));
        self.talk
            .set_frame(rect(0.0, 0.0, page.size.width, page_height));
        self.welcome
            .set_frame(rect(0.0, 0.0, page.size.width, page_height));
        self.band.view().setFrame(l.band);
        self.band.layout();
    }

    /// Clips what the sheet holds to the sheet's own shape, so a page
    /// scrolled under its bottom edge goes under the round corners rather
    /// than a straight cut.
    fn clip_to_sheet(&self) {
        let Some(layer) = self.sheet_inner.layer() else {
            return;
        };
        let Some(mask) = layer.mask() else {
            return;
        };
        let Ok(mask) = mask.downcast::<CAShapeLayer>() else {
            return;
        };
        let bounds = layer.bounds();
        let sheet = Radii::of(PebbleSize::L, Variant::A);
        let [tl, tr, br, bl] = sheet.0;
        // A flipped view's layer turns its mask upside down: so do its corners.
        let radii = if layer.isGeometryFlipped() {
            Radii([bl, br, tr, tl], sheet.1)
        } else {
            Radii([tl, tr, br, bl], sheet.1)
        };
        skin::quietly(|| {
            mask.setFrame(bounds);
            mask.setPath(Some(&pebble::path(bounds, radii)));
        });
    }

    /// The visible frame of the display showing `point`, else the first.
    fn visible_at(&self, point: NSPoint) -> NSRect {
        let screens = NSScreen::screens(self.mtm);
        let inside = |frame: NSRect| {
            point.x >= frame.origin.x
                && point.x < frame.origin.x + frame.size.width
                && point.y >= frame.origin.y
                && point.y < frame.origin.y + frame.size.height
        };
        let showing = screens.iter().find(|screen| inside(screen.frame()));
        showing
            .or_else(|| screens.iter().next())
            .map_or(rect(0.0, 0.0, 1440.0, 900.0), |screen| {
                screen.visibleFrame()
            })
    }

    fn set_transform(&self, scale: (f64, f64)) {
        if let Some(layer) = self.whole.layer() {
            let emergence = &habitat::current().emergence;
            let transform = opening::emerging(emergence, scale, self.anchor.get(), pivot(&layer));
            skin::quietly(|| layer.setTransform(transform));
        }
    }

    /// Stretches the window out of the creature, or fades it in.
    fn play_opening(&self) {
        self.motion.set(self.motion.get() + 1);
        let Some(layer) = self.whole.layer() else {
            return;
        };
        layer.removeAllAnimations();
        if motion::reduced() {
            skin::quietly(|| {
                layer.setTransform(identity());
                layer.setOpacity(0.0);
            });
            fade(&layer, 1.0, None);
            return;
        }
        skin::quietly(|| layer.setOpacity(1.0));
        let frames = opening::opening(&habitat::current().emergence);
        self.play(&layer, &frames, None);
    }

    /// Back into the creature (or a fade), then the panel goes.
    fn play_closing(shell: &Rc<Shell>) {
        let generation = shell.motion.get() + 1;
        shell.motion.set(generation);
        shell.closing.set(true);
        let Some(layer) = shell.whole.layer() else {
            shell.panel.orderOut(None);
            return;
        };
        let weak = Rc::downgrade(shell);
        let done: Box<dyn Fn()> = Box::new(move || {
            let Some(shell) = weak.upgrade() else {
                return;
            };
            // Opened again meanwhile: it stays.
            if shell.motion.get() != generation {
                return;
            }
            shell.panel.orderOut(None);
            shell.closing.set(false);
            shell.stop_clock();
            if let Some(layer) = shell.whole.layer() {
                skin::quietly(|| {
                    layer.removeAllAnimations();
                    layer.setTransform(identity());
                    layer.setOpacity(1.0);
                });
            }
        });
        if motion::reduced() {
            fade(&layer, 0.0, Some(done));
            return;
        }
        let frames = opening::closing(&habitat::current().emergence);
        shell.play(&layer, &frames, Some(done));
    }

    /// Plays `frames` (width and height scales, 60 a second) on `layer`,
    /// about the creature's head, then runs `done`.
    fn play(&self, layer: &CALayer, frames: &[(f64, f64)], done: Option<Box<dyn Fn()>>) {
        let anchor = self.anchor.get();
        let pivot = pivot(layer);
        let emergence = &habitat::current().emergence;
        let values: Vec<Retained<NSValue>> = frames
            .iter()
            // SAFETY: a plain struct boxed in an NSValue.
            .map(|scale| unsafe {
                NSValue::valueWithCATransform3D(opening::emerging(emergence, *scale, anchor, pivot))
            })
            .collect();
        let last = frames.last().copied().unwrap_or((1.0, 1.0));
        let animation =
            CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("transform")));
        let values = scenery::any(NSArray::from_retained_slice(&values));
        // SAFETY: an array of NSValue-wrapped transforms, as the key path expects.
        unsafe { animation.setValues(Some(&values)) };
        animation.setDuration(frames.len().saturating_sub(1) as f64 / opening::FRAME_RATE);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        if let Some(done) = done {
            let block = RcBlock::new(done);
            // SAFETY: the block runs once on the main thread, when the animation ends.
            unsafe { CATransaction::setCompletionBlock(Some(&block)) };
        }
        layer.setTransform(opening::emerging(emergence, last, anchor, pivot));
        layer.addAnimation_forKey(&animation, Some(&NSString::from_str("emerge")));
        CATransaction::commit();
    }

    fn mark_creature(&self, shown: bool) {
        if let Some(old) = self.mark.take() {
            old.removeFromSuperview();
        }
        if !shown {
            return;
        }
        let colors = self.palette();
        let anchor = self.anchor.get();
        let size = 22.0;
        let mark = TopDownView::new(
            self.mtm,
            rect(anchor.x - size / 2.0, anchor.y - size, size, size),
        );
        mark.setWantsLayer(true);
        if let Some(layer) = mark.layer() {
            let ring = CAShapeLayer::new();
            let bounds = CGRect::new(CGPoint::new(2.0, 2.0), CGSize::new(size - 4.0, size - 4.0));
            ring.setPath(Some(&pebble::path(
                bounds,
                Radii::uniform(size / 2.0 - 2.0),
            )));
            ring.setFillColor(Some(&colors.cg(Token::Moss)));
            ring.setStrokeColor(Some(&colors.cg(Token::Ink)));
            ring.setLineWidth(2.0);
            layer.addSublayer(&ring);
        }
        self.stage.addSubview(&mark);
        self.mark.replace(Some(mark));
    }
}

/// The ground's view: from its bank's top to the case's bottom.
fn ground_frame(l: &Layout) -> NSRect {
    rect(
        0.0,
        l.ground.origin.y - hill(),
        l.size.width,
        l.ground.size.height + hill(),
    )
}

/// Where Core Animation scales `layer` about, in its superlayer's points:
/// its position, where its anchor point sits.
fn pivot(layer: &CALayer) -> NSPoint {
    let position = layer.position();
    NSPoint::new(position.x, position.y)
}

fn identity() -> CATransform3D {
    opening::transform((1.0, 1.0), NSPoint::new(0.0, 0.0), NSPoint::new(0.0, 0.0))
}

/// Fades `layer` to `opacity` in the Reduce Motion fade, then runs `done`.
fn fade(layer: &CALayer, opacity: f64, done: Option<Box<dyn Fn()>>) {
    let animation = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    // SAFETY: NSNumber is a valid value for a scalar key path.
    unsafe {
        animation.setFromValue(Some(&NSNumber::new_f64(f64::from(layer.opacity()))));
        animation.setToValue(Some(&NSNumber::new_f64(opacity)));
    }
    animation.setDuration(REDUCED_FADE);
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    if let Some(done) = done {
        let block = RcBlock::new(done);
        // SAFETY: the block runs once on the main thread, when the fade ends.
        unsafe { CATransaction::setCompletionBlock(Some(&block)) };
    }
    layer.setOpacity(opacity as f32);
    layer.addAnimation_forKey(&animation, Some(&NSString::from_str("fade")));
    CATransaction::commit();
}

/// Has `view` and everything in it drawn again.
fn redraw(view: &NSView) {
    view.setNeedsDisplay(true);
    for subview in view.subviews().iter() {
        redraw(&subview);
    }
}

#[cfg(test)]
mod tests {
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    use super::{SCREEN_MARGIN, SIZE, ground_frame};
    use crate::ui::design::habitat;
    use crate::ui::terrarium::layout::{hill, layout};
    use crate::ui::terrarium::opening;

    #[test]
    fn the_case_is_its_fixed_size_above_the_head_on_a_roomy_screen() {
        let visible = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 944.0));
        let head = NSPoint::new(700.0, 150.0);
        let inner = NSRect::new(
            NSPoint::new(SCREEN_MARGIN, SCREEN_MARGIN),
            NSSize::new(1512.0 - 2.0 * SCREEN_MARGIN, 944.0 - 2.0 * SCREEN_MARGIN),
        );
        let placed = opening::place(SIZE, head, inner, &habitat::current().emergence);
        assert_eq!(placed.case.size, SIZE);
        // The case sits above the head, inside the screen.
        let case_bottom = placed.panel.origin.y + placed.case.origin.y;
        assert!(case_bottom > head.y);
        assert!(case_bottom + SIZE.height <= visible.size.height);
    }

    #[test]
    fn the_ground_view_reaches_up_to_its_hill() {
        let l = layout(SIZE, false);
        let ground = ground_frame(&l);
        assert_eq!(ground.origin.y, l.ground.origin.y - hill());
        assert_eq!(ground.origin.y + ground.size.height, SIZE.height);
    }
}
