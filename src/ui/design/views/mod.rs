//! The skinned views: custom NSViews drawn in layers from the design's
//! tokens, never AppKit's bezels. Each shows the five states (default,
//! hover, focus, pressed, disabled), takes the keyboard, has an
//! accessibility role and label, and redraws itself when the palette
//! changes.
//!
//! What the pages are built of, shared so no page invents its own: a
//! [`ListRow`], a side list's [`SideEntry`], a [`SectionLabel`], a
//! [`Card`], a [`SettingsRow`], a [`Choice`] (segmented, or a page's
//! sub-tabs), an [`EmptyState`], the page's scrolling column
//! ([`PageScroll`]), a run of text that recolors itself ([`Paragraph`]),
//! beside the buttons, the [`Toggle`], the counter and the field a
//! conversation is written in ([`ChatField`]). Whatever sits on a card
//! says so with [`Surface::Paper2`], so a quiet pebble never melts into it.

pub mod badge;
pub mod button;
pub mod card;
pub mod chat_field;
pub mod choice;
pub mod empty_state;
pub mod icon_view;
pub mod list_row;
pub mod page_scroll;
pub mod paragraph;
pub mod pebble_view;
pub mod section_label;
pub mod settings_row;
pub mod side_entry;
pub mod skin;
pub mod toggle;

pub use badge::CounterBadge;
pub use button::{ButtonContent, ButtonKind, PebbleButton};
pub use card::Card;
pub use chat_field::ChatField;
pub use choice::{Choice, ChoiceKind, ChoiceOption};
pub use empty_state::EmptyState;
pub use icon_view::IconView;
pub use list_row::{ListRow, RowContent};
pub use page_scroll::PageScroll;
pub use paragraph::Paragraph;
pub use pebble_view::Pebble;
pub use section_label::SectionLabel;
pub use settings_row::SettingsRow;
pub use side_entry::SideEntry;
pub use skin::{State, Surface};
pub use toggle::Toggle;

#[cfg(test)]
mod tests {
    use objc2::ClassType;

    #[test]
    fn every_design_view_class_registers() {
        let names = [
            super::badge::CounterBadge::class().name(),
            super::button::PebbleButton::class().name(),
            super::card::CardContent::class().name(),
            super::chat_field::ChatField::class().name(),
            super::choice::Choice::class().name(),
            super::empty_state::EmptyState::class().name(),
            super::icon_view::IconView::class().name(),
            super::list_row::ListRow::class().name(),
            super::page_scroll::PageScrollView::class().name(),
            super::page_scroll::PageDocument::class().name(),
            super::paragraph::Paragraph::class().name(),
            super::paragraph::SelectableText::class().name(),
            super::pebble_view::Pebble::class().name(),
            super::section_label::SectionLabel::class().name(),
            super::settings_row::SettingsRow::class().name(),
            super::side_entry::SideEntry::class().name(),
            super::toggle::Toggle::class().name(),
        ];
        for name in names {
            let name = name.to_str().unwrap_or_default();
            assert!(name.starts_with("Wibble"), "{name}");
        }
        assert_eq!(names.len(), 17);
    }
}
