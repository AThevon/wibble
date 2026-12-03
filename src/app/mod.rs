//! The running app: the tick, the windows, the modules, the menus. The
//! only layer that knows them all.
//!
//! [`run`] builds the [`core::Core`] on the main thread and hands the
//! thread to AppKit; from then on the display's frames or a timer (`ticker`)
//! tick the core (`tick`) at the pace `cadence` picks, and AppKit callbacks post `signals` to it.

mod alert;
mod cadence;
mod carry;
mod core;
mod expression;
mod glance;
mod hiding;
mod host;
pub mod menu;
pub mod menu_bar;
mod owed;
pub mod pocket;
mod relocate;
mod remark;
pub mod report;
mod settings;
mod setup;
pub mod signals;
pub mod stances;
mod swap;
mod talk;
mod tick;
mod ticker;
pub mod welcome;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

/// Starts Wibble on the main thread and runs until it quits.
pub fn run() {
    let Some(main_thread) = MainThreadMarker::new() else {
        eprintln!("wibble: the app must start on the main thread");
        std::process::exit(1);
    };
    // The local log first: a crash from here on leaves its trace.
    crate::log::start();
    let application = NSApplication::sharedApplication(main_thread);
    // No Dock icon and no menu bar of its own: it lives on the desktop.
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    // From its disk image or a temporary copy: the offer to move to
    // Applications, before anything starts (a yes ends this process).
    let put_off = relocate::at_launch(main_thread);
    let mut core = core::Core::start(main_thread);
    if put_off {
        core.remember_put_off();
    }
    core::CORE.with(|cell| *cell.borrow_mut() = Some(core));
    application.run();
}
