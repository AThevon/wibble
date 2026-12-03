//! Applying the creature's setup: name, theme, size, quality, pointer
//! play, shield, language, the pocket (its cards, its Ask field, its
//! shortcut). Each part is applied only where it
//! differs from what is shown, so the `creature` module may send its whole
//! setup after every change.

use crate::creature::kind;
use crate::i18n::{self, Address, Lang, Tr};
use crate::module::Setup;
use crate::ui::design::palette;

use super::core::Core;

/// The sizes the core accepts, whatever the setup says.
const SIZES: (f64, f64) = (0.5, 3.0);

pub(crate) fn apply(core: &mut Core, setup: Setup) {
    // The kind of wibble: another one swaps in (`app::swap`), which puts
    // its colours on with it; the one on stage takes a new colour at once,
    // a swap under way or not (one chosen while the new kind is loaded or
    // comes up, or the one leaving chosen again and recoloured).
    let wanted = kind::of(setup.kind).unwrap_or(&kind::JELLY);
    if wanted == core.kind {
        let variant = wanted.variant(setup.theme);
        core.stage.set_palette(variant.palette);
        palette::set_theme(variant.id);
    } else {
        core.want_kind(wanted);
    }

    let size = size_of(&setup, crate::env::var("SIZE").as_deref());
    if size != core.creature.footprint().size {
        resize(core, size);
    }

    core.stage
        .set_quality(setup.quality, setup.battery_on_low_power);
    core.creature.set_pointer_play(setup.pointer_play);
    core.creature.set_liveliness(setup.lively);
    core.creature.set_edge_hiding(setup.edge_hiding);

    // The one choice, for the windows made from now on too.
    crate::ui::privacy::set_hidden(setup.shielded);
    for window in core.windows.all() {
        window.set_shielded(setup.shielded);
    }
    core.menu.set_shielded(setup.shielded);
    core.detail.set_shielded(setup.shielded);
    core.pocket.set_shielded(setup.shielded);
    core.expression.bubble.set_shielded(setup.shielded);
    if let Some(report) = &core.report {
        report.set_shielded(setup.shielded);
    }
    let pocket_changed = setup.pocket != core.setup.pocket;
    if pocket_changed {
        for slot in &mut core.slots {
            slot.dirty.cards = true;
        }
    }

    let lang = lang_of(
        &setup,
        crate::env::var(i18n::LANG_VAR).as_deref(),
        Lang::system,
    );
    let name = Setup::name_of(&setup.name);
    let who = Who {
        lang,
        name: &name,
        kind: wanted.id,
        address: setup.address,
    };
    if !who.speaks(&core.tr) {
        restring(core, &who);
    }
    core.setup = setup;
    if pocket_changed {
        core.set_ask();
    }
    core.refresh_shortcut();
}

/// `WIBBLE_SIZE` when it reads as a number, else the setup's; kept within
/// [`SIZES`].
fn size_of(setup: &Setup, forced: Option<&str>) -> f64 {
    let wanted = forced
        .and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|size| size.is_finite())
        .unwrap_or(setup.size);
    if wanted.is_finite() {
        wanted.clamp(SIZES.0, SIZES.1)
    } else {
        1.0
    }
}

/// `WIBBLE_LANG` when it names a language, then the setup's, then the
/// system's.
fn lang_of(setup: &Setup, forced: Option<&str>, system: impl Fn() -> Lang) -> Lang {
    forced
        .and_then(Lang::from_code)
        .or(setup.lang)
        .unwrap_or_else(system)
}

/// The creature and its windows at `size`, in its kind's footprint.
pub(super) fn resize(core: &mut Core, size: f64) {
    let footprint = core.kind.footprint(size);
    core.creature.resize(footprint);
    let windows = &core.windows;
    windows.body.resize(&footprint);
    windows.spill.resize(&footprint);
    windows.prop.resize_prop(size);
    windows.suds.resize_prop(size);
}

/// Who speaks every text: in which language, under which name, the kind
/// of wibble (its own lines) and, in French, "tu" or "vous".
pub(crate) struct Who<'a> {
    pub(crate) lang: Lang,
    pub(crate) name: &'a str,
    pub(crate) kind: &'static str,
    pub(crate) address: Address,
}

impl<'a> Who<'a> {
    /// The one `tr` speaks as now.
    pub(crate) fn of(tr: &'a Tr) -> Who<'a> {
        Who {
            lang: tr.lang(),
            name: tr.name(),
            kind: tr.kind(),
            address: tr.address(),
        }
    }

    /// Whether `tr` speaks as this one already.
    fn speaks(&self, tr: &Tr) -> bool {
        tr.lang() == self.lang
            && tr.name() == self.name
            && tr.kind() == self.kind
            && tr.address() == self.address
    }

    /// The tables, said by this one.
    fn tr(&self, tables: &[&'static i18n::Strings]) -> Tr {
        let mut tr = Tr::new(self.lang, tables);
        tr.set_name(self.name);
        tr.set_kind(self.kind);
        tr.set_address(self.address);
        tr
    }
}

/// Every text said by `who`: the tables, the main menu, the creature's
/// label, the detail view, the pocket; the modules describe their
/// settings, items, cards and glances again.
pub(crate) fn restring(core: &mut Core, who: &Who<'_>) {
    core.tr = who.tr(&core.tables);
    core.install_main_menu();
    let label = core.tr.with("core.creature.label", &[]);
    core.windows.body.set_label(&label);
    core.detail.restring(&core.tr);
    core.detail.settings().restring(&core.tr);
    core.pocket.restring(&core.tr);
    for slot in &mut core.slots {
        slot.dirty.settings = true;
        slot.dirty.menu = true;
        slot.dirty.cards = true;
        slot.dirty.glance = true;
        // The Ask field's hint, the yes and no, the past conversations'
        // dates: asked again in the new language.
        slot.dirty.conversation = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_stays_within_bounds_and_the_variable_wins() {
        let setup = |size| Setup {
            size,
            ..Setup::default()
        };
        assert_eq!(size_of(&setup(1.3), None), 1.3);
        assert_eq!(size_of(&setup(9.0), None), 3.0);
        assert_eq!(size_of(&setup(0.1), None), 0.5);
        assert_eq!(size_of(&setup(f64::NAN), None), 1.0);
        assert_eq!(size_of(&setup(1.3), Some(" 0.8 ")), 0.8);
        assert_eq!(size_of(&setup(1.3), Some("huge")), 1.3);
        assert_eq!(size_of(&setup(1.3), Some("12")), 3.0);
    }

    #[test]
    fn the_variable_then_the_setting_then_the_system_say_the_language() {
        let french = Setup {
            lang: Some(Lang::Fr),
            ..Setup::default()
        };
        let system = || Lang::En;
        assert_eq!(lang_of(&french, Some("en"), system), Lang::En);
        assert_eq!(lang_of(&french, Some("klingon"), system), Lang::Fr);
        assert_eq!(lang_of(&french, None, system), Lang::Fr);
        assert_eq!(lang_of(&Setup::default(), None, || Lang::Fr), Lang::Fr);
    }

    #[test]
    fn the_texts_are_said_again_when_who_speaks_changes() {
        let tables = [&i18n::core::STRINGS];
        let who = Who {
            lang: Lang::Fr,
            name: "Oscar",
            kind: "caillou",
            address: Address::Vous,
        };
        let tr = who.tr(&tables);
        assert_eq!(
            (tr.lang(), tr.name(), tr.kind(), tr.address()),
            (Lang::Fr, "Oscar", "caillou", Address::Vous)
        );
        assert!(who.speaks(&tr));
        assert!(Who::of(&tr).speaks(&tr));
        for other in [
            Who {
                lang: Lang::En,
                ..Who::of(&tr)
            },
            Who {
                name: "Iris",
                ..Who::of(&tr)
            },
            Who {
                kind: "jelly",
                ..Who::of(&tr)
            },
            Who {
                address: Address::Tu,
                ..Who::of(&tr)
            },
        ] {
            assert!(!other.speaks(&tr));
        }
    }
}
