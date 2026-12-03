//! Wibble's skin for the detail view: a terrarium of cut paper
//! (docs/design.md). The sky by the hour, the top band with the creature's
//! name and the close pebble, the nav column and the sheet, the ground and
//! the habitat's decor; the window comes out of the creature and goes back
//! in. What it shows (the places and their pages) is the flow's
//! (`ui::detail::flow`); `ui::detail::DetailWindow` puts the two together.

pub mod band;
pub mod click;
pub mod header;
pub mod layout;
pub mod nav;
pub mod opening;
pub mod scenery;
