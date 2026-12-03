//! The floating-panel setup every Wibble window shares: no frame, no
//! activation, see-through, above other apps on every Space, in
//! screenshots and sharing or not as `privacy` says.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSPanel, NSPopUpMenuWindowLevel, NSStatusWindowLevel,
    NSWindowCollectionBehavior, NSWindowLevel, NSWindowStyleMask,
};
use objc2_foundation::NSRect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloatStyle {
    /// The creature and its props: above apps, never in the window cycle.
    Creature,
    /// The creature's menu: above the creature and the detail view.
    Menu,
    /// The detail view over the creature's head.
    Detail,
}

impl FloatStyle {
    fn level(self) -> NSWindowLevel {
        match self {
            FloatStyle::Creature | FloatStyle::Detail => NSStatusWindowLevel,
            FloatStyle::Menu => NSPopUpMenuWindowLevel,
        }
    }

    fn behaviour(self) -> NSWindowCollectionBehavior {
        use NSWindowCollectionBehavior as Behave;
        let everywhere = Behave::CanJoinAllSpaces | Behave::FullScreenAuxiliary;
        match self {
            FloatStyle::Creature => everywhere | Behave::Stationary | Behave::IgnoresCycle,
            FloatStyle::Menu => everywhere | Behave::Transient,
            FloatStyle::Detail => everywhere,
        }
    }

    /// Whether the window hears the pointer move without a button down.
    fn hears_moves(self) -> bool {
        matches!(self, FloatStyle::Creature | FloatStyle::Menu)
    }
}

/// The frame style of every Wibble panel: borderless, never activating Wibble.
pub fn frame_style() -> NSWindowStyleMask {
    NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel
}

/// Borderless, non-activating, transparent, no system shadow, on every Space
/// and over full-screen apps, kept when the app deactivates; level and
/// behaviour per `style`.
pub fn dress(panel: &NSPanel, style: FloatStyle) {
    let window = panel;
    window.setStyleMask(frame_style());
    // SAFETY: Rust owns the panel through `Retained`; AppKit must not also
    // release it when it closes.
    unsafe { window.setReleasedWhenClosed(false) };
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setHidesOnDeactivate(false);
    window.setLevel(style.level());
    window.setCollectionBehavior(style.behaviour());
    window.setAcceptsMouseMovedEvents(style.hears_moves());
    // In screenshots and sharing or not, as the one choice says now.
    super::privacy::follow(window);
    match style {
        FloatStyle::Menu => window.setBecomesKeyOnlyIfNeeded(false),
        FloatStyle::Detail => window.setFloatingPanel(true),
        FloatStyle::Creature => {}
    }
}

/// A new panel at `frame` (screen points), dressed for `style`.
pub fn panel(mtm: MainThreadMarker, frame: NSRect, style: FloatStyle) -> Retained<NSPanel> {
    let backing = NSBackingStoreType::Buffered;
    let fresh = NSPanel::alloc(mtm);
    let made = NSPanel::initWithContentRect_styleMask_backing_defer(
        fresh,
        frame,
        frame_style(),
        backing,
        false,
    );
    dress(&made, style);
    made
}

#[cfg(test)]
mod tests {
    use objc2_app_kit::{NSPopUpMenuWindowLevel, NSStatusWindowLevel, NSWindowCollectionBehavior};

    use super::FloatStyle;

    #[test]
    fn the_menu_floats_above_the_creature_and_the_detail_view() {
        assert_eq!(FloatStyle::Creature.level(), NSStatusWindowLevel);
        assert_eq!(FloatStyle::Detail.level(), NSStatusWindowLevel);
        assert_eq!(FloatStyle::Menu.level(), NSPopUpMenuWindowLevel);
        assert!(FloatStyle::Menu.level() > FloatStyle::Detail.level());
    }

    #[test]
    fn every_style_follows_the_user_across_spaces() {
        for style in [FloatStyle::Creature, FloatStyle::Menu, FloatStyle::Detail] {
            let behaviour = style.behaviour();
            assert!(behaviour.contains(NSWindowCollectionBehavior::CanJoinAllSpaces));
            assert!(behaviour.contains(NSWindowCollectionBehavior::FullScreenAuxiliary));
        }
        assert!(
            FloatStyle::Creature
                .behaviour()
                .contains(NSWindowCollectionBehavior::IgnoresCycle)
        );
        assert!(
            FloatStyle::Menu
                .behaviour()
                .contains(NSWindowCollectionBehavior::Transient)
        );
        assert!(!FloatStyle::Detail.hears_moves());
    }
}
