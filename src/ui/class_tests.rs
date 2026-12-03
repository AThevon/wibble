//! Every Objective-C class the app defines registers. objc2 builds a class
//! the first time it is used, at the app's launch, and panics there when the
//! class cannot be made: ivars aligned past 8 bytes, a method whose types do
//! not match the one it overrides (checked in debug builds), a name taken
//! twice. Each class is made here instead, so a launch never finds out first.

use std::collections::HashSet;
use std::path::Path;

use objc2::ClassType;

/// The name of every class the app defines, registering each.
fn every_class() -> Vec<&'static str> {
    [
        super::creature_menu::view::MenuItem::class(),
        super::creature_menu::view::MenuPanel::class(),
        super::creature_menu::view::MenuView::class(),
        super::creature_view::MetalHostView::class(),
        super::creature_window::CreatureHost::class(),
        super::design::views::badge::CounterBadge::class(),
        super::design::views::button::PebbleButton::class(),
        super::design::views::card::CardContent::class(),
        super::design::views::chat_field::ChatField::class(),
        super::design::views::chat_field::ChatText::class(),
        super::design::views::choice::Choice::class(),
        super::design::views::empty_state::EmptyState::class(),
        super::design::views::icon_view::IconView::class(),
        super::design::views::list_row::ListRow::class(),
        super::design::views::page_scroll::PageDocument::class(),
        super::design::views::page_scroll::PageScroller::class(),
        super::design::views::page_scroll::PageScrollView::class(),
        super::design::views::paragraph::Paragraph::class(),
        super::design::views::paragraph::SelectableText::class(),
        super::design::views::pebble_view::Pebble::class(),
        super::design::views::section_label::SectionLabel::class(),
        super::design::views::settings_row::SettingsRow::class(),
        super::design::views::side_entry::SideEntry::class(),
        super::design::views::toggle::Toggle::class(),
        super::design::watch::Watcher::class(),
        super::frame_link::FrameTarget::class(),
        super::held::HeldView::class(),
        super::key_panel::KeyPanel::class(),
        super::pocket::cup::CupView::class(),
        super::pocket::daily::DayView::class(),
        super::pocket::daily::DialRing::class(),
        super::pocket::daily::PaceBar::class(),
        super::pocket::edit::spot::EditSpot::class(),
        super::pocket::mac_views::SketchView::class(),
        super::pocket::monitor::BarView::class(),
        super::pocket::monitor::ChartView::class(),
        super::pocket::sentence::DashView::class(),
        super::pocket::switch::CardSwitch::class(),
        super::pocket_editor::options::OptionRow::class(),
        super::pocket_editor::recorder::KeysCatcher::class(),
        super::pocket_editor::vignette::Vignette::class(),
        super::settings_page::bubble::BubbleRow::class(),
        super::settings_page::portrait::KindStage::class(),
        super::settings_page::scene::SceneView::class(),
        super::settings_page::sheet::SheetBackdrop::class(),
        super::settings_page::sheet::SheetBody::class(),
        super::settings_page::swatches::Swatch::class(),
        super::settings_page::swatches::ThemeSwatches::class(),
        super::settings_page::text_box::BoxText::class(),
        super::settings_page::text_box::TextBox::class(),
        super::settings_page::tile::IconChip::class(),
        super::settings_page::tile::ServiceTile::class(),
        super::settings_page::tile::StateDot::class(),
        super::pocket::painted::Painted::class(),
        super::speech::SpeechView::class(),
        super::target::ClosureTarget::class(),
        super::terrarium::click::ClickView::class(),
        super::terrarium::scenery::DecorView::class(),
        super::top_down::TopDownView::class(),
        super::window_watch::WindowWatch::class(),
    ]
    .into_iter()
    .map(|class| class.name().to_str().expect("class names are UTF-8"))
    .collect()
}

#[test]
fn every_class_registers_under_its_own_wibble_name() {
    let names = every_class();
    let unique: HashSet<_> = names.iter().collect();
    assert_eq!(
        unique.len(),
        names.len(),
        "a name is taken twice: {names:?}"
    );
    for name in &names {
        assert!(name.starts_with("Wibble"), "{name} is not one of Wibble's");
    }
}

#[test]
fn every_defined_class_is_listed_above() {
    // A new `define_class!` must join `every_class`, or its launch panic
    // would go unseen again.
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let defined = count_definitions(&src);
    assert_eq!(
        defined,
        every_class().len(),
        "{defined} classes are defined under src/: list the new one in every_class"
    );
}

fn count_definitions(dir: &Path) -> usize {
    let mut count = 0;
    for entry in std::fs::read_dir(dir).expect("src/ is readable") {
        let path = entry.expect("src/ is readable").path();
        if path.is_dir() {
            count += count_definitions(&path);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = std::fs::read_to_string(&path).expect("sources are UTF-8");
            // `define_class!(`, `objc2::define_class! {`...; not a comment.
            count += text
                .lines()
                .map(str::trim_start)
                .filter(|line| !line.starts_with("//"))
                .filter(|line| line.contains(concat!("define_class", "!")))
                .count();
        }
    }
    count
}
