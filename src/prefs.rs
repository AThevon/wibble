//! settings.json: one JSON object, one key per module id, each module's
//! own object under it. Keys this app does not know are kept as they are:
//! another build of Wibble may share the folder and write its own.
//!
//! Every write reads the file again first, so what someone else wrote since
//! is kept, then replaces the one module's value and swaps the file in
//! whole (`settings.json.tmp`, then a rename).

use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// The file's name in the support folder.
pub const FILE: &str = "settings.json";
/// Where an unreadable file is moved on the first write.
pub const UNREADABLE: &str = "settings.unreadable.json";

/// The settings of every module.
pub struct Prefs {
    /// `None`: in memory only.
    path: Option<PathBuf>,
    doc: Map<String, Value>,
    trouble: Option<PrefsError>,
    /// The modules shipped off by default ([`Prefs::shipping_off`]).
    off: &'static [&'static str],
}

#[derive(Debug, Clone, PartialEq)]
pub enum PrefsError {
    /// The file exists but is not a JSON object: it is left alone until the
    /// first write, which moves it to `settings.unreadable.json`.
    Unreadable(String),
    /// This module's value does not match its struct; the defaults are used.
    Shape {
        module: String,
        why: String,
    },
    Write(String),
}

impl fmt::Display for PrefsError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrefsError::Unreadable(why) => write!(out, "{FILE} cannot be read: {why}"),
            PrefsError::Shape { module, why } => {
                write!(out, "the {module} settings do not fit: {why}")
            }
            PrefsError::Write(why) => write!(out, "{FILE} cannot be saved: {why}"),
        }
    }
}

/// What reading the file gave.
enum Read {
    Missing,
    Object(Map<String, Value>),
    /// There, but not a JSON object (or not readable at all).
    Unreadable(String),
}

fn read_file(path: &PathBuf) -> Read {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Read::Missing,
        Err(e) => return Read::Unreadable(e.to_string()),
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(doc)) => Read::Object(doc),
        Ok(_) => Read::Unreadable("not a JSON object".to_string()),
        Err(e) => Read::Unreadable(e.to_string()),
    }
}

impl Prefs {
    /// `paths::support_dir()/settings.json` (WIBBLE_SUPPORT_DIR wins).
    pub fn default_path() -> Option<std::path::PathBuf> {
        crate::paths::support_dir().map(|dir| dir.join(FILE))
    }

    /// Reads `path`; a missing file is an empty object.
    pub fn open(path: PathBuf) -> Prefs {
        let (doc, trouble) = match read_file(&path) {
            Read::Missing => (Map::new(), None),
            Read::Object(doc) => (doc, None),
            Read::Unreadable(why) => (Map::new(), Some(PrefsError::Unreadable(why))),
        };
        Prefs {
            path: Some(path),
            doc,
            trouble,
            off: &[],
        }
    }

    /// No file: for tests and snapshots.
    pub fn in_memory() -> Prefs {
        Prefs {
            path: None,
            doc: Map::new(),
            trouble: None,
            off: &[],
        }
    }

    /// The same settings with `off` the modules shipped off by default
    /// (`modules::OFF_BY_DEFAULT`): one of them with nothing saved yet
    /// reads its defaults with its main switch (`on`) off, so a module
    /// found broken stays off for everyone who never touched it. What the
    /// user saved for it always wins.
    pub fn shipping_off(mut self, off: &'static [&'static str]) -> Prefs {
        self.off = off;
        self
    }

    /// What went wrong opening the file, if anything.
    pub fn trouble(&self) -> Option<&PrefsError> {
        self.trouble.as_ref()
    }

    /// The module's value, or the defaults (with the error) when absent or misshapen.
    pub fn read<T: DeserializeOwned + Default>(&self, module: &str) -> (T, Option<PrefsError>) {
        let Some(value) = self.doc.get(module) else {
            if self.off.contains(&module) {
                // Its defaults, its main switch off.
                let off = serde_json::json!({ "on": false });
                return (T::deserialize(off).unwrap_or_default(), None);
            }
            return (T::default(), None);
        };
        match T::deserialize(value) {
            Ok(found) => (found, None),
            Err(e) => (
                T::default(),
                Some(PrefsError::Shape {
                    module: module.to_string(),
                    why: e.to_string(),
                }),
            ),
        }
    }

    /// Re-reads the file (another build of Wibble, such as the lab, may have
    /// written its own keys since), replaces this module's value in what it
    /// read, and writes the file atomically (`settings.json.tmp` then
    /// rename). Creates the folder. A file unreadable at that moment is
    /// moved to `settings.unreadable.json` first (`-2`, `-3`... when that
    /// is taken: an earlier copy is never written over).
    pub fn write<T: Serialize>(&mut self, module: &str, value: &T) -> Result<(), PrefsError> {
        let value =
            serde_json::to_value(value).map_err(|why| PrefsError::Write(why.to_string()))?;
        let Some(path) = self.path.clone() else {
            self.doc.insert(module.to_string(), value);
            return Ok(());
        };
        let mut doc = match read_file(&path) {
            Read::Missing => Map::new(),
            Read::Object(doc) => doc,
            Read::Unreadable(_) => {
                // Never over an earlier copy: a second incident keeps both.
                let mut aside = path.with_file_name(UNREADABLE);
                let mut n = 2;
                while aside.exists() {
                    aside = path.with_file_name(format!("settings.unreadable-{n}.json"));
                    n += 1;
                }
                fs::rename(&path, &aside).map_err(|why| PrefsError::Write(why.to_string()))?;
                Map::new()
            }
        };
        doc.insert(module.to_string(), value);
        let text =
            serde_json::to_string_pretty(&doc).map_err(|why| PrefsError::Write(why.to_string()))?;
        save(&path, &text).map_err(|why| PrefsError::Write(why.to_string()))?;
        self.doc = doc;
        if matches!(self.trouble, Some(PrefsError::Unreadable(_))) {
            self.trouble = None;
        }
        Ok(())
    }

    /// For a module.
    pub fn for_module(&mut self, module: &'static str) -> ModulePrefs<'_> {
        ModulePrefs {
            prefs: self,
            module,
        }
    }
}

/// `text` into `path` through a temporary file next to it, renamed over it.
fn save(path: &PathBuf, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut tmp = path.clone().into_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, format!("{text}\n"))?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// One module's settings in the file.
pub struct ModulePrefs<'a> {
    prefs: &'a mut Prefs,
    module: &'static str,
}

impl ModulePrefs<'_> {
    /// The defaults and a one-line technical reason when unreadable (the
    /// whole file, or this module's value); the module turns it into a
    /// problem in the user's words with `tr`.
    pub fn read<T: DeserializeOwned + Default>(&self) -> (T, Option<String>) {
        let (settings, shape) = self.prefs.read::<T>(self.module);
        let why = shape.or_else(|| self.prefs.trouble.clone());
        (settings, why.map(|e| e.to_string()))
    }

    pub fn write<T: Serialize>(&mut self, value: &T) -> Result<(), String> {
        self.prefs
            .write(self.module, value)
            .map_err(|why| why.to_string())
    }

    /// Whether the file holds any settings at all, this module's or
    /// another's: read before anything is written, it tells an install
    /// that ran before from a first launch.
    pub fn any_saved(&self) -> bool {
        !self.prefs.doc.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use std::path::Path;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(default)]
    struct Calls {
        on: bool,
        ignored: Vec<String>,
    }

    impl Default for Calls {
        fn default() -> Self {
            Calls {
                on: true,
                ignored: Vec::new(),
            }
        }
    }

    /// A fresh folder of its own under the system's temporary one, removed
    /// when dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Folder {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("wibble-prefs-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            Folder(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("nested").join(FILE)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn json(path: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let folder = Folder::new();
        let prefs = Prefs::open(folder.file());
        assert_eq!(prefs.trouble(), None);
        assert_eq!(prefs.read::<Calls>("calls"), (Calls::default(), None));
        assert!(!folder.file().exists(), "nothing written by reading");
    }

    #[test]
    fn a_foreign_flat_key_survives_a_write() {
        let folder = Folder::new();
        fs::create_dir_all(folder.file().parent().unwrap()).unwrap();
        fs::write(folder.file(), r#"{"theme": "matcha", "size": 1.3}"#).unwrap();
        let mut prefs = Prefs::open(folder.file());
        let off = Calls {
            on: false,
            ignored: vec!["zoom".into()],
        };
        prefs.write("calls", &off).unwrap();
        let doc = json(&folder.file());
        assert_eq!(doc["theme"], "matcha");
        assert_eq!(doc["size"], 1.3);
        assert_eq!(doc["calls"]["on"], false);
        assert_eq!(Prefs::open(folder.file()).read::<Calls>("calls").0, off);
    }

    #[test]
    fn a_misshapen_value_gives_the_defaults_and_says_why() {
        let folder = Folder::new();
        fs::create_dir_all(folder.file().parent().unwrap()).unwrap();
        fs::write(folder.file(), r#"{"calls": {"on": "yes please"}}"#).unwrap();
        let prefs = Prefs::open(folder.file());
        let (calls, why) = prefs.read::<Calls>("calls");
        assert_eq!(calls, Calls::default());
        assert!(
            matches!(&why, Some(PrefsError::Shape { module, .. }) if module == "calls"),
            "{why:?}"
        );
        // A missing field is only a default (`serde(default)`).
        let mut prefs = Prefs::in_memory();
        prefs
            .write("calls", &serde_json::json!({ "ignored": ["meet"] }))
            .unwrap();
        let (calls, why) = prefs.read::<Calls>("calls");
        assert_eq!((calls.on, why), (true, None));
    }

    #[test]
    fn an_unreadable_file_is_kept_until_a_write_then_moved_aside() {
        let folder = Folder::new();
        fs::create_dir_all(folder.file().parent().unwrap()).unwrap();
        fs::write(folder.file(), "not json {").unwrap();
        let mut prefs = Prefs::open(folder.file());
        assert!(matches!(prefs.trouble(), Some(PrefsError::Unreadable(_))));
        assert_eq!(prefs.read::<Calls>("calls").0, Calls::default());
        let (_, why) = prefs.for_module("calls").read::<Calls>();
        assert!(why.is_some_and(|w| w.contains("cannot be read")));
        assert_eq!(fs::read_to_string(folder.file()).unwrap(), "not json {");
        prefs.write("calls", &Calls::default()).unwrap();
        let aside = folder.file().with_file_name(UNREADABLE);
        assert_eq!(fs::read_to_string(aside).unwrap(), "not json {");
        assert_eq!(json(&folder.file())["calls"]["on"], true);
        assert_eq!(prefs.trouble(), None);
        // An array is not an object either.
        fs::write(folder.file(), "[1, 2]").unwrap();
        assert!(Prefs::open(folder.file()).trouble().is_some());
    }

    #[test]
    fn the_write_swaps_the_file_in_whole() {
        let folder = Folder::new();
        let mut prefs = Prefs::open(folder.file());
        prefs.write("calls", &Calls::default()).unwrap();
        let dir = folder.file().parent().unwrap().to_path_buf();
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec![FILE.to_string()], "no .tmp left");
    }

    #[test]
    fn two_modules_keep_to_their_own_object() {
        let folder = Folder::new();
        let mut prefs = Prefs::open(folder.file());
        prefs.write("calls", &Calls::default()).unwrap();
        prefs
            .for_module("music")
            .write(&serde_json::json!({ "on": false }))
            .unwrap();
        let quiet = Calls {
            on: false,
            ignored: vec![],
        };
        prefs.for_module("calls").write(&quiet).unwrap();
        let doc = json(&folder.file());
        assert_eq!(doc["music"]["on"], false);
        assert_eq!(doc["calls"]["on"], false);
        let reopened = Prefs::open(folder.file());
        assert_eq!(reopened.read::<Calls>("calls").0, quiet);
    }

    #[test]
    fn a_key_written_by_someone_else_after_opening_survives_the_next_write() {
        let folder = Folder::new();
        let mut prefs = Prefs::open(folder.file());
        prefs.write("calls", &Calls::default()).unwrap();
        // Another build writes its own key meanwhile.
        let mut other = json(&folder.file());
        other["lab_only"] = serde_json::json!("kept");
        fs::write(folder.file(), other.to_string()).unwrap();
        prefs
            .write(
                "calls",
                &Calls {
                    on: false,
                    ignored: vec![],
                },
            )
            .unwrap();
        let doc = json(&folder.file());
        assert_eq!(doc["lab_only"], "kept");
        assert_eq!(doc["calls"]["on"], false);
    }

    #[test]
    fn in_memory_it_reads_back_what_it_wrote_and_touches_no_file() {
        let mut prefs = Prefs::in_memory();
        let mut module = prefs.for_module("calls");
        assert_eq!(module.read::<Calls>(), (Calls::default(), None));
        let off = Calls {
            on: false,
            ignored: vec!["x".into()],
        };
        module.write(&off).unwrap();
        assert_eq!(module.read::<Calls>(), (off, None));
        assert!(Prefs::default_path().is_none_or(|p| p.ends_with(FILE)));
    }

    #[test]
    fn a_module_shipped_off_reads_its_defaults_with_its_switch_off_until_saved() {
        #[derive(Debug, PartialEq, serde::Serialize, Deserialize)]
        #[serde(default)]
        struct Helper {
            on: bool,
            every: u32,
        }
        impl Default for Helper {
            fn default() -> Self {
                Helper { on: true, every: 5 }
            }
        }
        let mut prefs = Prefs::in_memory().shipping_off(&["helper"]);
        // Off, the rest as its defaults say; another module untouched.
        let off = Helper {
            on: false,
            every: 5,
        };
        assert_eq!(prefs.read::<Helper>("helper"), (off, None));
        assert_eq!(prefs.read::<Helper>("other").0, Helper::default());
        // Nothing is written by reading: it still counts as never saved.
        assert!(!prefs.for_module("helper").any_saved());
        // What the user saved wins, on or off.
        let on = Helper { on: true, every: 9 };
        prefs.write("helper", &on).unwrap();
        assert_eq!(prefs.read::<Helper>("helper").0, on);
        // Settings without an `on` switch read as their defaults.
        let prefs = Prefs::in_memory().shipping_off(&["plain"]);
        assert_eq!(prefs.read::<Vec<u32>>("plain"), (Vec::new(), None));
    }
}
