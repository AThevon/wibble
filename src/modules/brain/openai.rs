//! One client for every OpenAI-compatible server: an API (Anthropic's
//! OpenAI-compatible endpoint, OpenAI, any other) or a local model
//! (Ollama, LM Studio). It posts to `<base>/chat/completions` with
//! `stream: true` and reads the server-sent events as they come.
//!
//! The request goes through the system's `curl` (`/usr/bin/curl`, the
//! Mac's own trust store and proxies), its whole configuration (URL,
//! headers with the key, body) written on curl's stdin, so the key never
//! shows in a process's arguments. curl reads no `~/.curlrc` (`-q`), takes
//! the address as written (`--globoff`) and speaks only HTTPS, or plain
//! HTTP to this Mac itself (`--proto`): see `check`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::engine::{self, Engine, Request, Role, Stop, TIME_LIMIT};
use super::process;
use super::secrets::Secrets;

/// The Mac's curl.
pub const CURL: &str = "/usr/bin/curl";

/// Where and how to ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    /// `https://api.anthropic.com/v1`, `http://localhost:11434/v1`...
    pub base: String,
    pub model: String,
    /// The API key, if the server wants one.
    pub key: Option<String>,
}

/// An address that may be asked, once checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    /// `https://`; else plain `http://` to this Mac.
    pub https: bool,
    /// Its host is this Mac (`localhost`, `127.0.0.1`, `::1`).
    pub local: bool,
}

/// Why an address may not be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadAddress {
    /// Not `http://` or `https://` (`file://`, `ftp://`...).
    Scheme,
    /// Plain `http://` to another machine: what is sent, a key included,
    /// would cross the network in clear.
    Plain,
    /// No host, a name and password in it, spaces or odd characters.
    Odd,
}

/// Whether `base` may be asked: `https://` anywhere, plain `http://` only
/// to this Mac. Pure.
pub fn check(base: &str) -> Result<Checked, BadAddress> {
    let base = base.trim();
    let lower = base.to_ascii_lowercase();
    let (https, rest) = if let Some(rest) = lower.strip_prefix("https://") {
        (true, rest)
    } else if let Some(rest) = lower.strip_prefix("http://") {
        (false, rest)
    } else {
        return Err(BadAddress::Scheme);
    };
    if base
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\\' | '{' | '}'))
    {
        return Err(BadAddress::Odd);
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err(BadAddress::Odd);
    }
    let (host, port) = if let Some(inside) = authority.strip_prefix('[') {
        let Some((host, after)) = inside.split_once(']') else {
            return Err(BadAddress::Odd);
        };
        (host, after.strip_prefix(':'))
    } else {
        match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        }
    };
    if host.is_empty()
        || host.contains(['[', ']'])
        || port.is_some_and(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()))
    {
        return Err(BadAddress::Odd);
    }
    let local = matches!(host, "localhost" | "127.0.0.1" | "::1");
    if !https && !local {
        return Err(BadAddress::Plain);
    }
    Ok(Checked { https, local })
}

/// `text` without a line that could hold a header or a key: an error
/// shown to the user never carries one.
pub fn scrub(text: &str, key: Option<&str>) -> String {
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            !["authorization:", "bearer ", "api-key:"]
                .iter()
                .any(|header| lower.contains(header))
        })
        .collect();
    let mut kept = kept.join("\n");
    if let Some(key) = key.map(str::trim).filter(|k| k.len() >= 4) {
        kept = kept.replace(key, "…");
    }
    if kept.trim().is_empty() && !text.trim().is_empty() {
        return "the server's answer is not shown, it may hold a key".to_string();
    }
    kept
}

impl Endpoint {
    /// The chat completions URL under the base.
    pub fn url(&self) -> String {
        format!(
            "{}/chat/completions",
            self.base.trim().trim_end_matches('/')
        )
    }
}

/// The request's JSON body.
pub fn body(request: &Request, model: &str) -> Json {
    let mut messages = vec![json!({"role": "system", "content": request.system})];
    let last = request.messages.len().saturating_sub(1);
    for (at, (role, text)) in request.messages.iter().enumerate() {
        // The modules' data in a message of its own, before the user's
        // last words.
        if at == last && !request.data.is_empty() {
            messages.push(json!({"role": "user", "content": request.data}));
        }
        let role = match role {
            Role::User => "user",
            Role::Assistant => "assistant",
        };
        messages.push(json!({"role": role, "content": text}));
    }
    json!({
        "model": model,
        "messages": messages,
        "stream": true,
        "max_tokens": request.budget.unwrap_or(1024),
    })
}

/// `text` as a quoted value of a curl config file.
pub(super) fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// curl's configuration for `request` to `endpoint`, as written on its stdin.
pub fn config(endpoint: &Endpoint, request: &Request) -> String {
    let mut lines = vec![
        format!("url = {}", quoted(&endpoint.url())),
        format!("header = {}", quoted("Content-Type: application/json")),
        format!("header = {}", quoted("Accept: text/event-stream")),
    ];
    if let Some(key) = endpoint.key.as_ref().filter(|k| !k.trim().is_empty()) {
        lines.push(format!(
            "header = {}",
            quoted(&format!("Authorization: Bearer {}", key.trim()))
        ));
    }
    let body = body(request, &endpoint.model).to_string();
    lines.push(format!("data-binary = {}", quoted(&body)));
    lines.join("\n") + "\n"
}

/// What a stream of server-sent events and plain JSON adds up to.
#[derive(Debug, Default)]
pub struct Reader {
    /// The answer so far.
    pub text: String,
    /// What was not an event: an error body, a whole JSON answer; at most
    /// `engine::MAX_ANSWER`.
    rest: String,
    /// The answer went past `engine::MAX_ANSWER`, or its stream did.
    pub cut: bool,
    /// The stream's `[DONE]` came.
    done: bool,
}

impl Reader {
    /// One line of the response; true when the answer grew.
    pub fn line(&mut self, line: &str) -> bool {
        let line = line.trim_end_matches('\r');
        let Some(data) = line.strip_prefix("data:") else {
            if !line.starts_with(':') && !line.starts_with("event:") {
                engine::grow(&mut self.rest, line);
                engine::grow(&mut self.rest, "\n");
            }
            return false;
        };
        let data = data.trim();
        if data == "[DONE]" {
            self.done = true;
            return false;
        }
        let Ok(event) = serde_json::from_str::<Json>(data) else {
            return false;
        };
        if let Some(error) = error_of(&event) {
            self.rest = error;
            return false;
        }
        if event["choices"][0]["finish_reason"].is_string() {
            self.done = true;
        }
        let piece = event["choices"][0]["delta"]["content"]
            .as_str()
            .unwrap_or_default();
        if self.cut || piece.is_empty() {
            return false;
        }
        self.cut = !engine::grow(&mut self.text, piece);
        true
    }

    /// The answer, or why there is none, once the response ended.
    pub fn finish(self, ok: bool, stderr: &str) -> Result<String, String> {
        if !self.text.trim().is_empty() {
            // Without its end (`[DONE]` or a finish reason), the stream
            // stopped short.
            return Ok(if self.cut || !self.done {
                self.text + engine::CUT
            } else {
                self.text
            });
        }
        let rest = self.rest.trim();
        if let Ok(whole) = serde_json::from_str::<Json>(rest) {
            if let Some(error) = error_of(&whole) {
                return Err(error);
            }
            if let Some(text) = whole["choices"][0]["message"]["content"].as_str() {
                let (text, cut) = engine::clip(text);
                return Ok(if cut || self.cut {
                    text + engine::CUT
                } else {
                    text
                });
            }
        }
        if !rest.is_empty() && !rest.starts_with('{') {
            return Err(rest.chars().take(200).collect());
        }
        if !ok && !stderr.is_empty() {
            return Err(stderr.to_string());
        }
        if !rest.is_empty() {
            return Err(rest.chars().take(200).collect());
        }
        Err("the answer was empty".to_string())
    }
}

/// The message of an error the server sent, if `json` is one.
fn error_of(json: &Json) -> Option<String> {
    let error = json.get("error")?;
    Some(
        error["message"]
            .as_str()
            .or_else(|| error.as_str())
            .unwrap_or("the server said no")
            .to_string(),
    )
}

/// An OpenAI-compatible server, asked through curl.
pub struct Compatible {
    pub endpoint: Endpoint,
    /// Where its key is read from when `endpoint` has none: a key store
    /// and the account, read on the engine's thread as it runs.
    pub key_from: Option<(Arc<dyn Secrets + Send + Sync>, String)>,
    /// curl, `/usr/bin/curl` but in tests.
    pub curl: PathBuf,
}

impl Compatible {
    pub fn new(endpoint: Endpoint) -> Compatible {
        Compatible {
            endpoint,
            key_from: None,
            curl: PathBuf::from(CURL),
        }
    }
}

impl Engine for Compatible {
    fn run(
        &self,
        request: &Request,
        partial: &mut dyn FnMut(&str),
        stop: &Stop,
    ) -> Result<String, String> {
        if self.endpoint.model.trim().is_empty() {
            return Err("no model named".to_string());
        }
        let Ok(checked) = check(&self.endpoint.base) else {
            return Err("this address may not be asked".to_string());
        };
        let mut endpoint = self.endpoint.clone();
        if endpoint.key.is_none()
            && let Some((secrets, account)) = &self.key_from
        {
            match secrets.get(account) {
                Ok(Some(key)) => endpoint.key = Some(key),
                Ok(None) => return Err("the API key is no longer in the Keychain".to_string()),
                Err(why) => return Err(why),
            }
        }
        let key = endpoint.key.clone();
        self.ask(&endpoint, request, partial, stop, checked)
            .map_err(|why| scrub(&why, key.as_deref()))
    }
}

/// curl's arguments for a question to an address `checked`, stopped
/// after `limit` seconds, the rest on its standard input.
pub(super) fn curl_args(checked: Checked, limit: &str) -> Vec<String> {
    let proto = if checked.https { "=https" } else { "=http" };
    let mut args = vec![
        // No ~/.curlrc: only what is written here.
        "-q",
    ];
    if checked.local {
        // A model on this Mac: never by a proxy of the environment
        // (`http_proxy`, `ALL_PROXY`), which would send the question to
        // another machine.
        args.extend(["--noproxy", "*"]);
    }
    args.extend([
        "--proto",
        proto,
        "--proto-redir",
        proto,
        "--globoff",
        "--silent",
        "--show-error",
        "--no-buffer",
        "--fail-with-body",
        "--max-time",
        limit,
        "--config",
        "-",
    ]);
    args.iter().map(|s| s.to_string()).collect()
}

impl Compatible {
    fn ask(
        &self,
        endpoint: &Endpoint,
        request: &Request,
        partial: &mut dyn FnMut(&str),
        stop: &Stop,
        checked: Checked,
    ) -> Result<String, String> {
        let limit = TIME_LIMIT.as_secs().to_string();
        let args = curl_args(checked, &limit);
        let mut reader = Reader::default();
        let ended = process::run(
            Path::new(&self.curl),
            &args,
            &config(endpoint, request),
            None,
            &[],
            TIME_LIMIT,
            stop,
            &mut |line| {
                if reader.line(line) {
                    partial(&reader.text);
                }
            },
        )?;
        if ended.timed_out {
            return Err("it took too long".to_string());
        }
        if ended.stopped {
            return Err("stopped".to_string());
        }
        reader.cut |= ended.cut;
        reader.finish(ended.ok, &ended.stderr)
    }
}
