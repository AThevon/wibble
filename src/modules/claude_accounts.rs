//! Claude Code's accounts of this Mac, as both the coding agents' cards
//! and the brain's Claude Code engine know them: the same folders, the
//! same ids, the same names. A folder is an account (`~/.claude`, the one
//! `CLAUDE_CONFIG_DIR` names, any `~/.claude-<name>`, folders added by
//! hand); its id is stable whatever else is found; its name is the one the
//! user gave, else its folder's ("Perso" for `~/.claude-perso`).
//!
//! The names given and the folders added are Wibble's own, in
//! `<support>/claude-accounts.json`: both modules read them, the coding
//! agents' page writes them. Nothing of Claude Code's is read here.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Wibble's file of the names and folders, in its support folder.
const FILE: &str = "claude-accounts.json";

/// What the user said of the accounts: the names they gave, by id, and
/// the folders they added.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Names {
    pub(crate) labels: BTreeMap<u32, String>,
    pub(crate) folders: Vec<PathBuf>,
}

/// The names and folders kept in `support`, none when there is no file.
pub(crate) fn load(support: &Path) -> Names {
    fs::read_to_string(support.join(FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Keeps `names` in `support`.
pub(crate) fn save(support: &Path, names: &Names) -> Result<(), String> {
    fs::create_dir_all(support).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(names).map_err(|e| e.to_string())?;
    fs::write(support.join(FILE), text).map_err(|e| e.to_string())
}

/// The configuration folders: `~/.claude`, `env` (`CLAUDE_CONFIG_DIR`),
/// any `~/.claude-<name>` that has a `projects` folder or a settings file,
/// then those added by hand (`extra`), each once.
pub(crate) fn dirs(home: &Path, env: Option<&Path>, extra: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let main = home.join(".claude");
    if main.is_dir() {
        dirs.push(main);
    }
    if let Some(env) = env
        && env.is_dir()
    {
        dirs.push(env.to_path_buf());
    }
    if let Ok(entries) = fs::read_dir(home) {
        let mut others: Vec<PathBuf> = entries
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(".claude-"))
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir() && (p.join("projects").is_dir() || p.join("settings.json").exists())
            })
            .collect();
        others.sort();
        dirs.extend(others);
    }
    dirs.extend(extra.iter().filter(|d| d.is_dir()).cloned());
    let mut seen = std::collections::HashSet::new();
    dirs.retain(|d| seen.insert(fs::canonicalize(d).unwrap_or_else(|_| d.clone())));
    dirs
}

/// An account's id, stable whatever else is found: 0 for `~/.claude`
/// (the one account an earlier Wibble knew, so a card placed then keeps
/// it), else a hash of its folder as written from the home folder.
pub(crate) fn id_of(home: &Path, dir: &Path) -> u32 {
    if dir == home.join(".claude") {
        return 0;
    }
    let shown = match dir.strip_prefix(home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => dir.display().to_string(),
    };
    // FNV-1a, never 0.
    let mut hash: u32 = 0x811c_9dc5;
    for byte in shown.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash.max(1)
}

/// A folder's own name: "perso" for `~/.claude-perso`, none for `~/.claude`.
pub(crate) fn folder_label(dir: &Path) -> Option<String> {
    let name = dir.file_name()?.to_string_lossy().to_string();
    let label = name
        .strip_prefix(".claude-")
        .or(name.strip_prefix("claude-"))?;
    (!label.is_empty()).then(|| label.to_string())
}

/// "perso" as a name: "Perso".
pub(crate) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The name of account `id` in folder `dir`: the user's, else its
/// folder's, capitalized; `None` for the main one without a name.
pub(crate) fn name_of(names: &Names, id: u32, dir: Option<&Path>) -> Option<String> {
    if let Some(own) = names.labels.get(&id).filter(|l| !l.trim().is_empty()) {
        return Some(own.trim().to_string());
    }
    dir.and_then(folder_label).map(|label| capitalized(&label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_names_hold_whatever_else_is_found() {
        let home = Path::new("/Users/me");
        assert_eq!(id_of(home, &home.join(".claude")), 0);
        let perso = id_of(home, &home.join(".claude-perso"));
        assert_ne!(perso, 0);
        assert_eq!(perso, id_of(home, &home.join(".claude-perso")));
        assert_ne!(perso, id_of(home, &home.join(".claude-work")));
        let mut names = Names::default();
        assert_eq!(name_of(&names, 0, Some(&home.join(".claude"))), None);
        assert_eq!(
            name_of(&names, perso, Some(&home.join(".claude-perso"))).as_deref(),
            Some("Perso")
        );
        names.labels.insert(0, " Boulot ".to_string());
        assert_eq!(
            name_of(&names, 0, Some(&home.join(".claude"))).as_deref(),
            Some("Boulot")
        );
    }

    #[test]
    fn names_and_folders_come_back_as_kept() {
        let dir =
            std::env::temp_dir().join(format!("wibble-claude-accounts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(load(&dir), Names::default());
        let mut names = Names::default();
        names.labels.insert(7, "Perso".to_string());
        names.folders.push(PathBuf::from("/x/claude-config"));
        save(&dir, &names).unwrap();
        assert_eq!(load(&dir), names);
        let _ = fs::remove_dir_all(&dir);
    }
}
