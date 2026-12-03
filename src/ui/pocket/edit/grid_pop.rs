//! The grid's popover, from the bar's "Grid": how it grows (free: it
//! follows the cards, the crown grows it, Done gives back its empty
//! edges; fixed: its cells stay, even empty), the templates to start
//! from (the grids of cards, then the chat on the right, on top, in the
//! middle, alone), each drawn, saying what it would take out (Undo gives
//! it back) and off when the screen cannot hold it or it needs the
//! brain; then its size by hand, one to five columns and one to four
//! rows within what the screen holds, a step that would take a card out
//! saying which. What it offers is pure ([`templates`], [`steps`]) and
//! tested.

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::{NSPoint, NSSize};

use super::pop::{GAP, PAD, PopShell};
use super::{EditData, EditWords};
use crate::module::pocket::template::{self, TEMPLATES, Template};
use crate::module::pocket::{Grid, GridMode, PocketEdit, Slot, place};
use crate::ui::design::palette::Token;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{PageScroll, Paragraph, SettingsRow, Surface};
use crate::ui::pocket_editor::options::{Opt, OptionList};
use crate::ui::pocket_editor::schematic::Glyph;
use crate::ui::pocket_editor::stepper::Stepper;

/// A template as the popover offers it.
#[derive(Clone, Debug, PartialEq)]
pub struct Offered {
    pub template: Template,
    /// The screen holds its grid.
    pub fits: bool,
    /// It holds the chat and the brain is off.
    pub needs_brain: bool,
    /// What it would take out.
    pub lost: Vec<Slot>,
    /// The pocket is that template now.
    pub chosen: bool,
}

/// Every template for `data`'s profile.
pub fn templates(data: &EditData) -> Vec<Offered> {
    let profile = data.profile();
    let room = data.room;
    let chat = profile
        .chat()
        .and_then(|i| profile.slots[i].at.map(|at| (at, profile.slots[i].size)));
    TEMPLATES
        .iter()
        .map(|t| {
            let fits = t.grid.columns <= room.columns && t.grid.rows <= room.rows;
            let needs_brain = t.chat.is_some() && !data.brain;
            let lost = if fits && !needs_brain {
                template::plan(profile, t).1
            } else {
                Vec::new()
            };
            Offered {
                template: *t,
                fits,
                needs_brain,
                lost,
                chosen: profile.grid == t.grid && chat == t.chat,
            }
        })
        .collect()
}

/// The steppers' state: the grid's size, whether a step each way may be
/// taken, and what a step down would take out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Steps {
    pub columns: u8,
    pub rows: u8,
    pub fewer_columns: bool,
    pub more_columns: bool,
    pub fewer_rows: bool,
    pub more_rows: bool,
    pub lost_column: Vec<Slot>,
    pub lost_row: Vec<Slot>,
}

/// The steppers for `data`'s profile: within one and what the screen
/// holds (five columns, four rows at most).
pub fn steps(data: &EditData) -> Steps {
    let profile = data.profile();
    let grid = profile.grid;
    let most = data.room.within(Grid::MOST.columns, Grid::MOST.rows);
    let lost = |grid: Grid| place::fit_into(&profile.slots, grid).1;
    Steps {
        columns: grid.columns,
        rows: grid.rows,
        fewer_columns: grid.columns > 1,
        more_columns: grid.columns < most.columns,
        fewer_rows: grid.rows > 1,
        more_rows: grid.rows < most.rows,
        lost_column: if grid.columns > 1 {
            lost(Grid::any(grid.columns - 1, grid.rows))
        } else {
            Vec::new()
        },
        lost_row: if grid.rows > 1 {
            lost(Grid::any(grid.columns, grid.rows - 1))
        } else {
            Vec::new()
        },
    }
}

/// The grid a step of the steppers asks for: `columns` (or the rows)
/// one more or one less.
pub fn stepped(data: &EditData, columns: bool, delta: i32) -> Option<PocketEdit> {
    let steps = steps(data);
    let may = match (columns, delta > 0) {
        (true, true) => steps.more_columns,
        (true, false) => steps.fewer_columns,
        (false, true) => steps.more_rows,
        (false, false) => steps.fewer_rows,
    };
    if !may {
        return None;
    }
    let step = |n: u8| u8::try_from(i32::from(n) + delta).ok();
    let grid = if columns {
        Grid::any(step(steps.columns)?, steps.rows)
    } else {
        Grid::any(steps.columns, step(steps.rows)?)
    };
    Some(PocketEdit::Grid(data.profile, grid))
}

/// What a template says under its name.
fn template_note(data: &EditData, words: &EditWords, offered: &Offered) -> String {
    if !offered.fits {
        return words.too_big.clone();
    }
    if offered.needs_brain {
        return words.chat_brain.clone();
    }
    if !offered.lost.is_empty() {
        let names = data.names_of(&offered.lost, words);
        return super::words::fill(&words.removes, &[("cards", &names)]);
    }
    let grid = offered.template.grid;
    match offered.template.chat {
        Some(_) => super::words::fill(&words.template_chat, &[("grid", &grid.label())]),
        None => super::words::fill(
            &words.template_cards,
            &[
                ("columns", &grid.columns.to_string()),
                ("rows", &grid.rows.to_string()),
            ],
        ),
    }
}

/// The popover.
pub struct GridPop {
    pub shell: PopShell,
    heading_mode: Retained<Paragraph>,
    modes: OptionList,
    heading_templates: Retained<Paragraph>,
    templates: OptionList,
    /// What is under its heading, scrolling when the pocket is short.
    scroll: PageScroll,
    heading_custom: Retained<Paragraph>,
    columns: Retained<SettingsRow>,
    rows: Retained<SettingsRow>,
    _steppers: (Stepper, Stepper),
    warnings: Vec<Retained<Paragraph>>,
    room: Retained<Paragraph>,
}

impl GridPop {
    pub fn new(
        mtm: MainThreadMarker,
        data: &EditData,
        words: &EditWords,
        edit: Rc<dyn Fn(PocketEdit)>,
        close: Rc<dyn Fn()>,
    ) -> GridPop {
        let shell = PopShell::new(mtm, &words.close, move || close());
        let profile = data.profile();
        shell.set_title(&words.grid_title, &profile.grid.label());
        // Under its heading, all of it scrolls when the pocket is short.
        let scroll = PageScroll::new(
            mtm,
            objc2_foundation::NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(200.0, 100.0)),
        );
        scroll.set_edge_fade(14.0);
        shell.body.addSubview(&scroll.view);
        let doc = scroll.document.clone();
        let heading = |text: &str| {
            let p = Paragraph::new(mtm, text, Role::Label.style(), Token::Ink2, false);
            doc.addSubview(&p);
            p
        };
        let heading_mode = heading(&words.grows);
        let mut modes = OptionList::new(mtm, &words.grows, Surface::Paper);
        modes.set_options(vec![
            Opt::new(
                words
                    .modes
                    .get(GridMode::Free.index())
                    .cloned()
                    .unwrap_or_default(),
            )
            .note(Some(words.free_about.clone())),
            Opt::new(
                words
                    .modes
                    .get(GridMode::Fixed.index())
                    .cloned()
                    .unwrap_or_default(),
            )
            .note(Some(words.fixed_about.clone())),
        ]);
        modes.select(Some(profile.mode.index()));
        let p = data.profile;
        let send = Rc::clone(&edit);
        modes.set_action(move |index| {
            if let Some(mode) = GridMode::at(index) {
                send(PocketEdit::GridMode(p, mode));
            }
        });
        doc.addSubview(&modes.view);
        let heading_templates = heading(&words.templates);
        let offered = templates(data);
        let mut list = OptionList::new(mtm, &words.templates, Surface::Paper);
        list.set_options(
            offered
                .iter()
                .map(|o| {
                    let t = o.template;
                    Opt::new(words.template_name(t.id, t.grid))
                        .note(Some(template_note(data, words, o)))
                        .glyph(Glyph::Grid {
                            columns: t.grid.columns,
                            rows: t.grid.rows,
                            chat: t
                                .chat
                                .map(|(at, size)| (at.column, at.row, size.columns, size.rows)),
                        })
                        .enabled(o.fits && !o.needs_brain)
                })
                .collect(),
        );
        list.select(offered.iter().position(|o| o.chosen));
        let ids: Vec<&'static str> = offered.iter().map(|o| o.template.id).collect();
        let send = Rc::clone(&edit);
        list.set_action(move |index| {
            if let Some(id) = ids.get(index) {
                send(PocketEdit::Template(p, id));
            }
        });
        doc.addSubview(&list.view);
        let heading_custom = heading(&words.custom);
        let steps = steps(data);
        let stepper = |columns: bool| {
            let (less, more) = if columns {
                (&words.fewer_columns, &words.more_columns)
            } else {
                (&words.fewer_rows, &words.more_rows)
            };
            let stepper = Stepper::new(mtm, less, more);
            let (value, may_less, may_more) = if columns {
                (steps.columns, steps.fewer_columns, steps.more_columns)
            } else {
                (steps.rows, steps.fewer_rows, steps.more_rows)
            };
            let widest: Vec<String> = (1..=5).map(|n: u8| n.to_string()).collect();
            stepper.set(&value.to_string(), &widest, may_less, may_more);
            let data = data.clone();
            let send = Rc::clone(&edit);
            stepper.set_action(move |delta| {
                if let Some(change) = stepped(&data, columns, delta) {
                    send(change);
                }
            });
            stepper
        };
        let columns_stepper = stepper(true);
        let rows_stepper = stepper(false);
        let columns = SettingsRow::new(mtm, &words.columns, "", Some(columns_stepper.as_view()));
        let rows = SettingsRow::new(mtm, &words.rows, "", Some(rows_stepper.as_view()));
        doc.addSubview(&columns);
        doc.addSubview(&rows);
        let mut warnings = Vec::new();
        for (lost, may, word) in [
            (
                &steps.lost_column,
                steps.fewer_columns,
                &words.fewer_columns,
            ),
            (&steps.lost_row, steps.fewer_rows, &words.fewer_rows),
        ] {
            if may && !lost.is_empty() {
                let names = data.names_of(lost, words);
                let text = format!(
                    "{word} · {}",
                    super::words::fill(&words.removes, &[("cards", &names)])
                );
                let p = Paragraph::new(mtm, &text, Role::Small.style(), Token::Accent, true);
                doc.addSubview(&p);
                warnings.push(p);
            }
        }
        let room = Paragraph::new(
            mtm,
            &super::words::fill(&words.room, &[("grid", &data.room.label())]),
            Role::Small.style(),
            Token::Ink2,
            true,
        );
        doc.addSubview(&room);
        GridPop {
            shell,
            heading_mode,
            modes,
            heading_templates,
            templates: list,
            scroll,
            heading_custom,
            columns,
            rows,
            _steppers: (columns_stepper, rows_stepper),
            warnings,
            room,
        }
    }

    /// Laid out `width` wide, `most` tall at most (what is under its
    /// heading scrolling); returns its size.
    pub fn fit(&self, width: f64, most: f64) -> NSSize {
        let inner = width - 2.0 * PAD;
        let top = self.shell.head(width);
        // In the scroll's document, from its top.
        let mut y = 0.0;
        let heading = |p: &Paragraph, y: &mut f64| {
            let h = p.fit(inner);
            p.setFrameOrigin(NSPoint::new(4.0, *y + 4.0));
            *y += h + 8.0;
        };
        heading(&self.heading_mode, &mut y);
        let h = self.modes.fit(inner);
        self.modes.view.setFrameOrigin(NSPoint::new(0.0, y));
        y += h + GAP;
        heading(&self.heading_templates, &mut y);
        let h = self.templates.fit(inner);
        self.templates.view.setFrameOrigin(NSPoint::new(0.0, y));
        y += h + GAP;
        heading(&self.heading_custom, &mut y);
        for row in [&self.columns, &self.rows] {
            let h = row.fit(inner);
            row.setFrameOrigin(NSPoint::new(0.0, y));
            y += h;
        }
        y += GAP / 2.0;
        for warning in &self.warnings {
            let h = warning.fit(inner);
            warning.setFrameOrigin(NSPoint::new(0.0, y));
            y += h + 4.0;
        }
        let h = self.room.fit(inner);
        self.room.setFrameOrigin(NSPoint::new(0.0, y));
        y += h;
        let shown = y.min((most - top - PAD).max(200.0)).ceil();
        self.scroll.view.setFrame(objc2_foundation::NSRect::new(
            NSPoint::new(PAD, top),
            NSSize::new(inner, shown),
        ));
        self.scroll.finish(y);
        self.shell.finish(width, top + shown + PAD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::pocket::{At, CardId, Pocket, Profile, Size, Solved};

    fn data(grid: Grid, room: Grid, brain: bool, slots: Vec<Slot>) -> EditData {
        let profile = Profile {
            id: "p".into(),
            grid,
            slots,
            ..Profile::default()
        };
        EditData {
            pocket: Pocket {
                active: "p".into(),
                profiles: vec![profile],
                ..Pocket::default()
            },
            solved: Solved {
                grid,
                ..Solved::default()
            },
            room,
            brain,
            ..EditData::default()
        }
    }

    fn card(id: &str, at: (u8, u8)) -> Slot {
        Slot::at(CardId::parse(id).unwrap(), At::new(at.0, at.1), Size::ONE)
    }

    #[test]
    fn a_template_the_screen_cannot_hold_or_that_needs_the_brain_is_off() {
        let d = data(Grid::any(2, 2), Grid::any(3, 2), false, vec![]);
        let offered = templates(&d);
        let of = |id: &str| offered.iter().find(|o| o.template.id == id).unwrap();
        assert!(of("2x2").fits && of("2x2").chosen);
        assert!(!of("3x3").fits);
        assert!(of("chat_alone").fits && of("chat_alone").needs_brain);
        assert!(!of("chat_right").fits);
    }

    #[test]
    fn a_template_says_what_it_would_take_out() {
        let slots = vec![
            card("timer/timer", (0, 0)),
            card("note/note", (1, 0)),
            card("battery/battery", (0, 1)),
        ];
        let d = data(Grid::any(2, 2), Grid::any(5, 4), true, slots);
        let offered = templates(&d);
        let of = |id: &str| offered.iter().find(|o| o.template.id == id).unwrap();
        assert!(of("3x2").lost.is_empty());
        // The chat alone keeps no room for the cards.
        assert_eq!(of("chat_alone").lost.len(), 3);
        assert_eq!(of("2x1").lost.len(), 1);
    }

    #[test]
    fn the_steppers_stay_within_one_and_the_screen_and_say_what_a_step_loses() {
        let slots = vec![card("timer/timer", (0, 0)), card("note/note", (2, 1))];
        let d = data(Grid::any(3, 2), Grid::any(4, 2), true, slots.clone());
        let s = steps(&d);
        assert!(s.fewer_columns && s.more_columns && s.fewer_rows && !s.more_rows);
        assert!(s.lost_column.is_empty(), "the note finds a free place");
        assert_eq!(
            stepped(&d, true, 1),
            Some(PocketEdit::Grid(0, Grid::any(4, 2)))
        );
        assert_eq!(stepped(&d, false, 1), None);
        // A grid full: a step down loses a card.
        let full: Vec<Slot> = (0..3)
            .flat_map(|c| (0..2).map(move |r| (c, r)))
            .zip(["a/a", "b/b", "c/c", "d/d", "e/e", "f/f"])
            .map(|((c, r), id)| card(id, (c, r)))
            .collect();
        let d = data(Grid::any(3, 2), Grid::any(5, 4), true, full);
        let s = steps(&d);
        assert_eq!(s.lost_column.len(), 2);
        assert_eq!(s.lost_row.len(), 3);
        let one = data(Grid::any(1, 1), Grid::any(5, 4), true, vec![]);
        let s = steps(&one);
        assert!(!s.fewer_columns && !s.fewer_rows);
        assert_eq!(stepped(&one, true, -1), None);
    }
}
