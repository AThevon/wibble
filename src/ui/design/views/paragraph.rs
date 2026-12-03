//! A run of text that is neither a row's nor a section label's: a date,
//! a summary, a note under a setting, a figure beside a button. In one
//! type role and token, on one line cut at its end or wrapped to a width;
//! it recolors itself when its light or dark or the theme changes, so a
//! page need not draw itself again for that.
//!
//! A paragraph is not selectable, but one made with
//! [`Paragraph::selectable`] (a turn of the Talk place): its text is then
//! a text view that is never edited, selected with the mouse on
//! `selection` (the text keeps its ink), copied with Cmd+C or its
//! right-click menu (AppKit's Copy, Look Up, Translate, Share, Services,
//! and "Copy message", the whole text), never a stop of Tab, and a key
//! typed while it has the keyboard goes where its page says (the Talk
//! place's field).

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSBackgroundColorAttributeName, NSEvent, NSEventModifierFlags, NSFocusRingType,
    NSForegroundColorAttributeName, NSLineBreakMode, NSLinkAttributeName, NSMenu, NSMenuItem,
    NSTextField, NSTextView, NSUnderlineStyleAttributeName, NSView,
};
use objc2_foundation::{NSDictionary, NSNumber, NSPoint, NSRange, NSRect, NSSize, NSString, NSURL};

use crate::ui::design::palette::{self, Token};
use crate::ui::design::typography::TextStyle;
use crate::ui::pasteboard;

/// What a key typed into a selectable paragraph does.
type Typed = Rc<dyn Fn(&NSEvent)>;

#[derive(Default)]
pub struct SelectableIvars {
    /// The title of the item that copies a whole (a turn: "Copy message")
    /// and what it copies; none: no such item.
    whole: RefCell<Option<(String, String)>>,
    /// A key typed while it has the keyboard, handed on.
    typed: RefCell<Option<Typed>>,
}

define_class!(
    /// A paragraph's text that can be selected: a text view never edited,
    /// never a stop of Tab, its selection dropped when it lets the
    /// keyboard go.
    #[unsafe(super(NSTextView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSelectableText"]
    #[ivars = SelectableIvars]
    pub struct SelectableText;

    impl SelectableText {
        #[unsafe(method(canBecomeKeyView))]
        fn can_become_key_view(&self) -> bool {
            // Reached by the mouse only: Tab goes past the turns.
            false
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            // SAFETY: forwards to NSTextView.
            let resigned: bool = unsafe { msg_send![super(self), resignFirstResponder] };
            if resigned {
                self.setSelectedRange(NSRange::new(0, 0));
            }
            resigned
        }

        #[unsafe(method_id(menuForEvent:))]
        fn menu_for_event(&self, event: &NSEvent) -> Option<Retained<NSMenu>> {
            // SAFETY: forwards to NSTextView, which builds its text menu.
            let menu: Option<Retained<NSMenu>> = unsafe { msg_send![super(self), menuForEvent: event] };
            let menu = menu.unwrap_or_else(|| NSMenu::new(self.mtm()));
            self.dress_menu(&menu);
            Some(menu)
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let chord = event
                .modifierFlags()
                .intersects(NSEventModifierFlags::Command | NSEventModifierFlags::Control);
            let chars = event.characters().map(|c| c.to_string()).unwrap_or_default();
            let typed = self.ivars().typed.borrow().clone();
            if let Some(typed) = typed
                && is_typing(&chars, chord)
            {
                typed(event);
                return;
            }
            // SAFETY: forwards the event to NSTextView (the arrows, a beep).
            unsafe { msg_send![super(self), keyDown: event] }
        }

        #[unsafe(method(insertTab:))]
        fn insert_tab(&self, _sender: Option<&AnyObject>) {
            if let Some(window) = self.window() {
                window.selectKeyViewFollowingView(self);
            }
        }

        #[unsafe(method(insertBacktab:))]
        fn insert_backtab(&self, _sender: Option<&AnyObject>) {
            if let Some(window) = self.window() {
                window.selectKeyViewPrecedingView(self);
            }
        }

        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, _sender: Option<&AnyObject>) {
            // Esc lets the selection go; the next one goes on to the window.
            if let Some(window) = self.window() {
                window.makeFirstResponder(None);
            }
        }
    }
);

impl SelectableText {
    fn blank(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SelectableIvars::default());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: NSTextView's initializer, called once on a fresh allocation.
        let text: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        text.setEditable(false);
        text.setSelectable(true);
        text.setRichText(true);
        text.setDrawsBackground(false);
        text.setAllowsUndo(false);
        text.setUsesFontPanel(false);
        text.setFocusRingType(NSFocusRingType::None);
        text.setTextContainerInset(NSSize::new(0.0, 0.0));
        text.setVerticallyResizable(false);
        text.setHorizontallyResizable(false);
        // SAFETY: the text view made its own container and keeps it.
        if let Some(container) = unsafe { text.textContainer() } {
            container.setWidthTracksTextView(false);
            // As a label's cell insets its text: the same lines, the same place.
            container.setLineFragmentPadding(LABEL_INSET);
        }
        text
    }

    /// Its text menu without what edits (Cut, Paste, Font, Spelling,
    /// Substitutions...), "Copy message" after Copy.
    fn dress_menu(&self, menu: &NSMenu) {
        let entries: Vec<Entry> = (0..menu.numberOfItems())
            .filter_map(|at| menu.itemAtIndex(at))
            .map(|item| entry_of(&item))
            .collect();
        let kept = prune(&entries);
        for at in (0..entries.len()).rev() {
            if !kept.contains(&at) {
                menu.removeItemAtIndex(at as isize);
            }
        }
        let Some((title, whole)) = self.ivars().whole.borrow().clone() else {
            return;
        };
        let item = pasteboard::copy_item(self.mtm(), &title, &whole);
        let copy = (0..menu.numberOfItems())
            .filter_map(|at| menu.itemAtIndex(at).map(|item| (at, item)))
            .find(|(_, item)| item.action() == Some(sel!(copy:)))
            .map(|(at, _)| at);
        match copy {
            Some(at) => menu.insertItem_atIndex(&item, at + 1),
            None => {
                if menu.numberOfItems() > 0 {
                    menu.insertItem_atIndex(&NSMenuItem::separatorItem(self.mtm()), 0);
                }
                menu.insertItem_atIndex(&item, 0);
            }
        }
    }

    /// Its size laid out at most `width` wide: its widest line, its lines.
    fn measure(&self, width: f64) -> NSSize {
        // SAFETY: the text view's own layout manager and container, read
        // on the main thread.
        unsafe {
            let (Some(layout), Some(container)) = (self.layoutManager(), self.textContainer())
            else {
                return NSSize::new(0.0, 0.0);
            };
            container.setContainerSize(NSSize::new(width, 1.0e7));
            layout.ensureLayoutForTextContainer(&container);
            let height = layout.usedRectForTextContainer(&container).size.height;
            // The used rect runs the container's width once a line wraps:
            // the widest line is the width the text takes.
            let glyphs = layout.numberOfGlyphs();
            let mut at = 0;
            let mut widest: f64 = 0.0;
            while at < glyphs {
                let mut range = NSRange::new(0, 0);
                let line =
                    layout.lineFragmentUsedRectForGlyphAtIndex_effectiveRange(at, &mut range);
                widest = widest.max(line.origin.x + line.size.width);
                at = range.location + range.length.max(1);
            }
            NSSize::new(widest.ceil(), height.ceil())
        }
    }
}

/// How far a label's cell insets its text on each side.
const LABEL_INSET: f64 = 2.0;

/// An item of a text menu, as [`prune`] reads it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Entry {
    separator: bool,
    /// Its action's name.
    action: Option<String>,
    /// The actions of its submenu's items.
    inside: Vec<String>,
}

fn entry_of(item: &NSMenuItem) -> Entry {
    let name = |item: &NSMenuItem| {
        item.action()
            .map(|action| action.name().to_string_lossy().into_owned())
    };
    Entry {
        separator: item.isSeparatorItem(),
        action: name(item),
        inside: item
            .submenu()
            .map(|sub| {
                (0..sub.numberOfItems())
                    .filter_map(|at| sub.itemAtIndex(at))
                    .filter_map(|item| name(&item))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// What edits a text, offered by AppKit's text menu even where nothing
/// is ever edited.
const EDITS: [&str; 4] = ["cut:", "paste:", "pasteAsPlainText:", "pasteAsRichText:"];
/// A submenu holding one of these edits (Font, Spelling and Grammar,
/// Substitutions, Transformations, Layout Orientation).
const EDITING_MENUS: [&str; 7] = [
    "orderFrontFontPanel:",
    "showGuessPanel:",
    "checkSpelling:",
    "orderFrontSubstitutionsPanel:",
    "uppercaseWord:",
    "changeLayoutOrientation:",
    "toggleContinuousSpellChecking:",
];

/// The items of a text menu kept for a text never edited: all but what
/// edits, without a separator at either end or two in a row. Pure.
fn prune(entries: &[Entry]) -> Vec<usize> {
    let edits = |entry: &Entry| {
        entry.action.as_deref().is_some_and(|a| EDITS.contains(&a))
            || entry
                .inside
                .iter()
                .any(|a| EDITING_MENUS.contains(&a.as_str()))
    };
    let mut kept: Vec<usize> = Vec::new();
    for (at, entry) in entries.iter().enumerate() {
        if edits(entry) {
            continue;
        }
        let after_gap = kept.last().is_none_or(|&last| entries[last].separator);
        if entry.separator && after_gap {
            continue;
        }
        kept.push(at);
    }
    while kept.last().is_some_and(|&last| entries[last].separator) {
        kept.pop();
    }
    kept
}

/// Whether a key is typing, which a selectable paragraph hands on: letters,
/// figures, signs and the space, not a chord with Cmd or Ctrl, nor a
/// control or function key (the arrows, Return, Esc, Delete). Pure.
fn is_typing(chars: &str, chord: bool) -> bool {
    !chord
        && !chars.is_empty()
        && chars
            .chars()
            .all(|c| !c.is_control() && !('\u{F700}'..='\u{F8FF}').contains(&c))
}

/// `range` (bytes of `text`) in UTF-16 units, as AppKit counts; `None`
/// when it does not fall on `text`'s characters. Pure.
fn utf16_range(text: &str, range: Range<usize>) -> Option<NSRange> {
    if range.start > range.end
        || range.end > text.len()
        || !text.is_char_boundary(range.start)
        || !text.is_char_boundary(range.end)
    {
        return None;
    }
    let start = text[..range.start].encode_utf16().count();
    let length = text[range].encode_utf16().count();
    Some(NSRange::new(start, length))
}

/// What a paragraph draws its text with.
enum Shown {
    /// A label, neither selected nor edited.
    Label(Retained<NSTextField>),
    /// A text view the mouse selects.
    Text(Retained<SelectableText>),
}

pub struct ParagraphIvars {
    text: RefCell<String>,
    style: Cell<TextStyle>,
    color: Cell<Token>,
    wraps: Cell<bool>,
    shown: Shown,
    /// Parts of the text that are links (a selectable paragraph's): where
    /// each is in the text, in bytes, and its web address.
    links: RefCell<Vec<(Range<usize>, String)>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleParagraph"]
    #[ivars = ParagraphIvars]
    pub struct Paragraph;

    impl Paragraph {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl Paragraph {
    /// `text` in `style` and `color`, on one line cut at its end, or
    /// wrapped when `wraps`; size it with [`fit`](Self::fit).
    pub fn new(
        mtm: MainThreadMarker,
        text: &str,
        style: TextStyle,
        color: Token,
        wraps: bool,
    ) -> Retained<Self> {
        let field = if wraps {
            NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm)
        } else {
            let field = NSTextField::labelWithString(&NSString::from_str(""), mtm);
            field.setMaximumNumberOfLines(1);
            if let Some(cell) = field.cell() {
                cell.setWraps(false);
                cell.setTruncatesLastVisibleLine(true);
            }
            field.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
            field
        };
        field.setSelectable(false);
        Self::made(mtm, text, style, color, wraps, Shown::Label(field))
    }

    /// `text` wrapped, in `style` and `color`, that the mouse selects and
    /// Cmd+C or its right-click menu copies; that menu also has `whole`'s
    /// item, its title and what it copies ("Copy message", the whole
    /// turn). Size it with [`fit`](Self::fit).
    pub fn selectable(
        mtm: MainThreadMarker,
        text: &str,
        style: TextStyle,
        color: Token,
        whole: Option<(&str, &str)>,
    ) -> Retained<Self> {
        let view = SelectableText::blank(mtm);
        view.ivars()
            .whole
            .replace(whole.map(|(title, text)| (title.to_string(), text.to_string())));
        Self::made(mtm, text, style, color, true, Shown::Text(view))
    }

    fn made(
        mtm: MainThreadMarker,
        text: &str,
        style: TextStyle,
        color: Token,
        wraps: bool,
        shown: Shown,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ParagraphIvars {
            text: RefCell::new(text.to_string()),
            style: Cell::new(style),
            color: Cell::new(color),
            wraps: Cell::new(wraps),
            shown,
            links: RefCell::new(Vec::new()),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.addSubview(view.inner());
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    /// The view that draws the text.
    fn inner(&self) -> &NSView {
        match &self.ivars().shown {
            Shown::Label(field) => field,
            Shown::Text(text) => text,
        }
    }

    /// A selectable paragraph hands what is typed while it has the
    /// keyboard to `typed` (its page's field), instead of a beep.
    pub fn set_typed(&self, typed: impl Fn(&NSEvent) + 'static) {
        if let Shown::Text(text) = &self.ivars().shown {
            text.ivars().typed.replace(Some(Rc::new(typed)));
        }
    }

    /// Parts of a selectable paragraph's text that open a web page at a
    /// click: where each is in the text (bytes) and its address, `https://`
    /// or `http://` only (any other is left as text).
    pub fn set_links(&self, links: Vec<(Range<usize>, String)>) {
        let links = links
            .into_iter()
            .filter(|(_, url)| {
                let lower = url.to_ascii_lowercase();
                lower.starts_with("https://") || lower.starts_with("http://")
            })
            .collect();
        self.ivars().links.replace(links);
        self.restyle();
    }

    /// Its right-click menu (a paragraph that is not selectable): on its
    /// text and on itself.
    pub fn set_menu(&self, menu: Option<&NSMenu>) {
        // SAFETY: a menu or none, retained by the view.
        unsafe { self.setMenu(menu) };
        if let Shown::Label(field) = &self.ivars().shown {
            // SAFETY: as above, on the label it holds.
            unsafe { field.setMenu(menu) };
        }
    }

    /// The width the text takes on one line, uncut, whatever width it
    /// was last fitted to.
    pub fn natural_width(&self) -> f64 {
        let field = match &self.ivars().shown {
            Shown::Label(field) => field,
            Shown::Text(text) => return text.measure(1.0e7).width,
        };
        if self.ivars().wraps.get() {
            // A wrapped text measures within its last width otherwise.
            field.setPreferredMaxLayoutWidth(0.0);
        }
        field.fittingSize().width.ceil()
    }

    /// Lays it out at most `width` wide (one line cut there, or wrapped
    /// to it); takes the size it needs and returns its height.
    pub fn fit(&self, width: f64) -> f64 {
        let field = match &self.ivars().shown {
            Shown::Label(field) => field,
            Shown::Text(text) => {
                let size = text.measure(width);
                let size = NSSize::new(size.width.min(width), size.height);
                text.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
                // Laid out where it was measured, whatever its own width.
                // SAFETY: the text view's own container.
                if let Some(container) = unsafe { text.textContainer() } {
                    container.setContainerSize(NSSize::new(width, 1.0e7));
                }
                self.setFrameSize(size);
                return size.height;
            }
        };
        let size = if self.ivars().wraps.get() {
            field.setPreferredMaxLayoutWidth(width);
            let mut size = field.fittingSize();
            // A text just over the width can come back on one line, wider
            // than asked: its cell wraps it within the width.
            if size.width > width
                && let Some(cell) = field.cell()
            {
                let bounds = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, 1.0e6));
                size = cell.cellSizeForBounds(bounds);
            }
            NSSize::new(size.width.min(width).ceil(), size.height.ceil())
        } else {
            let size = field.fittingSize();
            NSSize::new(size.width.min(width).ceil(), size.height.ceil())
        };
        field.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        self.setFrameSize(size);
        size.height
    }

    /// Shows `text` instead, sized again by the next [`fit`](Self::fit).
    pub fn set_text(&self, text: &str) {
        if *self.ivars().text.borrow() != text {
            self.ivars().text.replace(text.to_string());
            self.restyle();
        }
    }

    /// Its colour from now on.
    pub fn set_color(&self, color: Token) {
        if self.ivars().color.replace(color) != color {
            self.restyle();
        }
    }

    pub fn text(&self) -> String {
        self.ivars().text.borrow().clone()
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let text = ivars.text.borrow();
        let color = palette.ns(ivars.color.get());
        let attributed = ivars.style.get().attributed(&text, &color);
        match &ivars.shown {
            Shown::Label(field) => {
                field.setAttributedStringValue(&attributed);
                if !ivars.wraps.get() {
                    field.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
                }
            }
            Shown::Text(view) => {
                // SAFETY: the text view's own storage, on the main thread.
                if let Some(storage) = unsafe { view.textStorage() } {
                    storage.setAttributedString(&attributed);
                    let shown = storage.string().to_string();
                    for (range, url) in ivars.links.borrow().iter() {
                        let (Some(at), Some(link)) = (
                            utf16_range(&shown, range.clone()),
                            NSURL::URLWithString(&NSString::from_str(url)),
                        ) else {
                            continue;
                        };
                        // SAFETY: a link attribute takes an NSURL, over a
                        // range within the string.
                        unsafe { storage.addAttribute_value_range(NSLinkAttributeName, &link, at) };
                    }
                }
                // A link: underlined in the text's own color, never
                // AppKit's blue.
                let underline = NSNumber::new_isize(1);
                // SAFETY: attribute names, each with a value of its type.
                let link_looks = unsafe {
                    NSDictionary::<NSString, AnyObject>::from_slices(
                        &[
                            NSUnderlineStyleAttributeName,
                            NSForegroundColorAttributeName,
                        ],
                        &[&*underline as &AnyObject, &*color as &AnyObject],
                    )
                };
                // SAFETY: a dictionary of attribute names to values.
                unsafe { view.setLinkTextAttributes(Some(&link_looks)) };
                // The selection on `selection`, the text keeping its ink.
                let fill = palette.ns(Token::Selection);
                // SAFETY: AppKit's attribute names are immutable statics,
                // each given a color as it expects.
                let looks = unsafe {
                    NSDictionary::<NSString, AnyObject>::from_slices(
                        &[
                            NSBackgroundColorAttributeName,
                            NSForegroundColorAttributeName,
                        ],
                        &[&*fill as &AnyObject, &*color as &AnyObject],
                    )
                };
                // SAFETY: a dictionary of attribute names to colors, as
                // the selection's look takes.
                unsafe { view.setSelectedTextAttributes(&looks) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(action: &str) -> Entry {
        Entry {
            action: Some(action.to_string()),
            ..Entry::default()
        }
    }

    fn gap() -> Entry {
        Entry {
            separator: true,
            ..Entry::default()
        }
    }

    fn submenu(inside: &[&str]) -> Entry {
        Entry {
            action: Some("submenuAction:".to_string()),
            inside: inside.iter().map(|a| a.to_string()).collect(),
            ..Entry::default()
        }
    }

    #[test]
    fn the_text_menu_keeps_what_reads_and_copies_never_what_edits() {
        // AppKit's menu for a text view that is never edited.
        let menu = [
            item("_lookUpDefiniteRangeInDictionaryFromMenu:"),
            item("_translate:"),
            gap(),
            item("_searchWithGoogleFromMenu:"),
            gap(),
            item("cut:"),
            item("copy:"),
            item("paste:"),
            item("pasteAsPlainText:"),
            gap(),
            submenu(&["orderFrontSharingServicePicker:"]),
            gap(),
            submenu(&["orderFrontFontPanel:", "underline:"]),
            gap(),
            submenu(&["showGuessPanel:", "checkSpelling:"]),
            submenu(&["orderFrontSubstitutionsPanel:"]),
            submenu(&["startSpeaking:", "stopSpeaking:"]),
        ];
        // Look Up, Translate, gap, Search, gap, Copy, gap, Share, gap,
        // Speech: no two gaps in a row where Font went.
        assert_eq!(prune(&menu), vec![0, 1, 2, 3, 4, 6, 9, 10, 11, 16]);
        // Nothing kept at either end is a gap.
        assert_eq!(prune(&[gap(), item("copy:"), gap(), item("cut:")]), vec![1]);
        assert!(prune(&[gap(), item("paste:")]).is_empty());
    }

    #[test]
    fn a_link_is_placed_by_utf16_units() {
        // "é" is one unit, "🌊" two.
        let text = "Sources: é 🌊 maree.info";
        let at = text.find("maree").unwrap();
        let range = utf16_range(text, at..text.len()).unwrap();
        assert_eq!((range.location, range.length), (14, 10));
        assert!(utf16_range(text, 0..text.len() + 1).is_none());
        // Inside a character: not a range.
        let wave = text.find('🌊').unwrap();
        assert!(utf16_range(text, wave + 1..wave + 2).is_none());
    }

    #[test]
    fn typing_is_letters_and_signs_never_a_chord_nor_a_function_key() {
        assert!(is_typing("a", false));
        assert!(is_typing("É", false));
        assert!(is_typing(" ", false));
        assert!(is_typing("?", false));
        // Cmd+C copies, Ctrl+A moves: chords stay with the text.
        assert!(!is_typing("c", true));
        // Return, Esc, Delete, Tab, an arrow (a function key).
        for key in ["\r", "\u{1b}", "\u{7f}", "\t", "\u{F702}"] {
            assert!(!is_typing(key, false), "{key:?}");
        }
        assert!(!is_typing("", false));
    }
}
