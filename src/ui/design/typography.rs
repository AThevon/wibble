//! Type (docs/design.md): the habitat's three families (`habitat::Fonts`:
//! for the jelly, Bricolage Grotesque for titles and what is read, Martian
//! Mono for figures and labels), variable fonts embedded in the binary
//! under the SIL Open Font License (see assets/fonts). Each [`Role`] sets
//! its size, line height and optical size, the habitat its weight; the
//! weight and optical size are set on the fonts' variation axes through
//! Core Text. SF Pro and SF Mono stand in when a font cannot load.

use std::{cell::RefCell, collections::HashMap};

use objc2::{AllocAnyThread, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
    NSColor, NSFont, NSFontAttributeName, NSFontWeightBold, NSFontWeightMedium,
    NSFontWeightRegular, NSFontWeightSemibold, NSForegroundColorAttributeName, NSKernAttributeName,
    NSMutableParagraphStyle, NSParagraphStyleAttributeName, NSTextAlignment,
};
use objc2_core_foundation::{CFData, CFNumber, CFRetained};
use objc2_core_text::{CTFont, CTFontDescriptor, CTFontManagerCreateFontDescriptorFromData};
use objc2_foundation::{
    NSAttributedString, NSAttributedStringKey, NSDictionary, NSNumber, NSString,
};

use super::habitat::{self, FontFile};

/// The habitat's three families, by what they set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    /// Display and Title (the jelly's Bricolage Grotesque).
    Title,
    /// What is read (the jelly's Bricolage Grotesque).
    Text,
    /// Figures, labels and code (the jelly's Martian Mono).
    Mono,
}

impl Face {
    /// The font file this face is in the habitat on screen.
    pub fn file(self) -> FontFile {
        let fonts = habitat::current().fonts;
        match self {
            Face::Title => fonts.title,
            Face::Text => fonts.text,
            Face::Mono => fonts.mono,
        }
    }
}

/// The variation axes, by their OpenType tags.
const WGHT: i32 = i32::from_be_bytes(*b"wght");
const OPSZ: i32 = i32::from_be_bytes(*b"opsz");
/// Core Text's number spacing feature and its monospaced (tabular) setting.
const NUMBER_SPACING: i32 = 6;
const MONOSPACED_NUMBERS: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// Title face 26 / 30, opsz 48 (the jelly's: Bricolage, 500).
    Display,
    /// Title face 18 / 23, opsz 24 (Bricolage, 600).
    Title,
    /// Text face 14.5 / 21, opsz 14 (Bricolage, 400).
    Body,
    /// Text face 14.5 / 21 (Bricolage, 600).
    BodyStrong,
    /// Text face 12.5 / 17 (Bricolage, 400).
    Small,
    /// Mono face 10.5 / 14, tracking +0.4 (Martian Mono, 500); uppercase
    /// only for section labels (see [`TextStyle::uppercase`]).
    Label,
    /// Mono face 11.5 / 15, tabular figures (Martian Mono, 500).
    Figure,
    /// Mono face 12 / 18 (Martian Mono, 400).
    Code,
}

/// How a run of text is set: a [`Role`]'s values, adjustable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub face: Face,
    pub size: f64,
    pub line_height: f64,
    /// The `wght` axis, 100 to 800.
    pub weight: f64,
    /// The `opsz` axis, for a face that has one; `None` follows the point
    /// size.
    pub optical_size: Option<f64>,
    /// Extra space between letters, in points.
    pub tracking: f64,
    pub tabular: bool,
    pub uppercase: bool,
}

impl Role {
    pub const ALL: [Role; 8] = [
        Role::Display,
        Role::Title,
        Role::Body,
        Role::BodyStrong,
        Role::Small,
        Role::Label,
        Role::Figure,
        Role::Code,
    ];

    /// Its style in the habitat on screen: its face and weight are the
    /// habitat's (`habitat::Fonts`).
    pub fn style(self) -> TextStyle {
        let weights = habitat::current().fonts.weights;
        let text = |face, size, line_height, weight, optical_size| TextStyle {
            face,
            size,
            line_height,
            weight,
            optical_size,
            tracking: 0.0,
            tabular: false,
            uppercase: false,
        };
        let mono = |size, line_height, weight| TextStyle {
            face: Face::Mono,
            size,
            line_height,
            weight,
            optical_size: None,
            tracking: 0.0,
            tabular: false,
            uppercase: false,
        };
        match self {
            Role::Display => text(Face::Title, 26.0, 30.0, weights.display, Some(48.0)),
            Role::Title => text(Face::Title, 18.0, 23.0, weights.title, Some(24.0)),
            Role::Body => text(Face::Text, 14.5, 21.0, weights.body, Some(14.0)),
            Role::BodyStrong => text(Face::Text, 14.5, 21.0, weights.body_strong, Some(14.0)),
            Role::Small => text(Face::Text, 12.5, 17.0, weights.small, None),
            Role::Label => TextStyle {
                tracking: 0.4,
                ..mono(10.5, 14.0, weights.label)
            },
            Role::Figure => TextStyle {
                tabular: true,
                ..mono(11.5, 15.0, weights.figure)
            },
            Role::Code => mono(12.0, 18.0, weights.code),
        }
    }

    pub fn font(self) -> Retained<NSFont> {
        self.style().font()
    }
}

/// A text style's attributes, as AppKit takes them.
type Attributes = NSDictionary<NSAttributedStringKey, AnyObject>;

thread_local! {
    /// The embedded fonts, loaded straight from the binary, by the
    /// address of their data.
    static LOADED: RefCell<Vec<(usize, CFRetained<CTFontDescriptor>)>> =
        const { RefCell::new(vec![]) };
    /// Fonts made so far, by style: a style's font is made once.
    static MADE: RefCell<HashMap<[u64; 6], Retained<NSFont>>> = RefCell::new(HashMap::new());
}

/// Where a font file's data is: what tells two files apart.
fn address(file: &FontFile) -> usize {
    file.data.as_ptr() as usize
}

/// Loads the fonts every habitat embeds (once is enough; again reloads
/// them). Text falls back to SF Pro and SF Mono for any that fail.
pub fn register() -> Result<(), String> {
    let mut failed: Vec<String> = Vec::new();
    LOADED.with(|cell| {
        let mut faces = cell.borrow_mut();
        faces.clear();
        let files = habitat::ALL
            .iter()
            .flat_map(|h| [h.fonts.title, h.fonts.text, h.fonts.mono]);
        for file in files {
            if faces.iter().any(|(at, _)| *at == address(&file)) {
                continue;
            }
            let data = CFData::from_bytes(file.data);
            // SAFETY: the bytes are a whole font file, compiled into the binary.
            match unsafe { CTFontManagerCreateFontDescriptorFromData(&data) } {
                Some(descriptor) => faces.push((address(&file), descriptor)),
                None => failed.push(file.family.to_string()),
            }
        }
    });
    MADE.with(|made| made.borrow_mut().clear());
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("Could not load the fonts ({}).", failed.join(", ")))
    }
}

fn loaded(file: &FontFile) -> Option<CFRetained<CTFontDescriptor>> {
    if LOADED.with(|loaded| loaded.borrow().is_empty()) {
        let _ = register();
    }
    LOADED.with(|loaded| {
        loaded
            .borrow()
            .iter()
            .find(|(at, _)| *at == address(file))
            .map(|(_, descriptor)| descriptor.clone())
    })
}

impl TextStyle {
    pub fn weight(self, weight: f64) -> Self {
        Self { weight, ..self }
    }

    pub fn size(self, size: f64, line_height: f64) -> Self {
        Self {
            size,
            line_height,
            ..self
        }
    }

    /// In capitals, for section labels.
    pub fn uppercase(self) -> Self {
        Self {
            uppercase: true,
            ..self
        }
    }

    fn key(&self) -> [u64; 6] {
        [
            address(&self.face.file()) as u64,
            self.size.to_bits(),
            self.weight.to_bits(),
            self.optical_size.map_or(0, f64::to_bits),
            u64::from(self.tabular),
            0,
        ]
    }

    /// The font, made once per style.
    pub fn font(&self) -> Retained<NSFont> {
        let key = self.key();
        if let Some(font) = MADE.with(|made| made.borrow().get(&key).cloned()) {
            return font;
        }
        let font = self.make().unwrap_or_else(|| self.fallback());
        MADE.with(|made| made.borrow_mut().insert(key, font.clone()));
        font
    }

    /// Whether the embedded font is the one used, not SF.
    pub fn is_embedded(&self) -> bool {
        loaded(&self.face.file()).is_some()
    }

    fn make(&self) -> Option<Retained<NSFont>> {
        let file = self.face.file();
        let mut descriptor = loaded(&file)?;
        let mut axes = vec![(WGHT, self.weight.clamp(file.weights.0, file.weights.1))];
        if let Some((low, high)) = file.optical_size {
            let opsz = self.optical_size.unwrap_or(self.size);
            axes.push((OPSZ, opsz.clamp(low, high)));
        }
        for (axis, value) in axes {
            // SAFETY: a valid descriptor and an axis tag of the font.
            descriptor = unsafe {
                CTFontDescriptor::copy_with_variation(&descriptor, &CFNumber::new_i32(axis), value)
            };
        }
        if self.tabular {
            // SAFETY: a valid descriptor and a Core Text feature and selector pair.
            descriptor = unsafe {
                CTFontDescriptor::copy_with_feature(
                    &descriptor,
                    &CFNumber::new_i32(NUMBER_SPACING),
                    &CFNumber::new_i32(MONOSPACED_NUMBERS),
                )
            };
        }
        // SAFETY: the descriptor is valid, and a null matrix stands for the identity.
        let font =
            unsafe { CTFont::with_font_descriptor(&descriptor, self.size, std::ptr::null()) };
        let owned = CFRetained::into_raw(font).as_ptr().cast::<NSFont>();
        // SAFETY: CTFont is toll-free bridged to NSFont, and the one
        // reference moves with the pointer.
        unsafe { Retained::from_raw(owned) }
    }

    /// SF Pro or SF Mono at the same size and about the same weight.
    fn fallback(&self) -> Retained<NSFont> {
        // SAFETY: the font weight constants AppKit exports never change.
        let weight = unsafe {
            match self.weight {
                w if w < 450.0 => NSFontWeightRegular,
                w if w < 550.0 => NSFontWeightMedium,
                w if w < 650.0 => NSFontWeightSemibold,
                _ => NSFontWeightBold,
            }
        };
        if self.face.file().mono {
            NSFont::monospacedSystemFontOfSize_weight(self.size, weight)
        } else {
            NSFont::systemFontOfSize_weight(self.size, weight)
        }
    }

    /// Font, color and tracking, for one line of text.
    pub fn attributes(
        &self,
        color: &NSColor,
    ) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
        self.dictionary(color, false, None)
    }

    /// The same, plus the line height, for paragraphs.
    pub fn paragraph_attributes(
        &self,
        color: &NSColor,
    ) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
        self.dictionary(color, true, None)
    }

    fn dictionary(
        &self,
        color: &NSColor,
        lines: bool,
        alignment: Option<NSTextAlignment>,
    ) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
        let font = self.font();
        let kern = NSNumber::new_f64(self.tracking);
        let paragraph = NSMutableParagraphStyle::new();
        paragraph.setMinimumLineHeight(self.line_height);
        paragraph.setMaximumLineHeight(self.line_height);
        if let Some(alignment) = alignment {
            paragraph.setAlignment(alignment);
        }
        // SAFETY: the attribute names AppKit exports never change.
        let mut keys: Vec<&NSAttributedStringKey> = vec![unsafe { NSFontAttributeName }, unsafe {
            NSForegroundColorAttributeName
        }];
        let mut values: Vec<&AnyObject> = vec![&font, color];
        if self.tracking != 0.0 {
            keys.push(unsafe { NSKernAttributeName });
            values.push(&kern);
        }
        if lines {
            keys.push(unsafe { NSParagraphStyleAttributeName });
            values.push(&paragraph);
        }
        NSDictionary::from_slices(&keys, &values)
    }

    /// `text` set in this style and `color`, in capitals if it says so.
    pub fn attributed(&self, text: &str, color: &NSColor) -> Retained<NSAttributedString> {
        self.string(text, &self.attributes(color))
    }

    /// `text` as a paragraph of this style, every line centered: the
    /// string's own paragraph style, which a text field's alignment does
    /// not reach once wrapped.
    pub fn centered(&self, text: &str, color: &NSColor) -> Retained<NSAttributedString> {
        self.string(
            text,
            &self.dictionary(color, true, Some(NSTextAlignment::Center)),
        )
    }

    fn string(&self, text: &str, look: &Attributes) -> Retained<NSAttributedString> {
        let shown = if self.uppercase {
            text.to_uppercase()
        } else {
            text.to_string()
        };
        let shown = NSString::from_str(&shown);
        let fresh = NSAttributedString::alloc();
        // SAFETY: each attribute's value is of the type its key expects.
        unsafe { NSAttributedString::initWithString_attributes(fresh, &shown, Some(look)) }
    }

    /// Where a line of this style puts its baseline, measured from the top
    /// of a box `height` high, so that its capitals sit in the middle.
    pub fn centered_baseline(&self, height: f64) -> f64 {
        let font = self.font();
        (height + font.capHeight()) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis(font: &NSFont, tag: i32) -> Option<f64> {
        // SAFETY: NSFont is toll-free bridged to CTFont.
        let ct: &CTFont = unsafe { &*(font as *const NSFont).cast::<CTFont>() };
        // SAFETY: a valid font; the dictionary maps axis tags to numbers.
        let variation = unsafe { ct.variation() }?;
        let key = CFNumber::new_i32(tag);
        // SAFETY: the keys and values are CFNumbers.
        let value = unsafe { variation.value(std::ptr::from_ref(&*key).cast()) };
        if value.is_null() {
            return None;
        }
        // SAFETY: a CFNumber, as Core Text documents.
        let number: &CFNumber = unsafe { &*value.cast::<CFNumber>() };
        number.as_f64()
    }

    #[test]
    fn the_embedded_fonts_load_with_their_axes() {
        register().expect("both fonts load");
        let body = Role::Body.font();
        assert_eq!(
            body.familyName().unwrap().to_string(),
            "Bricolage Grotesque"
        );
        assert_eq!(body.pointSize(), 14.5);
        let title = Role::Title.font();
        assert_eq!(axis(&title, WGHT), Some(600.0));
        assert_eq!(axis(&title, OPSZ), Some(24.0));
        let display = Role::Display.font();
        assert_eq!(axis(&display, OPSZ), Some(48.0));
        let figure = Role::Figure.font();
        assert_eq!(figure.familyName().unwrap().to_string(), "Martian Mono");
        assert_eq!(axis(&figure, WGHT), Some(500.0));
        // Made once per style.
        assert!(std::ptr::eq(&*Role::Body.font(), &*body));
    }

    #[test]
    fn roles_read_like_master() {
        let label = Role::Label.style();
        assert_eq!(
            (label.size, label.line_height, label.tracking),
            (10.5, 14.0, 0.4)
        );
        assert!(!label.uppercase && label.uppercase().uppercase);
        assert!(Role::Figure.style().tabular);
        assert_eq!(Role::BodyStrong.style().weight, 600.0);
        assert_eq!(Role::Small.style().line_height, 17.0);
    }
}
