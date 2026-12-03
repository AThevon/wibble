//! The Pocket group's pages in Settings: panes the core draws itself
//! (the `creature` module's sections name them with
//! `Control::Pane(CorePane::Pocket(page))`), from what the core gathers
//! across the modules: the pocket's model, whether the brain is on, the
//! shortcut. One page at a time (docs/using.md, the Pocket):
//!
//! - Layout: the button that opens the pocket's edit mode (the pocket is
//!   edited in place), then how it comes out: density, where it opens,
//!   the Ask field;
//! - Pockets: each pocket in small, a new one, rename, reset, delete;
//! - Shortcut: its switch, its keys, whether it opens the Ask field (the
//!   brain's own switch, sent to it), the card it opens on.
//!
//! A choice of more than two options is one row showing its value, whose
//! options open in the page's sheet ([`PageHooks`]). Every change is a
//! `PocketEdit` handed to [`EditorHandlers::edit`] (the core sends it to
//! the `creature` module, which saves the pocket and hands it over),
//! applied here at once too, so the page follows without waiting for the
//! next render. What is pure (the drawings, the keys typed) is in its own
//! modules and tested.

pub mod options;
pub mod recorder;
pub mod schematic;
pub mod stepper;
pub mod vignette;
pub mod words;

#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::module::pocket::{Available, CardId, Density, Grid, Pocket, PocketEdit, Position};
use crate::module::{Link, PocketPage};
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, Card, Paragraph, PebbleButton, SettingsRow, Surface, Toggle,
};
use crate::ui::settings_page::text_box::TextBox;
use crate::ui::top_down::TopDownView;

use options::Opt;
use recorder::{Recorder, RecorderWords, Typed};
use schematic::Glyph;
use vignette::{Shows, Vignette};
pub use words::Words;

/// Between a heading and its card, two pieces of a card.
const HEADING_GAP: f64 = space::S;
const BUTTON_GAP: f64 = space::S;
/// The widest a text box gets.
const BOX_WIDTH: f64 = 320.0;
/// A choice's value at the end of its row while it takes at most this
/// much of the row, else under its title.
const CHOICE_BESIDE: f64 = 0.66;

/// A card a module offers now, in pocket order.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub card: CardId,
    pub title: String,
    pub reading: String,
    pub urgency: u8,
}

/// What the core hands the editor.
#[derive(Clone, Debug)]
pub struct EditorData {
    pub pocket: Pocket,
    /// A module holds a conversation (the brain is on).
    pub chat: bool,
    /// The conversation lets the shortcut open the chat.
    pub shortcut_asks: bool,
    /// Another app holds the shortcut's keys.
    pub shortcut_taken: bool,
    /// Every card offered now, in pocket order.
    pub offers: Vec<Offer>,
    /// Every card any module can offer, by module.
    pub available: Vec<Available>,
    /// Each profile's name, in the user's language.
    pub names: Vec<String>,
    pub words: Rc<Words>,
}

/// What sends a change to the pocket.
pub type Edit = Rc<dyn Fn(PocketEdit)>;

/// What sends the switch of the shortcut opening the Ask field.
pub type AskSwitch = Rc<dyn Fn(bool)>;

/// What the editor sends.
pub struct EditorHandlers {
    pub edit: Edit,
    /// "Edit the pocket": the pocket's edit mode opens over the desktop.
    pub begin: Rc<dyn Fn()>,
    /// The switch of the shortcut opening the Ask field, sent to the
    /// module holding the conversation; none without one.
    pub ask: Option<AskSwitch>,
}

/// A choice's options for the page to open in its sheet, by `button`:
/// `pick` takes the one chosen.
pub struct Choose {
    pub title: String,
    pub opts: Vec<Opt>,
    pub chosen: Option<usize>,
    pub pick: Rc<dyn Fn(usize)>,
    pub button: Retained<PebbleButton>,
}

/// What the page the editor sits on does for it.
#[derive(Clone)]
pub struct PageHooks {
    /// Opens a choice's sheet over the page.
    pub choose: Rc<dyn Fn(Choose)>,
    /// Goes to another page (a service's).
    pub follow: Rc<dyn Fn(Link)>,
}

/// The title of `card`: as offered now, else from its module's list.
fn title_of(data: &EditorData, card: &CardId) -> String {
    data.offers
        .iter()
        .find(|o| o.card == *card)
        .map(|o| o.title.clone())
        .or_else(|| {
            data.available
                .iter()
                .find(|a| a.card == *card)
                .map(|a| a.title.clone())
        })
        .unwrap_or_else(|| card.as_str().to_string())
}

/// One thing down a card.
enum Piece {
    Row(Retained<SettingsRow>),
    /// A choice: its value at the row's end, under its title when it is
    /// too long for that.
    Choice(Rc<Choice>),
}

impl Piece {
    fn view(&self) -> Vec<Retained<NSView>> {
        match self {
            Piece::Row(row) => vec![Retained::into_super(row.clone())],
            Piece::Choice(choice) => vec![
                Retained::into_super(choice.row.clone()),
                Retained::into_super(choice.button.clone()),
            ],
        }
    }

    /// Lays it out from `y`, `width` wide; its height.
    fn fit(&self, y: f64, width: f64) -> f64 {
        match self {
            Piece::Row(row) => {
                let height = row.fit(width);
                row.setFrameOrigin(NSPoint::new(0.0, y));
                height
            }
            Piece::Choice(choice) => {
                let size = choice.button.frame().size;
                if size.width <= width * CHOICE_BESIDE {
                    let height = choice
                        .row
                        .fit(width - size.width - space::L)
                        .max(size.height + space::L);
                    choice.row.setFrameOrigin(NSPoint::new(0.0, y));
                    choice.button.setFrameOrigin(NSPoint::new(
                        width - size.width,
                        y + ((height - size.height) / 2.0).round(),
                    ));
                    height
                } else {
                    let height = choice.row.fit(width);
                    choice.row.setFrameOrigin(NSPoint::new(0.0, y));
                    let top = y + height - space::XS;
                    choice.button.setFrameOrigin(NSPoint::new(0.0, top));
                    height - space::XS + size.height + space::S
                }
            }
        }
    }
}

/// A heading and its card, and what goes down the card.
struct Block {
    heading: Retained<Paragraph>,
    card: Card,
    pieces: RefCell<Vec<(Piece, bool)>>,
    shown: Cell<bool>,
    /// The views taken off at the last [`Block::clear`], kept alive until
    /// the next: the button that asked for it may still be running.
    retired: RefCell<Vec<Retained<NSView>>>,
}

impl Block {
    fn new(mtm: MainThreadMarker, parent: &NSView, index: usize) -> Block {
        let heading = Paragraph::new(mtm, "", Role::Title.style().weight(500.0), Token::Ink, true);
        parent.addSubview(&heading);
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let card = Card::new(mtm, frame, index);
        parent.addSubview(&card.view);
        Block {
            heading,
            card,
            pieces: RefCell::new(Vec::new()),
            shown: Cell::new(true),
            retired: RefCell::new(Vec::new()),
        }
    }

    fn add(&self, piece: Piece) -> usize {
        for view in piece.view() {
            self.card.content.addSubview(&view);
        }
        let mut pieces = self.pieces.borrow_mut();
        pieces.push((piece, true));
        pieces.len() - 1
    }

    fn show(&self, index: usize, shown: bool) {
        if let Some((piece, on)) = self.pieces.borrow_mut().get_mut(index) {
            *on = shown;
            for view in piece.view() {
                view.setHidden(!shown);
            }
        }
    }

    fn clear(&self) {
        let mut retired = Vec::new();
        for (piece, _) in self.pieces.borrow_mut().drain(..) {
            for view in piece.view() {
                view.removeFromSuperview();
                retired.push(view);
            }
        }
        self.retired.replace(retired);
    }

    /// What VoiceOver calls its card; `heading` over it, when given.
    fn set_title(&self, title: &str, heading: bool) {
        self.heading.set_text(if heading { title } else { "" });
        self.card.set_label(title);
    }

    /// Shown on the page part it belongs to, or hidden.
    fn set_shown(&self, shown: bool) {
        self.shown.set(shown);
        self.heading
            .setHidden(!shown || self.heading.text().is_empty());
        self.card.view.setHidden(!shown);
    }

    /// Lays it out from `x`, `y`; its height (none while hidden).
    fn fit(&self, x: f64, y: f64, width: f64) -> f64 {
        if !self.shown.get() {
            return 0.0;
        }
        let mut top = y;
        if !self.heading.text().is_empty() {
            let height = self.heading.fit(width);
            self.heading.setFrameOrigin(NSPoint::new(x, top));
            top += height + HEADING_GAP;
        }
        let inner = (width - 2.0 * space::CARD_PADDING).max(1.0);
        let mut h = 0.0;
        for (piece, shown) in self.pieces.borrow().iter() {
            if *shown {
                h += piece.fit(h, inner);
            }
        }
        let height = Card::height_for(h);
        self.card.view.setFrame(NSRect::new(
            NSPoint::new(x, top),
            NSSize::new(width, height),
        ));
        self.card.content.setFrame(NSRect::new(
            NSPoint::new(space::CARD_PADDING, space::CARD_PADDING),
            NSSize::new(inner, h),
        ));
        top + height - y
    }
}

/// A settings row.
fn row(
    mtm: MainThreadMarker,
    title: &str,
    about: &str,
    control: Option<&NSView>,
) -> Retained<SettingsRow> {
    SettingsRow::new(mtm, title, about, control)
}

/// A small button as wide as it needs.
fn size_button(button: &PebbleButton) {
    button.setFrameSize(NSSize::new(
        button.fitting_width(),
        ButtonKind::Tab.view_height(),
    ));
}

/// The modules' cards `profile` holds, in its order.
fn cards_of(profile: &crate::module::pocket::Profile) -> Vec<CardId> {
    profile
        .slots
        .iter()
        .filter(|slot| slot.tile() == crate::module::pocket::Tile::Card)
        .map(|slot| slot.card.clone())
        .collect()
}

/// A choice of the page: one row showing its value, which opens the
/// options in a sheet over the page, stacked one per line.
struct Choice {
    row: Retained<SettingsRow>,
    button: Retained<PebbleButton>,
    title: String,
    opts: RefCell<Vec<Opt>>,
    chosen: Cell<Option<usize>>,
    pick: Rc<dyn Fn(usize)>,
}

impl Choice {
    /// Its options and the one chosen, which its button shows.
    fn set(&self, opts: Vec<Opt>, chosen: Option<usize>) {
        let value = chosen
            .and_then(|at| opts.get(at))
            .map(|o| o.title.clone())
            .unwrap_or_default();
        self.button.set_content(ButtonContent {
            label: value.clone(),
            icon: None,
            count: None,
        });
        self.button
            .set_spoken(Some(&format!("{}, {value}", self.title)));
        size_button(&self.button);
        self.opts.replace(opts);
        self.chosen.set(chosen);
    }
}

/// The Pockets page: each pocket in small, New; Rename, Reset, Delete;
/// the name box while renaming.
struct Pockets {
    holder: Retained<TopDownView>,
    vignettes: RefCell<Vec<Retained<Vignette>>>,
    shape: RefCell<Vec<String>>,
    rename: Retained<PebbleButton>,
    reset: Retained<PebbleButton>,
    delete: Retained<PebbleButton>,
    name: Retained<TextBox>,
    renaming: Cell<bool>,
    retired: RefCell<Vec<Retained<Vignette>>>,
}

struct Inner {
    mtm: MainThreadMarker,
    me: Weak<Inner>,
    root: Retained<TopDownView>,
    data: RefCell<Option<EditorData>>,
    edit: RefCell<Option<Edit>>,
    begin: RefCell<Option<Rc<dyn Fn()>>>,
    ask: RefCell<Option<AskSwitch>>,
    hooks: RefCell<Option<PageHooks>>,
    resized: RefCell<Option<Rc<dyn Fn()>>>,
    width: Cell<f64>,
    built_for: RefCell<Option<Rc<Words>>>,
    refused: Cell<bool>,
    // Layout, Pockets, Shortcut.
    layout: Block,
    pockets: Pockets,
    opening: Block,
    recorder: RefCell<Option<Rc<Recorder>>>,
    /// Pieces kept to update in place, by the block they belong to.
    live: RefCell<Live>,
    /// The page shown (one page of the Pocket group).
    part: Cell<PocketPage>,
}

/// The views of the blocks updated in place.
#[derive(Default)]
struct Live {
    density: Option<Rc<Choice>>,
    position: Option<Rc<Choice>>,
    ask: Option<(Retained<Toggle>, Retained<SettingsRow>)>,
    opens: Option<Rc<Choice>>,
    shortcut: Option<(Retained<Toggle>, Retained<SettingsRow>)>,
    keys_row: Option<(Retained<SettingsRow>, usize)>,
    ask_opens: Option<(Retained<Toggle>, Retained<SettingsRow>)>,
}

/// The editor; [`PocketEditor::view`] goes in the Settings page's pane.
pub struct PocketEditor(Rc<Inner>);

impl PocketEditor {
    pub fn new(mtm: MainThreadMarker) -> PocketEditor {
        let inner = Rc::new_cyclic(|me: &Weak<Inner>| {
            let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
            let root = TopDownView::new(mtm, frame);
            let layout = Block::new(mtm, &root, 3);
            let holder = TopDownView::new(mtm, frame);
            root.addSubview(&holder);
            let pocket_button = |label: &str| {
                let button = PebbleButton::small(mtm, label, None, label);
                root.addSubview(&button);
                button
            };
            let pockets = Pockets {
                holder,
                vignettes: RefCell::new(Vec::new()),
                shape: RefCell::new(Vec::new()),
                rename: pocket_button(""),
                reset: pocket_button(""),
                delete: pocket_button(""),
                name: TextBox::one_line(mtm, BOX_WIDTH, "", "", ""),
                renaming: Cell::new(false),
                retired: RefCell::new(Vec::new()),
            };
            root.addSubview(&pockets.name);
            let opening = Block::new(mtm, &root, 6);
            Inner {
                mtm,
                me: me.clone(),
                root,
                data: RefCell::new(None),
                edit: RefCell::new(None),
                begin: RefCell::new(None),
                ask: RefCell::new(None),
                hooks: RefCell::new(None),
                resized: RefCell::new(None),
                width: Cell::new(400.0),
                built_for: RefCell::new(None),
                refused: Cell::new(false),
                layout,
                pockets,
                opening,
                recorder: RefCell::new(None),
                live: RefCell::new(Live::default()),
                part: Cell::new(PocketPage::Layout),
            }
        });
        inner.wire_pockets();
        PocketEditor(inner)
    }

    pub fn view(&self) -> &NSView {
        &self.0.root
    }

    /// Called when its height changes on its own (renaming a pocket).
    pub fn set_resized(&self, resized: impl Fn() + 'static) {
        self.0.resized.replace(Some(Rc::new(resized)));
    }

    /// What the page it sits on does for it: a choice's sheet, a link.
    pub fn set_hooks(&self, hooks: PageHooks) {
        self.0.hooks.replace(Some(hooks));
    }

    /// Draws `data`; edits go to `handlers`.
    pub fn render(&self, data: EditorData, handlers: EditorHandlers) {
        self.0.edit.replace(Some(handlers.edit));
        self.0.begin.replace(Some(handlers.begin));
        self.0.ask.replace(handlers.ask);
        self.0.data.replace(Some(data));
        self.0.refresh();
        self.0.resize();
    }

    /// Lays it out `width` wide; returns its height.
    pub fn fit(&self, width: f64) -> f64 {
        self.0.fit(width)
    }

    /// Shows `part`, one page of the Pocket group: the layout, the
    /// pockets, the shortcut.
    pub fn show_part(&self, part: PocketPage) {
        if self.0.part.replace(part) != part {
            self.0.end_typing();
            self.0.pockets.renaming.set(false);
            self.0.refresh();
            self.0.resize();
        }
    }

    /// The part shown.
    pub fn part(&self) -> PocketPage {
        self.0.part.get()
    }

    /// Whether the core filled it yet.
    pub fn has_data(&self) -> bool {
        self.0.data.borrow().is_some()
    }

    /// Whether the keys are being typed in the shortcut's recorder.
    pub fn is_listening(&self) -> bool {
        self.0
            .recorder
            .borrow()
            .as_ref()
            .is_some_and(|r| r.is_listening())
    }

    /// The recorder stops listening, the keys kept as they were.
    pub fn stop_listening(&self) {
        let recorder = self.0.recorder.borrow().clone();
        if let Some(recorder) = recorder {
            recorder.cancel();
        }
    }

    /// A text box is being written in, or the keys are being typed.
    pub fn is_editing(&self) -> bool {
        self.0.pockets.name.is_editing() || self.is_listening()
    }

    /// Shows the name box, as Rename does (for snapshots).
    pub fn rename(&self) {
        self.0.start_renaming();
    }
}

impl Inner {
    fn words(&self) -> Option<Rc<Words>> {
        self.data.borrow().as_ref().map(|d| d.words.clone())
    }

    fn resize(&self) {
        let resized = self.resized.borrow().clone();
        if let Some(resized) = resized {
            resized();
        }
    }

    /// Sends `edit`, and applies it here at once.
    fn send(&self, edit: PocketEdit) {
        let send = self.edit.borrow().clone();
        if let Some(send) = send {
            send(edit.clone());
        }
        if let Some(data) = self.data.borrow_mut().as_mut() {
            // Each profile's name by its id, as the core named it.
            let named: std::collections::HashMap<String, String> = data
                .pocket
                .profiles
                .iter()
                .map(|p| p.id.clone())
                .zip(data.names.iter().cloned())
                .collect();
            edit.apply(&mut data.pocket);
            data.names = data
                .pocket
                .profiles
                .iter()
                .map(|p| match p.name.trim() {
                    "" => named.get(&p.id).cloned().unwrap_or_else(|| p.id.clone()),
                    written => written.to_string(),
                })
                .collect();
        }
    }

    /// A name or Focus modes being typed are saved first, to the pocket
    /// they were typed for: a click on another pocket, or on Delete, does
    /// not take the keyboard from the box, and its text would otherwise
    /// go to the pocket in use after the change.
    fn end_typing(&self) {
        let typing = self.pockets.name.is_editing();
        if typing && let Some(window) = self.root.window() {
            window.makeFirstResponder(None);
        }
    }

    /// The modules' cards of the profile in use, in its order (not the
    /// chat nor Wibble's choice: no panel of their own to open).
    fn cards(&self) -> Vec<CardId> {
        self.data
            .borrow()
            .as_ref()
            .map(|d| cards_of(&d.pocket.profiles[d.pocket.active_index()]))
            .unwrap_or_default()
    }

    fn profile(&self) -> usize {
        self.data
            .borrow()
            .as_ref()
            .map_or(0, |d| d.pocket.active_index())
    }

    /// Draws everything from the data, building the blocks again when
    /// the words changed.
    fn refresh(&self) {
        let Some(words) = self.words() else {
            return;
        };
        let fresh = self
            .built_for
            .borrow()
            .as_ref()
            .is_none_or(|built| **built != *words);
        if fresh {
            self.build(&words);
            self.built_for.replace(Some(words.clone()));
        }
        self.update_blocks(&words);
        self.update_pockets(&words);
        self.fit(self.width.get());
    }

    /// Builds every block for `words`.
    fn build(&self, words: &Rc<Words>) {
        self.build_layout(words);
        self.build_opening(words);
        self.restring_pockets(words);
    }

    fn edit_with(
        &self,
        make: impl Fn(&Inner, usize) -> Option<PocketEdit> + 'static,
    ) -> impl Fn() + 'static {
        let me = self.me.clone();
        move || {
            if let Some(inner) = me.upgrade() {
                inner.end_typing();
                let profile = inner.profile();
                if let Some(edit) = make(&inner, profile) {
                    inner.send(edit);
                    inner.refresh();
                    inner.resize();
                }
            }
        }
    }

    fn picked(
        &self,
        make: impl Fn(&Inner, usize, usize) -> Option<PocketEdit> + 'static,
    ) -> impl Fn(usize) + 'static {
        let me = self.me.clone();
        move |at| {
            if let Some(inner) = me.upgrade() {
                inner.end_typing();
                let profile = inner.profile();
                if let Some(edit) = make(&inner, profile, at) {
                    inner.send(edit);
                    inner.refresh();
                    inner.resize();
                }
            }
        }
    }

    fn switched(
        &self,
        make: impl Fn(&Inner, usize, bool) -> Option<PocketEdit> + 'static,
    ) -> impl Fn(bool) + 'static {
        let me = self.me.clone();
        move |on| {
            if let Some(inner) = me.upgrade() {
                inner.end_typing();
                let profile = inner.profile();
                if let Some(edit) = make(&inner, profile, on) {
                    inner.send(edit);
                    inner.refresh();
                    inner.resize();
                }
            }
        }
    }

    /// A choice titled `title`: its row, its value's button opening the
    /// sheet, `make` the edit an option makes.
    fn choice(
        &self,
        title: &str,
        make: impl Fn(&Inner, usize, usize) -> Option<PocketEdit> + 'static,
    ) -> Rc<Choice> {
        let button = PebbleButton::small(self.mtm, "", None, title);
        button.set_surface(Surface::Paper2);
        button.set_trailing_icon(Some(Icon::Down));
        size_button(&button);
        button.setAccessibilityLabel(Some(&NSString::from_str(title)));
        let choice = Rc::new(Choice {
            row: row(self.mtm, title, "", None),
            button: button.clone(),
            title: title.to_string(),
            opts: RefCell::new(Vec::new()),
            chosen: Cell::new(None),
            pick: Rc::new(self.picked(make)),
        });
        let me = self.me.clone();
        let weak = Rc::downgrade(&choice);
        button.set_action(move || {
            if let (Some(inner), Some(choice)) = (me.upgrade(), weak.upgrade()) {
                inner.open_choice(&choice);
            }
        });
        choice
    }

    /// The sheet of `choice`, over the page.
    fn open_choice(&self, choice: &Choice) {
        self.end_typing();
        let choose = self.hooks.borrow().as_ref().map(|h| h.choose.clone());
        if let Some(choose) = choose {
            choose(Choose {
                title: choice.title.clone(),
                opts: choice.opts.borrow().clone(),
                chosen: choice.chosen.get(),
                pick: choice.pick.clone(),
                button: choice.button.clone(),
            });
        }
    }

    fn build_layout(&self, words: &Words) {
        let mtm = self.mtm;
        let b = &self.layout;
        b.clear();
        b.set_title(&words.layout, false);
        // The pocket itself is edited in place: its button first.
        let edit = PebbleButton::new(
            mtm,
            ButtonKind::Primary,
            ButtonContent {
                label: words.edit_pocket.clone(),
                ..Default::default()
            },
        );
        edit.setFrameSize(NSSize::new(
            edit.fitting_width(),
            ButtonKind::Primary.view_height(),
        ));
        let me = self.me.clone();
        edit.set_action(move || {
            let begin = me.upgrade().and_then(|inner| inner.begin.borrow().clone());
            if let Some(begin) = begin {
                begin();
            }
        });
        b.add(Piece::Row(row(
            mtm,
            &words.edit_pocket_title,
            "",
            Some(&edit),
        )));
        let density = self.choice(&words.density, |_, profile, at| {
            Some(PocketEdit::Density(profile, Density::at(at)?))
        });
        b.add(Piece::Choice(density.clone()));
        let position = self.choice(&words.position, |_, profile, at| {
            Some(PocketEdit::Position(profile, Position::at(at)?))
        });
        b.add(Piece::Choice(position.clone()));
        let ask = Toggle::new(mtm, &words.ask_field, false);
        ask.set_action(self.switched(|_, profile, on| Some(PocketEdit::AskField(profile, on))));
        let ask_row = row(mtm, &words.ask_field, "", Some(&ask));
        b.add(Piece::Row(ask_row.clone()));
        let mut live = self.live.borrow_mut();
        live.density = Some(density);
        live.position = Some(position);
        live.ask = Some((ask, ask_row));
    }

    fn build_opening(&self, words: &Words) {
        let mtm = self.mtm;
        let b = &self.opening;
        b.clear();
        b.set_title(&words.opening, false);
        let shortcut = Toggle::new(mtm, &words.shortcut, false);
        shortcut.set_action(self.switched(|_, _, on| Some(PocketEdit::Shortcut(on))));
        let shortcut_row = row(mtm, &words.shortcut, "", Some(&shortcut));
        b.add(Piece::Row(shortcut_row.clone()));
        let recorder = Recorder::new(mtm, &self.root);
        recorder.set_words(RecorderWords {
            listening: words.shortcut_listening.clone(),
            change: words.shortcut_change.clone(),
        });
        let me = self.me.clone();
        recorder.set_heard(move |typed| {
            if let Some(inner) = me.upgrade() {
                match typed {
                    Typed::Keys(keys) => {
                        inner.refused.set(false);
                        inner.send(PocketEdit::ShortcutKeys(keys));
                    }
                    Typed::Refused => inner.refused.set(true),
                    Typed::Cancelled => inner.refused.set(false),
                }
                inner.refresh();
                inner.resize();
            }
        });
        let keys_row = row(mtm, &words.shortcut_keys, "", Some(&recorder.button));
        let keys_piece = b.add(Piece::Row(keys_row.clone()));
        self.recorder.replace(Some(recorder));
        // Whether it opens the Ask field: the brain's own switch.
        let ask = Toggle::new(mtm, &words.ask_opens, false);
        let me = self.me.clone();
        ask.set_action(move |on| {
            if let Some(inner) = me.upgrade() {
                let ask = inner.ask.borrow().clone();
                if let Some(ask) = ask {
                    ask(on);
                }
                if let Some(data) = inner.data.borrow_mut().as_mut() {
                    data.shortcut_asks = on;
                }
                inner.refresh();
            }
        });
        let ask_row = row(mtm, &words.ask_opens, "", Some(&ask));
        b.add(Piece::Row(ask_row.clone()));
        let opens = self.choice(&words.opens_on, |inner, profile, at| {
            let card = match at.checked_sub(1) {
                None => None,
                Some(at) => Some(inner.cards().get(at)?.clone()),
            };
            Some(PocketEdit::Open(profile, card))
        });
        b.add(Piece::Choice(opens.clone()));
        let mut live = self.live.borrow_mut();
        live.opens = Some(opens);
        live.shortcut = Some((shortcut, shortcut_row));
        live.keys_row = Some((keys_row, keys_piece));
        live.ask_opens = Some((ask, ask_row));
    }

    /// The Pockets page's words: its buttons, its name box.
    fn restring_pockets(&self, words: &Words) {
        let p = &self.pockets;
        for (button, label) in [
            (&p.rename, &words.rename),
            (&p.reset, &words.reset),
            (&p.delete, &words.delete),
        ] {
            button.set_content(ButtonContent {
                label: label.clone(),
                icon: None,
                count: None,
            });
            button.set_spoken(Some(label));
            size_button(button);
        }
        p.name.set_placeholder(&words.name_hint);
        p.name
            .setAccessibilityLabel(Some(&NSString::from_str(&words.name)));
        p.shape.borrow_mut().clear();
    }

    /// The Pockets page's buttons and name box do what they say.
    fn wire_pockets(&self) {
        let p = &self.pockets;
        let me = self.me.clone();
        p.rename.set_action(move || {
            if let Some(inner) = me.upgrade() {
                inner.start_renaming();
            }
        });
        p.reset
            .set_action(self.edit_with(|_, profile| Some(PocketEdit::ResetProfile(profile))));
        p.delete.set_action(self.edit_with(|inner, profile| {
            inner.pockets.renaming.set(false);
            Some(PocketEdit::RemoveProfile(profile))
        }));
        let me = self.me.clone();
        p.name.set_save(move |text| {
            if let Some(inner) = me.upgrade() {
                let profile = inner.profile();
                inner.pockets.renaming.set(false);
                inner.send(PocketEdit::Rename(profile, text));
                inner.refresh();
                inner.resize();
            }
        });
    }

    /// The name box shown under the pockets, its text the name, ready
    /// to write.
    fn start_renaming(&self) {
        let p = &self.pockets;
        let name = {
            let data = self.data.borrow();
            data.as_ref()
                .and_then(|d| d.names.get(d.pocket.active_index()).cloned())
                .unwrap_or_default()
        };
        p.name.set_value(&name);
        p.renaming.set(true);
        self.fit(self.width.get());
        self.resize();
        p.name.focus();
    }

    /// Each pocket in small, and New: built again when they change.
    fn update_pockets(&self, words: &Words) {
        let data = self.data.borrow();
        let Some(data) = data.as_ref() else { return };
        let p = &self.pockets;
        let index = data.pocket.active_index();
        let shows: Vec<Shows> = data
            .names
            .iter()
            .zip(&data.pocket.profiles)
            .enumerate()
            .map(|(i, (name, profile))| {
                let grid = Grid::chosen(profile.grid.columns, profile.grid.rows);
                Shows::Pocket {
                    name: name.clone(),
                    columns: grid.columns,
                    rows: grid.rows,
                    chosen: i == index,
                }
            })
            .chain(std::iter::once(Shows::New(words.new_pocket.clone())))
            .collect();
        let shape: Vec<String> = shows.iter().map(|s| format!("{s:?}")).collect();
        p.delete.set_enabled(data.pocket.profiles.len() > 1);
        if *p.shape.borrow() == shape {
            return;
        }
        let same_count = p.vignettes.borrow().len() == shows.len();
        if same_count {
            for (view, shows) in p.vignettes.borrow().iter().zip(shows) {
                view.set_shows(shows);
            }
        } else {
            let old: Vec<_> = p.vignettes.take();
            for view in &old {
                view.removeFromSuperview();
            }
            p.retired.replace(old);
            let count = data.pocket.profiles.len();
            let made: Vec<Retained<Vignette>> = shows
                .into_iter()
                .enumerate()
                .map(|(i, shows)| {
                    let view = Vignette::new(self.mtm, shows, i);
                    let me = self.me.clone();
                    if i < count {
                        view.set_action(move || {
                            if let Some(inner) = me.upgrade() {
                                inner.end_typing();
                                inner.pockets.renaming.set(false);
                                inner.send(PocketEdit::Activate(i));
                                inner.refresh();
                                inner.resize();
                            }
                        });
                    } else {
                        view.set_action(move || {
                            if let Some(inner) = me.upgrade() {
                                inner.new_pocket();
                            }
                        });
                    }
                    p.holder.addSubview(&view);
                    view
                })
                .collect();
            p.vignettes.replace(made);
        }
        p.shape.replace(shape);
    }

    /// A new pocket, in use, named "Pocket n".
    fn new_pocket(&self) {
        self.end_typing();
        let (name, count) = {
            let data = self.data.borrow();
            let Some(data) = data.as_ref() else { return };
            let n = (data.pocket.profiles.len() + 1).to_string();
            (
                words::fill(&data.words.new_name, &[("n", &n)]),
                data.pocket.profiles.len(),
            )
        };
        self.send(PocketEdit::AddProfile(name));
        self.send(PocketEdit::Activate(count));
        self.refresh();
        self.resize();
    }

    /// The layout and the shortcut, from the data.
    fn update_blocks(&self, words: &Words) {
        let data = self.data.borrow();
        let Some(data) = data.as_ref() else { return };
        let pocket = &data.pocket;
        let profile = &pocket.profiles[pocket.active_index()];
        let live = self.live.borrow();
        if let Some(choice) = &live.density {
            choice.set(
                Density::ALL
                    .iter()
                    .zip(&words.densities)
                    .map(|(d, name)| Opt::new(name).glyph(Glyph::Density(*d)))
                    .collect(),
                Some(profile.density.index()),
            );
        }
        if let Some(choice) = &live.position {
            choice.set(
                Position::ALL
                    .iter()
                    .zip(&words.positions)
                    .map(|(p, name)| Opt::new(name).glyph(Glyph::Position(*p)))
                    .collect(),
                Some(profile.position.index()),
            );
        }
        if let Some((ask, row)) = &live.ask {
            // Over the cards while no chat is placed; with the brain off,
            // it waits for it.
            ask.set_on(profile.ask_field && data.chat);
            ask.set_enabled(data.chat);
            row.set_explanation(if data.chat { "" } else { &words.needs_brain });
        }

        // Shortcut.
        if let Some(choice) = &live.opens {
            let cards = cards_of(profile);
            let mut opts = vec![Opt::new(&words.opens_on_cards)];
            opts.extend(cards.iter().map(|card| Opt::new(title_of(data, card))));
            let at = profile
                .open
                .as_ref()
                .and_then(|card| cards.iter().position(|each| each == card))
                .map_or(0, |at| at + 1);
            choice.set(opts, Some(at));
        }
        if let Some((toggle, row)) = &live.shortcut {
            toggle.set_on(pocket.shortcut.on);
            // What it opens on is the next rows' to say (the Ask field's
            // switch, the card it opens on).
            let about = if pocket.shortcut.on && data.shortcut_taken {
                &words.shortcut_taken
            } else {
                &words.shortcut_cards
            };
            row.set_explanation(about);
        }
        if let Some((row, piece)) = &live.keys_row {
            let refused = if self.refused.get() {
                words.shortcut_refused.as_str()
            } else {
                ""
            };
            row.set_explanation(refused);
            self.opening.show(*piece, pocket.shortcut.on);
        }
        if let Some((toggle, row)) = &live.ask_opens {
            toggle.set_on(data.shortcut_asks && data.chat);
            toggle.set_enabled(data.chat);
            row.set_explanation(if data.chat {
                &words.ask_opens_about
            } else {
                &words.needs_brain
            });
        }
        if let Some(recorder) = self.recorder.borrow().as_ref() {
            recorder.show(&pocket.shortcut.keys.label(&words.space));
        }
    }

    fn fit(&self, width: f64) -> f64 {
        self.width.set(width);
        // Nothing to show before the core first fills it.
        if self.data.borrow().is_none() {
            self.root.setFrameSize(NSSize::new(width, 0.0));
            return 0.0;
        }
        let part = self.part.get();
        let on = |block: &Block, shown: bool| {
            if shown {
                block.set_shown(block.shown.get());
            } else {
                block.heading.setHidden(true);
                block.card.view.setHidden(true);
            }
        };
        on(&self.layout, part == PocketPage::Layout);
        on(&self.opening, part == PocketPage::Shortcut);
        let pockets = part == PocketPage::Pockets;
        let p = &self.pockets;
        for view in [
            Retained::into_super(p.holder.clone()),
            Retained::into_super(p.rename.clone()),
            Retained::into_super(p.reset.clone()),
            Retained::into_super(p.delete.clone()),
        ] {
            view.setHidden(!pockets);
        }
        p.name.setHidden(!(pockets && p.renaming.get()));
        let height = match part {
            PocketPage::Layout => self.layout.fit(0.0, 0.0, width),
            PocketPage::Shortcut => self.opening.fit(0.0, 0.0, width),
            PocketPage::Pockets => {
                let views = p.vignettes.borrow().clone();
                let holder_h = vignette::lay_out(&views, 0.0, 0.0, width);
                p.holder.setFrame(NSRect::new(
                    NSPoint::new(0.0, 0.0),
                    NSSize::new(width, holder_h),
                ));
                let mut y = holder_h + space::L;
                let mut x = 0.0;
                let mut line = 0.0_f64;
                for button in [&p.rename, &p.reset, &p.delete] {
                    let size = button.frame().size;
                    if x > 0.0 && x + size.width > width {
                        x = 0.0;
                        y += line + BUTTON_GAP;
                        line = 0.0;
                    }
                    button.setFrameOrigin(NSPoint::new(x, y));
                    x += size.width + BUTTON_GAP;
                    line = line.max(size.height);
                }
                y += line;
                if p.renaming.get() {
                    y += space::M;
                    let w = BOX_WIDTH.min(width);
                    p.name.setFrame(NSRect::new(
                        NSPoint::new(0.0, y),
                        NSSize::new(w, p.name.box_height()),
                    ));
                    y += p.name.box_height();
                }
                y
            }
        };
        self.root.setFrameSize(NSSize::new(width, height));
        height
    }
}
