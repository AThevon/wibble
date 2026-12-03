//! The coding assistant's command-line tool, run as it is installed:
//! Claude Code (`claude -p`). Wibble never reads or touches its login: the
//! tool signs in as it always does. It is given its model (`--model`, an
//! alias), and asked the user's plan (`claude auth status --json`, of
//! which only `subscriptionType` and `loggedIn` are read) for Auto to
//! pick one, and for the accounts of this Mac to be told apart.
//!
//! It runs in a neutral folder (Wibble's support folder, `brain/`), with
//! the prompt on stdin, and with the flags that keep it from using tools,
//! files or servers of its own (see `claude_args`): none at all, or with
//! "Search the web" on, its web search alone (`WebSearch`, never
//! `WebFetch`), at most [`engine::MOST_SEARCHES`] a question, the run
//! stopped at the one after. Codex is not offered:
//! `codex exec` has no way to turn its tools off, so it could read the
//! user's files whatever the sandbox. A GUI app
//! has a short `PATH`, so the tools are looked for where their installers
//! put them, then through a login shell, with a time limit.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value as Json;

use super::engine::{self, Engine, Request, Stop, TIME_LIMIT};
use super::model::{self, Model, Plan, Status};
use super::process;

/// Which tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Claude,
}

impl Tool {
    pub fn binary(self) -> &'static str {
        match self {
            Tool::Claude => "claude",
        }
    }
}

/// The folders installers put the tools in, under `home`, in the order
/// they are looked in: nvm's Node versions last.
pub fn places(home: &Path) -> Vec<PathBuf> {
    let mut places = vec![
        home.join(".local/bin"),
        home.join(".claude/local"),
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
        home.join(".npm-global/bin"),
        home.join(".bun/bin"),
        home.join(".volta/bin"),
    ];
    places.extend(node_versions(&home.join(".nvm/versions/node")));
    places
}

/// The `bin` folders of the Node versions nvm installed under `root`
/// (`v20.11.0/bin`...), the newest first. nvm sets its `PATH` in
/// `.zshrc`, which the login shell asked last (`-l`) does not read.
pub fn node_versions(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut versions: Vec<(Vec<u64>, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let numbers = name
                .strip_prefix('v')?
                .split('.')
                .map(|part| part.parse::<u64>().ok())
                .collect::<Option<Vec<_>>>()?;
            Some((numbers, entry.path().join("bin")))
        })
        .collect();
    versions.sort_by(|a, b| b.0.cmp(&a.0));
    versions.into_iter().map(|(_, bin)| bin).collect()
}

/// The first of `places` holding an executable `name`.
pub fn find_in(places: &[PathBuf], name: &str) -> Option<PathBuf> {
    places
        .iter()
        .map(|dir| dir.join(name))
        .find(|path| is_executable(path))
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// How long the login shell may take to say where a tool is.
const SHELL_LIMIT: Duration = Duration::from_secs(4);
/// How long `claude --help` may take.
const HELP_LIMIT: Duration = Duration::from_secs(10);
/// How long `claude auth status --json` may take, and the most of what it
/// prints that is read.
const AUTH_LIMIT: Duration = Duration::from_secs(10);
const AUTH_KEPT: usize = 16 * 1024;

/// How Claude Code can be kept apart from the user's own customizations
/// (hooks, plugins, MCP servers, CLAUDE.md, skills), from its `--help`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Isolation {
    /// `--safe-mode`: all of them off, its login kept.
    SafeMode,
    /// An older one: no settings file read (`--setting-sources ""`), and
    /// hooks off (`--settings '{"disableAllHooks":true}'`).
    NoSettings,
    /// Neither: it would run with them, so it is not used.
    Unsure,
}

/// What `claude --help` says it can do.
pub fn isolation_of(help: &str) -> Isolation {
    let has = |flag: &str| {
        help.split(|c: char| c.is_whitespace() || c == ',')
            .any(|word| word == flag)
    };
    if has("--safe-mode") {
        Isolation::SafeMode
    } else if has("--setting-sources") && has("--settings") {
        Isolation::NoSettings
    } else {
        Isolation::Unsure
    }
}

/// Whether `claude --help` lists the `auth` command (`claude auth status`
/// says the plan): a line of it whose first word is `auth`. An older CLI
/// without it would take `auth status` for a question.
pub fn auth_of(help: &str) -> bool {
    help.lines().any(|line| {
        line.split(|c: char| c.is_whitespace() || c == '|' || c == '[')
            .find(|word| !word.is_empty())
            == Some("auth")
    })
}

/// A tool found, how it can be kept apart, and whether it can say the
/// user's plan (`auth`, see [`auth_of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub isolation: Isolation,
    pub auth: bool,
}

/// Asks `program --help` (read only: no prompt, no login) how it can be
/// kept apart, and whether it has `auth`. Run without the
/// `CLAUDE_CONFIG_DIR`, the key or the token the app may have been
/// started with, as every run of it is. Blocking.
pub fn probe(program: &Path) -> (Isolation, bool) {
    let mut help = String::new();
    let path = path_for(program);
    let ended = process::run(
        program,
        &["--help".to_string()],
        "",
        None,
        &[
            ("PATH", Some(&path)),
            (CONFIG_DIR, None),
            (SIGN_IN[0], None),
            (SIGN_IN[1], None),
            (SIGN_IN[2], None),
        ],
        HELP_LIMIT,
        &process::Stop::default(),
        &mut |line| {
            help.push_str(line);
            help.push('\n');
        },
    );
    match ended {
        Ok(ended) if ended.ok => (isolation_of(&help), auth_of(&help)),
        _ => (Isolation::Unsure, false),
    }
}

/// Where `tool` is and how it can be kept apart (see `locate`). Blocking:
/// call it on a thread.
pub fn find(tool: Tool, shell: bool) -> Option<Found> {
    let path = locate(tool, shell)?;
    let (isolation, auth) = probe(&path);
    Some(Found {
        path,
        isolation,
        auth,
    })
}

/// Where `tool` is: the usual places first, then the user's login shell
/// (`$SHELL -lc 'command -v <tool>'`), unless `shell` is false. Blocking.
pub fn locate(tool: Tool, shell: bool) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    if let Some(found) = find_in(&places(&home), tool.binary()) {
        return Some(found);
    }
    if !shell {
        return None;
    }
    let login = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
    let mut said = String::new();
    let script = format!("command -v {}", tool.binary());
    let ended = process::run(
        Path::new(&login),
        &["-lc".to_string(), script],
        "",
        None,
        &[],
        SHELL_LIMIT,
        &process::Stop::default(),
        &mut |line| {
            if said.is_empty() && line.starts_with('/') {
                said = line.trim().to_string();
            }
        },
    )
    .ok()?;
    let path = PathBuf::from(said);
    (ended.ok && is_executable(&path)).then_some(path)
}

/// The `PATH` the tool runs with: its own folder first (a Node script
/// finds `node` beside it), then the usual places and the system's.
pub fn path_for(program: &Path) -> String {
    let mut dirs: Vec<String> = Vec::new();
    if let Some(dir) = program.parent() {
        dirs.push(dir.display().to_string());
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        dirs.extend(places(&home).iter().map(|d| d.display().to_string()));
    }
    dirs.extend(["/usr/bin", "/bin", "/usr/sbin", "/sbin"].map(String::from));
    dirs.dedup();
    dirs.join(":")
}

/// The flags that keep it apart from the user's own customizations;
/// `None` when nothing does.
pub fn apart(isolation: Isolation) -> Option<&'static [&'static str]> {
    match isolation {
        Isolation::SafeMode => Some(&["--safe-mode"]),
        Isolation::NoSettings => Some(&[
            "--setting-sources",
            "",
            "--settings",
            r#"{"disableAllHooks":true}"#,
        ]),
        Isolation::Unsure => None,
    }
}

/// Claude Code's arguments: print mode, streaming JSON, none of the
/// user's customizations (`--safe-mode`, or for an older one no settings
/// file and no hook), no tools at all (`--tools ""`), or with `search`
/// its web search alone, allowed without a question (`--tools
/// "WebSearch"` and `--allowedTools WebSearch`: `dontAsk` refuses any
/// tool not allowed beforehand; never `WebFetch`), no MCP server
/// (`--strict-mcp-config` with none given), nothing that asks
/// (`--permission-mode dontAsk`), no slash commands, no session kept on
/// disk, the model given (an alias, `--model`, never the user's own
/// default) and Wibble's own system prompt in place of the coding one.
/// The prompt goes on stdin. `None` when it cannot be kept apart.
pub fn claude_args(
    system: &str,
    isolation: Isolation,
    model: Model,
    search: bool,
) -> Option<Vec<String>> {
    let apart = apart(isolation)?;
    let tools: &[&str] = if search {
        &["--tools", SEARCH_TOOL, "--allowedTools", SEARCH_TOOL]
    } else {
        &["--tools", ""]
    };
    let mut rest: Vec<&str> = vec![
        "--model",
        model.alias(),
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
    ];
    rest.extend(tools);
    rest.extend([
        "--strict-mcp-config",
        "--permission-mode",
        "dontAsk",
        "--disable-slash-commands",
        "--no-session-persistence",
        "--system-prompt",
        system,
    ]);
    Some(
        ["-p"]
            .iter()
            .chain(apart)
            .chain(rest.iter())
            .map(|s| s.to_string())
            .collect(),
    )
}

/// Claude Code's web search tool: it searches, it never opens a page.
pub const SEARCH_TOOL: &str = "WebSearch";

/// The variable that names Claude Code's config folder.
pub const CONFIG_DIR: &str = "CLAUDE_CONFIG_DIR";

/// The variables that sign Claude Code in by themselves, whatever its
/// config folder: a key, a token. One the app was started with (from a
/// terminal, say) would answer for every account of the list.
pub const SIGN_IN: [&str; 3] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "CLAUDE_CODE_OAUTH_TOKEN",
];

/// What the CLI's environment gets over the app's: its `PATH`, its auto
/// memory off (`CLAUDE_CODE_DISABLE_AUTO_MEMORY`), so nothing of a
/// question is written down by it, and its account. A folder chosen is
/// named in `CLAUDE_CONFIG_DIR`; the default account (`None`) runs with
/// that variable taken out (a name with no value), whatever the app was
/// started with: Claude Code keys its sign-in on whether the variable is
/// set, so naming `~/.claude` in it is not the default account. A key or
/// a token the app was started with ([`SIGN_IN`]) is taken out too: the
/// account is the one chosen, not the one of the shell that opened the
/// app. The folder is only named: Wibble never reads what is in it.
pub fn claude_env(program: &Path, config: Option<&Path>) -> Vec<(&'static str, Option<String>)> {
    let mut env = vec![
        ("PATH", Some(path_for(program))),
        ("CLAUDE_CODE_DISABLE_AUTO_MEMORY", Some("1".to_string())),
        (CONFIG_DIR, config.map(|dir| dir.display().to_string())),
    ];
    env.extend(SIGN_IN.map(|name| (name, None)));
    env
}

/// `env` as [`process::run`] takes it.
pub fn borrowed<'a>(env: &'a [(&'static str, Option<String>)]) -> Vec<(&'a str, Option<&'a str>)> {
    env.iter().map(|(k, v)| (*k, v.as_deref())).collect()
}

/// The user's Claude plan, as `claude auth status --json` says it: the
/// plan of [`read_status`].
pub fn read_plan(program: &Path, config: Option<&Path>, dir: &Path) -> Option<Plan> {
    read_status(program, config, dir, &process::Stop::default()).map(|status| status.plan)
}

/// What `claude auth status --json` says of the account `config` (the
/// default one for `None`), run as the questions are (`program`, the same
/// environment, in the neutral folder `dir`), within [`AUTH_LIMIT`] and
/// until `stop` is pulled. Only its `loggedIn` and `subscriptionType` are
/// read ([`model::status_of`]): what it prints is never kept, logged or
/// shown, and its stderr is left as it is. It ends on an error for an
/// account signed out, and still says so: an error is an answer when what
/// it printed says `loggedIn` is false, and only then. `None` when it did
/// not answer (it could not be run, failed otherwise, was stopped or took
/// too long), which is not something it said: read again soon. Blocking:
/// on a thread.
pub fn read_status(
    program: &Path,
    config: Option<&Path>,
    dir: &Path,
    stop: &process::Stop,
) -> Option<Status> {
    let _ = std::fs::create_dir_all(dir);
    let env = claude_env(program, config);
    let env = borrowed(&env);
    let mut printed = String::new();
    let ended = process::run(
        program,
        &["auth", "status", "--json"].map(String::from),
        "",
        Some(dir),
        &env,
        AUTH_LIMIT,
        stop,
        &mut |line| {
            if printed.len() + line.len() < AUTH_KEPT {
                printed.push_str(line);
                printed.push('\n');
            }
        },
    );
    let ended = ended.ok()?;
    if ended.timed_out || ended.stopped || ended.cut {
        return None;
    }
    let status = model::status_of(&printed);
    (ended.ok || status.signed_in == Some(false)).then_some(status)
}

/// What Claude Code's `stream-json` lines add up to.
#[derive(Debug, Default)]
pub struct ClaudeStream {
    /// The answer so far, from the text deltas.
    pub text: String,
    /// The final result, or the error it ended on.
    result: Option<Result<String, String>>,
    /// The last whole assistant message's text.
    message: String,
    /// The answer went past `engine::MAX_ANSWER`, or its stream did.
    pub cut: bool,
    /// The web searches it started, by tool use id, with their words once
    /// known.
    searches: Vec<(String, Option<String>)>,
    /// Words of searches known since [`take_searching`](Self::take_searching).
    searching: Vec<String>,
    /// A tool was used since the last text: the next text starts a
    /// paragraph of its own.
    after_tool: bool,
}

impl ClaudeStream {
    /// How many web searches it started.
    pub fn searches(&self) -> usize {
        self.searches.len()
    }

    /// The words of the searches it started since asked last.
    pub fn take_searching(&mut self) -> Vec<String> {
        std::mem::take(&mut self.searching)
    }

    /// A search started (`id`, its words if known yet). Unknown shapes
    /// are let go: a block without an id counts by its words alone.
    fn search(&mut self, id: Option<&str>, words: Option<&str>) {
        let words = words.map(str::trim).filter(|w| !w.is_empty());
        let id = id
            .map(str::to_string)
            .or_else(|| words.map(|w| format!("?{w}")));
        let Some(id) = id else {
            return;
        };
        match self.searches.iter_mut().find(|(seen, _)| *seen == id) {
            Some((_, known)) => {
                if known.is_none()
                    && let Some(words) = words
                {
                    *known = Some(words.to_string());
                    self.searching.push(words.to_string());
                }
            }
            None => {
                self.searches.push((id, words.map(str::to_string)));
                if let Some(words) = words {
                    self.searching.push(words.to_string());
                }
            }
        }
    }

    /// What the answer is so far, the last whole message first.
    fn best(&self) -> String {
        if self.text.trim().is_empty() {
            self.message.clone()
        } else {
            self.text.clone()
        }
    }

    /// One line; true when the answer grew.
    pub fn line(&mut self, line: &str) -> bool {
        let Ok(event) = serde_json::from_str::<Json>(line.trim()) else {
            return false;
        };
        match event["type"].as_str() {
            Some("stream_event") => {
                let inner = &event["event"];
                if inner["type"] == "content_block_start" {
                    let block = &inner["content_block"];
                    match block["type"].as_str() {
                        Some("tool_use") | Some("server_tool_use") => {
                            self.after_tool = true;
                            if block["name"] == SEARCH_TOOL {
                                self.search(block["id"].as_str(), block["input"]["query"].as_str());
                            }
                        }
                        Some("text") if self.after_tool && !self.text.trim().is_empty() => {
                            self.after_tool = false;
                            self.cut |= !engine::grow(&mut self.text, "\n\n");
                        }
                        _ => {}
                    }
                    return false;
                }
                if inner["type"] == "content_block_delta" && inner["delta"]["type"] == "text_delta"
                {
                    let piece = inner["delta"]["text"].as_str().unwrap_or_default();
                    if self.cut || piece.is_empty() {
                        return false;
                    }
                    self.cut = !engine::grow(&mut self.text, piece);
                    return true;
                }
            }
            Some("assistant") => {
                for block in event["message"]["content"].as_array().into_iter().flatten() {
                    if block["type"] == "tool_use" && block["name"] == SEARCH_TOOL {
                        self.search(block["id"].as_str(), block["input"]["query"].as_str());
                    }
                }
                let text: String = event["message"]["content"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|block| block["type"] == "text")
                    .filter_map(|block| block["text"].as_str())
                    .collect();
                if !text.is_empty() {
                    let (text, cut) = engine::clip(&text);
                    self.message = text;
                    self.cut |= cut;
                }
            }
            Some("result") => {
                let (said, cut) = engine::clip(event["result"].as_str().unwrap_or_default());
                self.cut |= cut;
                let failed = event["is_error"].as_bool().unwrap_or(false)
                    || event["subtype"].as_str().is_some_and(|s| s != "success");
                self.result = Some(if failed {
                    Err(if said.is_empty() {
                        event["subtype"].as_str().unwrap_or("error").to_string()
                    } else {
                        said
                    })
                } else {
                    Ok(said)
                });
            }
            _ => {}
        }
        false
    }

    pub fn finish(self, stderr: &str) -> Result<String, String> {
        // Without its result line, the stream stopped before its end.
        let ended = self.result.is_some();
        let text = match self.result {
            Some(Err(why)) => return Err(why),
            Some(Ok(text)) if !text.trim().is_empty() => text,
            _ if !self.message.is_empty() => self.message,
            _ if !self.text.is_empty() => self.text,
            _ if !stderr.is_empty() => return Err(stderr.to_string()),
            _ => return Err(super::trouble::SILENT.to_string()),
        };
        if self.cut || !ended {
            Ok(text + engine::CUT)
        } else {
            Ok(text)
        }
    }
}

/// Claude Code's CLI as an engine.
pub struct Cli {
    pub program: PathBuf,
    pub isolation: Isolation,
    pub model: Model,
    /// Its `CLAUDE_CONFIG_DIR`; `None`: the default account, run without
    /// that variable.
    pub config: Option<PathBuf>,
    /// The neutral folder it runs in.
    pub dir: PathBuf,
    /// It may search the web ("Search the web" on): for answers only.
    pub search: bool,
}

impl Engine for Cli {
    fn run(
        &self,
        request: &Request,
        partial: &mut dyn FnMut(&str),
        stop: &Stop,
    ) -> Result<String, String> {
        self.run_searching(request, partial, &mut |_| {}, stop)
    }

    fn run_searching(
        &self,
        request: &Request,
        partial: &mut dyn FnMut(&str),
        searching: &mut dyn FnMut(&str),
        stop: &Stop,
    ) -> Result<String, String> {
        // Never run with the user's hooks, plugins or CLAUDE.md.
        let Some(args) = claude_args(&request.system, self.isolation, self.model, self.search)
        else {
            return Err("Claude Code cannot run apart from your own settings".to_string());
        };
        let _ = std::fs::create_dir_all(&self.dir);
        let env = claude_env(&self.program, self.config.as_deref());
        let env = borrowed(&env);
        let mut stream = ClaudeStream::default();
        let mut capped = false;
        let ended = process::run(
            &self.program,
            &args,
            &request.as_prompt(),
            Some(self.dir.as_path()),
            &env,
            TIME_LIMIT,
            stop,
            &mut |line| {
                if capped {
                    return;
                }
                if stream.line(line) {
                    partial(&stream.text);
                }
                for words in stream.take_searching() {
                    searching(&words);
                }
                // One search past the most: stopped before it runs.
                if stream.searches() > engine::MOST_SEARCHES {
                    capped = true;
                    stop.stop();
                }
            },
        )?;
        if capped {
            let kept = stream.best();
            return if kept.trim().is_empty() {
                Err(engine::CAPPED_SILENT.to_string())
            } else {
                Ok(kept + engine::CAPPED)
            };
        }
        if ended.timed_out {
            return Err("it took too long".to_string());
        }
        if ended.stopped {
            return Err("stopped".to_string());
        }
        stream.cut |= ended.cut;
        stream.finish(&super::openai::scrub(&ended.stderr, None))
    }
}
