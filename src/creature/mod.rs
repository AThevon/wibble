//! The 3D creature's shared contracts: what the asset holds, what the
//! behaviour hands the animator each tick, what the animator hands the
//! renderer, the reactions, its colours, its footprint on screen, how each
//! kind moves and plays (`temperament`), a kind's own play with its toys
//! (`play`), and the kinds of wibble there are
//! (`kind`).
//!
//! Pure logic, no AppKit and no Metal, tested with `cargo test`. The asset,
//! the motion engine (`crate::motion`) and the renderer (`crate::render`) are
//! built in parallel against these types; docs/creature.md describes the
//! creature itself.
//!
//! Space: everything 3D stays in glTF space, in meters: Y up, the creature
//! facing +Z (toward the viewer), its left side (bones `_L`) toward +X, its
//! origin on the ground between the feet. Nothing is converted at load.

pub mod asset;
pub mod face;
pub mod footprint;
pub mod frame;
pub mod kind;
pub mod palette;
pub mod physics;
pub mod play;
pub mod pose;
pub mod reaction;
pub mod scene;
pub mod temperament;

pub use asset::{CreatureAsset, MaterialKind};
pub use face::FaceParams;
pub use footprint::Footprint;
pub use frame::CreatureFrame;
pub use kind::Kind;
pub use palette::Palette;
pub use pose::{Pose, Transform};
pub use reaction::{Reaction, ReactionQueue};
pub use scene::CreatureScene;
