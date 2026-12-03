//! How a kind's materials are shaded, read from its asset, never from its
//! id: the meta's `palette.material_slots` names the palette slot each
//! material wears, and a slot names a surface. The jelly's slots (`body`,
//! `feet`, `loop`, ...) keep its gummy shading; a mineral kind's (`stone`,
//! `limbs`, `crystal`: docs/caillou.md) get the stone, clay and crystal
//! shaders, a furry kind's (`fur`, `nose`, `whisker` and a fixed colour's
//! prop: docs/tiggy.md) the plush fur, its glossy nose, hairline whiskers
//! and a matte prop, a fruity kind's (`rind`, `limb`, `stem`, `leaf`,
//! `frame`, `fixed.lens`, `fixed.juice`: docs/melow.md) a waxy rind, vine
//! limbs, a stem, a see-through leaf, a glossy frame and mirror lenses, a
//! potted plant's (`pot`, `soil`, `petal`, the bud's stem and heart, and
//! the fruity kind's `limb`, `stem` and `leaf` slots: docs/sprig.md) a clay
//! pot glazed as its variant says, crumbly soil, clay limbs, a satin stem,
//! leaves lit through and soft petals, all under the same light rig,
//! tonemap, edge and shadow. A kind without a
//! meta, or a material the meta does not name, is shaded as the jelly's.
//!
//! The crystals' light is eased here, frame to frame
//! ([`CrystalLight`]): whatever the clips key, it swells and fades over a
//! few frames, and its modes (`ctrl_geode`) become amounts the shader blends.

use std::path::Path;

use glam::Vec3;

use crate::creature::asset::{CreatureAsset, MaterialKind};
use crate::creature::face::{CrystalMode, FaceParams};
use crate::creature::pose::Pose;

/// The shading a material gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The jelly's gummy body, feet, antenna (by its `MaterialKind`).
    Jelly,
    /// A matte stone shell: masks R the agate band, G the cheeks, B the
    /// speckles, A the geode's bowl; COLOR_0 AO, convexity, height, the
    /// geode's proximity.
    Stone,
    /// Matte clay (a mineral kind's arms and legs).
    Clay,
    /// Faceted crystals: COLOR_0 R a shade per facet, G the crystal's id,
    /// B along it.
    Crystal,
    /// Short plush fur (a velvet sheen, a fuzzy rim): masks R the stripes,
    /// G the blush, B the cream, A the skin; COLOR_0 AO, convexity,
    /// height and the face plate on the body, AO, thickness, part id and
    /// along on the limbs, ears and tail.
    Fur,
    /// A little glossy nose, its palette's `loop_`.
    Nose,
    /// Hairline whiskers, `Variant::extra[0]`: never thinner than a pixel,
    /// fading instead.
    Whisker,
    /// A matte prop of a fixed colour (`fixed.<name>`: the meta's
    /// `palette.fixed`), the pebble a tiggy knocks off.
    Prop,
    /// A fresh fruit's waxy rind: masks R the stripes, G the blush, B the
    /// netting (raised), A the speckles; COLOR_0 AO, convexity, height,
    /// the face.
    Rind,
    /// A fruity kind's vine arms, hands, legs and feet (the soles, mask B
    /// in their tile).
    Limb,
    /// Its stem and brows, its palette's `loop_`.
    Stem,
    /// Its leaf, `Variant::extra[0]`, thin and lit through, its veins mask R.
    Leaf,
    /// Its sunglasses' glossy frame, `Variant::extra[1]`.
    Frame,
    /// Its lenses (`fixed.lens`): dark mirrors of a sky (`fixed.lens_sky`),
    /// drawn over its eyes, which show through as `ctrl_glasses.y` rises.
    Lens,
    /// A juice box (`fixed.juice`, its label band and its straw).
    Juice,
    /// A potted plant's clay pot (docs/sprig.md): masks R the glaze (how
    /// glossy: its variant's `glaze`), G the blush, B the painted band, A
    /// hairline cracks; COLOR_0 AO, convexity, the rim, the face. On a
    /// potted kind its `limb`, `stem` and `leaf` are its own too: clay
    /// limbs, a satin stem, leaves with two faces lit through.
    Pot,
    /// Its soil: masks R crumbs, G damp patches, B grits.
    Soil,
    /// Its bud: the calyx in its stem's colour (COLOR_0.b 0), the flower's
    /// heart (COLOR_0.b 1) in its variant's `heart`, dusted with pollen.
    Bud,
    /// Its petals, `Variant::extra[1]`: their base deeper (mask G), fine
    /// streaks (mask R), soft and a little see-through.
    Petal,
}

impl Surface {
    /// The surface a palette slot names.
    fn of_slot(slot: &str) -> Self {
        match slot {
            "stone" => Self::Stone,
            "limbs" => Self::Clay,
            "crystal" => Self::Crystal,
            "fur" => Self::Fur,
            "nose" => Self::Nose,
            "whisker" => Self::Whisker,
            "rind" => Self::Rind,
            "limb" => Self::Limb,
            "stem" => Self::Stem,
            "leaf" => Self::Leaf,
            "frame" => Self::Frame,
            "fixed.lens" => Self::Lens,
            "fixed.juice" => Self::Juice,
            "pot" => Self::Pot,
            "soil" => Self::Soil,
            "petal" => Self::Petal,
            // `M_bud`'s slot names both its colours (docs/sprig.md).
            bud if bud.starts_with("stem") && bud.contains("heart") => Self::Bud,
            fixed if fixed.starts_with("fixed.") => Self::Prop,
            _ => Self::Jelly,
        }
    }
}

/// A kind's look.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// Material name and its surface, for the materials not shaded as the jelly.
    surfaces: Vec<(String, Surface)>,
    /// The dust it raises, linear RGB.
    pub dust: Vec3,
    /// Where its geode sits at rest (creature meters): the recolor sweeps
    /// out from there, the crystals' halo shines round it.
    pub geode: Vec3,
    /// The skin joint that carries the geode, if it has one.
    pub geode_joint: Option<usize>,
    /// A prop's fixed colour (`Surface::Prop`), linear.
    pub prop: Vec3,
    /// A fruity kind's fixed colours (`Surface::Rind`), linear.
    pub fruit: Fruit,
    /// A potted plant's variants and fixed colours (`Surface::Pot`).
    pub plant: Plant,
}

/// A potted plant's colours beyond the app's palette (docs/sprig.md, the
/// meta's `palette`): each variant's flower heart and how glossy its
/// pot's glaze is, and its fixed colours, linear.
#[derive(Clone, Debug, PartialEq)]
pub struct Plant {
    /// Per variant: its pot (to know it by), its heart, its glaze 0..1.
    pub variants: Vec<PlantVariant>,
    /// The pollen, the water, the soil's crumbs.
    pub pollen: Vec3,
    pub water: Vec3,
    pub crumb: Vec3,
}

/// One variant of a potted plant's, as its meta gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlantVariant {
    pub pot: Vec3,
    pub heart: Vec3,
    pub glaze: f32,
}

impl Default for PlantVariant {
    fn default() -> Self {
        let rgb = crate::creature::palette::linear;
        Self {
            pot: rgb([0xD9, 0x77, 0x3F]),
            heart: rgb([0xF0, 0x8C, 0x2A]),
            glaze: 0.18,
        }
    }
}

impl Default for Plant {
    fn default() -> Self {
        let rgb = crate::creature::palette::linear;
        Self {
            variants: Vec::new(),
            pollen: rgb([0xFF, 0xE3, 0x6A]),
            water: rgb([0x8F, 0xD3, 0xF4]),
            crumb: rgb([0x6B, 0x4A, 0x32]),
        }
    }
}

impl Plant {
    /// From a meta's `palette`: its variants' `heart` and `glaze`, its
    /// `fixed` colours (the defaults' where it has none).
    fn from_palette(palette: &serde_json::Value) -> Self {
        let base = Self::default();
        let rgb = |value: &serde_json::Value| {
            value
                .as_str()
                .and_then(hex)
                .map(crate::creature::palette::linear)
        };
        let variants = palette["variants"]
            .as_object()
            .map(|variants| {
                variants
                    .values()
                    .filter_map(|v| {
                        Some(PlantVariant {
                            pot: rgb(&v["pot"])?,
                            heart: rgb(&v["heart"])?,
                            glaze: v["glaze"].as_f64().unwrap_or(0.2).clamp(0.0, 1.0) as f32,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let fixed = &palette["fixed"];
        Self {
            variants,
            pollen: rgb(&fixed["pollen"]).unwrap_or(base.pollen),
            water: rgb(&fixed["water"]).unwrap_or(base.water),
            crumb: rgb(&fixed["crumb"]).unwrap_or(base.crumb),
        }
    }

    /// The variant whose pot is `body` (linear: the palette's), the nearest
    /// one if none is exactly; the default's without variants.
    pub fn variant(&self, body: Vec3) -> PlantVariant {
        self.variants
            .iter()
            .min_by(|a, b| {
                a.pot
                    .distance_squared(body)
                    .total_cmp(&b.pot.distance_squared(body))
            })
            .copied()
            .unwrap_or_default()
    }
}

/// A fruity kind's fixed colours (docs/melow.md, the meta's
/// `palette.fixed`), linear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fruit {
    /// The lenses' deep glass, and the sunset they mirror.
    pub lens: Vec3,
    pub lens_sky: Vec3,
    /// The speckles' colour, and how far the rind is mixed toward it.
    pub speckle: Vec3,
    pub speckle_mix: f32,
    /// The juice box: its carton, its label band, its straw.
    pub juice: Vec3,
    pub juice_label: Vec3,
    pub straw: Vec3,
}

impl Default for Fruit {
    fn default() -> Self {
        let rgb = crate::creature::palette::linear;
        Self {
            lens: rgb([0x22, 0x1A, 0x3E]),
            lens_sky: rgb([0xFF, 0x8A, 0x4C]),
            speckle: rgb([0xFF, 0xFF, 0xFF]),
            speckle_mix: 0.32,
            juice: rgb([0xFF, 0x8A, 0x3D]),
            juice_label: rgb([0xFF, 0xF4, 0xE0]),
            straw: rgb([0xFF, 0x5A, 0x6A]),
        }
    }
}

impl Fruit {
    /// From a meta's `palette`: its `fixed` colours, the defaults' where
    /// it has none.
    fn from_palette(palette: &serde_json::Value) -> Self {
        let base = Self::default();
        let fixed = &palette["fixed"];
        let colour = |name: &str, or: Vec3| {
            fixed[name]
                .as_str()
                .and_then(hex)
                .map_or(or, crate::creature::palette::linear)
        };
        Self {
            lens: colour("lens", base.lens),
            lens_sky: colour("lens_sky", base.lens_sky),
            speckle: colour("speckle", base.speckle),
            speckle_mix: palette["speckle_mix"]
                .as_f64()
                .map_or(base.speckle_mix, |m| m.clamp(0.0, 1.0) as f32),
            juice: colour("juice", base.juice),
            juice_label: colour("juice_label", base.juice_label),
            straw: colour("straw", base.straw),
        }
    }
}

/// The meta's `palette.fixed.dust` when it has none (`#CFC4B8`).
const DUST: [u8; 3] = [0xCF, 0xC4, 0xB8];
/// A prop's colour when the meta has none (`#9A938C`, a pebble).
const PROP: [u8; 3] = [0x9A, 0x93, 0x8C];
/// Caillou's geode, when the asset has no `geode` bone: for a kind without
/// one, the top of its head, where a recolor starts.
const GEODE: Vec3 = Vec3::new(0.0, 0.58, -0.06);

impl Default for Look {
    fn default() -> Self {
        Self {
            surfaces: Vec::new(),
            dust: crate::creature::palette::linear(DUST),
            geode: GEODE,
            geode_joint: None,
            prop: crate::creature::palette::linear(PROP),
            fruit: Fruit::default(),
            plant: Plant::default(),
        }
    }
}

impl Look {
    /// The look of `asset`, from its meta beside it (none: the jelly's).
    pub fn of(asset: &CreatureAsset) -> Self {
        let mut look = asset
            .meta_path()
            .and_then(|path| Self::from_meta(&path))
            .unwrap_or_default();
        if let Some(bone) = asset.skeleton.find("geode") {
            let world = Pose::rest(&asset.skeleton).world(&asset.skeleton);
            if let Some(m) = world.get(bone) {
                look.geode = m.w_axis.truncate();
            }
            look.geode_joint = (bone < asset.skeleton.skin_joints).then_some(bone);
        }
        look
    }

    fn from_meta(path: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        let meta: serde_json::Value = serde_json::from_str(&text).ok()?;
        Some(Self::from_json(&meta))
    }

    /// The look a meta's JSON gives.
    pub fn from_json(meta: &serde_json::Value) -> Self {
        let palette = &meta["palette"];
        let surfaces = palette["material_slots"]
            .as_object()
            .map(|slots| {
                slots
                    .iter()
                    .filter_map(|(material, slot)| {
                        let surface = Surface::of_slot(slot.as_str()?);
                        (surface != Surface::Jelly).then(|| (material.clone(), surface))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let dust = palette["fixed"]["dust"]
            .as_str()
            .and_then(hex)
            .unwrap_or(DUST);
        // The first material that wears a fixed colour shaded as a prop
        // gives the prop's.
        let prop = palette["material_slots"]
            .as_object()
            .and_then(|slots| {
                slots.values().find_map(|slot| {
                    let slot = slot.as_str()?;
                    if Surface::of_slot(slot) != Surface::Prop {
                        return None;
                    }
                    let name = slot.strip_prefix("fixed.")?;
                    palette["fixed"][name].as_str().and_then(hex)
                })
            })
            .unwrap_or(PROP);
        Self {
            surfaces,
            dust: crate::creature::palette::linear(dust),
            geode: GEODE,
            geode_joint: None,
            prop: crate::creature::palette::linear(prop),
            fruit: Fruit::from_palette(palette),
            plant: Plant::from_palette(palette),
        }
    }

    /// How the material `kind` is shaded.
    pub fn surface(&self, kind: &MaterialKind) -> Surface {
        let name = match kind {
            MaterialKind::Body => "M_body",
            MaterialKind::Feet => "M_feet",
            MaterialKind::Other(name) => name.as_str(),
            _ => return Surface::Jelly,
        };
        self.surfaces
            .iter()
            .find(|(material, _)| material == name)
            .map_or(Surface::Jelly, |&(_, surface)| surface)
    }

    /// Whether it is a mineral (a stone shell): its lids are stone, its
    /// particles a stone's (hearts for bubbles, tinted sparkles).
    pub fn mineral(&self) -> bool {
        self.surfaces.iter().any(|(_, s)| *s == Surface::Stone)
    }

    /// Whether it is furry: its lids are fur, its pupils may narrow to a
    /// slit, its mouth is a cat's, its dust is tufts of its fur, its z a
    /// letter and its bubbles a cream comic's.
    pub fn furry(&self) -> bool {
        self.surfaces.iter().any(|(_, s)| *s == Surface::Fur)
    }

    /// Whether it is fruity (a rind): its lids are rind, its drops juice,
    /// its snaps and strums little notes.
    pub fn fruity(&self) -> bool {
        self.surfaces.iter().any(|(_, s)| *s == Surface::Rind)
    }

    /// Whether it is a potted plant (a clay pot): its lids are clay, its
    /// limbs, stem and leaf its own, its dust pollen, crumbs or seeds as
    /// its events say, its drops water.
    pub fn potted(&self) -> bool {
        self.surfaces.iter().any(|(_, s)| *s == Surface::Pot)
    }

    /// Whether petting raises hearts (a mineral's, a furry, a fruity or a
    /// potted kind's: only the jelly blows soap).
    pub fn hearts(&self) -> bool {
        self.mineral() || self.furry() || self.fruity() || self.potted()
    }
}

/// `#RRGGBB` as bytes.
fn hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// The crystals' light as the shader reads it, eased frame to frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrystalLight {
    /// How lit, 0 .. 1.
    pub level: f32,
    /// How much it jitters, 0 .. 1 (`Flicker`).
    pub flicker: f32,
    /// How much it twinkles, 0 .. 1 (`Twinkle`).
    pub twinkle: f32,
    /// The flash, 0 .. 1 (`Flash`): a swell to white, never a strobe.
    pub flash: f32,
    /// How dull, 0 .. 1 (`Dim`).
    pub dim: f32,
    /// How much it breathes on its own, 0 .. 1 (`Breathe`).
    pub breathe: f32,
}

impl CrystalLight {
    /// What `face` asks for, before easing.
    pub fn target(face: &FaceParams) -> Self {
        let mode = face.crystal_mode;
        let is = |m: CrystalMode| f32::from(u8::from(mode == m));
        Self {
            level: face.freckles.clamp(0.0, 1.0),
            flicker: if mode == CrystalMode::Flicker {
                face.flicker.clamp(0.0, 1.0).max(0.35)
            } else {
                face.flicker.clamp(0.0, 1.0)
            },
            twinkle: is(CrystalMode::Twinkle),
            flash: is(CrystalMode::Flash),
            dim: is(CrystalMode::Dim),
            breathe: is(CrystalMode::Breathe),
        }
    }

    /// Eases from `self` toward `target` over `dt` seconds: the light
    /// rises in about a tenth of a second and fades over a third, so no
    /// key ever flashes it on or off.
    pub fn ease(self, target: Self, dt: f32) -> Self {
        let step = |from: f32, to: f32, rise: f32, fall: f32| {
            let tau = if to > from { rise } else { fall };
            from + (to - from) * (1.0 - (-dt.max(0.0) / tau).exp())
        };
        Self {
            level: step(self.level, target.level, 0.10, 0.35),
            flicker: step(self.flicker, target.flicker, 0.08, 0.30),
            twinkle: step(self.twinkle, target.twinkle, 0.20, 0.40),
            flash: step(self.flash, target.flash, 0.06, 0.30),
            dim: step(self.dim, target.dim, 0.25, 0.25),
            breathe: step(self.breathe, target.breathe, 0.6, 0.6),
        }
    }

    /// How strong the halo round lit crystals is: none at rest, soft when
    /// happy, fullest on a flash.
    pub fn halo(&self) -> f32 {
        let lit = ((self.level.max(self.flash) - 0.2) / 0.7).clamp(0.0, 1.0);
        lit * lit * (3.0 - 2.0 * lit) * (1.0 - 0.7 * self.dim)
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.level, self.flicker, self.twinkle, self.flash]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creature::face::FaceParams;

    #[test]
    fn the_meta_names_the_surfaces() {
        let meta = serde_json::json!({
            "palette": {
                "material_slots": {
                    "M_body": "stone",
                    "M_crystal": "crystal",
                    "M_feet": "limbs",
                    "M_eye_L": "iris"
                },
                "fixed": { "dust": "#102030" }
            }
        });
        let look = Look::from_json(&meta);
        assert_eq!(look.surface(&MaterialKind::Body), Surface::Stone);
        assert_eq!(look.surface(&MaterialKind::Feet), Surface::Clay);
        assert_eq!(
            look.surface(&MaterialKind::Other("M_crystal".into())),
            Surface::Crystal
        );
        assert_eq!(look.surface(&MaterialKind::Film), Surface::Jelly);
        assert!(look.mineral());
        assert_eq!(
            look.dust,
            crate::creature::palette::linear([0x10, 0x20, 0x30])
        );
    }

    #[test]
    fn a_furry_meta_names_its_fur() {
        let meta = serde_json::json!({
            "palette": {
                "material_slots": {
                    "M_body": "fur",
                    "M_feet": "fur",
                    "M_eye_L": "iris",
                    "M_nose": "nose",
                    "M_whisker": "whisker",
                    "M_prop": "fixed.pebble"
                },
                "fixed": { "pebble": "#102030", "dust": "#E8DCCB" }
            }
        });
        let look = Look::from_json(&meta);
        assert_eq!(look.surface(&MaterialKind::Body), Surface::Fur);
        assert_eq!(look.surface(&MaterialKind::Feet), Surface::Fur);
        let other = |name: &str| look.surface(&MaterialKind::Other(name.into()));
        assert_eq!(other("M_nose"), Surface::Nose);
        assert_eq!(other("M_whisker"), Surface::Whisker);
        assert_eq!(other("M_prop"), Surface::Prop);
        assert_eq!(
            look.prop,
            crate::creature::palette::linear([0x10, 0x20, 0x30])
        );
        assert!(look.furry() && look.hearts() && !look.mineral());
        let jelly = Look::default();
        assert!(!jelly.furry() && !jelly.hearts());
    }

    #[test]
    fn a_fruity_meta_names_its_rind_and_its_glasses() {
        let meta = serde_json::json!({
            "palette": {
                "material_slots": {
                    "M_body": "rind",
                    "M_feet": "limb",
                    "M_eye_L": "iris",
                    "M_brow": "stem",
                    "M_stem": "stem",
                    "M_leaf": "leaf",
                    "M_glasses_frame": "frame",
                    "M_glasses_lens": "fixed.lens",
                    "M_prop": "fixed.juice"
                },
                "fixed": { "lens": "#102030", "lens_sky": "#A0B0C0", "juice": "#FF0000" },
                "speckle_mix": 0.5
            }
        });
        let look = Look::from_json(&meta);
        assert_eq!(look.surface(&MaterialKind::Body), Surface::Rind);
        assert_eq!(look.surface(&MaterialKind::Feet), Surface::Limb);
        let other = |name: &str| look.surface(&MaterialKind::Other(name.into()));
        assert_eq!(other("M_brow"), Surface::Stem);
        assert_eq!(other("M_stem"), Surface::Stem);
        assert_eq!(other("M_leaf"), Surface::Leaf);
        assert_eq!(other("M_glasses_frame"), Surface::Frame);
        assert_eq!(other("M_glasses_lens"), Surface::Lens);
        assert_eq!(other("M_prop"), Surface::Juice);
        let linear = crate::creature::palette::linear;
        assert_eq!(look.fruit.lens, linear([0x10, 0x20, 0x30]));
        assert_eq!(look.fruit.lens_sky, linear([0xA0, 0xB0, 0xC0]));
        assert_eq!(look.fruit.juice, linear([0xFF, 0x00, 0x00]));
        assert_eq!(look.fruit.speckle_mix, 0.5);
        // What it does not name keeps the defaults.
        assert_eq!(look.fruit.straw, Fruit::default().straw);
        // Its lens and its juice are no prop: the prop keeps its own.
        assert_eq!(look.prop, linear(PROP));
        assert!(look.fruity() && look.hearts() && !look.furry() && !look.mineral());
        assert!(!Look::default().fruity());
    }

    #[test]
    fn a_potted_meta_names_its_pot_and_its_plant() {
        let meta = serde_json::json!({
            "palette": {
                "material_slots": {
                    "M_body": "pot",
                    "M_soil": "soil",
                    "M_feet": "limb",
                    "M_eye_L": "iris",
                    "M_stem": "stem",
                    "M_leaf": "leaf",
                    "M_bud": "stem (COLOR_0.b 0) and heart (COLOR_0.b 1)",
                    "M_petal": "petal"
                },
                "variants": {
                    "a": { "pot": "#D9773F", "heart": "#F08C2A", "glaze": 0.18 },
                    "b": { "pot": "#3F7FCB", "heart": "#FFCF3A", "glaze": 0.92 }
                },
                "fixed": { "pollen": "#102030" }
            }
        });
        let look = Look::from_json(&meta);
        assert_eq!(look.surface(&MaterialKind::Body), Surface::Pot);
        assert_eq!(look.surface(&MaterialKind::Feet), Surface::Limb);
        let other = |name: &str| look.surface(&MaterialKind::Other(name.into()));
        assert_eq!(other("M_soil"), Surface::Soil);
        assert_eq!(other("M_bud"), Surface::Bud);
        assert_eq!(other("M_petal"), Surface::Petal);
        assert_eq!(other("M_leaf"), Surface::Leaf);
        assert!(look.potted() && look.hearts() && !look.fruity() && !look.mineral());
        assert!(!Look::default().potted());
        let linear = crate::creature::palette::linear;
        assert_eq!(look.plant.pollen, linear([0x10, 0x20, 0x30]));
        assert_eq!(look.plant.water, Plant::default().water);
        // Each variant known by its pot, the nearest one if none is exactly.
        let glazed = look.plant.variant(linear([0x3F, 0x7F, 0xCB]));
        assert_eq!(glazed.heart, linear([0xFF, 0xCF, 0x3A]));
        assert!((glazed.glaze - 0.92).abs() < 1e-6);
        let near_terracotta = look.plant.variant(linear([0xD0, 0x70, 0x40]));
        assert!((near_terracotta.glaze - 0.18).abs() < 1e-6);
        // Without variants, the default's.
        assert_eq!(Plant::default().variant(Vec3::ONE), PlantVariant::default());
    }

    #[test]
    fn without_slots_everything_is_the_jellys() {
        let look = Look::from_json(&serde_json::json!({
            "palette": { "material_slots": { "M_body": "body", "M_feet": "feet" } }
        }));
        assert_eq!(look.surface(&MaterialKind::Body), Surface::Jelly);
        assert!(!look.mineral());
        assert_eq!(Look::default().surface(&MaterialKind::Body), Surface::Jelly);
    }

    #[test]
    fn the_built_assets_have_their_looks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures");
        let jelly = root.join("jelly/jelly.glb");
        if jelly.is_file() {
            let look = Look::of(&CreatureAsset::load(&jelly).unwrap());
            assert!(!look.mineral());
        }
        let caillou = root.join("caillou/caillou.glb");
        if caillou.is_file() {
            let look = Look::of(&CreatureAsset::load(&caillou).unwrap());
            assert!(look.mineral());
            assert!(look.geode.y > 0.5, "the geode on its top: {}", look.geode);
        }
        let tiggy = root.join("tiggy/tiggy.glb");
        if tiggy.is_file() {
            let look = Look::of(&CreatureAsset::load(&tiggy).unwrap());
            assert!(look.furry() && !look.mineral());
        }
        let melow = root.join("melow/melow.glb");
        if melow.is_file() {
            let look = Look::of(&CreatureAsset::load(&melow).unwrap());
            assert!(look.fruity() && !look.furry() && !look.mineral());
        }
        if tiggy.is_file() {
            let look = Look::of(&CreatureAsset::load(&tiggy).unwrap());
            assert!(!look.fruity());
        }
        let sprig = root.join("sprig/sprig.glb");
        if sprig.is_file() {
            let look = Look::of(&CreatureAsset::load(&sprig).unwrap());
            assert!(look.potted() && !look.fruity() && !look.furry() && !look.mineral());
            assert_eq!(look.plant.variants.len(), 4, "its four variants");
        }
    }

    #[test]
    fn the_light_never_jumps() {
        let mut face = FaceParams {
            freckles: 1.0,
            crystal_mode: CrystalMode::Flash,
            ..FaceParams::default()
        };
        let mut light = CrystalLight::default();
        let target = CrystalLight::target(&face);
        let next = light.ease(target, 1.0 / 30.0);
        assert!(next.level < 0.35, "eased up: {}", next.level);
        assert!(next.flash < 0.5, "a swell, not a strobe: {}", next.flash);
        for _ in 0..30 {
            light = light.ease(target, 1.0 / 30.0);
        }
        assert!(light.level > 0.95 && light.flash > 0.95);
        face.freckles = 0.0;
        face.crystal_mode = CrystalMode::Calm;
        let fading = light.ease(CrystalLight::target(&face), 1.0 / 30.0);
        assert!(
            fading.level > 0.85,
            "fades slower than it rises: {}",
            fading.level
        );
    }

    #[test]
    fn the_halo_is_for_a_happy_light_only() {
        let at = |level| CrystalLight {
            level,
            ..CrystalLight::default()
        };
        assert_eq!(at(0.12).halo(), 0.0, "none at rest");
        assert!(at(0.5).halo() > 0.1 && at(0.5).halo() < at(0.9).halo());
        assert!((at(1.0).halo() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn panic_always_jitters_a_little() {
        let face = FaceParams {
            crystal_mode: CrystalMode::Flicker,
            ..FaceParams::default()
        };
        assert!(CrystalLight::target(&face).flicker >= 0.35);
    }
}
