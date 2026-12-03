//! The colors a window is drawn in: the habitat's theme the creature wears,
//! in the light or dark of the system (or of the view's own appearance).
//!
//! Views keep a [`Token`], never a color, and resolve it when they draw, so a
//! theme or appearance change only needs them to draw again: [`on_change`]
//! tells them.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSApplication, NSColor, NSView,
};
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::CGColor;
use objc2_foundation::NSArray;

use super::color::Rgb;
use super::habitat::{self, Habitat};
use super::sky::SkyPhase;

/// Every color of a theme in one mode (docs/design.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tokens {
    /// Sheets, pebbles, the input in light.
    pub paper: Rgb,
    /// Nav pebbles, inline code, work steps.
    pub paper2: Rgb,
    pub ink: Rgb,
    pub ink2: Rgb,
    /// Placeholders.
    pub hint: Rgb,
    /// The selected nav entry, the primary button, my messages.
    pub accent: Rgb,
    pub onaccent: Rgb,
    /// The shadow under accent pebbles.
    pub accentcast: Rgb,
    /// Hot counters, the live pulse, the focus ring.
    pub loop_: Rgb,
    pub loopink: Rgb,
    /// Quick-action seeds and reeds.
    pub moss: Rgb,
    pub moss2: Rgb,
    pub onmoss: Rgb,
    /// The ground band.
    pub soil: Rgb,
    /// The shadow under pebbles on the ground.
    pub soilcast: Rgb,
    /// The input on the ground.
    pub field: Rgb,
    /// The 2 pt rim of the input in dark.
    pub rim: Rgb,
    /// The shadow under pebbles on paper or sky.
    pub cast: Rgb,
    pub bubble: Rgb,
    /// Errors, with `paper` text on them.
    pub error: Rgb,
    /// The sky's three bands, top to bottom, per [`SkyPhase`].
    pub sky: [[Rgb; 3]; 4],
    /// What lies on the sky, per [`SkyPhase`]: `soil` and `soilcast` above
    /// are the day's.
    pub phased: [Phased; 4],
}

/// The colors that follow the sky's phase, kept apart from its lowest band
/// (docs/design.md): the ground, the shadow on it, the shadow on the sky.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phased {
    pub soil: Rgb,
    pub soilcast: Rgb,
    pub skycast: Rgb,
}

/// A theme of a habitat, in both modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeTokens {
    pub name: &'static str,
    pub light: Tokens,
    pub dark: Tokens,
}

/// A color role, resolved against a [`Palette`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    Paper,
    Paper2,
    Ink,
    Ink2,
    Hint,
    Accent,
    OnAccent,
    AccentCast,
    /// What is selected or on (a chosen segment, a switch turned on):
    /// `accent` in light, the light theme's deep `accent` in dark, never a
    /// light fill on a dark page.
    Chosen,
    /// Text and a switch's knob on `chosen`.
    OnChosen,
    /// The shadow under `chosen`.
    ChosenCast,
    Loop,
    LoopInk,
    Moss,
    Moss2,
    OnMoss,
    Soil,
    SoilCast,
    Field,
    Rim,
    Cast,
    /// The shadow under what sits on the sky (nav, source pebbles, the
    /// sheet): `cast`, darker at night where `cast` would glow.
    SkyCast,
    Bubble,
    Error,
    /// What waits on the user (a permission not given yet): amber in every
    /// habitat, so it never reads as the green of all is well.
    Waiting,
    /// The edge and text on `waiting`.
    WaitingInk,
    /// `ink2` without its tint: a neutral grey as light, for what is off.
    Neutral,
    /// Behind text selected with the mouse (a turn of the Talk place):
    /// `paper2` tinted toward `accent`, as far as `ink` on it keeps 4.5:1
    /// ([`selection`]); the text keeps its `ink`, never a light fill
    /// turned over.
    Selection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Light,
    Dark,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Light, Mode::Dark];

    /// The light or dark of an AppKit appearance.
    pub fn of(appearance: &NSAppearance) -> Mode {
        // SAFETY: AppKit's appearance-name constants are immutable statics.
        let (aqua, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
        let names = NSArray::from_slice(&[aqua, dark]);
        match appearance.bestMatchFromAppearancesWithNames(&names) {
            Some(name) if &*name == dark => Mode::Dark,
            _ => Mode::Light,
        }
    }

    /// The AppKit appearance to force on a view drawn in this mode.
    pub fn appearance(self) -> Option<Retained<NSAppearance>> {
        // SAFETY: AppKit's appearance-name constants are immutable statics.
        let name = unsafe {
            match self {
                Mode::Light => NSAppearanceNameAqua,
                Mode::Dark => NSAppearanceNameDarkAqua,
            }
        };
        NSAppearance::appearanceNamed(name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }
}

/// A theme of a habitat in one mode: what every color resolves against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub habitat: &'static Habitat,
    /// Index in the habitat's themes.
    pub theme: usize,
    pub mode: Mode,
    /// The sky's phase the window shows: the ground and the shadows on the
    /// sky follow it.
    pub phase: SkyPhase,
}

impl Palette {
    pub fn new(habitat: &'static Habitat, theme: usize, mode: Mode) -> Self {
        Self {
            habitat,
            theme: theme.min(habitat.themes.len() - 1),
            mode,
            phase: PHASE.get(),
        }
    }

    /// The same palette under the sky at `phase`.
    pub fn at(self, phase: SkyPhase) -> Self {
        Self { phase, ..self }
    }

    pub fn theme_name(&self) -> &'static str {
        self.habitat.themes[self.theme].name
    }

    pub fn tokens(&self) -> &'static Tokens {
        let theme = &self.habitat.themes[self.theme];
        match self.mode {
            Mode::Light => &theme.light,
            Mode::Dark => &theme.dark,
        }
    }

    pub fn rgb(&self, token: Token) -> Rgb {
        let t = self.tokens();
        // Increase contrast (System Settings › Accessibility › Display): the
        // quiet inks come close to the ink, the rims darker.
        let more = more_contrast();
        match token {
            Token::Paper => t.paper,
            Token::Paper2 => t.paper2,
            Token::Ink => t.ink,
            Token::Ink2 if more => t.ink2.mix(t.ink, 0.6),
            Token::Ink2 => t.ink2,
            Token::Hint if more => t.hint.mix(t.ink, 0.55),
            Token::Hint => t.hint,
            Token::Rim if more => t.rim.mix(t.ink, 0.5),
            Token::Accent => t.accent,
            Token::OnAccent => t.onaccent,
            Token::AccentCast => t.accentcast,
            Token::Chosen => self.habitat.themes[self.theme].light.accent,
            Token::OnChosen => self.habitat.themes[self.theme].light.onaccent,
            Token::ChosenCast => match self.mode {
                Mode::Light => t.accentcast,
                Mode::Dark => t.cast,
            },
            Token::Loop => t.loop_,
            Token::LoopInk => t.loopink,
            Token::Moss => t.moss,
            Token::Moss2 => t.moss2,
            Token::OnMoss => t.onmoss,
            Token::Soil => t.phased[self.phase as usize].soil,
            Token::SoilCast => t.phased[self.phase as usize].soilcast,
            Token::Field => t.field,
            Token::Rim => t.rim,
            Token::Cast => t.cast,
            Token::SkyCast => t.phased[self.phase as usize].skycast,
            Token::Bubble => t.bubble,
            Token::Error => t.error,
            Token::Waiting => match self.mode {
                Mode::Light => Rgb::hex(0xEDB532),
                Mode::Dark => Rgb::hex(0xF2C55C),
            },
            Token::WaitingInk => match self.mode {
                Mode::Light => Rgb::hex(0x6B4A00),
                Mode::Dark => Rgb::hex(0x4A3A00),
            },
            Token::Selection => selection(t),
            Token::Neutral => {
                let ink2 = self.rgb(Token::Ink2);
                let grey = ((u16::from(ink2.r) + u16::from(ink2.g) + u16::from(ink2.b)) / 3) as u8;
                Rgb {
                    r: grey,
                    g: grey,
                    b: grey,
                }
            }
        }
    }

    pub fn ns(&self, token: Token) -> Retained<NSColor> {
        self.rgb(token).ns()
    }

    pub fn cg(&self, token: Token) -> CFRetained<CGColor> {
        self.rgb(token).cg()
    }

    /// The sky's bands at `phase`, top to bottom.
    pub fn sky(&self, phase: SkyPhase) -> [Rgb; 3] {
        self.tokens().sky[phase as usize]
    }

    /// Text drawn straight on the sky's top band at `phase`: `ink2` where
    /// it reads, else `ink` or `paper`, whichever stands out more (`paper`
    /// on the light night sky).
    pub fn on_sky(&self, phase: SkyPhase) -> Rgb {
        let band = self.sky(phase)[0];
        let t = self.tokens();
        if t.ink2.contrast(band) >= 4.5 {
            t.ink2
        } else if t.ink.contrast(band) >= t.paper.contrast(band) {
            t.ink
        } else {
            t.paper
        }
    }
}

/// How far a selection tints `paper2` toward `accent` at most.
const SELECTION_TINT: f64 = 0.4;

/// What lies behind selected text in `t`: `paper2` tinted toward `accent`
/// as far as [`SELECTION_TINT`], less where `ink` on it would fall under
/// 4.5:1. Pure.
pub fn selection(t: &Tokens) -> Rgb {
    let mut tint = SELECTION_TINT;
    loop {
        let fill = t.paper2.mix(t.accent, tint);
        if tint <= 0.0 || t.ink.contrast(fill) >= 4.5 {
            return fill;
        }
        tint -= 0.05;
    }
}

/// Whether the system asks for more contrast (Increase contrast), read once
/// until it changes; [`force_contrast`] for snapshots and tests.
pub fn more_contrast() -> bool {
    if let Some(forced) = CONTRAST_FORCED.get() {
        return forced;
    }
    if let Some(known) = CONTRAST.get() {
        return known;
    }
    let now =
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldIncreaseContrast();
    CONTRAST.set(Some(now));
    now
}

/// Forces Increase contrast on or off (a snapshot), or gives it back to the
/// system with `None`; the listeners hear of it.
pub fn force_contrast(more: Option<bool>) {
    if CONTRAST_FORCED.replace(more) != more {
        notify();
    }
}

/// The display options changed: Increase contrast is read again, and the
/// listeners hear of it.
pub fn contrast_changed() {
    CONTRAST.set(None);
    notify();
}

thread_local! {
    static CONTRAST: Cell<Option<bool>> = const { Cell::new(None) };
    static CONTRAST_FORCED: Cell<Option<bool>> = const { Cell::new(None) };
    /// The theme the creature wears, as an index in its habitat's themes.
    static THEME: Cell<usize> = const { Cell::new(0) };
    /// The sky's phase in the window (day until it says).
    static PHASE: Cell<SkyPhase> = const { Cell::new(SkyPhase::Day) };
    static LISTENERS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
    /// How many listeners make the next addition sweep out the gone ones.
    static SWEEP_AT: Cell<usize> = const { Cell::new(SWEEP_FROM) };
}

/// The palette of the app's own appearance.
pub fn current(mtm: MainThreadMarker) -> Palette {
    let mode = Mode::of(&NSApplication::sharedApplication(mtm).effectiveAppearance());
    Palette::new(habitat::current(), THEME.get(), mode)
}

/// The creature's theme in `mode`.
pub fn worn(mode: Mode) -> Palette {
    Palette::new(habitat::current(), THEME.get(), mode)
}

/// The palette `view` is drawn in: the creature's theme, in the view's own
/// appearance (a window or a snapshot can force one).
pub fn for_view(view: &NSView) -> Palette {
    let mode = Mode::of(&view.effectiveAppearance());
    Palette::new(habitat::current(), THEME.get(), mode)
}

/// Wears the habitat's theme called `name` (as the creature's menu names
/// it, or a colour variant's id: any case, `_` for a space); a theme it
/// does not have, e.g. one made from a photo, falls back to the first.
/// Listeners hear of it when it changes.
pub fn set_theme(name: &str) {
    let name = name.replace('_', " ");
    let index = habitat::current()
        .themes
        .iter()
        .position(|theme| theme.name.eq_ignore_ascii_case(&name))
        .unwrap_or(0);
    if THEME.replace(index) != index {
        notify();
    }
}

/// Follows the window's sky to `phase`; listeners hear of it when it
/// changes, as the ground and the shadows on the sky change with it.
pub fn set_phase(phase: SkyPhase) {
    if PHASE.replace(phase) != phase {
        notify();
    }
}

/// A palette listener, and for a view's whether the view still lives (so a
/// gone view's listener goes before the next change).
struct Listener {
    run: Box<dyn Fn() -> bool>,
    alive: Option<Box<dyn Fn() -> bool>>,
}

/// The listeners kept before the first sweep.
const SWEEP_FROM: usize = 256;

/// Runs `listener` after each theme or appearance change, for as long as it
/// returns true: a view's listener holds it weakly and returns false once
/// it is gone. Main thread only, as the palette is.
pub fn on_change(_mtm: MainThreadMarker, listener: impl Fn() -> bool + 'static) {
    add(Listener {
        run: Box::new(listener),
        alive: None,
    });
}

/// Adds `listener`; views come and go between two changes (a peek's
/// buttons, a page's rows), so past a mark the gone views' listeners are
/// swept out, and the mark follows what stays.
fn add(listener: Listener) {
    LISTENERS.with(|listeners| {
        let mut listeners = listeners.borrow_mut();
        if listeners.len() >= SWEEP_AT.get() {
            listeners.retain(|listener| listener.alive.as_ref().is_none_or(|alive| alive()));
            SWEEP_AT.set((2 * listeners.len()).max(SWEEP_FROM));
        }
        listeners.push(listener);
    });
}

/// Tells every listener; those added meanwhile wait for the next change.
/// Every view that listens redraws, as after a theme change (a portrait
/// came in, the habitat changed).
pub fn redraw() {
    notify();
}

pub(super) fn notify() {
    let running = LISTENERS.with(|listeners| std::mem::take(&mut *listeners.borrow_mut()));
    let kept: Vec<_> = running
        .into_iter()
        .filter(|listener| (listener.run)())
        .collect();
    LISTENERS.with(|listeners| {
        let mut listeners = listeners.borrow_mut();
        let added = std::mem::replace(&mut *listeners, kept);
        listeners.extend(added);
    });
}

/// Calls `refresh` on `view` after each palette change while the view lives.
pub fn watch<V: MainThreadOnly + objc2::Message + 'static>(view: &V, refresh: fn(&V)) {
    let weak = objc2::rc::Weak::from_retained(&view.retain());
    let alive = weak.clone();
    add(Listener {
        run: Box::new(move || match weak.load() {
            Some(view) => {
                refresh(&view);
                true
            }
            None => false,
        }),
        alive: Some(Box::new(move || alive.load().is_some())),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::design::habitat::{self, JELLY};

    /// Every habitat's themes, by index.
    fn every_theme() -> impl Iterator<Item = (&'static Habitat, usize)> {
        habitat::ALL
            .iter()
            .flat_map(|habitat| (0..habitat.themes.len()).map(move |theme| (*habitat, theme)))
    }

    #[test]
    fn tokens_resolve_per_theme_and_mode() {
        let light = Palette::new(&JELLY, 0, Mode::Light);
        let dark = Palette::new(&JELLY, 0, Mode::Dark);
        assert_eq!(light.theme_name(), "Periwinkle");
        assert_eq!(light.rgb(Token::Paper), Rgb::hex(0xF5F5FA));
        assert_eq!(dark.rgb(Token::Paper), Rgb::hex(0x1D1E35));
        assert_eq!(
            Palette::new(&JELLY, 2, Mode::Dark).rgb(Token::Accent),
            Rgb::hex(0xEDA378)
        );
        // An index past the habitat's themes stays in range.
        assert_eq!(
            Palette::new(&JELLY, 9, Mode::Light).theme_name(),
            "Midnight"
        );
    }

    #[test]
    fn what_is_chosen_is_never_a_light_fill_on_a_dark_page() {
        for (habitat, theme) in every_theme() {
            let light = Palette::new(habitat, theme, Mode::Light);
            let dark = Palette::new(habitat, theme, Mode::Dark);
            assert_eq!(light.rgb(Token::Chosen), light.rgb(Token::Accent));
            // The light theme's deep accent, its text as legible.
            assert_eq!(dark.rgb(Token::Chosen), light.rgb(Token::Accent));
            let fill = dark.rgb(Token::Chosen);
            assert!(dark.rgb(Token::OnChosen).contrast(fill) >= 4.5);
            // A switch's light knob stands out on the dark page too.
            assert!(dark.rgb(Token::OnChosen).contrast(dark.rgb(Token::Paper)) >= 4.5);
        }
    }

    #[test]
    fn gone_views_listeners_are_swept_before_they_pile_up() {
        for _ in 0..3 * SWEEP_FROM {
            add(Listener {
                run: Box::new(|| true),
                alive: Some(Box::new(|| false)),
            });
        }
        add(Listener {
            run: Box::new(|| true),
            alive: None,
        });
        let count = LISTENERS.with(|listeners| listeners.borrow().len());
        assert!(count <= SWEEP_FROM, "{count}");
    }

    #[test]
    fn text_on_the_sky_flips_where_the_band_is_dark() {
        let light = Palette::new(&JELLY, 0, Mode::Light);
        assert_eq!(light.on_sky(SkyPhase::Day), light.rgb(Token::Ink2));
        assert_eq!(light.on_sky(SkyPhase::Night), light.rgb(Token::Paper));
        for (habitat, theme) in every_theme() {
            for mode in Mode::ALL {
                let palette = Palette::new(habitat, theme, mode);
                for phase in SkyPhase::ALL {
                    let ratio = palette.on_sky(phase).contrast(palette.sky(phase)[0]);
                    assert!(
                        ratio >= 4.5,
                        "{} {mode:?} {phase:?}: {ratio:.2}",
                        palette.theme_name()
                    );
                }
            }
        }
    }
}
