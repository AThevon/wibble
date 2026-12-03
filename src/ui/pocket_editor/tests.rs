use super::schematic::{self, BOX, Glyph, Mark, Rect};
use super::*;
use crate::i18n::{Lang, Tr};
use crate::module::pocket::{Density, Position, Size, Tint};

fn tr(lang: Lang) -> Tr {
    Tr::new(lang, &[&crate::i18n::core::STRINGS])
}

#[test]
fn every_text_of_the_editor_is_in_both_languages() {
    for lang in [Lang::En, Lang::Fr] {
        let words = Words::new(&tr(lang));
        let all = format!("{words:?}");
        assert!(!all.contains("core.editor"), "{lang:?}: {all}");
        assert!(!all.contains('\u{2014}'), "no em dash");
        assert_eq!(words.densities.len(), Density::ALL.len());
        assert_eq!(words.positions.len(), Position::ALL.len());
    }
    let fr = Words::new(&tr(Lang::Fr));
    assert!(fr.new_name.contains("{n}"));
}

#[test]
fn every_drawing_fits_its_box() {
    let mut glyphs: Vec<Glyph> = [Size::ONE, Size::WIDE, Size::TALL, Size::BIG]
        .iter()
        .map(|s| Glyph::Size(*s))
        .collect();
    glyphs.extend(Density::ALL.iter().map(|d| Glyph::Density(*d)));
    glyphs.extend(Position::ALL.iter().map(|p| Glyph::Position(*p)));
    glyphs.extend(Tint::ALL.iter().map(|t| Glyph::Tint(*t)));
    glyphs.extend((0..5).map(|step| Glyph::Silhouette { step, of: 5 }));
    for template in crate::module::pocket::template::TEMPLATES {
        glyphs.push(Glyph::Grid {
            columns: template.grid.columns,
            rows: template.grid.rows,
            chat: template
                .chat
                .map(|(at, size)| (at.column, at.row, size.columns, size.rows)),
        });
    }
    glyphs.push(Glyph::Grid {
        columns: 5,
        rows: 4,
        chat: None,
    });
    for glyph in glyphs {
        let marks = schematic::marks(glyph);
        assert!(!marks.is_empty(), "{glyph:?}");
        for mark in marks {
            let r: Rect = match mark {
                Mark::Card(r)
                | Mark::Chat(r)
                | Mark::Cell(r)
                | Mark::Creature(r)
                | Mark::Silhouette(r) => r,
                Mark::Swatch(r, _) => r,
            };
            assert!(
                r.x >= -0.01
                    && r.y >= -0.01
                    && r.x + r.w <= BOX.0 + 0.01
                    && r.y + r.h <= BOX.1 + 0.01,
                "{glyph:?}: {r:?}"
            );
            assert!(r.w > 0.0 && r.h > 0.0, "{glyph:?}: {r:?}");
        }
    }
    // A wide card takes two cells of the four, a tall one too.
    let cells = |s| {
        schematic::marks(Glyph::Size(s))
            .iter()
            .filter(|m| matches!(m, Mark::Cell(_)))
            .count()
    };
    assert_eq!(
        (cells(Size::ONE), cells(Size::WIDE), cells(Size::TALL)),
        (3, 2, 2)
    );
}

#[test]
fn a_key_typed_becomes_the_shortcut_only_with_a_modifier() {
    use super::recorder::{Typed, typed};
    use crate::module::pocket::{Key as Pressed, Keys};
    // Control, Option, Space.
    assert_eq!(
        typed(0x31, true, true, false, false),
        Typed::Keys(Keys::default())
    );
    assert!(matches!(
        typed(0x28, true, false, true, true),
        Typed::Keys(Keys {
            control: true,
            command: true,
            shift: true,
            key: Pressed::Letter('k'),
            ..
        })
    ));
    assert_eq!(typed(0x00, false, false, false, true), Typed::Refused);
    // Command alone (⌘C, ⌘Q) would take what every app uses.
    assert_eq!(typed(0x08, false, false, true, false), Typed::Refused);
    assert_eq!(typed(0x0C, false, false, true, false), Typed::Refused);
    assert_eq!(
        typed(0x24, true, false, false, false),
        Typed::Refused,
        "Return"
    );
    assert_eq!(typed(0x35, false, false, false, false), Typed::Cancelled);
}
