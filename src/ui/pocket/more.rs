//! What a card placed big (two cells by two and more) or across the grid
//! shows besides its reading: its module's read-only blocks
//! (`Module::card_more`: facts, gauges, a chart, shares, rows of a list
//! without their buttons, a few lines of text), drawn as a panel draws
//! them, on quiet `paper2` pebbles inside the card's `paper`.
//!
//! They fill the room the card's cells leave under its texts (two by two)
//! or beside them (across the grid, in columns side by side), whole lines
//! only: a row, a line of gauges, a fact, a line of text shows whole or
//! not at all, and what does not fit is left out ([`fit`], pure). A
//! heading shows only with the top of what it names. In columns they are
//! shared out about evenly, never in more columns than they make pieces.
//! The card asks for their height ([`wanted`]), so the grid's rows make
//! room for them (a long list up to a point: past it, it is cut).
//!
//! A new render of the same blocks' shapes in the same room updates the
//! views in place (a chart keeps gliding); anything else lays them out
//! anew.

use std::cell::RefCell;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::panel::{self, BlockShape, BlockView};
use super::text::{measure, wrap};
use crate::module::{Block, Row};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::top_down::TopDownView;

/// Between two blocks, and between two columns of blocks.
pub const GAP: f64 = panel::BLOCK_GAP;
/// The least width a column of blocks takes across the grid.
pub const LEAST_COLUMN: f64 = 170.0;

/// A block measured: where it ends when cut after each of its lines
/// (top down, from its top; the last its whole height), and whether it
/// is a heading, shown only with a line of what comes next.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    pub ends: Vec<f64>,
    pub heading: bool,
}

/// Where a block goes: its column and how many of its lines show (none:
/// left out).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fitted {
    pub column: usize,
    pub lines: usize,
}

/// How many columns of blocks `width` holds, `most` at most.
pub fn columns_in(width: f64, most: usize) -> usize {
    let fit = ((width + GAP) / (LEAST_COLUMN + GAP)).floor().max(1.0) as usize;
    fit.min(most.max(1))
}

/// Where the blocks `measured` go in `columns` columns `room` points
/// tall, `gap` between two of them, in order: each whole in the column it
/// comes to, else at the top of the next column when there is one, else
/// as many of its lines as fit whole (the column is then full); a block
/// without a line that fits is left out, and the next one tried. A
/// heading shows only with at least a line of the block after it, and
/// goes with it to the next column. In more than one column they are
/// shared out about evenly: a column takes the next block while it stays
/// within its share of the whole (each column then about as tall).
pub fn fit(measured: &[Measured], room: f64, columns: usize, gap: f64) -> Vec<Fitted> {
    let columns = columns.max(1);
    let whole: f64 = measured
        .iter()
        .filter_map(|m| m.ends.last())
        .map(|end| end + gap)
        .sum::<f64>()
        - gap;
    let share = if columns > 1 {
        let tallest = measured
            .iter()
            .filter_map(|m| m.ends.last().copied())
            .fold(0.0, f64::max);
        (whole / columns as f64).max(tallest) + 0.5
    } else {
        f64::INFINITY
    };
    fit_within(measured, room, share, columns, gap)
}

/// [`fit`], a column going on to the next past `share` (as well as past
/// `room`).
fn fit_within(
    measured: &[Measured],
    room: f64,
    share: f64,
    columns: usize,
    gap: f64,
) -> Vec<Fitted> {
    let room = room + 0.5;
    let columns = columns.max(1);
    let mut fitted = vec![Fitted::default(); measured.len()];
    let (mut column, mut y) = (0, 0.0_f64);
    let mut index = 0;
    while index < measured.len() && column < columns {
        let block = &measured[index];
        // A heading and what it names, as one.
        let (members, ends) = match measured.get(index + 1) {
            Some(next) if block.heading && !next.heading => {
                let head = block.ends.last().copied().unwrap_or(0.0);
                let ends: Vec<f64> = next.ends.iter().map(|e| head + space::XS + e).collect();
                (2, ends)
            }
            _ if block.heading => {
                index += 1;
                continue;
            }
            _ => (1, block.ends.clone()),
        };
        let Some(&whole) = ends.last() else {
            index += members;
            continue;
        };
        let start = if y > 0.0 { y + gap } else { 0.0 };
        let within = start + whole <= room && start + whole <= share;
        let from = if within || y <= 0.0 || column + 1 >= columns {
            start
        } else {
            column += 1;
            0.0
        };
        let lines = ends.iter().filter(|end| from + **end <= room).count();
        index += members;
        if lines == 0 {
            continue;
        }
        let first = index - members;
        if members == 2 {
            fitted[first] = Fitted {
                column,
                lines: measured[first].ends.len(),
            };
        }
        fitted[index - 1] = Fitted { column, lines };
        y = from + ends[lines - 1];
        if lines < ends.len() {
            // Cut short: this column is full.
            column += 1;
            y = 0.0;
        }
    }
    fitted
}

/// `block` cut after `lines` of its lines (a line of gauges holds two),
/// as [`fit`] counts them; a text's lines are those it holds.
pub fn cut(block: &Block, lines: usize) -> Block {
    match block {
        Block::Rows(rows) => Block::Rows(rows.iter().take(lines).cloned().collect()),
        Block::Facts(facts) => Block::Facts(facts.iter().take(lines).cloned().collect()),
        Block::Meters(meters) => Block::Meters(meters.iter().take(2 * lines).cloned().collect()),
        Block::Shares(shares) => Block::Shares(shares.iter().take(lines).cloned().collect()),
        Block::Say(text) => Block::Say(text.lines().take(lines).collect::<Vec<_>>().join("\n")),
        Block::Empty(text) => Block::Empty(text.lines().take(lines).collect::<Vec<_>>().join("\n")),
        other => other.clone(),
    }
}

/// The least width of a gauge beside another: narrower, each goes on a
/// line of its own.
const LEAST_METER: f64 = 160.0;

/// What a card shows of `blocks`: the read-only ones (a row without its
/// buttons; no editor, figure or button), its texts wrapped in lines
/// `width` wide as the card draws them, a word never cut; in a column too
/// narrow for two gauges side by side, each gauge a block of its own (so
/// a gauge's words are never cut either). In columns side by side
/// (`columns`), a list, facts and a text in short pieces, so what one
/// column cannot hold goes on in the next.
pub fn read_only(blocks: &[Block], width: f64, columns: bool) -> Vec<Block> {
    let narrow = width < 2.0 * LEAST_METER + GAP;
    let lines = |text: &str| {
        let measure = measure(Role::Body.style());
        text.split('\n')
            .flat_map(|paragraph| wrap(paragraph, width, &measure))
            .collect::<Vec<_>>()
            .join("\n")
    };
    blocks
        .iter()
        .filter_map(|block| match block {
            Block::Rows(rows) => Some(Block::Rows(
                rows.iter()
                    .map(|row| Row {
                        buttons: Vec::new(),
                        ..row.clone()
                    })
                    .collect(),
            )),
            Block::Say(text) => Some(Block::Say(lines(text))),
            Block::Empty(text) => Some(Block::Empty(lines(text))),
            Block::Editor { .. } | Block::Figure { .. } | Block::Buttons(_) => None,
            // What is pressed lives in the sheet only.
            Block::Cup(_)
            | Block::Segments { .. }
            | Block::Switch { .. }
            | Block::Sentences(_)
            | Block::Prompt { .. } => None,
            // Drawn to be pressed: an opened card's, never a big card's.
            Block::Checks(_) | Block::Dial(_) => None,
            other => Some(other.clone()),
        })
        .flat_map(|block| match block {
            Block::Meters(meters) if narrow => meters
                .into_iter()
                .map(|meter| Block::Meters(vec![meter]))
                .collect(),
            Block::Rows(rows) if columns => {
                rows.into_iter().map(|row| Block::Rows(vec![row])).collect()
            }
            Block::Facts(facts) if columns => facts
                .chunks(2)
                .map(|pair| Block::Facts(pair.to_vec()))
                .collect(),
            Block::Say(text) if columns => text
                .lines()
                .collect::<Vec<_>>()
                .chunks(2)
                .map(|lines| Block::Say(lines.join("\n")))
                .collect(),
            other => vec![other],
        })
        .filter(|block| !is_empty(block))
        .collect()
}

/// A block with nothing to show.
fn is_empty(block: &Block) -> bool {
    match block {
        Block::Rows(rows) => rows.is_empty(),
        Block::Facts(facts) => facts.is_empty(),
        Block::Meters(meters) => meters.is_empty(),
        Block::Shares(shares) => shares.is_empty(),
        Block::Say(text) | Block::Empty(text) | Block::Label(text) => text.trim().is_empty(),
        _ => false,
    }
}

/// How many lines a block holds, as [`fit`] and [`cut`] count them.
fn line_count(block: &Block) -> usize {
    match block {
        Block::Rows(rows) => rows.len(),
        Block::Facts(facts) => facts.len(),
        Block::Meters(meters) => meters.len().div_ceil(2),
        Block::Shares(shares) => shares.len(),
        Block::Say(text) | Block::Empty(text) => text.lines().count().max(1),
        _ => 1,
    }
}

/// What was laid out last.
struct Laid {
    /// The blocks as the module gave them, made read-only.
    given: Vec<Block>,
    size: (i64, i64),
    columns: usize,
    /// Each block's place, and the views of those that show (cut).
    fitted: Vec<Fitted>,
    views: Vec<(usize, BlockView)>,
}

/// A card's blocks, in a clear top-down view over the card's face.
pub struct MoreView {
    mtm: MainThreadMarker,
    pub view: Retained<TopDownView>,
    given: RefCell<Vec<Block>>,
    laid: RefCell<Option<Laid>>,
}

impl MoreView {
    pub fn new(mtm: MainThreadMarker) -> MoreView {
        let view = TopDownView::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
        );
        MoreView {
            mtm,
            view,
            given: RefCell::new(Vec::new()),
            laid: RefCell::new(None),
        }
    }

    /// The blocks the module gives now; shown at the next [`MoreView::place`].
    pub fn set_blocks(&self, blocks: &[Block]) {
        self.given.replace(blocks.to_vec());
    }

    /// The blocks the module gives now.
    pub fn given(&self) -> Vec<Block> {
        self.given.borrow().clone()
    }

    /// Whether it has anything to show.
    pub fn is_empty(&self) -> bool {
        self.given.borrow().is_empty()
    }

    /// Laid out in `frame` (in the card, y-up) in `columns` columns at
    /// most: what fits whole, in place when only what it reads changed.
    pub fn place(&self, frame: NSRect, columns: usize) {
        self.view.setFrame(frame);
        let width = frame.size.width.max(0.0);
        let room = frame.size.height.max(0.0);
        // As many columns as there are pieces to share out, at most: a
        // column more would stay empty, the others are wider for it.
        let mut columns = columns_in(width, columns);
        let (column_width, given) = loop {
            let column_width = ((width - GAP * (columns - 1) as f64) / columns as f64).floor();
            let given = read_only(&self.given.borrow(), column_width, columns > 1);
            if columns > 1 && given.len() < columns {
                columns = given.len().max(1);
                continue;
            }
            break (column_width, given);
        };
        let size = (width.round() as i64, room.round() as i64);
        let shapes =
            |blocks: &[Block]| blocks.iter().map(panel::shape).collect::<Vec<BlockShape>>();
        let mut laid = self.laid.borrow_mut();
        if let Some(old) = laid.as_mut()
            && old.size == size
            && old.columns == columns
        {
            if old.given == given {
                return;
            }
            let same = shapes(&old.given) == shapes(&given)
                && given
                    .iter()
                    .zip(&old.given)
                    .all(|(new, was)| line_count(new) == line_count(was));
            if same {
                for (index, view) in &old.views {
                    update(view, &cut(&given[*index], old.fitted[*index].lines));
                }
                lay(&old.views, &old.fitted, column_width);
                old.given = given;
                return;
            }
        }
        if let Some(old) = laid.take() {
            for (_, view) in old.views {
                for each in view.views() {
                    each.removeFromSuperview();
                }
            }
        }
        // Each block measured whole, then those that show cut and made anew.
        let measured: Vec<Measured> = given
            .iter()
            .map(|block| {
                let view = panel::make_block(self.mtm, block);
                for each in view.views() {
                    self.view.addSubview(&each);
                }
                let height = panel::place_block(&view, 0.0, 0.0, column_width, 0.0);
                let ends = ends_of(&view, block, height);
                for each in view.views() {
                    each.removeFromSuperview();
                }
                Measured {
                    ends,
                    heading: matches!(block, Block::Label(_)),
                }
            })
            .collect();
        let fitted = fit(&measured, room, columns, GAP);
        let views: Vec<(usize, BlockView)> = given
            .iter()
            .zip(&fitted)
            .enumerate()
            .filter(|(_, (_, fitted))| fitted.lines > 0)
            .map(|(index, (block, fitted))| {
                let view = panel::make_block(self.mtm, &cut(block, fitted.lines));
                for each in view.views() {
                    self.view.addSubview(&each);
                }
                (index, view)
            })
            .collect();
        lay(&views, &fitted, column_width);
        *laid = Some(Laid {
            given,
            size,
            columns,
            fitted,
            views,
        });
    }
}

/// How tall `blocks` ask a card's room to be in `columns` columns
/// `width` wide each (each made and measured as it will be drawn,
/// read-only): whole in one column, the tallest column once shared out
/// in more ([`fit`]). What a card placed big or across asks for.
pub fn wanted(mtm: MainThreadMarker, blocks: &[Block], width: f64, columns: usize) -> f64 {
    let given = read_only(blocks, width, columns > 1);
    if given.is_empty() {
        return 0.0;
    }
    let columns = columns.min(given.len()).max(1);
    let holder = TopDownView::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, 1.0)),
    );
    let measured: Vec<Measured> = given
        .iter()
        .map(|block| {
            let view = panel::make_block(mtm, block);
            for each in view.views() {
                holder.addSubview(&each);
            }
            let height = panel::place_block(&view, 0.0, 0.0, width, 0.0);
            Measured {
                ends: ends_of(&view, block, height),
                heading: matches!(block, Block::Label(_)),
            }
        })
        .collect();
    let fitted = fit(&measured, f64::MAX / 4.0, columns, GAP);
    let mut tops = vec![0.0_f64; columns];
    for (block, place) in measured.iter().zip(&fitted) {
        if place.lines == 0 {
            continue;
        }
        let end = block.ends[place.lines - 1];
        let top = &mut tops[place.column.min(columns - 1)];
        *top += if *top > 0.0 { GAP + end } else { end };
    }
    tops.into_iter().fold(0.0, f64::max)
}

/// The views placed top down in their columns.
fn lay(views: &[(usize, BlockView)], fitted: &[Fitted], column_width: f64) {
    let mut tops: Vec<f64> = Vec::new();
    for (index, view) in views {
        let column = fitted[*index].column;
        if tops.len() <= column {
            tops.resize(column + 1, 0.0);
        }
        let y = if tops[column] > 0.0 {
            tops[column] + GAP
        } else {
            0.0
        };
        let x = column as f64 * (column_width + GAP);
        let height = panel::place_block(view, x, y, column_width, 0.0);
        tops[column] = y + height;
    }
}

/// Where `view` (of `block`, placed at the top, `height` tall) ends cut
/// after each of its lines.
fn ends_of(view: &BlockView, block: &Block, height: f64) -> Vec<f64> {
    let lines = line_count(block);
    let even = || {
        (1..=lines)
            .map(|line| height * line as f64 / lines as f64)
            .collect::<Vec<f64>>()
    };
    let ends: Vec<f64> = match view {
        BlockView::Rows(rows) => rows
            .iter()
            .map(|row| {
                let frame = row.pebble.frame();
                frame.origin.y + frame.size.height
            })
            .collect(),
        BlockView::Facts { pebble, lines } => {
            let whole = pebble.frame().size.height;
            let count = lines.len();
            lines
                .iter()
                .enumerate()
                .map(|(i, (label, value))| {
                    if i + 1 == count {
                        return whole;
                    }
                    // The pebble is y-up inside: the lowest of the line's texts.
                    let low = label.frame().origin.y.min(value.frame().origin.y);
                    (whole - low + panel::ROW_PAD_Y).ceil()
                })
                .collect()
        }
        BlockView::Meters(meters) => meters.line_ends(),
        BlockView::Shares(shares) => shares.line_ends(),
        _ => even(),
    };
    if ends.is_empty() { vec![height] } else { ends }
}

/// `view` showing `block` now (of the same shape): its texts and readings.
fn update(view: &BlockView, block: &Block) {
    match (view, block) {
        (BlockView::Facts { lines, .. }, Block::Facts(facts)) => {
            for ((label, value), fact) in lines.iter().zip(facts) {
                label.set_text(&fact.label);
                value.set_text(&fact.value);
            }
        }
        (BlockView::Rows(views), Block::Rows(rows)) => {
            for (view, row) in views.iter().zip(rows) {
                view.title.set_text(&row.title);
                if let (Some(detail), Some(text)) = (&view.detail, &row.detail) {
                    detail.set_text(text);
                }
            }
        }
        (
            BlockView::Label(view) | BlockView::Say(view) | BlockView::Empty(view),
            Block::Label(text) | Block::Say(text) | Block::Empty(text),
        ) => view.set_text(text),
        (BlockView::Graph(view), Block::Graph(graph)) => view.update(graph),
        (BlockView::Meters(view), Block::Meters(meters)) => view.update(meters),
        (BlockView::Shares(view), Block::Shares(shares)) => view.update(shares),
        _ => {}
    }
}

/// The view, for the card to add.
impl MoreView {
    pub fn ns_view(&self) -> &NSView {
        &self.view
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::{ControlKey, Fact, Meter};

    fn lines(ends: &[f64]) -> Measured {
        Measured {
            ends: ends.to_vec(),
            heading: false,
        }
    }

    #[test]
    fn what_fits_shows_whole_lines_only_and_nothing_after_a_cut_line() {
        // Two rows of 40 (and 6 between), then a graph of 100.
        let rows = lines(&[40.0, 86.0, 132.0]);
        let graph = lines(&[100.0]);
        // All of it.
        let all = fit(&[rows.clone(), graph.clone()], 300.0, 1, GAP);
        assert_eq!(all[0].lines, 3);
        assert_eq!(all[1].lines, 1);
        // Room for two rows: the third and the graph left out, never cut.
        let short = fit(&[rows.clone(), graph.clone()], 100.0, 1, GAP);
        assert_eq!(short[0].lines, 2);
        assert_eq!(short[1].lines, 0);
        // The graph would not fit after the rows: left out whole, and
        // what comes after it still tried.
        let small = lines(&[30.0]);
        let tall = fit(&[rows.clone(), graph.clone(), small], 200.0, 1, GAP);
        assert_eq!((tall[0].lines, tall[1].lines, tall[2].lines), (3, 0, 1));
        // Not even a line: nothing.
        assert!(fit(&[rows], 20.0, 1, GAP).iter().all(|f| f.lines == 0));
    }

    #[test]
    fn across_the_grid_a_block_that_does_not_fit_goes_to_the_next_column() {
        let meters = lines(&[76.0, 160.0]);
        let facts = lines(&[30.0, 54.0, 80.0]);
        let fitted = fit(&[meters.clone(), facts.clone()], 110.0, 2, GAP);
        assert_eq!(
            fitted[0],
            Fitted {
                column: 0,
                lines: 1
            }
        );
        // Cut short, its column is full: what comes next goes on in the
        // next one.
        assert_eq!(
            fitted[1],
            Fitted {
                column: 1,
                lines: 3
            }
        );
        // With no column left, nothing after a cut.
        assert_eq!(fit(&[meters, facts], 110.0, 1, GAP)[1].lines, 0);
        let roomy = fit(&[lines(&[76.0]), lines(&[30.0, 54.0, 80.0])], 110.0, 2, GAP);
        assert_eq!(
            roomy[0],
            Fitted {
                column: 0,
                lines: 1
            }
        );
        assert_eq!(
            roomy[1],
            Fitted {
                column: 1,
                lines: 3
            }
        );
    }

    #[test]
    fn a_heading_shows_only_with_the_top_of_what_it_names() {
        let heading = Measured {
            ends: vec![16.0],
            heading: true,
        };
        let rows = lines(&[40.0, 86.0]);
        let fitted = fit(&[heading.clone(), rows.clone()], 70.0, 1, GAP);
        assert_eq!((fitted[0].lines, fitted[1].lines), (1, 1));
        let none = fit(&[heading.clone(), rows], 30.0, 1, GAP);
        assert_eq!((none[0].lines, none[1].lines), (0, 0));
        // A heading last, naming nothing: left out.
        assert_eq!(fit(&[heading], 100.0, 1, GAP)[0].lines, 0);
    }

    #[test]
    fn a_block_is_cut_at_its_lines_and_a_text_never_cuts_a_word() {
        let facts = Block::Facts(vec![
            Fact::new("a", "1"),
            Fact::new("b", "2"),
            Fact::new("c", "3"),
        ]);
        assert_eq!(
            cut(&facts, 2),
            Block::Facts(vec![Fact::new("a", "1"), Fact::new("b", "2")])
        );
        let meter = Meter {
            label: "5 h".into(),
            words: "Calm".into(),
            figure: "12%".into(),
            fill: 0.12,
            steps: 0,
            tint: crate::module::pocket::Tint::Plain,
            icon: None,
        };
        let meters = Block::Meters(vec![meter.clone(), meter.clone(), meter.clone()]);
        assert_eq!(line_count(&meters), 2);
        assert_eq!(cut(&meters, 1), Block::Meters(vec![meter.clone(), meter]));
        // A long note wraps between words, each line whole, then is cut
        // at a line.
        let text = "Ça se rapproche doucement du but, encore un effort avant ce soir";
        let made = read_only(&[Block::Say(text.into())], 120.0, false);
        let Block::Say(wrapped) = &made[0] else {
            panic!("a text")
        };
        let words: Vec<&str> = text.split(' ').collect();
        for line in wrapped.lines() {
            for word in line.split(' ') {
                assert!(words.contains(&word), "{word:?} cut in {wrapped:?}");
            }
        }
        assert!(wrapped.lines().count() > 1);
        assert_eq!(
            cut(&made[0], 1),
            Block::Say(wrapped.lines().next().unwrap().into())
        );
    }

    #[test]
    fn a_card_shows_only_what_reads_and_rows_without_their_buttons() {
        let row = Row {
            key: ControlKey::new("r"),
            title: "Stand-up".into(),
            detail: Some("10:00".into()),
            buttons: vec![crate::module::CardAction::press(
                ControlKey::new("done"),
                "Done",
            )],
        };
        let made = read_only(
            &[
                Block::Rows(vec![row.clone()]),
                Block::Buttons(vec![]),
                Block::Say("  ".into()),
                Block::Facts(vec![]),
            ],
            200.0,
            false,
        );
        assert_eq!(
            made,
            [Block::Rows(vec![Row {
                buttons: Vec::new(),
                ..row
            }])]
        );
        // Gauges two abreast in a wide column, one a block in a narrow one.
        let meter = Meter {
            label: "Memory".into(),
            words: "Filling up".into(),
            figure: "11 of 16 GB".into(),
            fill: 0.7,
            steps: 0,
            tint: crate::module::pocket::Tint::Plain,
            icon: None,
        };
        let two = Block::Meters(vec![meter.clone(), meter.clone()]);
        assert_eq!(
            read_only(std::slice::from_ref(&two), 400.0, false),
            std::slice::from_ref(&two)
        );
        assert_eq!(
            read_only(&[two], 200.0, false),
            [
                Block::Meters(vec![meter.clone()]),
                Block::Meters(vec![meter])
            ]
        );
        // In columns, facts by two, so the rest goes on in the next one.
        let facts = Block::Facts(vec![
            Fact::new("a", "1"),
            Fact::new("b", "2"),
            Fact::new("c", "3"),
        ]);
        assert_eq!(
            read_only(std::slice::from_ref(&facts), 200.0, true).len(),
            2
        );
        assert_eq!(read_only(&[facts], 200.0, false).len(), 1);
        assert_eq!(columns_in(370.0, 1), 1);
        assert_eq!(columns_in(600.0, 3), 3);
        assert_eq!(columns_in(300.0, 3), 1);
    }
}
