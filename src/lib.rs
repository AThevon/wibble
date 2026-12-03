//! Wibble: a small 3D creature that lives on your Mac's desktop.
//!
//! Everything is in this library; `src/main.rs` only calls [`app::run`].
//! Layers, from the bottom: `creature` (the shared contracts), `behavior`,
//! `motion` and `render` (pure or Metal, no AppKit), `module` (the module
//! contract), `ui` (AppKit views and windows), `modules` (the modules), and
//! `app` (the running app, which ties them together).

pub mod app;
pub mod behavior;
pub mod creature;
pub mod daytime;
pub mod env;
pub mod i18n;
pub mod install;
pub mod log;
pub mod module;
pub mod modules;
pub mod motion;
pub mod paths;
pub mod prefs;
pub mod render;
pub mod report;
pub mod safe_boot;
pub mod ui;
