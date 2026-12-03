//! The pages an answer drew on, when the brain may search the web. Pure.
//!
//! An answer keeps its sources at its end, as Markdown: a line
//! `Sources:` and a link a line (`- [title](url)`). It is how Claude
//! Code's web search writes them, how the brain's Anthropic engine adds
//! the pages its answer cites, and how a turn is kept in the
//! conversations' file; [`split`] takes them off for the text shown, the
//! sources drawn small under it.

use crate::module::Source;

/// The most sources kept for an answer.
pub const MOST: usize = 5;

/// A line that leads the sources: "Sources:", "**Sources**", "## Sources",
/// "Source :" (French spacing), any case.
fn is_header(line: &str) -> bool {
    let bare: String = line
        .trim()
        .trim_start_matches('#')
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | ':' | '\u{a0}'))
        .collect();
    matches!(bare.trim().to_lowercase().as_str(), "sources" | "source")
}

/// `url` when it may be shown as a link: `https://` or `http://`, a host,
/// no space nor quote.
fn web_address(url: &str) -> Option<String> {
    let url = url.trim().trim_end_matches(['.', ',', ';']);
    let lower = url.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let fine = !host.is_empty()
        && !url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '<' | '>' | '`'));
    fine.then(|| url.to_string())
}

/// One line of the list: `- [title](url)`, `* <url>`, `1. url`, `[t](u)`.
fn link_of(line: &str) -> Option<Source> {
    let line = line.trim();
    let line = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .or_else(|| line.strip_prefix("• "))
        .unwrap_or_else(|| {
            // "1. " or "1) ".
            let digits = line.chars().take_while(char::is_ascii_digit).count();
            match line[digits..]
                .strip_prefix(". ")
                .or(line[digits..].strip_prefix(") "))
            {
                Some(rest) if digits > 0 => rest,
                _ => line,
            }
        })
        .trim();
    if let Some(inside) = line.strip_prefix('[')
        && let Some((title, after)) = inside.rsplit_once("](")
        && let Some(url) = after.strip_suffix(')')
    {
        let url = web_address(url)?;
        return Some(Source {
            title: title.trim().to_string(),
            url,
        });
    }
    let line = line.trim_start_matches('<').trim_end_matches('>');
    web_address(line).map(|url| Source {
        title: String::new(),
        url,
    })
}

/// Where the line that leads the sources starts in `text`: the last one.
pub fn header_at(text: &str) -> Option<usize> {
    let mut at = 0;
    let mut found = None;
    for line in text.split_inclusive('\n') {
        if is_header(line) {
            found = Some(at);
        }
        at += line.len();
    }
    found
}

/// `text` without its sources at its end, and them (each address once, at
/// most [`MOST`]); the text whole and none when it does not end with a
/// list of sources (a line of anything else after the header).
pub fn split(text: &str) -> (String, Vec<Source>) {
    let whole = || (text.trim().to_string(), Vec::new());
    let Some(at) = header_at(text) else {
        return whole();
    };
    let mut sources: Vec<Source> = Vec::new();
    for line in text[at..].lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(source) = link_of(line) else {
            return whole();
        };
        if !sources.iter().any(|s| s.url == source.url) {
            sources.push(source);
        }
    }
    if sources.is_empty() {
        return whole();
    }
    sources.truncate(MOST);
    (text[..at].trim().to_string(), sources)
}

/// `text` with `sources` at its end, as [`split`] reads them.
pub fn join(text: &str, sources: &[Source]) -> String {
    if sources.is_empty() {
        return text.to_string();
    }
    let mut out = text.trim_end().to_string();
    out.push_str("\n\nSources:");
    for source in sources {
        let title = source.title.replace(['[', ']', '\n'], " ");
        out.push_str(&format!("\n- [{}]({})", title.trim(), source.url));
    }
    out
}

/// Adds `url` (and its `title`) to `sources` once, while there is room
/// and it is a web address.
pub fn add(sources: &mut Vec<Source>, title: &str, url: &str) {
    let Some(url) = web_address(url) else {
        return;
    };
    if sources.len() < MOST && !sources.iter().any(|s| s.url == url) {
        sources.push(Source {
            title: title.trim().to_string(),
            url,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(title: &str, url: &str) -> Source {
        Source {
            title: title.to_string(),
            url: url.to_string(),
        }
    }

    #[test]
    fn the_sources_at_the_end_come_off_the_text() {
        let answer = "High tide in Brest is at 14:02 today.\n\nSources:\n\
                      - [Tides Brest](https://maree.info/brest)\n\
                      - [SHOM](https://www.shom.fr/)\n";
        let (text, sources) = split(answer);
        assert_eq!(text, "High tide in Brest is at 14:02 today.");
        assert_eq!(
            sources,
            vec![
                source("Tides Brest", "https://maree.info/brest"),
                source("SHOM", "https://www.shom.fr/"),
            ]
        );
        // Kept and read back: the same.
        assert_eq!(split(&join(&text, &sources)), (text.clone(), sources));
    }

    #[test]
    fn headers_and_lists_are_read_the_ways_models_write_them() {
        for header in ["**Sources:**", "## Sources", "Sources :", "sources"] {
            let answer = format!("Yes.\n\n{header}\n1. https://a.org/x\n* <https://b.org>");
            let (text, sources) = split(&answer);
            assert_eq!(text, "Yes.", "{header}");
            assert_eq!(
                sources,
                vec![source("", "https://a.org/x"), source("", "https://b.org")]
            );
        }
    }

    #[test]
    fn a_text_that_only_talks_of_sources_keeps_them_in() {
        // Prose after the header: not a list of sources.
        let answer = "Sources:\nI could not find any good one.";
        assert_eq!(split(answer), (answer.to_string(), Vec::new()));
        // A header with nothing under it.
        assert_eq!(
            split("Fine.\nSources:"),
            ("Fine.\nSources:".to_string(), Vec::new())
        );
        // No header at all.
        assert_eq!(split("Plain."), ("Plain.".to_string(), Vec::new()));
    }

    #[test]
    fn only_web_addresses_are_links_each_once_and_a_few() {
        // A file, a script, a page given twice: no link, the text whole.
        let answer = "A.\nSources:\n- [x](file:///etc/passwd)";
        assert_eq!(split(answer).1, Vec::new());
        let answer = "A.\nSources:\n- [x](javascript:alert(1))";
        assert_eq!(split(answer).1, Vec::new());
        let mut sources = Vec::new();
        for at in 0..9 {
            add(&mut sources, "t", &format!("https://site{at}.org"));
            add(&mut sources, "t", &format!("https://site{at}.org"));
        }
        add(&mut sources, "t", "ftp://x.org");
        assert_eq!(sources.len(), MOST);
        assert_eq!(sources[0].url, "https://site0.org");
    }

    #[test]
    fn a_title_with_brackets_is_kept_readable() {
        let sources = [source("A [b] c", "https://a.org")];
        let kept = join("Text.", &sources);
        assert_eq!(kept, "Text.\n\nSources:\n- [A  b  c](https://a.org)");
        assert_eq!(split(&kept).1[0].url, "https://a.org");
    }

    #[test]
    fn the_header_is_found_while_an_answer_comes() {
        let coming = "It is 14:02.\n\nSources:\n- [Ti";
        assert_eq!(header_at(coming), Some(14));
        assert_eq!(header_at("No list here."), None);
    }
}
