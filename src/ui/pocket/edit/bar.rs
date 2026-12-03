//! The edit mode's bar, a `paper` pebble over the pocket: on its first
//! line the pockets (a pill each, the one in use within an `accent`
//! ring, and "+ New") and Done (filled `accent`) at its end; under them
//! the tools: the grid ("free 3 × 2"), Tidy (off without a hole), Undo
//! with how many gestures it holds, "Put it all back" (off while nothing
//! changed), the keys, and what the screen holds when it holds less than
//! the most a pocket may be, with the tiles it has no room for. After a
//! click elsewhere, a note over the tools says the pocket is still being
//! edited, a few seconds, the bar keeping its height. Lines wrap where the pocket is narrow
//! ([`flow`], pure). A pill pressed puts that pocket in use (it is the
//! one edited from then on); double-clicked (or F2) its name is written
//! in a box over it; "+ New" makes a copy of the one in use and names it
//! at once.

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::spot::{EditSpot, PILL_HEIGHT, SpotLook};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, Paragraph, Pebble, PebbleButton, Surface,
};
use crate::ui::top_down::TopDownView;

/// Inside the bar.
const PAD: f64 = space::S + space::XXS;
/// Between two pieces of a line, two lines.
const GAP: f64 = space::XS + space::XXS;
const LINE_GAP: f64 = space::S;

/// Where pieces `widths` wide go on lines `width` wide, `gap` apart: each
/// its x and its line, a piece wider than a line alone on its own.
pub fn flow(widths: &[f64], width: f64, gap: f64) -> Vec<(f64, usize)> {
    let mut out = Vec::with_capacity(widths.len());
    let (mut x, mut line) = (0.0, 0);
    for w in widths {
        if x > 0.0 && x + w > width + 0.5 {
            x = 0.0;
            line += 1;
        }
        out.push((x, line));
        x += w + gap;
    }
    out
}

/// What the bar shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarState {
    pub pockets: Vec<String>,
    pub active: usize,
    /// "free 3 × 2".
    pub grid: String,
    pub holes: bool,
    pub undo: usize,
    pub changed: bool,
    /// "This screen holds 3 × 2", while it holds less than the most.
    pub room: Option<String>,
    /// "2 off this screen: Claude Code, Wibble's choice".
    pub off: Option<String>,
    /// After a click elsewhere: still editing, Done to finish.
    pub still: Option<String>,
}

/// What its buttons call.
#[derive(Clone)]
pub struct BarCalls {
    pub done: Rc<dyn Fn()>,
    pub grid: Rc<dyn Fn()>,
    pub tidy: Rc<dyn Fn()>,
    pub undo: Rc<dyn Fn()>,
    pub reset: Rc<dyn Fn()>,
    pub keys: Rc<dyn Fn()>,
    /// A pocket's pill pressed, double-clicked.
    pub pill: Rc<dyn Fn(usize)>,
    pub rename: Rc<dyn Fn(usize)>,
    pub new_pocket: Rc<dyn Fn()>,
}

/// The bar's words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarWords {
    pub pockets: String,
    pub new_pocket: String,
    pub done: String,
    pub grid: String,
    pub tidy: String,
    pub tidy_about: String,
    pub undo: String,
    pub reset: String,
    pub keys: String,
}

pub struct BarView {
    pub pebble: Retained<Pebble>,
    /// Its content, top down: a name's box goes in it, over its pill.
    pub body: Retained<TopDownView>,
    pills: Vec<Retained<EditSpot>>,
    new: Retained<EditSpot>,
    pub done: Retained<PebbleButton>,
    pub grid: Retained<PebbleButton>,
    tidy: Retained<PebbleButton>,
    undo: Retained<PebbleButton>,
    reset: Retained<PebbleButton>,
    keys: Retained<PebbleButton>,
    note: Retained<Paragraph>,
    /// Over the tools after a click elsewhere: still editing.
    toast: Retained<Pebble>,
    toast_text: Retained<Paragraph>,
    /// The ring "Done" flashes with Reduce Motion.
    pub flash: Retained<Pebble>,
    state: BarState,
    words: BarWords,
}

fn tool(mtm: MainThreadMarker, label: &str, action: Rc<dyn Fn()>) -> Retained<PebbleButton> {
    let button = PebbleButton::new(
        mtm,
        ButtonKind::Tab,
        ButtonContent {
            label: label.to_string(),
            ..Default::default()
        },
    );
    button.set_surface(Surface::Paper);
    button.set_action(move || action());
    button
}

fn fitted(button: &PebbleButton) {
    let height = button
        .frame()
        .size
        .height
        .max(ButtonKind::Tab.view_height());
    button.setFrameSize(NSSize::new(button.fitting_width(), height));
}

impl BarView {
    pub fn new(
        mtm: MainThreadMarker,
        words: BarWords,
        state: BarState,
        calls: BarCalls,
    ) -> BarView {
        let pebble = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(400.0, 80.0)),
            PebbleSize::L,
            Variant::A,
            Token::Paper,
            Elevation::Floating,
        );
        pebble.set_label(&words.pockets);
        let body = TopDownView::new(mtm, pebble.bounds());
        pebble.addSubview(&body);
        let pills: Vec<Retained<EditSpot>> = state
            .pockets
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let pill = EditSpot::new(
                    mtm,
                    SpotLook::Pill {
                        active: index == state.active,
                        dashed: false,
                    },
                );
                pill.set_label(name);
                let pressed = Rc::clone(&calls.pill);
                pill.set_action(move || pressed(index));
                let rename = Rc::clone(&calls.rename);
                pill.set_double(move || rename(index));
                body.addSubview(&pill);
                pill
            })
            .collect();
        let new = EditSpot::new(
            mtm,
            SpotLook::Pill {
                active: false,
                dashed: true,
            },
        );
        new.set_label(&words.new_pocket);
        let fresh = Rc::clone(&calls.new_pocket);
        new.set_action(move || fresh());
        body.addSubview(&new);
        let done = PebbleButton::new(
            mtm,
            ButtonKind::Primary,
            ButtonContent {
                label: words.done.clone(),
                ..Default::default()
            },
        );
        let finish = Rc::clone(&calls.done);
        done.set_action(move || finish());
        let flash = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0)),
            PebbleSize::M,
            Variant::A,
            Token::Loop,
            Elevation::Flat,
        );
        flash.setAlphaValue(1.0);
        if let Some(layer) = flash.layer() {
            layer.setOpacity(0.0);
        }
        body.addSubview(&flash);
        body.addSubview(&done);
        let grid = tool(mtm, &words.grid, Rc::clone(&calls.grid));
        let tidy = tool(mtm, &words.tidy, Rc::clone(&calls.tidy));
        tidy.setToolTip(Some(&objc2_foundation::NSString::from_str(
            &words.tidy_about,
        )));
        let undo = tool(mtm, &words.undo, Rc::clone(&calls.undo));
        let reset = tool(mtm, &words.reset, Rc::clone(&calls.reset));
        let keys = tool(mtm, "?", Rc::clone(&calls.keys));
        keys.set_spoken(Some(&words.keys));
        for button in [&grid, &tidy, &undo, &reset, &keys] {
            body.addSubview(button);
        }
        let note = Paragraph::new(mtm, "", Role::Label.style(), Token::Ink2, true);
        body.addSubview(&note);
        let toast = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0)),
            PebbleSize::M,
            Variant::A,
            Token::Paper,
            Elevation::Flat,
        );
        let toast_text = Paragraph::new(mtm, "", Role::BodyStrong.style(), Token::Accent, true);
        toast.addSubview(&toast_text);
        toast.setHidden(true);
        body.addSubview(&toast);
        let bar = BarView {
            pebble,
            body,
            pills,
            new,
            done,
            grid,
            tidy,
            undo,
            reset,
            keys,
            note,
            toast,
            toast_text,
            flash,
            state: BarState::default(),
            words,
        };
        bar.show(&state);
        BarView { state, ..bar }
    }

    /// The pockets' count changed: the bar must be made again.
    pub fn same_pockets(&self, state: &BarState) -> bool {
        self.state.pockets == state.pockets
    }

    /// Shows `state` (the pockets' count as made).
    pub fn set(&mut self, state: BarState) {
        if self.state == state {
            return;
        }
        self.show(&state);
        self.state = state;
    }

    fn show(&self, state: &BarState) {
        for (index, (pill, name)) in self.pills.iter().zip(&state.pockets).enumerate() {
            pill.set_label(name);
            pill.set_look(SpotLook::Pill {
                active: index == state.active,
                dashed: false,
            });
        }
        let grid = format!("{} · {}", self.words.grid, state.grid);
        self.grid.set_content(ButtonContent {
            label: grid.clone(),
            ..Default::default()
        });
        self.grid.set_spoken(Some(&grid));
        self.tidy.set_enabled(state.holes);
        self.undo
            .set_count((state.undo > 0).then_some(state.undo as u32));
        self.undo.set_enabled(state.undo > 0);
        self.reset.set_enabled(state.changed);
        let text = [&state.room, &state.off]
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ");
        self.note.set_text(&text);
        self.note.setHidden(text.is_empty());
        let still = state.still.clone().unwrap_or_default();
        self.toast_text.set_text(&still);
        self.toast.setHidden(still.is_empty());
        for button in [
            &self.done,
            &self.grid,
            &self.tidy,
            &self.undo,
            &self.reset,
            &self.keys,
        ] {
            fitted(button);
        }
    }

    /// Laid out `width` wide; returns its height.
    pub fn fit(&self, width: f64) -> f64 {
        let inner = width - 2.0 * PAD;
        let done = self.done.frame().size;
        // The pockets' line, Done at its end.
        let mut widths: Vec<f64> = self.pills.iter().map(|p| p.pill_width()).collect();
        widths.push(self.new.pill_width());
        let pockets_room = (inner - done.width - LINE_GAP).max(80.0);
        let placed = flow(&widths, pockets_room, GAP);
        let lines = placed.last().map_or(1, |(_, line)| line + 1);
        let line_h = PILL_HEIGHT + GAP;
        let pills_top = PAD + ((done.height - PILL_HEIGHT) / 2.0).max(0.0);
        let views: Vec<&EditSpot> = self
            .pills
            .iter()
            .map(|p| &**p)
            .chain([&*self.new])
            .collect();
        for ((view, (x, line)), w) in views.iter().zip(&placed).zip(&widths) {
            view.setFrame(NSRect::new(
                NSPoint::new(PAD + x, pills_top + *line as f64 * line_h),
                NSSize::new(*w, PILL_HEIGHT),
            ));
        }
        self.done
            .setFrameOrigin(NSPoint::new(width - PAD - done.width, PAD));
        self.flash.setFrame(NSRect::new(
            NSPoint::new(width - PAD - done.width - 3.0, PAD - 3.0),
            NSSize::new(done.width + 6.0, done.height + 6.0),
        ));
        let first = (pills_top + lines as f64 * line_h - GAP).max(PAD + done.height);
        // The tools, wrapping.
        let tools: Vec<&NSView> = vec![&self.grid, &self.tidy, &self.undo, &self.reset, &self.keys];
        let mut widths: Vec<f64> = tools.iter().map(|t| t.frame().size.width).collect();
        let note_w = if self.note.isHidden() {
            0.0
        } else {
            self.note.fit(inner);
            self.note.frame().size.width
        };
        if note_w > 0.0 {
            widths.push(note_w);
        }
        let placed = flow(&widths, inner, GAP);
        let tool_h = ButtonKind::Tab.view_height();
        let top = first + LINE_GAP;
        for (view, (x, line)) in tools.iter().zip(&placed) {
            view.setFrameOrigin(NSPoint::new(PAD + x, top + *line as f64 * (tool_h + GAP)));
        }
        if note_w > 0.0
            && let Some((x, line)) = placed.last()
        {
            let h = self.note.frame().size.height;
            self.note.setFrameOrigin(NSPoint::new(
                PAD + x,
                top + *line as f64 * (tool_h + GAP) + ((tool_h - h) / 2.0).round(),
            ));
        }
        let lines = placed.last().map_or(1, |(_, line)| line + 1);
        let height = top + lines as f64 * tool_h + (lines - 1) as f64 * GAP + PAD;
        // The note of a click elsewhere over the tools, as tall as them.
        let tools_h = height - PAD - top;
        self.toast.setFrame(NSRect::new(
            NSPoint::new(PAD - space::XXS, top - space::XXS),
            NSSize::new(inner + 2.0 * space::XXS, tools_h + 2.0 * space::XXS),
        ));
        let text_w = inner - 2.0 * space::S;
        let text_h = self.toast_text.fit(text_w);
        self.toast_text.setFrameOrigin(NSPoint::new(
            space::S + space::XXS,
            ((tools_h + 2.0 * space::XXS - text_h) / 2.0).round(),
        ));
        let size = NSSize::new(width, height.ceil());
        self.pebble.setFrameSize(size);
        self.body
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        size.height
    }

    /// The frame of pocket `index`'s pill in [`BarView::body`], top down.
    pub fn pill_frame(&self, index: usize) -> Option<NSRect> {
        self.pills.get(index).map(|pill| pill.frame())
    }

    /// Where Tab from the grid takes the keys: the first pill.
    pub fn first(&self) -> &NSView {
        self.pills
            .first()
            .map_or(&*self.done as &NSView, |pill| &**pill)
    }

    /// The least a bar is wide: Done and a pill beside it.
    pub fn least(&self) -> f64 {
        let first = self.pills.first().map_or(80.0, |p| p.pill_width());
        2.0 * PAD + self.done.frame().size.width + LINE_GAP + first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pieces_go_on_while_they_fit_then_on_the_next_line() {
        let placed = flow(&[100.0, 80.0, 120.0, 40.0], 250.0, 10.0);
        assert_eq!(placed, vec![(0.0, 0), (110.0, 0), (0.0, 1), (130.0, 1)]);
        // One wider than the line: alone on its own.
        let placed = flow(&[300.0, 20.0], 250.0, 10.0);
        assert_eq!(placed, vec![(0.0, 0), (0.0, 1)]);
        assert!(flow(&[], 100.0, 10.0).is_empty());
    }
}
