//! Ollama, the app a local model runs in: whether it is on this Mac,
//! whether it runs, whether it holds the model, and the model's download.
//!
//! Wibble never installs or starts anything by itself. It looks: for the
//! app and the command where their installers put them (names only, no
//! file is opened), then asks the server on this Mac which models it
//! holds (`GET /api/tags`, two seconds at most). The download of a model
//! (`POST /api/pull`) starts only at the user's click, reports as it goes
//! and stops when asked; Ollama keeps what came, so it carries on later.
//!
//! Everything goes through the Mac's own `curl` to `http://localhost`
//! only, never another machine, not even a proxy the app was started
//! with: see [`local`] and [`curl_args`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value as Json, json};

use super::engine::Stop;
use super::openai;
use super::process;

/// Ollama's server on this Mac.
pub const BASE: &str = "http://localhost:11434";
/// Where Ollama is downloaded from: opened in the browser at a click.
pub const DOWNLOAD: &str = "https://ollama.com/download";

/// How long the server may take to list its models.
const TAGS_LIMIT: Duration = Duration::from_secs(2);
/// How long a model may take to come.
const PULL_LIMIT: Duration = Duration::from_secs(6 * 60 * 60);

/// Where Ollama stands on this Mac, for the model wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Neither its app nor its command is on this Mac.
    Absent,
    /// Installed, its server not answering; `app`: the app is there to be
    /// opened (else only the command, started from a terminal).
    Closed { app: bool },
    /// It runs, without the model.
    NoModel,
    /// It runs and holds the model.
    Ready,
}

/// What is installed of Ollama.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Installed {
    /// The app, where it is.
    pub app: Option<PathBuf>,
    /// The command alone is there.
    pub command: bool,
}

impl Installed {
    pub fn any(&self) -> bool {
        self.app.is_some() || self.command
    }
}

/// Where the app may be: the Mac's Applications and the user's own.
pub fn app_places(home: Option<&Path>) -> Vec<PathBuf> {
    let mut places = vec![PathBuf::from("/Applications/Ollama.app")];
    if let Some(home) = home {
        places.push(home.join("Applications/Ollama.app"));
    }
    places
}

/// Where its command may be: Homebrew's folders, the system's, the user's.
pub fn command_places(home: Option<&Path>) -> Vec<PathBuf> {
    let mut places = vec![
        PathBuf::from("/opt/homebrew/bin/ollama"),
        PathBuf::from("/usr/local/bin/ollama"),
    ];
    if let Some(home) = home {
        places.push(home.join(".local/bin/ollama"));
    }
    places
}

/// What is installed among `apps` and `commands`: names looked at, never
/// opened or run. Cheap: a few file lookups.
pub fn installed_in(apps: &[PathBuf], commands: &[PathBuf]) -> Installed {
    Installed {
        app: apps.iter().find(|path| path.is_dir()).cloned(),
        command: commands.iter().any(|path| path.is_file()),
    }
}

/// What is installed on this Mac, for the user whose home is `home`.
pub fn installed(home: Option<&Path>) -> Installed {
    installed_in(&app_places(home), &command_places(home))
}

/// Whether `base` is a server of this Mac asked in plain HTTP: the only
/// kind asked here.
fn local(base: &str) -> bool {
    openai::check(base).is_ok_and(|checked| checked.local && !checked.https)
}

/// The name Ollama lists `model` under: with its tag, `latest` when none
/// is written.
fn tagged(model: &str) -> String {
    let model = model.trim().to_ascii_lowercase();
    // A tag follows the last colon after the last slash (a registry's
    // port is before it).
    let name = model.rsplit('/').next().unwrap_or(&model);
    if name.contains(':') {
        model
    } else {
        format!("{model}:latest")
    }
}

/// Whether the server's list of models (`tags`, the body of
/// `/api/tags`) holds `model`; `None` when it is not such a list. Pure.
pub fn holds(tags: &str, model: &str) -> Option<bool> {
    let json: Json = serde_json::from_str(tags.trim()).ok()?;
    let models = json.get("models")?.as_array()?;
    let wanted = tagged(model);
    Some(models.iter().any(|entry| {
        ["name", "model"]
            .iter()
            .filter_map(|key| entry[*key].as_str())
            .any(|name| tagged(name) == wanted)
    }))
}

/// How many of the models held are named to the user, and how long a
/// name may be.
const NAMED: usize = 4;
const NAME_MAX: usize = 40;

/// The models the server's list (`tags`) names, as the user would write
/// them (`:latest` left out), the first few; empty when it is not such a
/// list. Pure.
pub fn names(tags: &str) -> Vec<String> {
    let Ok(json) = serde_json::from_str::<Json>(tags.trim()) else {
        return Vec::new();
    };
    let Some(models) = json.get("models").and_then(Json::as_array) else {
        return Vec::new();
    };
    models
        .iter()
        .filter_map(|entry| entry["name"].as_str().or_else(|| entry["model"].as_str()))
        .map(|name| name.trim().trim_end_matches(":latest"))
        // A name is shown as it is: only plain ones.
        .filter(|name| {
            !name.is_empty()
                && name.chars().count() <= NAME_MAX
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-:/".contains(c))
        })
        .take(NAMED)
        .map(str::to_string)
        .collect()
}

/// curl's arguments for a request to this Mac, its address and body on
/// its standard input, stopped after `limit`.
fn curl_args(limit: Duration, more: &[&str]) -> Vec<String> {
    let limit = limit.as_secs().max(1).to_string();
    let mut args: Vec<String> = [
        // No ~/.curlrc: only what is written here, to this Mac only.
        "-q",
        // Nor a proxy of the environment (`http_proxy`, `ALL_PROXY`):
        // what is asked of this Mac never goes by another machine.
        "--noproxy",
        "*",
        "--proto",
        "=http",
        "--proto-redir",
        "=http",
        "--globoff",
        "--silent",
        "--show-error",
        "--max-time",
        &limit,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    args.extend(more.iter().map(|s| s.to_string()));
    args.extend(["--config".to_string(), "-".to_string()]);
    args
}

/// The models the server at `base` holds, as it lists them; an error
/// when it does not answer. Blocking, two seconds at most.
pub fn tags(base: &str, curl: &Path) -> Result<String, String> {
    if !local(base) {
        return Err("not a server of this Mac".to_string());
    }
    let url = format!("{}/api/tags", base.trim().trim_end_matches('/'));
    let mut body = String::new();
    let ended = process::run(
        curl,
        &curl_args(TAGS_LIMIT, &["--connect-timeout", "1", "--fail"]),
        &format!("url = \"{url}\"\n"),
        None,
        &[],
        TAGS_LIMIT + Duration::from_secs(1),
        &process::Stop::default(),
        &mut |line| {
            body.push_str(line);
            body.push('\n');
        },
    )?;
    if ended.ok {
        Ok(body)
    } else {
        Err(ended.stderr)
    }
}

/// Where Ollama stands for `model`, and the models it holds: its server
/// at `base` asked first, what is `installed` telling the rest when it
/// does not answer (or is not Ollama's). Blocking: call it on a thread.
pub fn look(base: &str, model: &str, installed: &Installed, curl: &Path) -> (State, Vec<String>) {
    let tags = tags(base, curl).ok();
    match tags.as_deref().and_then(|tags| holds(tags, model)) {
        Some(true) => (State::Ready, names(tags.as_deref().unwrap_or_default())),
        Some(false) => (State::NoModel, names(tags.as_deref().unwrap_or_default())),
        None if installed.any() => (
            State::Closed {
                app: installed.app.is_some(),
            },
            Vec::new(),
        ),
        None => (State::Absent, Vec::new()),
    }
}

/// Where Ollama stands for `model`: see [`look`].
#[cfg(test)]
pub fn state(base: &str, model: &str, installed: &Installed, curl: &Path) -> State {
    look(base, model, installed, curl).0
}

/// How far a download is, in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
    /// Its files came: Ollama checks and files them, which takes from a
    /// few seconds to a minute or more.
    pub checking: bool,
}

impl Progress {
    /// Out of a hundred; `None` before any size is known.
    pub fn percent(self) -> Option<u8> {
        (self.total > 0).then(|| (self.done.min(self.total) * 100 / self.total) as u8)
    }
}

/// What Ollama says as a model comes, added up: a model is several files,
/// each reported apart.
#[derive(Debug, Default)]
pub struct Pulling {
    /// Each file by its digest: what came, of how much.
    files: BTreeMap<String, (u64, u64)>,
    /// Its files came, and Ollama says it does something else than
    /// fetching (checking them, writing its list).
    checking: bool,
    /// Its last line said it is all there.
    pub done: bool,
    /// What it said went wrong.
    pub error: Option<String>,
}

impl Pulling {
    /// One line of the server's answer; the progress when it moved.
    pub fn line(&mut self, line: &str) -> Option<Progress> {
        let json: Json = serde_json::from_str(line.trim()).ok()?;
        if let Some(error) = json.get("error") {
            let said = error
                .as_str()
                .or_else(|| error["message"].as_str())
                .unwrap_or("the download failed");
            self.error = Some(said.chars().take(200).collect());
            return None;
        }
        let status = json["status"].as_str().unwrap_or_default();
        if status == "success" {
            self.done = true;
        }
        let before = self.progress();
        match (json["digest"].as_str(), json["total"].as_u64()) {
            (Some(digest), Some(total)) => {
                let done = json["completed"].as_u64().unwrap_or(0).min(total);
                self.files.insert(digest.to_string(), (done, total));
                // Another file after all: it is fetching again.
                self.checking = false;
            }
            // "verifying sha256 digest", "writing manifest": after the
            // files, not before them ("pulling manifest").
            // Its last line changes nothing of what shows.
            _ if self.done => {}
            _ => {
                self.checking =
                    !self.files.is_empty() && !status.is_empty() && !status.starts_with("pulling");
            }
        }
        let now = self.progress();
        (now != before).then_some(now)
    }

    pub fn progress(&self) -> Progress {
        let mut progress = Progress {
            checking: self.checking,
            ..Progress::default()
        };
        for (done, total) in self.files.values() {
            progress.done = progress.done.saturating_add(*done);
            progress.total = progress.total.saturating_add(*total);
        }
        progress
    }
}

/// Asks the server at `base` to download `model`, `progress` told as it
/// moves, until it is all there, `stop` is pulled (Ollama keeps what
/// came) or it fails. Blocking, for as long as the download takes: call
/// it on a thread, only at the user's click.
pub fn pull(
    base: &str,
    model: &str,
    curl: &Path,
    progress: &mut dyn FnMut(Progress),
    stop: &Stop,
) -> Result<(), String> {
    if !local(base) {
        return Err("not a server of this Mac".to_string());
    }
    let model = model.trim();
    if model.is_empty() {
        return Err("no model named".to_string());
    }
    let url = format!("{}/api/pull", base.trim().trim_end_matches('/'));
    // `name` is what older servers read.
    let body = json!({"model": model, "name": model, "stream": true}).to_string();
    let quoted = body.replace('\\', "\\\\").replace('"', "\\\"");
    let config = format!(
        "url = \"{url}\"\nheader = \"Content-Type: application/json\"\ndata-binary = \"{quoted}\"\n"
    );
    let mut pulling = Pulling::default();
    let ended = process::run_long(
        curl,
        &curl_args(PULL_LIMIT, &["--no-buffer", "--connect-timeout", "2"]),
        &config,
        PULL_LIMIT,
        stop,
        &mut |line| {
            if let Some(now) = pulling.line(line) {
                progress(now);
            }
        },
    )?;
    if ended.stopped {
        return Err("stopped".to_string());
    }
    if let Some(error) = pulling.error {
        return Err(error);
    }
    if pulling.done {
        return Ok(());
    }
    if ended.timed_out {
        return Err("it took too long".to_string());
    }
    if !ended.stderr.is_empty() {
        return Err(ended.stderr);
    }
    Err("the download stopped before its end".to_string())
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use super::*;

    const CURL: &str = openai::CURL;

    /// A server on this Mac's loopback that answers each request with the
    /// next of `responses` (status line and all), and keeps what it was
    /// sent. No network: `127.0.0.1` only.
    fn serve(responses: Vec<String>) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen: Arc<Mutex<Vec<String>>> = Arc::default();
        let kept = Arc::clone(&seen);
        std::thread::spawn(move || {
            for response in responses {
                let Ok((stream, _)) = listener.accept() else {
                    return;
                };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap_or(0);
                    }
                    head.push_str(&line);
                    if line == "\r\n" {
                        break;
                    }
                }
                let mut body = vec![0; length];
                let _ = reader.read_exact(&mut body);
                kept.lock()
                    .unwrap()
                    .push(head + &String::from_utf8_lossy(&body));
                let mut stream = stream;
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });
        (base, seen)
    }

    fn ok(body: &str) -> String {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{body}"
        )
    }

    /// An address of this Mac where nothing listens.
    fn nobody() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        base
    }

    const TAGS: &str = r#"{"models":[
        {"name":"llama3.2:latest","model":"llama3.2:latest","size":2019393189},
        {"name":"qwen2.5:7b","model":"qwen2.5:7b","size":4683087332}]}"#;

    #[test]
    fn a_model_is_held_under_its_tag_latest_when_none_is_written() {
        assert_eq!(holds(TAGS, "llama3.2"), Some(true));
        assert_eq!(holds(TAGS, " Llama3.2:latest "), Some(true));
        assert_eq!(holds(TAGS, "qwen2.5:7b"), Some(true));
        // Another tag of a model held is another model.
        assert_eq!(holds(TAGS, "qwen2.5"), Some(false));
        assert_eq!(holds(TAGS, "llama3.2:1b"), Some(false));
        assert_eq!(holds(TAGS, "mistral"), Some(false));
        assert_eq!(holds(r#"{"models":[]}"#, "llama3.2"), Some(false));
        // Not Ollama's list: another server on that port says nothing.
        assert_eq!(holds("<html>hello</html>", "llama3.2"), None);
        assert_eq!(holds(r#"{"data":[]}"#, "llama3.2"), None);
        assert_eq!(holds("", "llama3.2"), None);
        // A registry's port is not a tag.
        assert_eq!(
            tagged("localhost:5000/me/model"),
            "localhost:5000/me/model:latest"
        );
        assert_eq!(tagged("hf.co/me/model:Q4"), "hf.co/me/model:q4");
    }

    #[test]
    fn the_models_held_are_named_as_the_user_would_write_them() {
        assert_eq!(names(TAGS), ["llama3.2", "qwen2.5:7b"]);
        assert!(names(r#"{"models":[]}"#).is_empty());
        assert!(names("<html>hello</html>").is_empty());
        // The first few only, and never a name that is not a plain one.
        let many = r#"{"models":[{"name":"a"},{"name":"b:1"},{"model":"c"},{"name":"d"},
            {"name":"e"},{"name":"<b>x</b>"}]}"#;
        assert_eq!(names(many), ["a", "b:1", "c", "d"]);
        let odd = format!(
            r#"{{"models":[{{"name":"two words"}},{{"name":"{}"}},{{"name":"ok/fine-1.5"}}]}}"#,
            "x".repeat(41)
        );
        assert_eq!(names(&odd), ["ok/fine-1.5"]);
    }

    #[test]
    fn this_mac_is_asked_past_any_proxy_of_the_environment() {
        // `http_proxy` or `ALL_PROXY` set where the app was started would
        // send what is asked of `localhost` to that proxy.
        let args = curl_args(TAGS_LIMIT, &[]);
        let at = args
            .iter()
            .position(|a| a == "--noproxy")
            .expect("--noproxy");
        assert_eq!(args[at + 1], "*");
        assert_eq!(args[0], "-q");
    }

    #[test]
    fn what_is_installed_is_told_from_names_alone() {
        let dir = std::env::temp_dir().join(format!("wibble-ollama-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("home");
        std::fs::create_dir_all(&home).unwrap();
        let apps = vec![home.join("Applications/Ollama.app")];
        let commands = vec![home.join(".local/bin/ollama")];
        assert_eq!(installed_in(&apps, &commands), Installed::default());
        assert!(!installed_in(&apps, &commands).any());
        // The command alone.
        std::fs::create_dir_all(home.join(".local/bin")).unwrap();
        std::fs::write(&commands[0], "").unwrap();
        let found = installed_in(&apps, &commands);
        assert!(found.any() && found.command && found.app.is_none());
        // The app: where it is, to open it.
        std::fs::create_dir_all(&apps[0]).unwrap();
        assert_eq!(installed_in(&apps, &commands).app, Some(apps[0].clone()));
        // The usual places, the user's own among them.
        assert_eq!(
            app_places(Some(&home)),
            [PathBuf::from("/Applications/Ollama.app"), apps[0].clone()]
        );
        assert!(command_places(Some(&home)).contains(&commands[0]));
        assert_eq!(app_places(None).len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn its_state_comes_from_the_server_then_from_what_is_installed() {
        let curl = Path::new(CURL);
        let app = Installed {
            app: Some(PathBuf::from("/Applications/Ollama.app")),
            command: false,
        };
        let command = Installed {
            app: None,
            command: true,
        };
        let none = Installed::default();
        // It answers: ready, or without the model, whatever is installed.
        let (base, seen) = serve(vec![ok(TAGS), ok(TAGS)]);
        assert_eq!(state(&base, "llama3.2", &none, curl), State::Ready);
        assert_eq!(state(&base, "mistral", &app, curl), State::NoModel);
        let asked = seen.lock().unwrap().join("\n");
        assert!(asked.starts_with("GET /api/tags HTTP/1.1"), "{asked}");
        // Nobody answers: installed but closed, or not there at all.
        let base = nobody();
        assert_eq!(
            state(&base, "llama3.2", &app, curl),
            State::Closed { app: true }
        );
        assert_eq!(
            state(&base, "llama3.2", &command, curl),
            State::Closed { app: false }
        );
        assert_eq!(state(&base, "llama3.2", &none, curl), State::Absent);
        // Another server on that port, or one that fails: not running.
        let (base, _) = serve(vec![
            ok("<html>hello</html>"),
            "HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\n\r\noops".to_string(),
        ]);
        assert_eq!(
            state(&base, "llama3.2", &app, curl),
            State::Closed { app: true }
        );
        assert_eq!(state(&base, "llama3.2", &none, curl), State::Absent);
        // Another machine, or https, is never asked.
        assert!(tags("http://example.com:11434", curl).is_err());
        assert!(tags("https://localhost:11434", curl).is_err());
    }

    #[test]
    fn a_download_adds_up_its_files_and_ends_on_success() {
        let mut pulling = Pulling::default();
        assert_eq!(pulling.line(r#"{"status":"pulling manifest"}"#), None);
        assert_eq!(pulling.progress().percent(), None);
        let first = pulling
            .line(r#"{"status":"pulling aaa","digest":"sha256:aaa","total":2000,"completed":500}"#);
        assert_eq!(
            first,
            Some(Progress {
                done: 500,
                total: 2000,
                checking: false
            })
        );
        assert_eq!(first.unwrap().percent(), Some(25));
        // The same again says nothing new; without `completed`, none yet.
        assert_eq!(
            pulling.line(
                r#"{"status":"pulling aaa","digest":"sha256:aaa","total":2000,"completed":500}"#
            ),
            None
        );
        let second = pulling.line(r#"{"status":"pulling bbb","digest":"sha256:bbb","total":2000}"#);
        assert_eq!(second.unwrap().percent(), Some(12));
        pulling.line(
            r#"{"status":"pulling aaa","digest":"sha256:aaa","total":2000,"completed":2000}"#,
        );
        pulling.line(
            r#"{"status":"pulling bbb","digest":"sha256:bbb","total":2000,"completed":9999}"#,
        );
        assert_eq!(pulling.progress().percent(), Some(100));
        assert!(!pulling.done && !pulling.progress().checking);
        // Its files there, Ollama checks them: said, so 100% is not read
        // as stuck.
        let checking = pulling.line(r#"{"status":"verifying sha256 digest"}"#);
        assert!(checking.is_some_and(|p| p.checking && p.percent() == Some(100)));
        assert_eq!(pulling.line(r#"{"status":"writing manifest"}"#), None);
        pulling.line(r#"{"status":"success"}"#);
        assert!(pulling.done && pulling.error.is_none());
        // What went wrong, in its words; a line that is not JSON is let go.
        let mut failed = Pulling::default();
        assert_eq!(failed.line("garbage"), None);
        failed.line(r#"{"error":"pull model manifest: file does not exist"}"#);
        assert_eq!(
            failed.error.as_deref(),
            Some("pull model manifest: file does not exist")
        );
    }

    #[test]
    fn a_model_is_pulled_from_the_server_of_this_mac_with_its_progress() {
        let curl = Path::new(CURL);
        let lines = [
            r#"{"status":"pulling manifest"}"#,
            r#"{"status":"pulling aaa","digest":"sha256:aaa","total":1000,"completed":250}"#,
            r#"{"status":"pulling aaa","digest":"sha256:aaa","total":1000,"completed":1000}"#,
            r#"{"status":"success"}"#,
        ]
        .join("\n");
        let (base, seen) = serve(vec![ok(&lines)]);
        let mut said = Vec::new();
        let done = pull(
            &base,
            "llama3.2",
            curl,
            &mut |progress| said.push(progress.percent()),
            &Stop::default(),
        );
        assert_eq!(done, Ok(()));
        assert_eq!(said, [Some(25), Some(100)]);
        let asked = seen.lock().unwrap().join("\n");
        assert!(asked.starts_with("POST /api/pull HTTP/1.1"), "{asked}");
        assert!(asked.contains(r#""model":"llama3.2""#), "{asked}");
        assert!(asked.contains(r#""stream":true"#), "{asked}");

        // A model Ollama does not know: its words.
        let (base, _) = serve(vec![ok(
            r#"{"error":"pull model manifest: file does not exist"}"#,
        )]);
        let failed = pull(&base, "nope", curl, &mut |_| {}, &Stop::default());
        assert_eq!(
            failed,
            Err("pull model manifest: file does not exist".to_string())
        );
        // Cut before its end: not a success.
        let (base, _) = serve(vec![ok(
            r#"{"status":"pulling aaa","digest":"sha256:aaa","total":1000,"completed":250}"#,
        )]);
        assert!(pull(&base, "llama3.2", curl, &mut |_| {}, &Stop::default()).is_err());
        // Nobody there, no model named, another machine: nothing comes.
        assert!(pull(&nobody(), "llama3.2", curl, &mut |_| {}, &Stop::default()).is_err());
        assert!(pull(&base, " ", curl, &mut |_| {}, &Stop::default()).is_err());
        assert!(
            pull(
                "http://example.com:11434",
                "llama3.2",
                curl,
                &mut |_| {},
                &Stop::default()
            )
            .is_err()
        );
        // Stopped before it starts: nothing is asked.
        let stop = Stop::default();
        stop.stop();
        let (base, seen) = serve(vec![ok(&lines)]);
        assert_eq!(
            pull(&base, "llama3.2", curl, &mut |_| {}, &stop),
            Err("stopped".to_string())
        );
        assert!(seen.lock().unwrap().is_empty());
    }

    #[test]
    fn a_download_under_way_stops_when_asked() {
        // A server that sends a first line, then holds the connection.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap_or(0) > 2 {
                line.clear();
            }
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\n\r\n{\"status\":\"pulling aaa\",\"digest\":\"sha256:aaa\",\"total\":1000,\"completed\":10}\n",
            );
            let _ = stream.flush();
            std::thread::sleep(Duration::from_secs(20));
        });
        let stop = Stop::default();
        let (told, heard) = std::sync::mpsc::channel();
        let puller = {
            let stop = stop.clone();
            std::thread::spawn(move || {
                pull(
                    &base,
                    "llama3.2",
                    Path::new(CURL),
                    &mut |progress| {
                        let _ = told.send(progress);
                    },
                    &stop,
                )
            })
        };
        let first = heard.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(first.percent(), Some(1));
        let before = std::time::Instant::now();
        stop.stop();
        assert_eq!(puller.join().unwrap(), Err("stopped".to_string()));
        assert!(before.elapsed() < Duration::from_secs(5));
    }
}
