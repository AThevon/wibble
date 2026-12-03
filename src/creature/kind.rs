//! The kinds of wibble (docs/creature.md, "Kinds"): one lives on the desktop
//! at a time, chosen in Settings. A kind names its asset (a folder under
//! `assets/creatures/`, the same in the app bundle's `creatures/`), its name
//! and its one-line character (keys of the `creature` module's strings), its
//! habitat (`ui::design::habitat::of`, by the kind's id), its colour
//! variants, how it moves and where it is in its window (its temperament
//! and footprint), its toys (the Play menu's rows) and how it plays with
//! them (its own play beside its asset, else the jelly's). A kind whose asset
//! is missing is never offered.
//!
//! Adding a kind: its asset folder (a GLB and its sidecars, named after its
//! id: `<id>.glb`, `<id>.meta.json`, `<id>_masks.png`), a `Kind` here and a
//! line in [`KINDS`], its strings in `modules/creature/strings.rs`, its
//! habitat in `ui/design/habitat/`, its toys' props beside its asset (a
//! prop it has not got is the jelly's of that name).

use std::path::PathBuf;
use std::sync::Mutex;

use super::footprint::{self, Footprint, Shape};
use super::palette::{self, Palette, Rgb};
use super::play::{self, Plays};
use super::scene::ToyLook;
use super::temperament::Temperament;

/// A kind of wibble.
#[derive(Debug, PartialEq)]
pub struct Kind {
    /// Its id, as saved in the settings ("jelly").
    pub id: &'static str,
    /// Its folder under `assets/creatures/` and the bundle's `creatures/`.
    pub folder: &'static str,
    /// The GLB in that folder; its sidecars are named after its stem
    /// (`CreatureAsset::meta_path`, `CreatureAsset::masks_path`).
    pub glb: &'static str,
    /// The motion meta beside it.
    pub meta: &'static str,
    /// The mask texture beside it (optional: without it the body is plain).
    pub masks: &'static str,
    /// Its name and its one-line character, as string keys of the
    /// `creature` module ("Jelly", "Curious and playful").
    pub name: &'static str,
    pub character: &'static str,
    /// Its colour variants, the default first.
    pub variants: &'static [Variant],
    /// How it moves and plays.
    pub temperament: &'static Temperament,
    /// Where it is in its window, in meters ([`Kind::footprint`]).
    pub shape: &'static Shape,
    /// Its toys, in the Play menu's order: what it plays with, by itself
    /// too (it never takes out a toy it has not got).
    pub toys: &'static [Plaything],
}

/// How the behaviour plays with a toy (docs/creature.md, "Eat", "Play",
/// "Mess").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToyPlay {
    /// Set down a little way off; it goes over and eats its three bites.
    Dish,
    /// Rolled in from the screen's edge; it goes after it and plays.
    Marble,
    /// A hiccup that leaves a suds pile to scrub away.
    Hiccup,
}

/// A toy of a kind: how it plays, what it is, and its row in the Play menu.
#[derive(Debug, PartialEq)]
pub struct Plaything {
    pub play: ToyPlay,
    pub look: ToyLook,
    /// Its row's title, a string key of the `creature` module.
    pub label: &'static str,
}

impl Plaything {
    const fn new(play: ToyPlay, look: ToyLook, label: &'static str) -> Self {
        Self { play, look, label }
    }
}

/// A colour variant of a kind: what the creature wears, and the habitat
/// theme of the same name the windows wear.
#[derive(Debug, PartialEq)]
pub struct Variant {
    /// As saved in the settings ("periwinkle"); the habitat's theme of this
    /// name, any case, spaces for underscores.
    pub id: &'static str,
    /// Its name, a string key of the `creature` module.
    pub name: &'static str,
    /// The creature's eight colour slots (docs/creature.md, "Kinds" says
    /// what each slot is on a kind other than the jelly).
    pub palette: Palette,
    /// Two more colours a kind's material may use beyond the eight slots:
    /// on Caillou the agate rim round the geode (mask R) and the geode's
    /// bowl (mask A), on Tiggy its whiskers and its cream, on Melow its leaf
    /// and its sunglasses' frame, on Sprig its leaves and its petals; the
    /// jelly has none (black, unused).
    pub extra: [Rgb; 2],
}

/// The jelly: the first kind, the default, and the one used whenever the
/// chosen one cannot be.
pub static JELLY: Kind = Kind {
    id: "jelly",
    folder: "jelly",
    glb: "jelly.glb",
    meta: "jelly.meta.json",
    masks: "jelly_masks.png",
    name: "creature.kind.jelly",
    character: "creature.kind.jelly_character",
    variants: &[
        Variant {
            id: "periwinkle",
            name: "creature.theme.periwinkle",
            palette: palette::PERIWINKLE,
            extra: [[0, 0, 0]; 2],
        },
        Variant {
            id: "matcha",
            name: "creature.theme.matcha",
            palette: palette::MATCHA,
            extra: [[0, 0, 0]; 2],
        },
        Variant {
            id: "apricot",
            name: "creature.theme.apricot",
            palette: palette::APRICOT,
            extra: [[0, 0, 0]; 2],
        },
        Variant {
            id: "midnight",
            name: "creature.theme.midnight",
            palette: palette::MIDNIGHT,
            extra: [[0, 0, 0]; 2],
        },
    ],
    temperament: &Temperament::JELLY,
    shape: &footprint::JELLY,
    toys: &[
        Plaything::new(
            ToyPlay::Dish,
            ToyLook::Bubbleberries,
            "creature.toy.bubbleberry",
        ),
        Plaything::new(ToyPlay::Marble, ToyLook::Marble, "creature.toy.marble"),
        Plaything::new(ToyPlay::Hiccup, ToyLook::Suds, "creature.toy.suds"),
    ],
};

/// A caillou's slots, from its asset's meta (`palette.variants`,
/// docs/caillou.md, "Colours"): `body` the stone shell, `freckle` its
/// speckles, `lining` the crystals, `cheek` the blush, `feet` the arms and
/// legs, `loop_` the crystals' light, the irises; its [`Variant::extra`]
/// the agate rim and the geode's bowl.
const fn stone(
    stone: Rgb,
    speckle: Rgb,
    crystal: Rgb,
    glow: Rgb,
    cheek: Rgb,
    limbs: Rgb,
    iris: Rgb,
) -> Palette {
    Palette {
        body: stone,
        freckle: speckle,
        lining: crystal,
        cheek,
        feet: limbs,
        loop_: glow,
        iris_left: iris,
        iris_right: iris,
    }
}

/// Caillou: a living pebble-geode, shy and clumsy (docs/caillou.md).
pub static CAILLOU: Kind = Kind {
    id: "caillou",
    folder: "caillou",
    glb: "caillou.glb",
    meta: "caillou.meta.json",
    masks: "caillou_masks.png",
    name: "creature.kind.caillou",
    character: "creature.kind.caillou_character",
    variants: &[
        Variant {
            id: "amethyst",
            name: "creature.theme.amethyst",
            palette: stone(
                [0xA5, 0x9C, 0x94],
                [0x6F, 0x66, 0x5F],
                [0x9A, 0x6A, 0xD8],
                [0xD9, 0xBC, 0xFF],
                [0xF2, 0x89, 0x9C],
                [0x80, 0x71, 0x63],
                [0x7A, 0x5C, 0xC6],
            ),
            extra: [[0xEE, 0xE6, 0xF4], [0x47, 0x30, 0x5F]],
        },
        Variant {
            id: "citrine",
            name: "creature.theme.citrine",
            palette: stone(
                [0xC9, 0xB8, 0x99],
                [0x8F, 0x7C, 0x5D],
                [0xF2, 0xA6, 0x3A],
                [0xFF, 0xE0, 0x8C],
                [0xF0, 0x89, 0x7A],
                [0xA1, 0x8C, 0x66],
                [0xC0, 0x7A, 0x2A],
            ),
            extra: [[0xFF, 0xF4, 0xDC], [0x6A, 0x47, 0x18]],
        },
        Variant {
            id: "aquamarine",
            name: "creature.theme.aquamarine",
            palette: stone(
                [0x8E, 0x9B, 0xA5],
                [0x5C, 0x68, 0x73],
                [0x4C, 0xC0, 0xBC],
                [0xA9, 0xF6, 0xEE],
                [0xF0, 0x91, 0x9F],
                [0x5F, 0x72, 0x81],
                [0x2E, 0x8E, 0x94],
            ),
            extra: [[0xE2, 0xF4, 0xF3], [0x1C, 0x4C, 0x54]],
        },
        Variant {
            id: "rose_quartz",
            name: "creature.theme.rose_quartz",
            palette: stone(
                [0xDA, 0xD1, 0xCB],
                [0xA7, 0x9B, 0x95],
                [0xF1, 0xA2, 0xBE],
                [0xFF, 0xD8, 0xE6],
                [0xF2, 0x7C, 0x95],
                [0xAB, 0x99, 0x8E],
                [0xC6, 0x5E, 0x7E],
            ),
            extra: [[0xFF, 0xF0, 0xF4], [0x7B, 0x3D, 0x53]],
        },
    ],
    temperament: &Temperament::CAILLOU,
    shape: &footprint::CAILLOU,
    // Each played its own way, as its build writes (caillou.play.json,
    // docs/caillou.md, "Its play").
    toys: &[
        Plaything::new(ToyPlay::Dish, ToyLook::Crystals, "creature.toy.crystals"),
        Plaything::new(ToyPlay::Marble, ToyLook::Pebble, "creature.toy.pebble"),
    ],
};

/// A melow's slots, from its asset's meta (`palette.app_slots`,
/// docs/melow.md, "Colours"): `body` its rind, `freckle` the stripes,
/// `lining` the netting, `cheek` the blush, `feet` the arms and legs,
/// `loop_` the stem (and the brows), the irises; its [`Variant::extra`]
/// the leaf and the sunglasses' frame.
const fn melon(
    rind: Rgb,
    stripe: Rgb,
    net: Rgb,
    cheek: Rgb,
    limb: Rgb,
    stem: Rgb,
    iris: Rgb,
) -> Palette {
    Palette {
        body: rind,
        freckle: stripe,
        lining: net,
        cheek,
        feet: limb,
        loop_: stem,
        iris_left: iris,
        iris_right: iris,
    }
}

/// Melow: a cool melon in sunglasses, super chill (docs/melow.md).
pub static MELOW: Kind = Kind {
    id: "melow",
    folder: "melow",
    glb: "melow.glb",
    meta: "melow.meta.json",
    masks: "melow_masks.png",
    name: "creature.kind.melow",
    character: "creature.kind.melow_character",
    variants: &[
        Variant {
            id: "honeydew",
            name: "creature.theme.honeydew",
            palette: melon(
                [0xCF, 0xE5, 0xA2],
                [0xC4, 0xDD, 0x95],
                [0xCF, 0xE5, 0xA2],
                [0xED, 0xC7, 0x9C],
                [0x4F, 0x8A, 0x3A],
                [0x6B, 0x5B, 0x34],
                [0x4E, 0x7A, 0x3A],
            ),
            extra: [[0x5F, 0xA0, 0x46], [0x1E, 0x22, 0x33]],
        },
        Variant {
            id: "watermelon",
            name: "creature.theme.watermelon",
            palette: melon(
                [0x3E, 0x8A, 0x44],
                [0x1C, 0x4F, 0x27],
                [0x3E, 0x8A, 0x44],
                [0xFF, 0x6F, 0x7D],
                [0xA8, 0xD4, 0x6F],
                [0x6A, 0x55, 0x30],
                [0x3B, 0x2A, 0x22],
            ),
            extra: [[0x4E, 0x9C, 0x3B], [0xE5, 0x33, 0x3F]],
        },
        Variant {
            id: "cantaloupe",
            name: "creature.theme.cantaloupe",
            palette: melon(
                [0xD9, 0xA8, 0x6F],
                [0xCD, 0xA4, 0x6C],
                [0xF4, 0xE4, 0xC4],
                [0xFF, 0x94, 0x68],
                [0x5E, 0x94, 0x40],
                [0x7A, 0x60, 0x34],
                [0x6A, 0x4A, 0x2A],
            ),
            extra: [[0x5D, 0x9A, 0x3F], [0x1E, 0x9C, 0x96]],
        },
        Variant {
            id: "canary",
            name: "creature.theme.canary",
            palette: melon(
                [0xF6, 0xD1, 0x3A],
                [0xEE, 0xC5, 0x31],
                [0xF6, 0xD1, 0x3A],
                [0xFF, 0x9C, 0x7E],
                [0x4F, 0x9A, 0x3E],
                [0x6E, 0x5A, 0x2C],
                [0x3E, 0x6F, 0xA8],
            ),
            extra: [[0x58, 0xA4, 0x42], [0x5B, 0x3F, 0xA8]],
        },
    ],
    temperament: &Temperament::MELOW,
    shape: &footprint::MELOW,
    toys: &[
        Plaything::new(ToyPlay::Dish, ToyLook::Juice, "creature.toy.juice"),
        Plaything::new(
            ToyPlay::Marble,
            ToyLook::BeachBall,
            "creature.toy.beach_ball",
        ),
    ],
};

/// A sprig's slots, from its asset's meta (`palette.app_slots`,
/// docs/sprig.md, "Colours"): `body` its pot, `freckle` the painted band,
/// `lining` the soil, `cheek` the blush, `feet` the arms and legs, `loop_`
/// the stem (and the sepals), the irises; its [`Variant::extra`] the leaves
/// and the petals. Its flower's heart and its pot's glaze are in the meta
/// alone (the shader's).
const fn plant(
    pot: Rgb,
    band: Rgb,
    soil: Rgb,
    cheek: Rgb,
    limb: Rgb,
    stem: Rgb,
    iris: Rgb,
) -> Palette {
    Palette {
        body: pot,
        freckle: band,
        lining: soil,
        cheek,
        feet: limb,
        loop_: stem,
        iris_left: iris,
        iris_right: iris,
    }
}

/// Sprig: a little potted plant that walks, curious and sunny
/// (docs/sprig.md).
pub static SPRIG: Kind = Kind {
    id: "sprig",
    folder: "sprig",
    glb: "sprig.glb",
    meta: "sprig.meta.json",
    masks: "sprig_masks.png",
    name: "creature.kind.sprig",
    character: "creature.kind.sprig_character",
    variants: &[
        Variant {
            id: "terracotta",
            name: "creature.theme.terracotta",
            palette: plant(
                [0xD9, 0x77, 0x3F],
                [0xF6, 0xDD, 0xB4],
                [0x5C, 0x3F, 0x2C],
                [0xFF, 0x8C, 0x7A],
                [0xC6, 0x6A, 0x36],
                [0x5D, 0xA8, 0x3A],
                [0x4A, 0x2E, 0x1E],
            ),
            extra: [[0x6C, 0xC2, 0x4A], [0xFF, 0xD2, 0x3F]],
        },
        Variant {
            id: "glazed",
            name: "creature.theme.glazed",
            palette: plant(
                [0x3F, 0x7F, 0xCB],
                [0xF4, 0xF6, 0xFA],
                [0x4C, 0x35, 0x27],
                [0xFF, 0x9A, 0xAE],
                [0x35, 0x70, 0xB8],
                [0x3B, 0x7A, 0x39],
                [0x1E, 0x2E, 0x4E],
            ),
            extra: [[0x2F, 0x7A, 0x3C], [0xFF, 0xFF, 0xFF]],
        },
        Variant {
            id: "moss",
            name: "creature.theme.moss",
            palette: plant(
                [0x8C, 0x98, 0x83],
                [0xCB, 0xD5, 0xBA],
                [0x4E, 0x3B, 0x2B],
                [0xFF, 0x9C, 0xA0],
                [0x7A, 0x86, 0x72],
                [0x7D, 0xB4, 0x3B],
                [0x3E, 0x4A, 0x30],
            ),
            extra: [[0xA8, 0xD9, 0x4B], [0xFF, 0x8D, 0xBA]],
        },
        Variant {
            id: "dusk",
            name: "creature.theme.dusk",
            palette: plant(
                [0x52, 0x52, 0x5D],
                [0x86, 0x76, 0xB8],
                [0x2E, 0x25, 0x21],
                [0xE9, 0x8A, 0xAE],
                [0x62, 0x62, 0x6F],
                [0x2D, 0x6B, 0x66],
                [0x7E, 0xD6, 0xCC],
            ),
            extra: [[0x2B, 0x7B, 0x78], [0x9D, 0x6F, 0xE2]],
        },
    ],
    temperament: &Temperament::SPRIG,
    shape: &footprint::SPRIG,
    // Each played its own way, as its build writes (sprig.play.json,
    // docs/sprig.md, "Its play").
    toys: &[
        Plaything::new(
            ToyPlay::Dish,
            ToyLook::WateringCan,
            "creature.toy.watering_can",
        ),
        Plaything::new(
            ToyPlay::Marble,
            ToyLook::Dandelion,
            "creature.toy.dandelion",
        ),
    ],
};

/// A tiggy's slots, from its asset's meta (`palette.app_slots`,
/// docs/tiggy.md, "Colours"): `body` its fur, `freckle` the stripes,
/// `lining` the cream (muzzle, bib and belly), `cheek` the blush (and the
/// tongue), `feet` the skin (inner ears and pads), `loop_` its nose, the
/// irises; its [`Variant::extra`] the whiskers and the cream again.
const fn tiger(
    fur: Rgb,
    stripe: Rgb,
    cream: Rgb,
    skin: Rgb,
    nose: Rgb,
    cheek: Rgb,
    iris: Rgb,
) -> Palette {
    Palette {
        body: fur,
        freckle: stripe,
        lining: cream,
        cheek,
        feet: skin,
        loop_: nose,
        iris_left: iris,
        iris_right: iris,
    }
}

/// Tiggy: a round young tiger cub, cocky and mischievous (docs/tiggy.md).
pub static TIGGY: Kind = Kind {
    id: "tiggy",
    folder: "tiggy",
    glb: "tiggy.glb",
    meta: "tiggy.meta.json",
    masks: "tiggy_masks.png",
    name: "creature.kind.tiggy",
    character: "creature.kind.tiggy_character",
    variants: &[
        Variant {
            id: "amber",
            name: "creature.theme.amber",
            palette: tiger(
                [0xF0, 0x8A, 0x2E],
                [0x4A, 0x2A, 0x1C],
                [0xFF, 0xF0, 0xD9],
                [0xF2, 0xA8, 0xA0],
                [0xD9, 0x73, 0x7A],
                [0xFF, 0x8C, 0x8C],
                [0x7F, 0xB2, 0x3A],
            ),
            extra: [[0xFF, 0xF8, 0xEE], [0xFF, 0xF0, 0xD9]],
        },
        Variant {
            id: "snow",
            name: "creature.theme.snow",
            palette: tiger(
                [0xF4, 0xF1, 0xEC],
                [0x5D, 0x6E, 0x84],
                [0xFF, 0xFF, 0xFF],
                [0xF4, 0xB8, 0xBE],
                [0xE5, 0x8C, 0x9C],
                [0xFF, 0x9A, 0xA8],
                [0x4C, 0x9B, 0xE0],
            ),
            extra: [[0xB8, 0xC2, 0xCF], [0xFF, 0xFF, 0xFF]],
        },
        Variant {
            id: "golden",
            name: "creature.theme.golden",
            palette: tiger(
                [0xF2, 0xCC, 0x7E],
                [0xA8, 0x62, 0x2E],
                [0xFF, 0xF6, 0xE2],
                [0xF0, 0xB2, 0xA2],
                [0xD8, 0x84, 0x78],
                [0xFF, 0x9C, 0x88],
                [0x3F, 0xA8, 0x8C],
            ),
            extra: [[0xFF, 0xF8, 0xEC], [0xFF, 0xF6, 0xE2]],
        },
        Variant {
            id: "midnight",
            name: "creature.theme.midnight",
            palette: tiger(
                [0x3C, 0x3A, 0x44],
                [0x6B, 0x4A, 0x72],
                [0x9C, 0x96, 0xA6],
                [0xB9, 0x84, 0x8E],
                [0x8E, 0x5E, 0x6E],
                [0xE0, 0x78, 0x8C],
                [0xB8, 0xD8, 0x4A],
            ),
            extra: [[0xD8, 0xD4, 0xDE], [0x9C, 0x96, 0xA6]],
        },
    ],
    temperament: &Temperament::TIGGY,
    shape: &footprint::TIGGY,
    toys: &[
        Plaything::new(ToyPlay::Marble, ToyLook::Yarn, "creature.toy.yarn"),
        Plaything::new(ToyPlay::Marble, ToyLook::Feather, "creature.toy.feather"),
    ],
};

/// Every kind, the jelly first, then in alphabetical order.
pub static KINDS: [&Kind; 5] = [&JELLY, &CAILLOU, &MELOW, &SPRIG, &TIGGY];

/// The kind called `id` (any case), if there is one.
pub fn of(id: &str) -> Option<&'static Kind> {
    let id = id.trim();
    KINDS
        .iter()
        .copied()
        .find(|kind| kind.id.eq_ignore_ascii_case(id))
}

/// The kinds whose asset is there, the jelly first: the ones offered.
pub fn offered() -> Vec<&'static Kind> {
    KINDS
        .iter()
        .copied()
        .filter(|kind| kind.available())
        .collect()
}

/// The kind to show for the saved `id`: that kind while its asset is
/// there (`available`), else the jelly. The saved value itself is left as
/// it is, so the kind comes back once its asset does.
pub fn chosen(id: &str, available: impl Fn(&Kind) -> bool) -> &'static Kind {
    of(id).filter(|kind| available(kind)).unwrap_or(&JELLY)
}

/// The plays read so far, by their file ([`Kind::own_play`]).
static PLAYS: Mutex<Vec<(PathBuf, &'static Plays)>> = Mutex::new(Vec::new());

/// GLBs that stand in for a kind's, by kind id ([`pretend`]).
static PRETEND: Mutex<Vec<(&'static str, PathBuf)>> = Mutex::new(Vec::new());

/// For the snapshots, reels and tests: the kind `id`'s GLB is at `path`
/// from now on (a stand-in while its asset is not built), its sidecars
/// beside it named after that file's stem. `None` forgets it.
pub fn pretend(id: &'static str, path: Option<PathBuf>) {
    let mut pretend = PRETEND
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    pretend.retain(|(kind, _)| *kind != id);
    if let Some(path) = path {
        pretend.push((id, path));
    }
}

fn pretended(id: &str) -> Option<PathBuf> {
    let pretend = PRETEND
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    pretend
        .iter()
        .find(|(kind, _)| *kind == id)
        .map(|(_, path)| path.clone())
}

impl Kind {
    /// Where the build writes its GLB, from the repository root.
    pub fn dev_path(&self) -> PathBuf {
        PathBuf::from("assets/creatures")
            .join(self.folder)
            .join(self.glb)
    }

    /// Its GLB inside `Wibble.app`, under `Contents/Resources`.
    pub fn bundle_path(&self) -> PathBuf {
        PathBuf::from("creatures").join(self.folder).join(self.glb)
    }

    /// Where its GLB is: a stand-in given to [`pretend`]; for the jelly
    /// `WIBBLE_CREATURE` when set; else
    /// beside the app in `Wibble.app/Contents/Resources`, else in the
    /// checkout the binary was built in (`target/<profile>/…` under it:
    /// `cargo run`, the examples and tests). Found from the binary's place,
    /// not a path baked in at build time: a shipped binary does not carry
    /// the developer's checkout.
    pub fn asset_path(&self) -> Option<PathBuf> {
        if let Some(path) = pretended(self.id) {
            return path.is_file().then_some(path);
        }
        if self.id == JELLY.id
            && let Some(path) = crate::env::var_os("CREATURE").filter(|p| !p.is_empty())
        {
            return Some(PathBuf::from(path));
        }
        let exe = std::env::current_exe().ok()?;
        let bundled = Some(
            exe.parent()?
                .parent()?
                .join("Resources")
                .join(self.bundle_path()),
        );
        let checkout = exe
            .ancestors()
            .skip(1)
            .take(5)
            .map(|dir| dir.join(self.dev_path()))
            .collect::<Vec<_>>();
        bundled
            .into_iter()
            .chain(checkout)
            .find(|path| path.is_file())
    }

    /// Its footprint at the user's `size`.
    pub fn footprint(&self, size: f64) -> Footprint {
        Footprint::of(self.shape, size)
    }

    /// Its asset is there: it may be offered and chosen.
    pub fn available(&self) -> bool {
        self.asset_path().is_some()
    }

    /// The variant at `index`, the first past the end.
    pub fn variant(&'static self, index: usize) -> &'static Variant {
        &self.variants[index.min(self.variants.len() - 1)]
    }

    /// Whether it plays with a toy that plays as `play`.
    pub fn plays(&self, play: ToyPlay) -> bool {
        self.toys.iter().any(|toy| toy.play == play)
    }

    /// Its own play with its toys ([`super::play`]): `<stem>.play.json`
    /// beside its GLB, against its meta, read once. Without one, or when it
    /// does not parse (said on stderr), none: its toys play as the jelly's.
    pub fn own_play(&self) -> &'static Plays {
        let Some(glb) = self.asset_path() else {
            return &play::NONE;
        };
        let stem = glb.file_stem().and_then(|s| s.to_str()).unwrap_or(self.id);
        let path = glb.with_file_name(format!("{stem}.play.json"));
        let mut read = PLAYS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, plays)) = read.iter().find(|(p, _)| *p == path) {
            return plays;
        }
        let plays = match std::fs::read_to_string(&path) {
            Ok(text) => {
                let meta = std::fs::read_to_string(glb.with_file_name(format!("{stem}.meta.json")));
                Plays::parse(&text, meta.ok().as_deref()).unwrap_or_else(|error| {
                    eprintln!("wibble: {}: {error}", path.display());
                    Plays::default()
                })
            }
            Err(_) => Plays::default(),
        };
        let plays: &'static Plays = Box::leak(Box::new(plays));
        read.push((path, plays));
        plays
    }

    /// The place of the variant called `id` (any case), else 0.
    pub fn variant_index(&self, id: &str) -> usize {
        let id = id.trim();
        self.variants
            .iter()
            .position(|variant| variant.id.eq_ignore_ascii_case(id))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_jelly_comes_first_and_ids_are_unique() {
        assert_eq!(KINDS[0], &JELLY);
        let mut ids: Vec<_> = KINDS.iter().map(|k| k.id).collect();
        ids.dedup();
        assert_eq!(ids.len(), KINDS.len());
        assert_eq!(of(" Caillou "), Some(&CAILLOU));
        assert_eq!(of("dragon"), None);
    }

    #[test]
    fn files_follow_the_id() {
        for kind in KINDS {
            assert_eq!(kind.glb, format!("{}.glb", kind.id));
            assert_eq!(kind.meta, format!("{}.meta.json", kind.id));
            assert_eq!(kind.masks, format!("{}_masks.png", kind.id));
            assert_eq!(
                kind.dev_path(),
                PathBuf::from(format!("assets/creatures/{}/{}.glb", kind.folder, kind.id))
            );
            assert_eq!(
                kind.bundle_path(),
                PathBuf::from(format!("creatures/{}/{}.glb", kind.folder, kind.id))
            );
            assert!(!kind.variants.is_empty());
        }
    }

    #[test]
    fn the_jellys_variants_are_its_themes() {
        let ids: Vec<_> = JELLY.variants.iter().map(|v| v.id).collect();
        let themes: Vec<_> = palette::THEMES
            .iter()
            .map(|(name, _)| name.to_ascii_lowercase())
            .collect();
        assert_eq!(ids, themes);
        for (variant, (_, colours)) in JELLY.variants.iter().zip(palette::THEMES) {
            assert_eq!(variant.palette, colours);
        }
    }

    #[test]
    fn the_caillou_has_its_four_stones() {
        let ids: Vec<_> = CAILLOU.variants.iter().map(|v| v.id).collect();
        assert_eq!(ids, ["amethyst", "citrine", "aquamarine", "rose_quartz"]);
        assert_eq!(CAILLOU.variant_index("Rose_Quartz"), 3);
        assert_eq!(CAILLOU.variant_index("periwinkle"), 0);
        assert_eq!(CAILLOU.variant(9).id, "rose_quartz");
    }

    #[test]
    fn the_caillous_colours_are_its_assets() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(CAILLOU.dev_path())
            .with_file_name(CAILLOU.meta);
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        let meta: serde_json::Value = serde_json::from_str(&text).unwrap();
        let hex = |v: &serde_json::Value| -> Rgb {
            let s = v.as_str().unwrap().trim_start_matches('#');
            let byte = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap();
            [byte(0), byte(2), byte(4)]
        };
        assert_eq!(meta["palette"]["default"], CAILLOU.variants[0].id);
        for variant in CAILLOU.variants {
            let colours = &meta["palette"]["variants"][variant.id];
            let p = &variant.palette;
            assert_eq!(p.body, hex(&colours["stone"]), "{}", variant.id);
            assert_eq!(p.freckle, hex(&colours["speckle"]));
            assert_eq!(p.lining, hex(&colours["crystal"]));
            assert_eq!(p.loop_, hex(&colours["crystal_glow"]));
            assert_eq!(p.cheek, hex(&colours["cheek"]));
            assert_eq!(p.feet, hex(&colours["limbs"]));
            assert_eq!(p.iris_left, hex(&colours["iris"]));
            assert_eq!(p.iris_right, hex(&colours["iris"]));
            assert_eq!(variant.extra[0], hex(&colours["rim"]));
            assert_eq!(variant.extra[1], hex(&colours["cavity"]));
        }
    }

    #[test]
    fn each_kind_has_its_own_tuning_the_jelly_its_own() {
        assert_eq!(JELLY.temperament, &Temperament::JELLY);
        assert_eq!(JELLY.footprint(1.5), Footprint::jelly(1.5));
        assert_eq!(CAILLOU.temperament, &Temperament::CAILLOU);
        assert_ne!(CAILLOU.footprint(1.0), Footprint::jelly(1.0));
        assert_eq!(TIGGY.temperament, &Temperament::TIGGY);
        assert_ne!(TIGGY.footprint(1.0), Footprint::jelly(1.0));
        assert_eq!(MELOW.temperament, &Temperament::MELOW);
        assert_ne!(MELOW.footprint(1.0), Footprint::jelly(1.0));
        assert_eq!(SPRIG.temperament, &Temperament::SPRIG);
        assert_ne!(SPRIG.footprint(1.0), Footprint::jelly(1.0));
    }

    #[test]
    fn the_tiggy_has_its_four_coats() {
        let ids: Vec<_> = TIGGY.variants.iter().map(|v| v.id).collect();
        assert_eq!(ids, ["amber", "snow", "golden", "midnight"]);
        assert_eq!(of("TIGGY"), Some(&TIGGY));
        assert_eq!(TIGGY.variant_index("Golden"), 2);
        assert_eq!(TIGGY.variant_index("periwinkle"), 0);
    }

    #[test]
    fn the_melow_has_its_four_melons() {
        let ids: Vec<_> = MELOW.variants.iter().map(|v| v.id).collect();
        assert_eq!(ids, ["honeydew", "watermelon", "cantaloupe", "canary"]);
        assert_eq!(of(" Melow"), Some(&MELOW));
        assert_eq!(MELOW.variant_index("CANARY"), 3);
        assert_eq!(MELOW.variant_index("amber"), 0);
    }

    #[test]
    fn the_sprig_has_its_four_pots() {
        let ids: Vec<_> = SPRIG.variants.iter().map(|v| v.id).collect();
        assert_eq!(ids, ["terracotta", "glazed", "moss", "dusk"]);
        assert_eq!(of("Sprig "), Some(&SPRIG));
        assert_eq!(SPRIG.variant_index("Dusk"), 3);
        assert_eq!(SPRIG.variant_index("canary"), 0);
    }

    #[test]
    fn the_sprigs_colours_are_its_assets() {
        assert_slots_follow_the_meta(&SPRIG);
    }

    #[test]
    fn the_tiggys_colours_are_its_assets() {
        assert_slots_follow_the_meta(&TIGGY);
    }

    #[test]
    fn the_melows_colours_are_its_assets() {
        assert_slots_follow_the_meta(&MELOW);
    }

    /// The kind's colours are its meta's, slot by slot as the meta's
    /// `palette.app_slots` maps them.
    fn assert_slots_follow_the_meta(kind: &Kind) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(kind.dev_path())
            .with_file_name(kind.meta);
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        let meta: serde_json::Value = serde_json::from_str(&text).unwrap();
        let hex = |v: &serde_json::Value| -> Rgb {
            let s = v.as_str().unwrap().trim_start_matches('#');
            let byte = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap();
            [byte(0), byte(2), byte(4)]
        };
        let palette = &meta["palette"];
        assert_eq!(palette["default"], kind.variants[0].id);
        // The app's slots as the meta maps them.
        let slots = &palette["app_slots"];
        for variant in kind.variants {
            let colours = &palette["variants"][variant.id];
            let slot = |name: &str| hex(&colours[slots[name].as_str().unwrap()]);
            let p = &variant.palette;
            assert_eq!(p.body, slot("body"), "{}", variant.id);
            assert_eq!(p.freckle, slot("freckle"));
            assert_eq!(p.lining, slot("lining"));
            assert_eq!(p.cheek, slot("cheek"));
            assert_eq!(p.feet, slot("feet"));
            assert_eq!(p.loop_, slot("loop_"));
            assert_eq!(p.iris_left, slot("iris_left"));
            assert_eq!(p.iris_right, slot("iris_right"));
            for (i, extra) in variant.extra.iter().enumerate() {
                let name = slots["extra"][i].as_str().unwrap();
                assert_eq!(*extra, hex(&colours[name]), "{} extra {i}", variant.id);
            }
        }
    }

    #[test]
    fn the_caillou_the_melow_the_sprig_and_the_tiggy_are_there_in_the_checkout() {
        assert!(CAILLOU.available());
        assert!(MELOW.available());
        assert!(SPRIG.available());
        assert!(TIGGY.available());
        assert_eq!(offered(), vec![&JELLY, &CAILLOU, &MELOW, &SPRIG, &TIGGY]);
    }

    #[test]
    fn a_missing_kind_falls_back_to_the_jelly() {
        let all = |_: &Kind| true;
        let jelly_only = |kind: &Kind| kind.id == "jelly";
        assert_eq!(chosen("caillou", all), &CAILLOU);
        assert_eq!(chosen("caillou", jelly_only), &JELLY);
        assert_eq!(chosen("tiggy", all), &TIGGY);
        assert_eq!(chosen("tiggy", jelly_only), &JELLY);
        assert_eq!(chosen("melow", all), &MELOW);
        assert_eq!(chosen("melow", jelly_only), &JELLY);
        assert_eq!(chosen("sprig", all), &SPRIG);
        assert_eq!(chosen("sprig", jelly_only), &JELLY);
        assert_eq!(chosen("unicorn", all), &JELLY);
        assert_eq!(chosen("", all), &JELLY);
    }

    #[test]
    fn each_kind_plays_with_its_own_toys() {
        let looks = |kind: &Kind| kind.toys.iter().map(|t| t.look).collect::<Vec<_>>();
        assert_eq!(
            looks(&JELLY),
            [ToyLook::Bubbleberries, ToyLook::Marble, ToyLook::Suds]
        );
        assert_eq!(looks(&CAILLOU), [ToyLook::Crystals, ToyLook::Pebble]);
        assert_eq!(looks(&TIGGY), [ToyLook::Yarn, ToyLook::Feather]);
        assert_eq!(looks(&MELOW), [ToyLook::Juice, ToyLook::BeachBall]);
        assert_eq!(looks(&SPRIG), [ToyLook::WateringCan, ToyLook::Dandelion]);
        assert!(!SPRIG.plays(ToyPlay::Hiccup) && SPRIG.plays(ToyPlay::Dish));
        assert!(!MELOW.plays(ToyPlay::Hiccup) && MELOW.plays(ToyPlay::Dish));
        assert!(JELLY.plays(ToyPlay::Hiccup));
        assert!(!CAILLOU.plays(ToyPlay::Hiccup) && CAILLOU.plays(ToyPlay::Dish));
        assert!(!TIGGY.plays(ToyPlay::Dish) && TIGGY.plays(ToyPlay::Marble));
        // Each look once, and its prop beside the kind's asset (the jelly's
        // own are always there).
        for kind in KINDS {
            let mut seen = looks(kind);
            seen.dedup();
            assert_eq!(seen.len(), kind.toys.len(), "{}", kind.id);
            let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/creatures")
                .join(kind.folder);
            for toy in kind.toys {
                assert!(
                    folder.join(toy.look.prop()).is_file(),
                    "{}: {}",
                    kind.id,
                    toy.look.prop()
                );
            }
        }
    }

    #[test]
    fn the_jelly_is_there_in_the_checkout() {
        assert_eq!(
            JELLY.dev_path(),
            PathBuf::from(super::super::asset::DEV_PATH)
        );
        assert!(JELLY.available());
        assert_eq!(offered()[0], &JELLY);
    }
}
