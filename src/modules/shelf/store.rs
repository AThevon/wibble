//! Where what the creature holds is kept on disk: `shelf.json` in the
//! support folder (the list, with a bookmark per original) and `shelf/<id>/`
//! for each thing (a small picture of it, and its file when the file only
//! exists here). Nothing outside `shelf/` and `shelf.json` is ever written,
//! moved or removed: an original is the user's.

use std::path::{Path, PathBuf};

use super::model::{Gone, Item, Lot};

/// The list's file, in the support folder: `shelf.json` (written in two
/// parts so it does not read as a key of the string tables).
const FILE: &str = concat!("shelf", ".json");
/// The folder of the things kept here, in the support folder.
const DIR: &str = "shelf";
/// The small picture of a thing, in its folder.
const THUMB: &str = "thumb.png";
/// A list that did not read, put aside.
const ASIDE: &str = concat!("shelf.unreadable", ".json");

/// Puts a file of the shelf's own in the Trash; true when it went.
pub(crate) type Trash = fn(&Path) -> bool;

/// What reading the saved list gave.
#[derive(Debug, PartialEq)]
pub(crate) enum Saved {
    /// None was saved yet.
    None,
    Lot(Lot),
    /// A file is there and does not read (cut short, or written by a
    /// later Wibble): it was put aside as `shelf.unreadable.json`, and the
    /// folders it named must be left alone.
    Unreadable,
}

pub(crate) struct Store {
    root: PathBuf,
    trash: Trash,
}

impl Store {
    /// A store in the folder `root`, trashing with `trash`.
    pub fn new(root: PathBuf, trash: Trash) -> Store {
        Store { root, trash }
    }

    fn file(&self) -> PathBuf {
        self.root.join(FILE)
    }

    pub fn dir(&self) -> PathBuf {
        self.root.join(DIR)
    }

    /// The folder of the thing `id`.
    pub fn item_dir(&self, id: u64) -> PathBuf {
        self.dir().join(id.to_string())
    }

    /// Where the small picture of the thing `id` is kept.
    pub fn thumb(&self, id: u64) -> PathBuf {
        self.item_dir(id).join(THUMB)
    }

    /// The list as saved. One that does not read is put aside, never
    /// written over: what it named is not lost for good.
    pub fn load(&self) -> Saved {
        let text = match std::fs::read(self.file()) {
            Ok(text) => text,
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Saved::None,
            Err(_) => return Saved::Unreadable,
        };
        match serde_json::from_slice(&text) {
            Ok(lot) => Saved::Lot(lot),
            Err(why) => {
                crate::log::warning!("what it held does not read, put aside: {why}");
                let _ = std::fs::rename(self.file(), self.root.join(ASIDE));
                Saved::Unreadable
            }
        }
    }

    /// Saves the list, swapped in whole once it is on the disk.
    pub fn save(&self, lot: &Lot) -> Result<(), String> {
        use std::io::Write as _;
        std::fs::create_dir_all(&self.root).map_err(|why| why.to_string())?;
        let text = serde_json::to_string_pretty(lot).map_err(|why| why.to_string())?;
        let part = self.root.join(format!("{FILE}.part"));
        let mut file = std::fs::File::create(&part).map_err(|why| why.to_string())?;
        file.write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|why| why.to_string())?;
        std::fs::rename(&part, self.file()).map_err(|why| why.to_string())
    }

    /// The saved list is forgotten.
    pub fn forget(&self) {
        let _ = std::fs::remove_file(self.file());
    }

    /// Makes the folder of the thing `id`, and returns it.
    pub fn make_dir(&self, id: u64) -> Result<PathBuf, String> {
        let dir = self.item_dir(id);
        std::fs::create_dir_all(&dir).map_err(|why| why.to_string())?;
        Ok(dir)
    }

    /// Writes a file of the shelf's own for the thing `id`.
    pub fn write(&self, id: u64, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        let path = self.make_dir(id)?.join(name);
        std::fs::write(&path, bytes).map_err(|why| why.to_string())?;
        Ok(path)
    }

    /// Whether `path` is a file of the thing `id`, in its folder here.
    fn owns(&self, id: u64, path: &Path) -> bool {
        path.parent() == Some(self.item_dir(id).as_path())
    }

    /// Removes from the disk what `gone` lists: a file of the shelf's own
    /// to the Trash or deleted, then its folder here. A file that is not
    /// in its folder here (an original) is left alone whatever the list
    /// says.
    pub fn clear(&self, gone: &Gone) {
        for item in &gone.trash {
            if item.owned && self.owns(item.id, &item.path) && item.path.exists() {
                (self.trash)(&item.path);
            }
            self.remove_dir(item);
        }
        for item in &gone.delete {
            self.remove_dir(item);
        }
    }

    fn remove_dir(&self, item: &Item) {
        let dir = self.item_dir(item.id);
        // Only ever a folder named by an id, right under `shelf/`.
        if dir.parent() == Some(self.dir().as_path()) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    /// Removes the folders under `shelf/` that neither `lot` nor what can
    /// still come back names: a promise cut short, a crash. A file found
    /// in one goes to the Trash, never deleted (only its small picture
    /// is). Only folders named by a number are looked at.
    pub fn sweep(&self, lot: &Lot) {
        let Ok(entries) = std::fs::read_dir(self.dir()) else {
            return;
        };
        let named = |id: u64| lot.items.iter().chain(&lot.last).any(|item| item.id == id);
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|name| name.parse::<u64>().ok()) else {
                continue;
            };
            if named(id) || !entry.path().is_dir() {
                continue;
            }
            for inside in std::fs::read_dir(entry.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                if inside.file_name() != THUMB {
                    (self.trash)(&inside.path());
                }
            }
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}
