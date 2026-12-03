//! Claude Code keeps its quotas to itself, but hands them to the status
//! line command it runs (`rate_limits` in the JSON on its standard input).
//! Wibble reads them through one portable line in that place of
//! `settings.json`, the user's own command kept whole inside it:
//!
//! ```sh
//! { "$HOME/.local/share/wibble/statusline-tap" 2>/dev/null || cat; } | ( <your command> )
//! ```
//!
//! On a machine without the tap (another Mac, Linux, a container sharing
//! the same dotfiles), `cat` hands the input to the command and nothing
//! more happens. Where Wibble put its tap, the tap hands the input on
//! untouched and writes the quotas down in Wibble's folder. No path of
//! this Mac is in the line: it can live in a file shared everywhere.
//!
//! A settings file that is a link, or lives in a git work tree, is shared:
//! Wibble never writes it, the page shows the line to put there. A plain
//! local file is changed on a click, as text, one value in place, checked
//! to parse as the same settings but for that value, a copy kept next to
//! it. Remove puts back what was there.
//!
//! Earlier, Wibble wrote `/bin/sh '<support>/agents/statusline.sh'` there,
//! a path of this Mac, the old command kept in `previous.sh`: such a line
//! is offered to be put back as it was, or turned into the portable line.

use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The tap, under the home folder: the same path on every machine.
pub(crate) const TAP: &str = ".local/share/wibble/statusline-tap";
/// The old script, in Wibble's folder (`<support>/agents/`).
pub(crate) const SCRIPT: &str = "statusline.sh";
/// What the installs changed, one record per settings file, to undo each.
const RECORD: &str = "statusline-install.json";
/// The copy of the settings file, next to it.
pub(crate) const BACKUP_SUFFIX: &str = ".wibble-backup";
/// The old script's command it replaced, next to it.
pub(crate) const PREVIOUS: &str = "previous.sh";
/// The first line of the old script's comment, how one of Wibble's is known.
const MARK: &str = "# Written by Wibble";
/// The tap, `@FOLDER@` standing for Wibble's folder.
const TAP_SCRIPT: &str = include_str!("tap.sh");
/// The portable line's start: the tap if it is there, else `cat`, piped
/// into the user's command.
const GUARD_HEAD: &str =
    "{ \"$HOME/.local/share/wibble/statusline-tap\" 2>/dev/null || cat; } | ( ";
/// The command inside the line when there was none before.
pub(crate) const NOTHING: &str = ":";

/// The portable line around `original` (the user's command, as written).
/// The command goes in as it is, unquoted, in a subshell of its own, so it
/// reads the same input and its exit code is the line's. A command of
/// several lines, with a `#` (a comment would swallow the `)`) or ending
/// in a backslash gets the closing parenthesis on a line of its own.
pub(crate) fn guard(original: &str) -> String {
    let original = if original.trim().is_empty() {
        NOTHING
    } else {
        original
    };
    let own_line = original.contains('\n') || original.contains('#') || original.ends_with('\\');
    let end = if own_line { "\n)" } else { " )" };
    format!("{GUARD_HEAD}{original}{end}")
}

/// The command inside a portable line, as [`guard`] put it there.
pub(crate) fn unguard(command: &str) -> Option<&str> {
    let rest = command.strip_prefix(GUARD_HEAD)?;
    rest.strip_suffix("\n)").or_else(|| rest.strip_suffix(" )"))
}

/// Whether `command` names one of Wibble's scripts anywhere, in a shape
/// [`unguard`] and [`old_script`] may not know.
fn mentions_wibble(command: &str) -> bool {
    let lower = command.to_lowercase();
    lower.contains("wibble/statusline-tap")
        || lower.contains("wibble/agents/statusline.sh")
        || lower.contains("wibble/agents/previous.sh")
}

/// Where this copy of Wibble keeps its files.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    /// Wibble's folder for the module (`<support>/agents`).
    pub(crate) folder: PathBuf,
    /// The tap (`~/.local/share/wibble/statusline-tap`).
    pub(crate) tap: PathBuf,
    /// The settings files of Claude Code's other accounts: the tap stays
    /// while one of them still has the line.
    pub(crate) others: Vec<PathBuf>,
}

/// Why Wibble leaves a settings file to the user.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shared {
    /// It is a link to this file.
    Link(PathBuf),
    /// It is in the git work tree of this folder.
    Git(PathBuf),
}

/// Whether `settings` is shared with other machines: a link (a dotfiles
/// folder, say) or inside a git work tree. Wibble does not write those.
pub(crate) fn shared(settings: &Path) -> Option<Shared> {
    if fs::symlink_metadata(settings).is_ok_and(|m| m.file_type().is_symlink()) {
        let target = fs::canonicalize(settings)
            .or_else(|_| fs::read_link(settings))
            .unwrap_or_else(|_| settings.to_path_buf());
        return Some(Shared::Link(target));
    }
    let real = fs::canonicalize(settings).ok().or_else(|| {
        let parent = fs::canonicalize(settings.parent()?).ok()?;
        Some(parent.join(settings.file_name()?))
    })?;
    real.ancestors()
        .skip(1)
        .find(|dir| dir.join(".git").exists())
        .map(|dir| Shared::Git(dir.to_path_buf()))
}

/// Where the status line stands in a settings file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Hook {
    /// No line of Wibble's yet. `before` is the line that changes, as the
    /// file has it (`None`: the file has no status line, one is added);
    /// `after` is the line as it will read, the portable one. `shared`:
    /// the file is the user's to change, `after` is what to put there.
    Ready {
        file: PathBuf,
        before: Option<String>,
        after: String,
        shared: Option<Shared>,
    },
    /// The portable line is in place. `tap`: whether this Mac records;
    /// `back`: what taking it out puts back; `ours`: this copy wrote it,
    /// with the record of what was there.
    Connected {
        file: PathBuf,
        tap: Tap,
        back: Back,
        shared: Option<Shared>,
        ours: bool,
    },
    /// The line an earlier Wibble wrote, `/bin/sh '<folder>/agents/statusline.sh'`,
    /// a path of this Mac (`script`). `back`: the command it replaced;
    /// `portable`: the portable line around it, as shown; `ours`: the
    /// script is in this copy's folder.
    Old {
        file: PathBuf,
        script: PathBuf,
        back: Back,
        portable: Option<String>,
        shared: Option<Shared>,
        ours: bool,
    },
    /// The file cannot be changed safely: why.
    Blocked { file: PathBuf, why: String },
}

/// The tap on this Mac.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tap {
    /// In place, as this version writes it.
    Ready,
    /// One an older Wibble wrote, or for another folder: written again.
    Stale,
    /// Not there: the line runs the command alone.
    Missing,
    /// A file of that name that is not Wibble's: left alone.
    Foreign,
}

/// What taking Wibble's line out puts back.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Back {
    /// This command, as JSON text (the file's own when it was written down).
    Command(String),
    /// No status line: the entry goes.
    Nothing,
    /// Not known: only a change by hand.
    Unknown,
}

impl Back {
    /// The line as shown, `"command": "..."`, when there is one.
    pub(crate) fn shown(&self) -> Option<String> {
        match self {
            Back::Command(raw) => Some(format!("\"command\": {raw}")),
            _ => None,
        }
    }

    /// The command itself.
    fn command(&self) -> Option<String> {
        match self {
            Back::Command(raw) => serde_json::from_str(raw).ok(),
            Back::Nothing => Some(NOTHING.to_string()),
            Back::Unknown => None,
        }
    }
}

/// What a migration from the old line turns it into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The command it replaced, as it was.
    Original,
    /// The portable line around that command.
    Portable,
}

/// The install, as written down to undo it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Record {
    /// The settings file, as named.
    settings: PathBuf,
    /// The status line's command before, as JSON text, when there was one.
    previous: Option<String>,
    /// Whether the whole `statusLine` entry was added.
    added: bool,
    /// Whether the file did not exist and was made.
    created: bool,
}

/// The script `command` runs when it is the old line of some copy of
/// Wibble: `/bin/sh '<folder>/agents/statusline.sh'`, the script bearing
/// Wibble's mark (or gone with its folder, a temporary one). A script of
/// the user's own of that name is not one.
pub(crate) fn old_script(command: &str) -> Option<PathBuf> {
    let quoted = command.strip_prefix("/bin/sh '")?.strip_suffix('\'')?;
    if quoted.replace("'\\''", "").contains('\'') {
        return None;
    }
    let path = PathBuf::from(quoted.replace("'\\''", "'"));
    let named = path.file_name().is_some_and(|n| n == SCRIPT)
        && path
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|n| n == "agents");
    if !named {
        return None;
    }
    match fs::read_to_string(&path) {
        Ok(text) => text.lines().any(|l| l.starts_with(MARK)).then_some(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(path),
        Err(_) => None,
    }
}

/// Whether `command` calls Wibble in any known shape.
fn is_wibble(command: &str) -> bool {
    unguard(command).is_some() || old_script(command).is_some() || mentions_wibble(command)
}

/// The command an old line replaced: from the record of its folder, else
/// its `previous.sh`, else the script's shape (no `previous.sh` to run: none
/// before), else the copy of the settings file.
fn old_back(script: &Path, settings: &Path, depth: u8) -> Back {
    let folder = script.parent().unwrap_or(script);
    if let Some(record) = read_record(folder, settings) {
        return match (record.previous, record.added) {
            (Some(raw), _) => behind_raw(raw, settings, depth),
            (None, true) => Back::Nothing,
            (None, false) => Back::Unknown,
        };
    }
    if let Ok(text) = fs::read_to_string(folder.join(PREVIOUS)) {
        let command = text.strip_suffix('\n').unwrap_or(&text);
        return behind(command, settings, depth);
    }
    if let Ok(text) = fs::read_to_string(script) {
        let runs_one = text.contains(PREVIOUS) || text.contains("previous=$(");
        return if runs_one {
            Back::Unknown
        } else {
            Back::Nothing
        };
    }
    let Ok(copy) = fs::read_to_string(backup_of(settings)) else {
        return Back::Unknown;
    };
    match locate(&copy) {
        Ok(Spot::Command { member }) => {
            let raw = copy[member.value.clone()].to_string();
            match serde_json::from_str::<String>(&raw) {
                Ok(command) if !is_wibble(&command) => Back::Command(raw),
                _ => Back::Unknown,
            }
        }
        Ok(Spot::Absent { .. }) => Back::Nothing,
        Err(_) => Back::Unknown,
    }
}

/// What a command stands for once Wibble's lines around it are taken
/// away: the command itself when it is not Wibble's.
fn behind(command: &str, settings: &Path, depth: u8) -> Back {
    if depth > 4 {
        return Back::Unknown;
    }
    if let Some(inner) = unguard(command) {
        return if inner == NOTHING {
            Back::Nothing
        } else {
            behind(inner, settings, depth + 1)
        };
    }
    if let Some(script) = old_script(command) {
        return old_back(&script, settings, depth + 1);
    }
    if mentions_wibble(command) {
        return Back::Unknown;
    }
    Back::Command(quoted(command))
}

/// [`behind`] for a command as JSON text, kept as it was written when it
/// is not Wibble's.
fn behind_raw(raw: String, settings: &Path, depth: u8) -> Back {
    match serde_json::from_str::<String>(&raw) {
        Ok(command) if !is_wibble(&command) => Back::Command(raw),
        Ok(command) => behind(&command, settings, depth),
        Err(_) => Back::Unknown,
    }
}

/// What taking the portable line `command` out of `settings` puts back:
/// the command the record wrote down when this very line is the one made
/// around it (a blank command or `:` too, made into `:`), else the command
/// inside the line.
fn connected_back(command: &str, settings: &Path, folder: &Path) -> Back {
    if let Some(raw) = read_record(folder, settings).and_then(|r| r.previous)
        && serde_json::from_str::<String>(&raw).is_ok_and(|was| guard(&was) == command)
    {
        return Back::Command(raw);
    }
    behind(command, settings, 0)
}

/// The status line's command in `text`, when it has one.
fn current_command(text: &str) -> Option<String> {
    let Ok(Spot::Command { member }) = locate(text) else {
        return None;
    };
    serde_json::from_str(&text[member.value.clone()]).ok()
}

/// `text` without its top-level `statusLine` member.
fn without_status_line(text: &str) -> Result<String, String> {
    let open = skip_space(text.as_bytes(), 0);
    let (top, _) = members(text, open).ok_or("it is not plain JSON")?;
    let at = top
        .iter()
        .position(|m| m.key == "statusLine")
        .ok_or("its status line went")?;
    if top.len() == 1 {
        // Alone: the space around it goes but for what was inside the
        // object before [`set_command`] added it (`{}` stays `{}`).
        let (_, close) = members(text, open).ok_or("it is not plain JSON")?;
        let before = &text[open + 1..top[0].start];
        let after = &text[top[0].value.end..close];
        let inside = match (before.strip_suffix("\n  "), after.strip_prefix('\n')) {
            (Some(before), Some(after)) => format!("{before}{after}"),
            _ => format!("{before}{after}"),
        };
        return Ok(format!("{}{inside}{}", &text[..open + 1], &text[close..]));
    }
    let cut = if at > 0 {
        top[at - 1].value.end..top[at].value.end
    } else {
        top[0].start..top[1].start
    };
    Ok(format!("{}{}", &text[..cut.start], &text[cut.end..]))
}

/// A member of a JSON object in a text: where its key starts and where its
/// value lies.
#[derive(Clone, Debug, PartialEq)]
struct Member {
    key: String,
    start: usize,
    value: Range<usize>,
}

/// The members of the object that opens at `open` in `text`, and the place
/// of its closing brace. `None` when it is not well formed.
fn members(text: &str, open: usize) -> Option<(Vec<Member>, usize)> {
    let b = text.as_bytes();
    if b.get(open) != Some(&b'{') {
        return None;
    }
    let mut out = Vec::new();
    let mut i = skip_space(b, open + 1);
    if b.get(i) == Some(&b'}') {
        return Some((out, i));
    }
    loop {
        if b.get(i) != Some(&b'"') {
            return None;
        }
        let start = i;
        let key_end = skip_string(b, i)?;
        let key: String = serde_json::from_str(&text[start..key_end]).ok()?;
        i = skip_space(b, key_end);
        if b.get(i) != Some(&b':') {
            return None;
        }
        let value_start = skip_space(b, i + 1);
        let value_end = skip_value(b, value_start)?;
        out.push(Member {
            key,
            start,
            value: value_start..value_end,
        });
        i = skip_space(b, value_end);
        match b.get(i) {
            Some(b',') => i = skip_space(b, i + 1),
            Some(b'}') => return Some((out, i)),
            _ => return None,
        }
    }
}

fn skip_space(b: &[u8], mut i: usize) -> usize {
    while b.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
        i += 1;
    }
    i
}

/// The end (exclusive) of the string that opens at `i`.
fn skip_string(b: &[u8], i: usize) -> Option<usize> {
    let mut j = i + 1;
    while let Some(&c) = b.get(j) {
        match c {
            b'\\' => j += 2,
            b'"' => return Some(j + 1),
            _ => j += 1,
        }
    }
    None
}

/// The end (exclusive) of the value that starts at `i`.
fn skip_value(b: &[u8], i: usize) -> Option<usize> {
    match b.get(i)? {
        b'"' => skip_string(b, i),
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut j = i;
            while let Some(&c) = b.get(j) {
                match c {
                    b'"' => {
                        j = skip_string(b, j)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(j + 1);
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            None
        }
        _ => {
            let mut j = i;
            while b
                .get(j)
                .is_some_and(|c| !c.is_ascii_whitespace() && !b",}]".contains(c))
            {
                j += 1;
            }
            (j > i).then_some(j)
        }
    }
}

/// The text of a JSON string.
fn quoted(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string())
}

/// A change to the settings text: the new text, and the lines before and
/// after as shown to the user.
#[derive(Clone, Debug, PartialEq)]
struct Change {
    text: String,
    before: Option<String>,
    after: String,
    /// The command before, as JSON text.
    previous: Option<String>,
    added: bool,
}

/// Where the status line's command is in `text`, a settings file.
enum Spot {
    /// No `statusLine`: added after the last member (or alone).
    Absent { top: (Vec<Member>, usize) },
    /// The command's member inside `statusLine`.
    Command { member: Member },
}

fn locate(text: &str) -> Result<Spot, String> {
    let open = skip_space(text.as_bytes(), 0);
    let top = members(text, open).ok_or("it is not plain JSON")?;
    let Some(line) = top.0.iter().find(|m| m.key == "statusLine") else {
        return Ok(Spot::Absent { top });
    };
    let (inner, _) = members(text, line.value.start).ok_or("its status line is not an object")?;
    let member = inner
        .into_iter()
        .find(|m| m.key == "command")
        .ok_or("its status line has no command")?;
    if text.as_bytes().get(member.value.start) != Some(&b'"') {
        return Err("its status line command is not text".to_string());
    }
    Ok(Spot::Command { member })
}

/// `text` with the status line's command set to `raw` (JSON text), or a
/// status line added with it, checked to parse as the same settings with
/// only that changed.
fn set_command(text: &str, raw: &str) -> Result<Change, String> {
    let original: Value = serde_json::from_str(text).map_err(|_| "it is not plain JSON")?;
    let value: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let mut expected = original.clone();
    let change = match locate(text)? {
        Spot::Command { member } => {
            // Only the value: the key, its colon and spacing stay as written.
            let after = format!("\"command\": {raw}");
            let new = format!(
                "{}{raw}{}",
                &text[..member.value.start],
                &text[member.value.end..]
            );
            expected["statusLine"]["command"] = value;
            Change {
                text: new,
                before: Some(text[member.start..member.value.end].to_string()),
                after,
                previous: Some(text[member.value.clone()].to_string()),
                added: false,
            }
        }
        Spot::Absent { top: (top, close) } => {
            let after = format!("\"statusLine\": {{\"type\": \"command\", \"command\": {raw}}}");
            let new = match top.last() {
                Some(last) => {
                    let first = &top[0];
                    let line_start = text[..first.start].rfind('\n').map_or(0, |n| n + 1);
                    let indent = &text[line_start..first.start];
                    let indent = if indent.trim().is_empty() && !indent.is_empty() {
                        indent
                    } else {
                        "  "
                    };
                    let joint = if text[..first.start].contains('\n') {
                        format!(",\n{indent}")
                    } else {
                        ", ".to_string()
                    };
                    format!(
                        "{}{joint}{after}{}",
                        &text[..last.value.end],
                        &text[last.value.end..]
                    )
                }
                None => format!("{}\n  {after}\n{}", &text[..close], &text[close..]),
            };
            expected["statusLine"] = serde_json::json!({"type": "command", "command": value});
            Change {
                text: new,
                before: None,
                after,
                previous: None,
                added: true,
            }
        }
    };
    checked(&change.text, &expected)?;
    Ok(change)
}

/// `text` without its `statusLine`, checked like [`set_command`].
fn take_out(text: &str) -> Result<String, String> {
    let mut expected: Value = serde_json::from_str(text).map_err(|_| "it is not plain JSON")?;
    if let Some(map) = expected.as_object_mut() {
        map.remove("statusLine");
    }
    let new = without_status_line(text)?;
    checked(&new, &expected)?;
    Ok(new)
}

fn checked(text: &str, expected: &Value) -> Result<(), String> {
    let parsed: Value = serde_json::from_str(text).map_err(|_| "the change would not read back")?;
    if parsed != *expected {
        return Err("the change would not read back".to_string());
    }
    Ok(())
}

/// The tap for Wibble's folder `folder`.
pub(crate) fn tap_script(folder: &Path) -> String {
    let folder = folder.to_string_lossy().replace('\'', "'\\''");
    TAP_SCRIPT.replace("@FOLDER@", &folder)
}

/// Where the tap stands on this Mac.
pub(crate) fn tap_state(place: &Place) -> Tap {
    match fs::read_to_string(&place.tap) {
        Ok(text) if text == tap_script(&place.folder) => Tap::Ready,
        Ok(text) if text.lines().nth(1).is_some_and(|l| l.starts_with(MARK)) => Tap::Stale,
        Ok(_) => Tap::Foreign,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Tap::Missing,
        Err(_) => Tap::Foreign,
    }
}

/// Writes the tap (and Wibble's folder it writes in), through a temporary
/// file, executable. A file of that name that is not Wibble's stays.
pub(crate) fn write_tap(place: &Place) -> Result<(), String> {
    if tap_state(place) == Tap::Foreign {
        return Err(format!(
            "{} is not Wibble's, it stays as it is",
            place.tap.display()
        ));
    }
    fs::create_dir_all(&place.folder).map_err(|e| e.to_string())?;
    let parent = place.tap.parent().ok_or("the tap has no folder")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = parent.join(".statusline-tap.wibble-tmp");
    fs::write(&tmp, tap_script(&place.folder)).map_err(|e| e.to_string())?;
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755));
    fs::rename(&tmp, &place.tap).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

/// Writes the tap again when an older Wibble wrote it (or for another
/// folder): `true` when it did. Nothing happens without a tap of Wibble's.
pub(crate) fn upkeep(place: &Place) -> Result<bool, String> {
    if tap_state(place) != Tap::Stale {
        return Ok(false);
    }
    write_tap(place)?;
    Ok(true)
}

/// A file a tap left this long ago is not one it still writes.
const LEFT: std::time::Duration = std::time::Duration::from_secs(3600);

/// Takes away what taps left in Wibble's folder: Claude Code ends its
/// status line when the next one comes, sometimes before the tap cleaned
/// after itself.
pub(crate) fn sweep(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let part = name.starts_with("claude-") && name.contains(".json.");
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age >= LEFT));
        if (part || name.starts_with(".tap-in.")) && old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Every install written down: a list, or the one record an earlier
/// Wibble wrote for its single account.
fn read_records(folder: &Path) -> Vec<Record> {
    let Ok(text) = fs::read_to_string(folder.join(RECORD)) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<Record>>(&text)
        .or_else(|_| serde_json::from_str::<Record>(&text).map(|r| vec![r]))
        .unwrap_or_default()
}

/// The install written down for `settings`.
fn read_record(folder: &Path, settings: &Path) -> Option<Record> {
    read_records(folder)
        .into_iter()
        .find(|r| r.settings == settings)
}

fn write_records(folder: &Path, records: &[Record]) -> Result<(), String> {
    if records.is_empty() {
        return match fs::remove_file(folder.join(RECORD)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(records).map_err(|e| e.to_string())?;
    fs::write(folder.join(RECORD), text).map_err(|e| e.to_string())
}

/// Writes down `record`, in place of the one of the same settings file.
fn write_record(folder: &Path, record: &Record) -> Result<(), String> {
    let mut records = read_records(folder);
    records.retain(|r| r.settings != record.settings);
    records.push(record.clone());
    write_records(folder, &records)
}

/// Forgets the install of `settings`, the others kept.
fn remove_record(folder: &Path, settings: &Path) {
    let mut records = read_records(folder);
    let before = records.len();
    records.retain(|r| r.settings != settings);
    if records.len() != before {
        let _ = write_records(folder, &records);
    }
}

/// The settings text, `{}` for a file not there yet (and whether it was).
fn read_settings(settings: &Path) -> Result<(String, bool), String> {
    match fs::read_to_string(settings) {
        Ok(text) => Ok((text, false)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(("{}\n".to_string(), true)),
        Err(e) => Err(e.to_string()),
    }
}

/// Where a settings file stands for this copy: ready for the portable
/// line (with the change), connected, the old line, or not safe to change.
pub(crate) fn hook(settings: &Path, place: &Place) -> Hook {
    let file = settings.to_path_buf();
    let text = match read_settings(settings) {
        Ok((text, _)) => text,
        Err(why) => return Hook::Blocked { file, why },
    };
    let shared = shared(settings);
    let current = match locate(&text) {
        Err(why) => return Hook::Blocked { file, why },
        Ok(Spot::Absent { .. }) => None,
        Ok(Spot::Command { .. }) => current_command(&text),
    };
    if let Some(current) = &current {
        if unguard(current).is_some() {
            let ours = read_record(&place.folder, settings).is_some();
            return Hook::Connected {
                tap: tap_state(place),
                back: connected_back(current, settings, &place.folder),
                shared,
                ours,
                file,
            };
        }
        if let Some(script) = old_script(current) {
            let back = old_back(&script, settings, 0);
            let portable = back
                .command()
                .map(|c| format!("\"command\": {}", quoted(&guard(&c))));
            let ours = script.parent() == Some(place.folder.as_path());
            return Hook::Old {
                file,
                script,
                back,
                portable,
                shared,
                ours,
            };
        }
        if mentions_wibble(current) {
            return Hook::Blocked {
                file,
                why: "its status line calls Wibble's script in a way Wibble does not know"
                    .to_string(),
            };
        }
    }
    let line = guard(current.as_deref().unwrap_or(NOTHING));
    match set_command(&text, &quoted(&line)) {
        Ok(change) => Hook::Ready {
            file,
            before: change.before,
            after: change.after,
            shared,
        },
        Err(why) => Hook::Blocked { file, why },
    }
}

/// Writes `text` over `path`, following a link to the real file, through a
/// temporary file next to it, with the old file's permissions.
fn replace(path: &Path, text: &str) -> Result<(), String> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut tmp = real.clone().into_os_string();
    tmp.push(".wibble-tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    if let Ok(meta) = fs::metadata(&real) {
        let _ = fs::set_permissions(&tmp, meta.permissions());
    }
    fs::rename(&tmp, &real).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

fn backup_of(settings: &Path) -> PathBuf {
    let mut name = settings.as_os_str().to_owned();
    name.push(BACKUP_SUFFIX);
    PathBuf::from(name)
}

/// Refuses a shared file: Wibble never writes one.
fn not_shared(settings: &Path) -> Result<(), String> {
    match shared(settings) {
        Some(_) => Err("the file is shared with other machines, Wibble does not write it".into()),
        None => Ok(()),
    }
}

/// Connects a plain local file: the tap, what to undo, a copy of the file,
/// then the portable line around the command that was there.
pub(crate) fn connect(settings: &Path, place: &Place) -> Result<(), String> {
    not_shared(settings)?;
    let (text, created) = read_settings(settings)?;
    let current = current_command(&text);
    if current.as_deref().is_some_and(is_wibble) {
        return Err("its status line calls Wibble already".to_string());
    }
    let line = guard(current.as_deref().unwrap_or(NOTHING));
    let change = set_command(&text, &quoted(&line))?;
    write_tap(place)?;
    let record = Record {
        settings: settings.to_path_buf(),
        previous: change.previous.clone(),
        added: change.added,
        created,
    };
    write_record(&place.folder, &record)?;
    if !created {
        fs::copy(settings, backup_of(settings)).map_err(|e| e.to_string())?;
    } else if let Some(parent) = settings.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    replace(settings, &change.text)
}

/// Puts `back` in place of the status line of a plain file: the command,
/// or no status line (the file goes when Wibble made it and it is empty).
fn put_back(settings: &Path, text: &str, back: &Back, folder: &Path) -> Result<(), String> {
    match back {
        Back::Command(raw) => replace(settings, &set_command(text, raw)?.text),
        Back::Nothing => {
            let new = take_out(text)?;
            let empty = serde_json::from_str::<Value>(&new)
                .ok()
                .and_then(|v| v.as_object().map(|m| m.is_empty()))
                .unwrap_or(false);
            let created = read_record(folder, settings).is_some_and(|r| r.created);
            if empty && created {
                fs::remove_file(settings).map_err(|e| e.to_string())
            } else {
                replace(settings, &new)
            }
        }
        Back::Unknown => Err("nothing says what was there before".to_string()),
    }
}

/// Removes: in a plain file, the portable line gives way to the command
/// inside it (as it was written down when it is the same, or no status
/// line when Wibble added it); a shared file is left as it is, the line
/// running the command alone once the tap is gone. Then the tap (unless
/// another account's settings still have the line), the record and the
/// quotas written down go. The copy of the settings file stays.
pub(crate) fn disconnect(settings: &Path, place: &Place) -> Result<(), String> {
    let text = match fs::read_to_string(settings) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    if let Some(current) = text.as_deref().and_then(current_command) {
        // Read again now: a shared file may have changed (a pull) since
        // the page was drawn, the old line back in it.
        if old_script(&current).is_some() {
            return Err("its status line is an older one of Wibble's".to_string());
        }
        if let Some(text) = &text
            && shared(settings).is_none()
            && unguard(&current).is_some()
        {
            let back = connected_back(&current, settings, &place.folder);
            put_back(settings, text, &back, &place.folder)?;
        }
    }
    forget(place, settings);
    Ok(())
}

/// Turns the old line of a plain file into the command it replaced, or
/// into the portable line around that command. The old script and its
/// `previous.sh` go when they are this copy's; the record stays with the
/// portable line (it still says what was there before Wibble).
pub(crate) fn migrate(settings: &Path, place: &Place, target: Target) -> Result<(), String> {
    not_shared(settings)?;
    let text = fs::read_to_string(settings).map_err(|e| e.to_string())?;
    let current = current_command(&text).ok_or("its status line went")?;
    let script = old_script(&current).ok_or("its status line is not an older one of Wibble's")?;
    let back = old_back(&script, settings, 0);
    let ours = script.parent() == Some(place.folder.as_path());
    match target {
        Target::Original => {
            put_back(settings, &text, &back, &place.folder)?;
            if ours {
                forget(place, settings);
            }
        }
        Target::Portable => {
            let command = back.command().ok_or("nothing says what was there before")?;
            let change = set_command(&text, &quoted(&guard(&command)))?;
            write_tap(place)?;
            let kept = read_record(&place.folder, settings);
            if kept.is_none() {
                let record = Record {
                    settings: settings.to_path_buf(),
                    previous: match &back {
                        Back::Command(raw) => Some(raw.clone()),
                        _ => None,
                    },
                    added: back == Back::Nothing,
                    created: false,
                };
                write_record(&place.folder, &record)?;
            }
            let backup = backup_of(settings);
            if !backup.exists() {
                fs::copy(settings, &backup).map_err(|e| e.to_string())?;
            }
            replace(settings, &change.text)?;
            if ours {
                forget_old_script(place, settings);
            }
        }
    }
    Ok(())
}

/// Whether a settings file other than `settings` still has the portable line.
fn line_elsewhere(place: &Place, settings: &Path) -> bool {
    let this = fs::canonicalize(settings).unwrap_or_else(|_| settings.to_path_buf());
    place.others.iter().any(|other| {
        let real = fs::canonicalize(other).unwrap_or_else(|_| other.clone());
        real != this
            && fs::read_to_string(other)
                .ok()
                .and_then(|t| current_command(&t))
                .is_some_and(|c| unguard(&c).is_some())
    })
}

/// Whether `settings` or another account's settings file still runs this
/// copy's old script, `/bin/sh '<folder>/statusline.sh'`.
fn old_line_left(place: &Place, settings: &Path) -> bool {
    std::iter::once(settings)
        .chain(place.others.iter().map(PathBuf::as_path))
        .any(|file| {
            fs::read_to_string(file)
                .ok()
                .and_then(|t| current_command(&t))
                .and_then(|c| old_script(&c))
                .is_some_and(|script| script.parent() == Some(place.folder.as_path()))
        })
}

/// Deletes the old script and its `previous.sh`, unless a settings file
/// still runs them.
fn forget_old_script(place: &Place, settings: &Path) {
    if old_line_left(place, settings) {
        return;
    }
    let _ = fs::remove_file(place.folder.join(SCRIPT));
    let _ = fs::remove_file(place.folder.join(PREVIOUS));
}

/// Deletes the tap (unless another account still has the line), the old
/// script and its command (unless a settings file still runs it), this
/// account's record and quotas written down, and, with the tap, what a
/// tap cut short left behind. Another account's record and quotas stay.
fn forget(place: &Place, settings: &Path) {
    let tap_goes = !line_elsewhere(place, settings) && tap_state(place) != Tap::Foreign;
    if tap_goes {
        let _ = fs::remove_file(&place.tap);
    }
    forget_old_script(place, settings);
    let folder = &place.folder;
    remove_record(folder, settings);
    // The tap names its file after the configuration folder's basename.
    let mine = settings
        .parent()
        .and_then(Path::file_name)
        .map(|name| format!("claude-{}.json", name.to_string_lossy()));
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let quotas = mine
                .as_deref()
                .is_some_and(|mine| name == mine || name.starts_with(&format!("{mine}.")));
            if quotas || (tap_goes && name.starts_with(".tap-in.")) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = "{ \"$HOME/.local/share/wibble/statusline-tap\" 2>/dev/null || cat; } | ( ";

    #[test]
    fn the_line_keeps_the_command_whole_and_names_no_path_of_this_mac() {
        assert_eq!(GUARD_HEAD, LINE);
        assert_eq!(guard("bash ~/bar.sh"), format!("{LINE}bash ~/bar.sh )"));
        assert_eq!(guard("a # b"), format!("{LINE}a # b\n)"));
        assert_eq!(guard("  "), format!("{LINE}: )"));
        for nasty in [
            "bash ~/bar.sh",
            "echo ')' \"$(printf '%s' ')')\"; exit 0",
            "cat <<'EOF'\nline )\nEOF",
            "echo a \\",
            "echo trailing ",
            "x &",
            "echo a\n",
            "for d in \"$HOME/x\" /home/*/y; do [ -x \"$d/s\" ] && exec \"$d/s\"; done",
        ] {
            assert_eq!(unguard(&guard(nasty)), Some(nasty), "{nasty:?}");
        }
        assert_eq!(unguard("bash ~/bar.sh"), None);
        assert!(!guard("x").contains("/Users/"));
    }

    #[test]
    fn a_command_in_place_changes_only_that_line_and_comes_back() {
        let text = "{\n  \"model\": \"opus\",\n  \"statusLine\": {\n    \"type\": \"command\",\n    \"command\": \"bash ~/bar.sh\",\n    \"refreshInterval\": 2\n  },\n  \"theme\": \"dark\"\n}\n";
        let line = quoted(&guard("bash ~/bar.sh"));
        let change = set_command(text, &line).unwrap();
        assert_eq!(
            change.before.as_deref(),
            Some("\"command\": \"bash ~/bar.sh\"")
        );
        assert_eq!(change.after, format!("\"command\": {line}"));
        assert_eq!(change.previous.as_deref(), Some("\"bash ~/bar.sh\""));
        assert_eq!(change.text, text.replace("\"bash ~/bar.sh\"", &line));
        let back = set_command(&change.text, "\"bash ~/bar.sh\"").unwrap();
        assert_eq!(back.text, text);
    }

    #[test]
    fn a_missing_status_line_is_added_last_and_taken_out_again() {
        let text = "{\n  \"model\": \"opus\",\n  \"hooks\": {\"Stop\": []}\n}\n";
        let change = set_command(text, "\":\"").unwrap();
        assert_eq!(change.before, None);
        assert!(change.added);
        assert!(
            change
                .text
                .contains("]},\n  \"statusLine\": {\"type\": \"command\", \"command\": ")
        );
        assert_eq!(take_out(&change.text).unwrap(), text);
        let empty = set_command("{}\n", "\":\"").unwrap();
        assert!(serde_json::from_str::<Value>(&empty.text).is_ok());
        assert_eq!(take_out(&empty.text).unwrap(), "{}\n");
        let compact = r#"{"statusLine":{"command" : "x"}}"#;
        let change = set_command(compact, "\"y\"").unwrap();
        assert_eq!(change.text, r#"{"statusLine":{"command" : "y"}}"#);
        let flat = set_command("{\"a\": 1}", "\":\"").unwrap();
        assert!(flat.text.starts_with("{\"a\": 1, \"statusLine\""));
    }

    #[test]
    fn odd_files_are_left_alone() {
        assert!(set_command("not json", "\"x\"").is_err());
        assert!(set_command("{\"statusLine\": 3}", "\"x\"").is_err());
        assert!(set_command("{\"statusLine\": {\"type\": \"command\"}}", "\"x\"").is_err());
        assert_eq!(
            old_script("/bin/sh '/private/tmp/gone/agents/statusline.sh'"),
            Some(PathBuf::from("/private/tmp/gone/agents/statusline.sh"))
        );
        assert_eq!(old_script("bash ~/.claude/agents/statusline.sh"), None);
        assert_eq!(old_script("/bin/sh '/a/agents/statusline.sh' x'"), None);
        assert_eq!(old_script("/bin/sh '/a/other/statusline.sh'"), None);
        assert!(mentions_wibble(
            "x; ~/.local/share/wibble/statusline-tap | y"
        ));
        assert!(!mentions_wibble("bash ~/.claude/agents/statusline.sh"));
    }

    #[test]
    fn strings_with_braces_and_escapes_do_not_confuse_the_reader() {
        let text = r#"{"a": "}{\"", "statusLine": {"command": "echo \"}\" {", "type": "command"}, "b": [1, {"c": "]"}]}"#;
        let change = set_command(text, "\"x\"").unwrap();
        assert_eq!(
            change.before.as_deref(),
            Some(r#""command": "echo \"}\" {""#)
        );
        let back: Value = serde_json::from_str(&change.text).unwrap();
        assert_eq!(back["b"][1]["c"], "]");
    }

    #[test]
    fn the_tap_names_its_folder_once_and_nothing_else_of_this_mac() {
        let tap = tap_script(Path::new(
            "/Users/me/Library/Application Support/Wibble/agents",
        ));
        assert!(tap.starts_with("#!/bin/sh\n# Written by Wibble"));
        assert!(tap.contains("folder='/Users/me/Library/Application Support/Wibble/agents'\n"));
        assert_eq!(tap.matches("/Users/").count(), 1);
        assert!(!tap.contains("plutil"));
        assert!(!tap.contains('\u{2014}'));
        assert!(
            !tap.contains("$$"),
            "temporary files from mktemp, not the PID"
        );
        assert!(tap_script(Path::new("/a/it's")).contains("folder='/a/it'\\''s'\n"));
    }
}
