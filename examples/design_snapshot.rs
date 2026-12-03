//! Draws the design system's board offscreen, one PNG per theme and mode:
//! tokens, sky, type, spacing, pebbles, elevation, icons, and every
//! component in its five states. `cargo run --example design_snapshot`
//! writes them to target/design-snapshots/ (or the folder given).
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearanceCustomization, NSApplication, NSBitmapImageFileType, NSColorRenderingIntent,
    NSColorSpace, NSTextField, NSView,
};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
use wibble::ui;

use ui::design::elevation::Elevation;
use ui::design::habitat;
use ui::design::icons::Icon;
use ui::design::motion;
use ui::design::palette::{self, Mode, Palette, Token};
use ui::design::pebble::{PebbleSize, Variant};
use ui::design::sky::SkyPhase;
use ui::design::space;
use ui::design::typography::Role;
use ui::design::views::{
    ButtonContent, ButtonKind, Card, Choice, ChoiceKind, ChoiceOption, CounterBadge, EmptyState,
    IconView, ListRow, Pebble, PebbleButton, RowContent, SectionLabel, SettingsRow, State, Surface,
    Toggle,
};
use ui::settings_page::swatches::ThemeSwatches;
use ui::settings_page::text_box::TextBox;
use ui::top_down::TopDownView;

const WIDTH: f64 = 780.0;
const MARGIN: f64 = 20.0;
const INNER: f64 = 18.0;
const NAME_COLUMN: f64 = 104.0;
const CELL: f64 = 124.0;
const ROW: f64 = 50.0;

/// Builds one board top to bottom, `y` growing downward.
struct Board {
    mtm: MainThreadMarker,
    root: Retained<TopDownView>,
    palette: Palette,
    y: f64,
}

impl Board {
    fn text(&self, parent: &NSView, text: &str, role: Role, color: Token, at: NSPoint) -> f64 {
        let style = if role == Role::Label {
            role.style().uppercase()
        } else {
            role.style()
        };
        let string = style.attributed(text, &self.palette.ns(color));
        let label = NSTextField::labelWithAttributedString(&string, self.mtm);
        label.sizeToFit();
        let size = label.frame().size;
        label.setFrameOrigin(at);
        parent.addSubview(&label);
        size.height
    }

    fn fill(&self, parent: &NSView, frame: NSRect, rgb: ui::design::Rgb) -> Retained<NSView> {
        let view = NSView::initWithFrame(NSView::alloc(self.mtm), frame);
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            layer.setBackgroundColor(Some(&rgb.cg()));
            layer.setCornerRadius(0.0);
        }
        parent.addSubview(&view);
        view
    }

    /// A sheet pebble for one section, `height` high, with its label; its
    /// content view is flipped so it lays out downward.
    fn section(&mut self, title: &str, height: f64, index: usize) -> Retained<TopDownView> {
        let frame = NSRect::new(
            NSPoint::new(MARGIN, self.y),
            NSSize::new(WIDTH - 2.0 * MARGIN, height),
        );
        let sheet = Pebble::new(
            self.mtm,
            frame,
            PebbleSize::L,
            Variant::nth(index),
            Token::Paper,
            Elevation::Sheet,
        );
        self.root.addSubview(&sheet);
        let content = TopDownView::new(self.mtm, NSRect::new(NSPoint::new(0.0, 0.0), frame.size));
        sheet.addSubview(&content);
        self.text(
            &content,
            title,
            Role::Label,
            Token::Ink2,
            NSPoint::new(INNER, 14.0),
        );
        self.y += height + 22.0;
        content
    }
}

fn button(mtm: MainThreadMarker, kind: ButtonKind, selected: bool) -> Retained<PebbleButton> {
    let content = match kind {
        ButtonKind::Nav if selected => ButtonContent {
            label: "Settings".into(),
            icon: Some(Icon::Settings),
            count: None,
        },
        ButtonKind::Nav => ButtonContent {
            label: "Music".into(),
            icon: Some(Icon::Music),
            count: None,
        },
        ButtonKind::Primary => ButtonContent {
            label: "Send".into(),
            ..ButtonContent::default()
        },
        ButtonKind::Secondary => ButtonContent {
            label: "Cancel".into(),
            ..ButtonContent::default()
        },
        ButtonKind::Send => ButtonContent {
            label: String::new(),
            icon: Some(Icon::Send),
            count: None,
        },
        ButtonKind::Check => ButtonContent {
            label: String::new(),
            icon: selected.then_some(Icon::Check),
            count: None,
        },
        ButtonKind::Tab => ButtonContent {
            label: "Calls".into(),
            icon: None,
            count: Some(2),
        },
    };
    let button = PebbleButton::new(mtm, kind, content);
    button.set_selected(selected);
    button
}

fn board(mtm: MainThreadMarker, theme: usize, mode: Mode) -> Retained<TopDownView> {
    let habitat = habitat::current();
    palette::set_theme(habitat.themes[theme].name);
    let palette = Palette::new(habitat, theme, mode);
    let root = TopDownView::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, 4200.0)),
    );
    root.setWantsLayer(true);
    root.setAppearance(mode.appearance().as_deref());
    let mut board = Board {
        mtm,
        root: root.clone(),
        palette,
        y: MARGIN,
    };
    // The day sky behind everything, as the window shows it at noon.
    board.fill(&root, root.bounds(), palette.sky(SkyPhase::Day)[0]);
    let title = format!("{} · {}", palette.theme_name().to_lowercase(), mode.name());
    board.text(
        &root,
        &title,
        Role::Figure,
        Token::Ink2,
        NSPoint::new(MARGIN, board.y),
    );
    board.y += 28.0;

    // Colors.
    let swatches = [
        ("paper", Token::Paper),
        ("paper2", Token::Paper2),
        ("ink", Token::Ink),
        ("ink2", Token::Ink2),
        ("accent", Token::Accent),
        ("onaccent", Token::OnAccent),
        ("accentcast", Token::AccentCast),
        ("loop", Token::Loop),
        ("loopink", Token::LoopInk),
        ("moss", Token::Moss),
        ("moss2", Token::Moss2),
        ("onmoss", Token::OnMoss),
        ("soil", Token::Soil),
        ("soilcast", Token::SoilCast),
        ("field", Token::Field),
        ("hint", Token::Hint),
        ("rim", Token::Rim),
        ("cast", Token::Cast),
        ("skycast", Token::SkyCast),
        ("bubble", Token::Bubble),
        ("error", Token::Error),
    ];
    let columns = 4;
    let rows = swatches.len().div_ceil(columns);
    let sky_top = 44.0 + rows as f64 * 52.0;
    let section = board.section("colors and sky", sky_top + 96.0, 0);
    let cell_width = (WIDTH - 2.0 * MARGIN - 2.0 * INNER) / columns as f64;
    for (i, (name, token)) in swatches.iter().enumerate() {
        let x = INNER + (i % columns) as f64 * cell_width;
        let y = 40.0 + (i / columns) as f64 * 52.0;
        let chip = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(x, y), NSSize::new(cell_width - 10.0, 26.0)),
            PebbleSize::S,
            Variant::nth(i),
            *token,
            Elevation::Flat,
        );
        section.addSubview(&chip);
        let hex = format!("{name} #{:06X}", palette.rgb(*token).to_hex());
        board.text(
            &section,
            &hex,
            Role::Label,
            Token::Ink2,
            NSPoint::new(x, y + 29.0),
        );
    }
    let band_width = (WIDTH - 2.0 * MARGIN - 2.0 * INNER - 3.0 * 10.0) / 4.0;
    for (i, phase) in SkyPhase::ALL.iter().enumerate() {
        let x = INNER + i as f64 * (band_width + 10.0);
        for (b, rgb) in palette.sky(*phase).iter().enumerate() {
            let frame = NSRect::new(
                NSPoint::new(x, sky_top + b as f64 * 16.0),
                NSSize::new(band_width, 16.0),
            );
            board.fill(&section, frame, *rgb);
        }
        // The label the sky shows on its top band.
        let on_sky = palette.on_sky(*phase);
        let label = format!("{} · {}h", phase.name(), phase.starts_at());
        let string = Role::Label.style().attributed(&label, &on_sky.ns());
        let field = NSTextField::labelWithAttributedString(&string, mtm);
        field.sizeToFit();
        field.setFrameOrigin(NSPoint::new(x + 6.0, sky_top + 1.0));
        section.addSubview(&field);
    }

    // Type.
    let specimens = [
        (Role::Display, "a jelly on your desktop"),
        (Role::Title, "Wibble dances while the music plays"),
        (
            Role::Body,
            "It walks along the bottom of the screen, naps when you are away and hides during calls.",
        ),
        (Role::BodyStrong, "Two things, and only one is on."),
        (Role::Small, "12 min ago · in Music"),
        (Role::Label, "what it notices"),
        (Role::Figure, "14:30 · 120 bpm · 3 due · 0123456789"),
        (Role::Code, "settings.json"),
    ];
    let section = board.section("type", 44.0 + specimens.len() as f64 * 34.0, 1);
    let mut y = 40.0;
    for (role, text) in specimens {
        let name = format!("{role:?}").to_lowercase();
        board.text(
            &section,
            &name,
            Role::Label,
            Token::Ink2,
            NSPoint::new(INNER, y + 6.0),
        );
        board.text(
            &section,
            text,
            role,
            Token::Ink,
            NSPoint::new(INNER + 92.0, y),
        );
        y += 34.0;
    }

    // Spacing, pebbles and elevation.
    let section = board.section("spacing, pebbles, elevation", 330.0, 2);
    let mut x = INNER;
    for value in space::SCALE {
        let bar = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(x, 44.0), NSSize::new(value, 8.0)),
            PebbleSize::S,
            Variant::A,
            Token::Accent,
            Elevation::Flat,
        );
        section.addSubview(&bar);
        board.text(
            &section,
            &format!("{value}"),
            Role::Label,
            Token::Ink2,
            NSPoint::new(x, 56.0),
        );
        x += value + 26.0;
    }
    let shapes = [
        (PebbleSize::S, 70.0, 26.0),
        (PebbleSize::M, 110.0, 38.0),
        (PebbleSize::L, 150.0, 70.0),
    ];
    let mut y = 86.0;
    for (size, width, height) in shapes {
        let mut x = INNER;
        for variant in Variant::ALL {
            let pebble = Pebble::new(
                mtm,
                NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)),
                size,
                variant,
                Token::Paper2,
                Elevation::Raised,
            );
            section.addSubview(&pebble);
            x += width + 16.0;
        }
        board.text(
            &section,
            &format!("{size:?} a b c"),
            Role::Label,
            Token::Ink2,
            NSPoint::new(x, y + height / 2.0 - 7.0),
        );
        y += height + 16.0;
    }
    let levels = [
        ("0", Elevation::Flat),
        ("1", Elevation::Raised),
        ("2", Elevation::Sheet),
        ("3", Elevation::Floating),
    ];
    let mut x = 520.0;
    for (name, elevation) in levels {
        let pebble = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(x, 100.0), NSSize::new(44.0, 44.0)),
            PebbleSize::S,
            Variant::A,
            Token::Paper2,
            elevation,
        );
        section.addSubview(&pebble);
        board.text(
            &section,
            name,
            Role::Label,
            Token::Ink2,
            NSPoint::new(x + 18.0, 152.0),
        );
        x += 54.0;
    }
    // A level-1g pebble on a patch of ground.
    let ground = board.fill(
        &section,
        NSRect::new(NSPoint::new(520.0, 190.0), NSSize::new(206.0, 64.0)),
        palette.rgb(Token::Soil),
    );
    let grounded = Pebble::new(
        mtm,
        NSRect::new(NSPoint::new(16.0, 16.0), NSSize::new(80.0, 26.0)),
        PebbleSize::S,
        Variant::B,
        Token::Moss,
        Elevation::Grounded,
    );
    ground.addSubview(&grounded);
    board.text(
        &section,
        "1g",
        Role::Label,
        Token::Ink2,
        NSPoint::new(520.0, 260.0),
    );

    // Icons, in raised pebble cells.
    let per_row = 6;
    let icon_rows = Icon::ALL.len().div_ceil(per_row) as f64;
    let section = board.section("icons, 24 pt grid", 50.0 + icon_rows * 52.0, 0);
    for (i, icon) in Icon::ALL.iter().enumerate() {
        let x = INNER + (i % per_row) as f64 * 118.0;
        let y = 40.0 + (i / per_row) as f64 * 52.0;
        let cell = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(x, y), NSSize::new(36.0, 36.0)),
            PebbleSize::S,
            Variant::nth(i),
            Token::Paper2,
            Elevation::Raised,
        );
        section.addSubview(&cell);
        let view = IconView::new(mtm, *icon, 22.0, Token::Ink);
        view.setFrameOrigin(NSPoint::new(7.0, 7.0));
        cell.addSubview(&view);
        board.text(
            &section,
            icon.label(),
            Role::Label,
            Token::Ink2,
            NSPoint::new(x + 42.0, y + 12.0),
        );
    }

    // Components in their five states.
    let rows: [(&str, &str); 10] = [
        ("nav", "nav"),
        ("nav chosen", "nav-selected"),
        ("primary", "primary"),
        ("send", "send"),
        ("secondary", "secondary"),
        ("check", "check"),
        ("check ticked", "check-selected"),
        ("toggle on", "toggle-on"),
        ("toggle off", "toggle-off"),
        ("counter", "badge"),
    ];
    let section = board.section("components, five states", 70.0 + rows.len() as f64 * ROW, 1);
    for (i, state) in State::ALL.iter().enumerate() {
        let x = INNER + NAME_COLUMN + i as f64 * CELL;
        board.text(
            &section,
            state.name(),
            Role::Label,
            Token::Ink2,
            NSPoint::new(x, 40.0),
        );
    }
    for (r, (name, what)) in rows.iter().enumerate() {
        let top = 62.0 + r as f64 * ROW;
        board.text(
            &section,
            name,
            Role::Label,
            Token::Ink2,
            NSPoint::new(INNER, top + 16.0),
        );
        for (i, state) in State::ALL.iter().enumerate() {
            let x = INNER + NAME_COLUMN + i as f64 * CELL;
            let cell = TopDownView::new(
                mtm,
                NSRect::new(
                    NSPoint::new(x - 6.0, top),
                    NSSize::new(CELL - 6.0, ROW - 6.0),
                ),
            );
            section.addSubview(&cell);
            let height = ROW - 6.0;
            let view: Retained<NSView> = match *what {
                "toggle-on" | "toggle-off" => {
                    let toggle = Toggle::new(mtm, "Sounds", *what == "toggle-on");
                    toggle.show(*state);
                    Retained::into_super(toggle)
                }
                "badge" => Retained::into_super(CounterBadge::new(mtm, [3, 12, 7, 128, 1][i])),
                kind => {
                    let kind = match kind {
                        "nav" | "nav-selected" => ButtonKind::Nav,
                        "primary" => ButtonKind::Primary,
                        "send" => ButtonKind::Send,
                        "secondary" => ButtonKind::Secondary,
                        _ => ButtonKind::Check,
                    };
                    let selected = matches!(*what, "nav-selected" | "check-selected");
                    let button = button(mtm, kind, selected);
                    button.set_index(i);
                    button.show(*state);
                    Retained::into_super(button)
                }
            };
            let size = view.frame().size;
            view.setFrameOrigin(NSPoint::new(6.0, ((height - size.height) / 2.0).round()));
            cell.addSubview(&view);
        }
    }

    shared(&mut board);

    root.setFrameSize(NSSize::new(WIDTH, board.y));
    root
}

/// The shared components the pages are built of: list rows in their five
/// states and their kinds, section labels, a card of settings rows, the
/// choices (segmented and tabs) and an empty state.
fn shared(board: &mut Board) {
    let mtm = board.mtm;
    let width = WIDTH - 2.0 * MARGIN - 2.0 * INNER;
    let row = |content: RowContent, index: usize| {
        let row = ListRow::new(mtm, content, width / 2.0 - 8.0);
        row.set_index(index);
        row
    };

    // List rows: the five states, then the kinds of content.
    let section = board.section("shared: list rows", 40.0 + 5.0 * 66.0 + 10.0, 2);
    let mut y = 40.0;
    for (i, state) in State::ALL.iter().enumerate() {
        let r = row(
            RowContent::new("Water the plants")
                .subtitle("Reminders · every Monday")
                .trailing("15:12")
                .icon(Icon::Todo)
                .unread(i == 0),
            i,
        );
        r.show(*state);
        r.setFrameOrigin(NSPoint::new(INNER, y));
        section.addSubview(&r);
        board.text(
            &section,
            state.name(),
            Role::Label,
            Token::Ink2,
            NSPoint::new(INNER + width / 2.0 + 4.0, y + 4.0),
        );
        y += 66.0;
    }
    let kinds = [
        RowContent::new("Team call")
            .trailing("14:30")
            .icon(Icon::Calendar),
        RowContent::new("A letter from Sam")
            .subtitle("Shall we meet before the weekend?")
            .trailing("17:02")
            .icon(Icon::Mail)
            .unread(true)
            .opens_in("Mail"),
        RowContent::new("A title long enough to be cut at its end, as any row does when narrow")
            .trailing("3 open"),
    ];
    let mut y = 40.0 + 2.0 * 66.0;
    for (i, content) in kinds.into_iter().enumerate() {
        let r = row(content, i + 1);
        r.setFrameOrigin(NSPoint::new(INNER + width / 2.0 + 90.0, y));
        r.setFrameSize(NSSize::new(width / 2.0 - 90.0, r.frame().size.height));
        section.addSubview(&r);
        y += 66.0;
    }

    // A card on the sheet: a section label, rows on the card (paper), one
    // with a small action and a box to tick, then settings rows.
    let card_height = 760.0;
    let section = board.section(
        "shared: card, labels, settings rows",
        40.0 + card_height + 18.0,
        0,
    );
    let card = Card::new(
        mtm,
        NSRect::new(NSPoint::new(INNER, 40.0), NSSize::new(width, card_height)),
        1,
    );
    card.set_label("Settings sample");
    section.addSubview(&card.view);
    let inner = width - 2.0 * space::CARD_PADDING;
    let label = SectionLabel::new(mtm, "your list");
    label.setFrameOrigin(NSPoint::new(0.0, 0.0));
    card.content.addSubview(&label);
    let mut y = SectionLabel::height() + space::S;
    for (i, ticked) in [false, true].into_iter().enumerate() {
        let task = ListRow::new(
            mtm,
            RowContent::new(if ticked {
                "Call Sam back"
            } else {
                "Buy a new plant"
            })
            .trailing("manual"),
            inner,
        );
        task.set_index(i);
        task.set_surface(Surface::Paper2);
        let check = PebbleButton::new(
            mtm,
            ButtonKind::Check,
            ButtonContent {
                icon: ticked.then_some(Icon::Check),
                ..ButtonContent::default()
            },
        );
        check.set_selected(ticked);
        check.set_surface(Surface::Paper);
        task.set_leading(Some(&check));
        let open = PebbleButton::new(
            mtm,
            ButtonKind::Tab,
            ButtonContent {
                label: "Open".into(),
                icon: Some(Icon::Chevron),
                count: None,
            },
        );
        open.set_surface(Surface::Paper);
        task.set_accessory(Some(&open));
        task.setFrameOrigin(NSPoint::new(0.0, y));
        card.content.addSubview(&task);
        y += task.frame().size.height + space::PEBBLE_GAP;
    }
    y += space::S;
    let label = SectionLabel::new(mtm, "the creature");
    label.setFrameOrigin(NSPoint::new(0.0, y));
    card.content.addSubview(&label);
    y += SectionLabel::height() + space::XS;
    let size = Choice::new(
        mtm,
        ChoiceKind::Segmented,
        "Size",
        &["Tiny", "Small", "Standard", "Large", "Huge"].map(ChoiceOption::new),
        2,
    );
    size.set_surface(Surface::Paper2);
    let toggle = Toggle::new(mtm, "Sounds", true);
    let off = Toggle::new(mtm, "Calls", false);
    // An action in page content is a small one, as on every page.
    let reset = PebbleButton::small(mtm, "Reset", None, "Reset the settings");
    reset.set_surface(Surface::Paper2);
    // An action leading out of Wibble carries the arrow out.
    let music = PebbleButton::small(mtm, "Open Music", Some(Icon::Music), "Open Music");
    music.set_trailing_icon(Some(Icon::External));
    music.set_surface(Surface::Paper2);
    let themes = ThemeSwatches::new(mtm, "Theme", 0);
    let rows: [(&str, &str, &objc2_app_kit::NSView); 6] = [
        (
            "Theme",
            "Wibble and the window wear it; the worn one is the larger.",
            &themes,
        ),
        ("Size", "How big Wibble is on your screen.", &size),
        (
            "Sounds",
            "A small sound when Wibble has news for you.",
            &toggle,
        ),
        (
            "Calls",
            "Wibble stays quiet while the microphone or camera is on.",
            &off,
        ),
        (
            "Reset",
            "Every setting back to how it was at the first launch.",
            &reset,
        ),
        ("The playing song", "Opens in the Music app.", &music),
    ];
    for (title, explanation, control) in rows {
        let row = SettingsRow::new(mtm, title, explanation, Some(control));
        row.setFrameOrigin(NSPoint::new(0.0, y));
        y += row.fit(inner);
        card.content.addSubview(&row);
    }
    // A text area: a field, edged so it reads as a place to type.
    let row = SettingsRow::new(
        mtm,
        "A note",
        "Something for Wibble to keep, in your words.",
        None,
    );
    row.setFrameOrigin(NSPoint::new(0.0, y));
    y += row.fit(inner);
    card.content.addSubview(&row);
    let area = TextBox::new(mtm, inner, "A note", "e.g. water the plants on Monday…", "");
    area.setFrameOrigin(NSPoint::new(0.0, y));
    y += TextBox::height() + space::M;
    card.content.addSubview(&area);
    // The card and its section fitted to what they hold.
    let fitted = Card::height_for(y);
    card.view.setFrameSize(NSSize::new(width, fitted));
    if let Some(sheet) = unsafe { section.superview() } {
        let size = sheet.frame().size;
        sheet.setFrameSize(NSSize::new(
            size.width,
            size.height - (card_height - fitted),
        ));
        section.setFrameSize(sheet.frame().size);
    }
    board.y -= card_height - fitted;

    // Choices in their states, and an empty state.
    let section = board.section("shared: choices, empty state", 40.0 + 2.0 * ROW + 230.0, 1);
    for (i, state) in State::ALL.iter().enumerate() {
        let x = INNER + i as f64 * 142.0;
        board.text(
            &section,
            state.name(),
            Role::Label,
            Token::Ink2,
            NSPoint::new(x, 40.0),
        );
        let choice = Choice::new(
            mtm,
            ChoiceKind::Segmented,
            "Quality",
            &["Eco", "Fine"].map(ChoiceOption::new),
            1,
        );
        choice.show(0, *state);
        choice.setFrameOrigin(NSPoint::new(x, 60.0));
        section.addSubview(&choice);
    }
    let tabs = Choice::new(
        mtm,
        ChoiceKind::Tabs,
        "Sections",
        &[
            ChoiceOption::new("Today"),
            ChoiceOption::new("Waiting").count(3),
            ChoiceOption::new("Done"),
        ],
        0,
    );
    tabs.setFrameOrigin(NSPoint::new(INNER, 60.0 + ROW));
    section.addSubview(&tabs);
    board.text(
        &section,
        "tabs",
        Role::Label,
        Token::Ink2,
        NSPoint::new(INNER + tabs.frame().size.width + 12.0, 66.0 + ROW),
    );
    let empty = EmptyState::new(
        mtm,
        Icon::Todo,
        "Nothing here yet. What you add shows up here.",
    );
    empty.set_action("Add one", || {});
    let height = empty.fit(width);
    empty.setFrameOrigin(NSPoint::new(
        INNER,
        60.0 + 2.0 * ROW + (200.0 - height) / 2.0,
    ));
    section.addSubview(&empty);
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/design-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = ui::design::start(mtm) {
        eprintln!("{error}");
    }
    // `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`): drawn in that kind of wibble's habitat.
    if let Ok(kind) = std::env::var("WIBBLE_KIND") {
        wibble::ui::design::habitat::set_current(&kind);
    }
    motion::force(Some(false));
    let themes = habitat::current().themes.len();
    for theme in 0..themes {
        for mode in Mode::ALL {
            let root = board(mtm, theme, mode);
            let bounds = root.bounds();
            let rep = root
                .bitmapImageRepForCachingDisplayInRect(bounds)
                .expect("bitmap for the board");
            root.cacheDisplayInRect_toBitmapImageRep(bounds, &rep);
            // In sRGB, so its pixels read as the tokens' hex.
            let rep = rep
                .bitmapImageRepByConvertingToColorSpace_renderingIntent(
                    &NSColorSpace::sRGBColorSpace(),
                    NSColorRenderingIntent::Default,
                )
                .unwrap_or(rep);
            // SAFETY: an empty property dictionary is valid for PNG.
            let png = unsafe {
                rep.representationUsingType_properties(
                    NSBitmapImageFileType::PNG,
                    &NSDictionary::new(),
                )
            }
            .expect("PNG data");
            let name = habitat::current().themes[theme].name.to_lowercase();
            let path = format!("{dir}/{name}-{}.png", mode.name());
            assert!(
                png.writeToFile_atomically(&NSString::from_str(&path), true),
                "write {path}"
            );
            println!("{path}");
        }
    }
}
