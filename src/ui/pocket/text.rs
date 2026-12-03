//! The cards' texts: wrapped between words to the card's width, one layer
//! a line, never cut with an ellipsis, the lines of a text about as long
//! as each other (no short word left alone on the last one). On two
//! lines, a phrase stays whole: broken after its comma if it has one, and
//! no word alone on a line when another break avoids it. A word wider
//! than the card on its own (a long app name without a space) is broken
//! between letters.

use objc2::rc::Retained;
use objc2_app_kit::{NSAttributedStringNSStringDrawing, NSColor};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_quartz_core::{CALayer, CATextLayer};

use crate::ui::design::color::Rgb;
use crate::ui::design::typography::TextStyle;
use crate::ui::design::views::skin::{self, Line};

/// `text` in lines no wider than `width`, as `measure` measures them,
/// breaking at plain spaces only (a no-break space keeps "42 %"
/// together): as few lines as fit, then as narrow as they can be in that
/// many lines, so they come out balanced. Empty for a blank text.
pub fn wrap(text: &str, width: f64, measure: impl Fn(&str) -> f64) -> Vec<String> {
    let rows = greedy(text, width, &measure);
    if rows.len() < 2 {
        return rows;
    }
    // Narrower than its longest word, a line would break inside a word.
    let widest = text.split(' ').map(&measure).fold(0.0, f64::max);
    if widest > width {
        return rows;
    }
    if rows.len() == 2
        && let Some(two) = two_lines(text, width, &measure)
    {
        return two;
    }
    // The narrowest width giving as many lines, to the point.
    let (mut low, mut high) = (widest.floor(), width.floor());
    while low < high {
        let mid = ((low + high) / 2.0).floor();
        if greedy(text, mid, &measure).len() <= rows.len() {
            high = mid;
        } else {
            low = mid + 1.0;
        }
    }
    let balanced = greedy(text, high, &measure);
    if balanced.len() == rows.len() {
        balanced
    } else {
        rows
    }
}

/// `text` on two lines no wider than `width`: broken after a comma if it
/// has one, else where no word is left alone on a line if it can be,
/// then as balanced as can be. None if no break fits.
fn two_lines(text: &str, width: f64, measure: &impl Fn(&str) -> f64) -> Option<Vec<String>> {
    let words: Vec<&str> = text.split(' ').filter(|word| !word.is_empty()).collect();
    (1..words.len())
        .filter_map(|cut| {
            let (first, second) = (words[..cut].join(" "), words[cut..].join(" "));
            let widest = measure(&first).max(measure(&second));
            let comma = words[cut - 1].ends_with([',', ';', ':']);
            let alone = cut == 1 || cut == words.len() - 1;
            (widest <= width).then_some(((!comma, alone, widest), vec![first, second]))
        })
        .min_by(|(a, _), (b, _)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(_, rows)| rows)
}

/// Fills each line as far as it goes.
fn greedy(text: &str, width: f64, measure: &impl Fn(&str) -> f64) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        let joined = if row.is_empty() {
            word.to_string()
        } else {
            format!("{row} {word}")
        };
        if measure(&joined) <= width {
            row = joined;
            continue;
        }
        if !row.is_empty() {
            rows.push(std::mem::take(&mut row));
        }
        let mut rest = word;
        while measure(rest) > width {
            let cut = longest_start(rest, width, measure);
            rows.push(rest[..cut].to_string());
            rest = &rest[cut..];
        }
        row = rest.to_string();
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

/// The byte length of the longest start of `word` that fits, at least one
/// letter, never cut inside one (an accent, an emoji of several
/// characters: a flag, a skin tone, a family).
fn longest_start(word: &str, width: f64, measure: &impl Fn(&str) -> f64) -> usize {
    let ends = letter_ends(word);
    let mut fit = ends[0];
    for &end in &ends[1..] {
        if measure(&word[..end]) > width {
            break;
        }
        fit = end;
    }
    fit
}

/// Where each letter of `word` ends, in bytes: a character with those that
/// join it (a combining accent, a variation selector, a skin tone, a tag,
/// the keycap, what comes after a zero-width joiner, the second of a
/// flag's two regional letters).
fn letter_ends(word: &str) -> Vec<usize> {
    let regional = |c: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c);
    let joins = |c: char| {
        matches!(c,
            '\u{0300}'..='\u{036F}'
            | '\u{200C}'..='\u{200D}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{1F3FB}'..='\u{1F3FF}'
            | '\u{E0020}'..='\u{E007F}'
        )
    };
    let mut ends: Vec<usize> = Vec::new();
    let mut previous: Option<char> = None;
    // Regional letters in a row so far: an even count closes a flag.
    let mut flags = 0;
    for (at, c) in word.char_indices() {
        let end = at + c.len_utf8();
        let glued = previous.is_some_and(|p| p == '\u{200D}')
            || joins(c)
            || (regional(c) && flags % 2 == 1);
        flags = if regional(c) { flags + 1 } else { 0 };
        match ends.last_mut() {
            Some(last) if glued => *last = end,
            _ => ends.push(end),
        }
        previous = Some(c);
    }
    ends
}

/// How wide `text` is drawn in `style`.
pub fn measure(style: TextStyle) -> impl Fn(&str) -> f64 {
    let color = NSColor::blackColor();
    move |text| style.attributed(text, &color).size().width.ceil()
}

/// A wrapped text: its lines in one layer as big as the card, so a change
/// can lift them together.
pub struct Text {
    pub layer: Retained<CALayer>,
    style: TextStyle,
    lines: Vec<Line>,
}

impl Text {
    pub fn new(style: TextStyle) -> Text {
        Text {
            layer: CALayer::new(),
            style,
            lines: Vec::new(),
        }
    }

    /// Sets its lines in `style` from the next [`Text::show`] on (a card's
    /// figure a size down to keep its words whole).
    pub fn set_style(&mut self, style: TextStyle) {
        if self.style == style {
            return;
        }
        self.style = style;
        for line in self.lines.drain(..) {
            skin::quietly(|| line.layer.removeFromSuperlayer());
        }
    }

    /// Shows `rows` in `color`, a line layer each.
    pub fn show(&mut self, rows: &[String], color: Rgb) {
        while self.lines.len() > rows.len() {
            if let Some(line) = self.lines.pop() {
                skin::quietly(|| line.layer.removeFromSuperlayer());
            }
        }
        while self.lines.len() < rows.len() {
            let line = Line::new(self.style);
            skin::quietly(|| self.layer.addSublayer(&line.layer));
            self.lines.push(line);
        }
        for (line, row) in self.lines.iter_mut().zip(rows) {
            line.set_rgb(row, color);
        }
    }

    /// Its lines' layers, as drawn.
    pub fn line_layers(&self) -> impl Iterator<Item = &CATextLayer> {
        self.lines.iter().map(|line| &*line.layer)
    }

    /// Lays each line out at its own spot (its left edge and its middle,
    /// y-up), in a layer covering `size`: a text whose lines do not all
    /// start at one edge (a list's marks, a gap between paragraphs).
    pub fn place_at(&self, at: &[(f64, f64)], size: CGSize) {
        skin::quietly(|| {
            self.layer.setBounds(CGRect::new(CGPoint::ZERO, size));
            self.layer
                .setPosition(CGPoint::new(size.width / 2.0, size.height / 2.0));
        });
        for (line, (x, middle)) in self.lines.iter().zip(at) {
            line.place(*x, *middle);
        }
    }

    /// Lays its lines out from `top` down (y-up), left edge at `x`, in a
    /// layer covering a card of `size`.
    pub fn place(&self, x: f64, top: f64, size: CGSize) {
        skin::quietly(|| {
            self.layer.setBounds(CGRect::new(CGPoint::ZERO, size));
            self.layer
                .setPosition(CGPoint::new(size.width / 2.0, size.height / 2.0));
        });
        let step = self.style.line_height;
        for (i, line) in self.lines.iter().enumerate() {
            line.place(x, top - (i as f64 + 0.5) * step);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::design::typography::Role;

    /// Ten points a letter.
    fn letters(text: &str) -> f64 {
        10.0 * text.chars().count() as f64
    }

    #[test]
    fn a_text_wraps_between_words() {
        assert_eq!(wrap("Wide awake", 200.0, letters), ["Wide awake"]);
        assert_eq!(
            wrap("Sleeps as usual", 100.0, letters),
            ["Sleeps", "as usual"]
        );
        // Several spaces never make an empty line.
        assert_eq!(wrap("  a   b  ", 30.0, letters), ["a b"]);
        assert!(wrap("", 100.0, letters).is_empty());
        assert!(wrap("   ", 100.0, letters).is_empty());
    }

    #[test]
    fn two_lines_keep_a_phrase_whole() {
        // After the comma, not "Working" alone above the rest.
        assert_eq!(
            wrap("Working hard, 100%", 140.0, letters),
            ["Working hard,", "100%"]
        );
        // No word alone when another break holds.
        assert_eq!(
            wrap("Commence à se remplir", 150.0, letters),
            ["Commence à", "se remplir"]
        );
        let measured = |text: &str| {
            if text == "Commence" {
                60.0
            } else {
                letters(text)
            }
        };
        assert_eq!(
            wrap("Commence à se remplir", 130.0, measured),
            ["Commence à", "se remplir"]
        );
        let text = "En charge, pleine dans 1\u{a0}h\u{a0}20";
        let rows = wrap(text, 230.0, letters);
        assert_eq!(rows, ["En charge,", "pleine dans 1\u{a0}h\u{a0}20"]);
        // No comma, no better break: balanced.
        assert_eq!(
            wrap("Sleeps as usual", 100.0, letters),
            ["Sleeps", "as usual"]
        );
    }

    #[test]
    fn a_no_break_space_holds_its_words_together() {
        assert_eq!(
            wrap("Occupé, 42\u{a0}%", 80.0, letters),
            ["Occupé,", "42\u{a0}%"]
        );
    }

    #[test]
    fn a_word_wider_than_the_card_breaks_between_letters() {
        assert_eq!(
            wrap("Supercalifragilistic app", 80.0, letters),
            ["Supercal", "ifragili", "stic app"]
        );
        // Even a width under one letter keeps one a line.
        assert_eq!(wrap("ab", 5.0, letters), ["a", "b"]);
        // Accented letters are never split in their bytes.
        assert_eq!(wrap("ééé", 20.0, letters), ["éé", "é"]);
    }

    #[test]
    fn a_word_broken_between_letters_keeps_each_emoji_whole() {
        // An emoji a letter wide, whatever it is made of.
        let wide = |text: &str| 10.0 * letter_ends(text).len() as f64;
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        let thumb = "\u{1F44D}\u{1F3FD}";
        let flag = "\u{1F1EB}\u{1F1F7}";
        let heart = "\u{2764}\u{FE0F}";
        let word = format!("{family}{thumb}{flag}{flag}{heart}e\u{301}");
        assert_eq!(letter_ends(&word).len(), 6);
        let rows = wrap(&word, 20.0, wide);
        assert_eq!(
            rows,
            [
                format!("{family}{thumb}"),
                format!("{flag}{flag}"),
                format!("{heart}e\u{301}")
            ]
        );
        // Plain letters, one a letter.
        assert_eq!(letter_ends("abc"), [1, 2, 3]);
    }

    #[test]
    fn nothing_is_ever_left_out() {
        let text = "Microsoft Teams (work or school) is the busiest";
        for width in [40.0, 90.0, 164.0, 500.0] {
            let rows = wrap(text, width, letters);
            let squeezed = |s: &str| s.replace(' ', "");
            assert_eq!(squeezed(&rows.concat()), squeezed(text), "{width}");
            assert!(rows.iter().all(|row| letters(row) <= width.max(10.0)));
        }
    }

    #[test]
    fn real_fonts_measure_as_drawn() {
        let small = measure(Role::Small.style());
        assert!(small("Until you turn it off") > small("Until"));
        assert_eq!(small(""), 0.0);
    }
}
