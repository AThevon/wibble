//! AppKit views and windows. Imports `module` (the contract's types),
//! `i18n`, `creature`, `behavior` (types only), `motion`, `render`,
//! `daytime` and `paths`; never `app` nor `modules`.

pub mod alert;
#[cfg(test)]
mod class_tests;
pub mod creature_menu;
pub mod creature_view;
pub mod creature_window;
pub mod cursor;
pub mod design;
pub mod detail;
pub mod displays;
pub mod drag;
pub mod floating;
pub mod frame_link;
pub mod held;
pub mod hotkey;
pub mod key_panel;
pub mod main_menu;
pub mod open;
pub mod pasteboard;
pub mod pocket;
pub mod pocket_editor;
pub mod portraits;
pub mod power;
pub mod privacy;
pub mod report_sheet;
pub mod settings_page;
pub mod speech;
pub mod status_item;
pub mod talk_page;
pub mod target;
pub mod terrarium;
pub mod top_down;
pub mod touch;
pub mod welcome;
pub mod window_watch;
