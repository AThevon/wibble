//! Things given to the creature and taken back from it: what is dropped on
//! its body (files, a link, some text, a picture), what it then holds, and
//! what became of it once dragged back out. One module at most takes the
//! drops ([`crate::module::Module::catcher`]); the core draws what it says
//! the creature holds ([`crate::module::Host::carry`]) and lets the user
//! drag it out. Nothing here touches AppKit.

use std::path::{Path, PathBuf};

/// What the module that takes the drops accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Catcher {
    /// Links and selected text too, not files alone.
    pub text: bool,
}

/// One thing of a drop.
pub enum Thing {
    /// A file or a folder that exists, by its path. Never opened here.
    File(PathBuf),
    /// A file the source app writes on request (Mail, Photos, a browser).
    Promise(Box<dyn Promise>),
    /// A web link.
    Link { url: String, title: String },
    /// Selected text.
    Text(String),
    /// A picture with no file behind it, as PNG.
    Image(Vec<u8>),
}

impl std::fmt::Debug for Thing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Thing::File(path) => write!(f, "File({})", path.display()),
            Thing::Promise(promise) => write!(f, "Promise({:?})", promise.names()),
            Thing::Link { url, .. } => write!(f, "Link({url})"),
            Thing::Text(text) => write!(f, "Text({} chars)", text.chars().count()),
            Thing::Image(png) => write!(f, "Image({} bytes)", png.len()),
        }
    }
}

/// Called once per file a promise wrote, or once with what went wrong; on
/// any thread.
pub type Arrived = Box<dyn Fn(Result<PathBuf, String>) + Send + Sync>;

/// Files a source app promised: their names are known at once, the files
/// come later.
pub trait Promise {
    /// The names the source announced, possibly none.
    fn names(&self) -> Vec<String>;
    /// Asks the source to write its files into the folder `into` (which
    /// exists); `arrived` is told each one.
    fn receive(self: Box<Self>, into: &Path, arrived: Arrived);
}

/// What was dropped on the creature.
#[derive(Debug)]
pub struct Dropped {
    pub things: Vec<Thing>,
}

/// What the first sheet the creature holds looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sheet {
    #[default]
    File,
    Folder,
    Image,
    Link,
    Text,
}

/// What the creature holds for a module: drawn on it with its count, and
/// dragged out as files.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carry {
    /// The files a drag takes out, in order: those that exist now.
    pub files: Vec<PathBuf>,
    /// How many things it holds (those still coming included): the number
    /// drawn.
    pub count: usize,
    /// What the first one is.
    pub first: Sheet,
    /// A small picture of the first one (a PNG the module keeps), if any.
    pub thumb: Option<PathBuf>,
    /// A drag out may move the files where the Finder would (the same
    /// disk); else it only ever copies.
    pub movable: bool,
    /// For VoiceOver, after the creature's name: "holding 3 files".
    pub words: String,
}

/// How a drag out of what the creature holds ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// The files the drag carried: what the creature held when it began.
    pub files: Vec<PathBuf>,
    /// Something took the files; false when the drag was cancelled.
    pub taken: bool,
    /// The user held Option as it ended: the creature keeps them too.
    pub keep: bool,
}
