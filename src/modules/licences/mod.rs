//! Licences: what Wibble is built with and under which licence, on a
//! page of its own reached from Settings › General › About. Its code is
//! MIT, its creatures and its name are not; the fonts, the update
//! framework and the Rust crates linked in are listed by name, read from
//! the `COMPONENTS` part of `THIRD-PARTY-NOTICES.txt` as this build was
//! made with it (`scripts/notices.py` writes the file). The whole file,
//! with every licence text, ships inside the app
//! (`Contents/Resources`, `scripts/bundle.sh`): a button opens it in the
//! user's text editor.

mod strings;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::i18n::{Strings, Tr};
use crate::module::{Control, ControlKey, Host, Input, Link, Module, Page, Section, Value};

/// The notices as this build was made with them.
pub const NOTICES: &str = include_str!("../../../THIRD-PARTY-NOTICES.txt");

/// The file's name, in the app's resources and at the repository's root.
pub const FILE: &str = "THIRD-PARTY-NOTICES.txt";

/// "Open": the whole file, in the app the system picks for a text.
pub const TEXTS: ControlKey = ControlKey::new("texts");

/// One group of the notices' list (the fonts, the Rust crates).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Its title as the file writes it, without its count ("Fonts").
    pub title: String,
    pub items: Vec<Item>,
}

/// One thing Wibble is built with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Its name, with its version when it has one ("serde 1.0.229").
    pub name: String,
    /// Its licence, in a few words ("MIT").
    pub licence: String,
    /// Who holds it or where it comes from.
    pub from: String,
}

/// The groups of `notices`' `COMPONENTS` part: a title at the start of a
/// line, then its items, indented, `name | licence | from`.
pub fn components(notices: &str) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let lines = notices
        .lines()
        .skip_while(|line| *line != "COMPONENTS")
        .skip(1)
        .take_while(|line| *line != "LICENCE TEXTS");
    for line in lines {
        if line.trim().is_empty() || line.starts_with("---") {
            continue;
        }
        if let Some(item) = line.strip_prefix("  ") {
            let mut parts = item.splitn(3, " | ");
            let (Some(name), Some(licence), Some(from), Some(group)) =
                (parts.next(), parts.next(), parts.next(), groups.last_mut())
            else {
                continue;
            };
            group.items.push(Item {
                name: name.trim().to_string(),
                licence: licence.trim().to_string(),
                from: from.trim().to_string(),
            });
        } else {
            // "Fonts (14)": the count is the list's.
            let title = line.split(" (").next().unwrap_or(line);
            groups.push(Group {
                title: title.to_string(),
                items: Vec::new(),
            });
        }
    }
    groups
}

/// Where the file is: in `Wibble.app/Contents/Resources`, else at the
/// root of the checkout the binary was built in (`cargo run`).
pub fn file() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let bundled = exe.parent()?.parent()?.join("Resources").join(FILE);
    let checkout = exe.ancestors().skip(1).take(5).map(|dir| dir.join(FILE));
    std::iter::once(bundled)
        .chain(checkout)
        .find(|path| path.is_file())
}

/// Opens a file outside Wibble.
type Open = Box<dyn Fn(&Path)>;

pub struct Licences {
    groups: Vec<Group>,
    /// The whole file on this Mac, when it is there.
    file: Option<PathBuf>,
    open: Open,
}

impl Licences {
    pub fn new() -> Self {
        Self::with(
            file(),
            Box::new(|path| {
                if !crate::ui::open::file(path) {
                    crate::log::warning!("could not open {}", path.display());
                }
            }),
        )
    }

    /// With the file at `file` (or nowhere) and `open` to open it: the
    /// tests' and the snapshots', which open nothing.
    #[doc(hidden)]
    pub fn with(file: Option<PathBuf>, open: Open) -> Self {
        Self {
            groups: components(NOTICES),
            file,
            open,
        }
    }

    /// A group's title in the user's language; one this build has no
    /// word for keeps the file's.
    fn title(group: &Group, tr: &Tr) -> String {
        let key = match group.title.as_str() {
            "Fonts" => "licences.fonts",
            "Updates" => "licences.updates",
            "Rust" => "licences.rust",
            _ => return group.title.clone(),
        };
        tr.get(key).to_string()
    }
}

impl Default for Licences {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Licences {
    fn id(&self) -> &'static str {
        "licences"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("licences.title").to_string()
    }

    fn start(&mut self, _host: &mut dyn Host) {}

    fn poll(&mut self, _host: &mut dyn Host, _now: Instant) {}

    fn input(&mut self, input: Input, _host: &mut dyn Host) {
        if (input.key, &input.value) == (TEXTS, &Value::Press)
            && let Some(file) = &self.file
        {
            (self.open)(file);
        }
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut sections = vec![
            Section::new(
                Page::About,
                tr.get("licences.title"),
                vec![Control::Link {
                    title: tr.get("licences.link").to_string(),
                    about: Some(tr.get("licences.link_about").to_string()),
                    to: Link::Page(Page::Licences),
                    dot: None,
                }],
            ),
            Section::new(
                Page::Licences,
                tr.get("licences.own"),
                vec![
                    Control::Say(tr.get("licences.code").to_string()),
                    Control::Say(tr.get("licences.creatures").to_string()),
                ],
            ),
        ];
        for group in &self.groups {
            // One line per licence, with every piece under it by name.
            let mut by_licence: Vec<(&str, Vec<&str>)> = Vec::new();
            for item in &group.items {
                match by_licence.iter_mut().find(|(l, _)| *l == item.licence) {
                    Some((_, names)) => names.push(&item.name),
                    None => by_licence.push((&item.licence, vec![&item.name])),
                }
            }
            let controls = by_licence
                .iter()
                .map(|(licence, names)| {
                    Control::Say(tr.with(
                        "licences.item",
                        &[("what", &names.join(", ")), ("licence", licence)],
                    ))
                })
                .collect::<Vec<_>>();
            sections.push(Section::new(
                Page::Licences,
                Self::title(group, tr),
                controls,
            ));
        }
        let texts = match &self.file {
            Some(_) => Control::Action {
                key: TEXTS,
                title: tr.get("licences.texts_title").to_string(),
                about: Some(tr.get("licences.texts_about").to_string()),
                button: tr.get("licences.texts_open").to_string(),
            },
            None => Control::Say(tr.with("licences.texts_missing", &[("file", FILE)])),
        };
        sections.push(Section::new(
            Page::Licences,
            tr.get("licences.texts"),
            vec![texts],
        ));
        sections
    }
}
