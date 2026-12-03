//! Anthropic's own Messages API (`<base>/messages`), used only for an
//! answer with "Search the web" on and the Anthropic preset: its
//! OpenAI-compatible endpoint takes function tools alone, not the web
//! search Anthropic runs on its side. Everything else of the API engine
//! stays on `openai::Compatible`.
//!
//! The question goes as it does there (the system prompt, the turns, the
//! modules' data fenced in a block of its own before the user's last
//! words), with one tool: `web_search` (`web_search_20250305`, the plain
//! one: it searches and lists what it found, it opens no page and runs no
//! code), at most [`engine::MOST_SEARCHES`] a question (`max_uses`). Each
//! search's words are told as they come; the pages the answer cites go at
//! its end as sources (`sources::join`). The same curl as the other API
//! engines, its key on its standard input (`openai::curl_args`), never
//! in its arguments.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::engine::{self, Engine, Request, Role, Stop, TIME_LIMIT};
use super::openai::{self, CURL, Endpoint, quoted, scrub};
use super::process;
use super::secrets::Secrets;
use super::sources;
use crate::module::Source;

/// The Messages API version asked for.
pub const VERSION: &str = "2026-10-21";
/// The web search tool: the plain one, no code run around it.
pub const SEARCH_TYPE: &str = "web_search_20250305";

/// The request's JSON body: the turns, the modules' data in a block of
/// its own before the user's last words, and the web search.
pub fn body(request: &Request, model: &str) -> Json {
    let mut messages: Vec<Json> = Vec::new();
    let last = request.messages.len().saturating_sub(1);
    for (at, (role, text)) in request.messages.iter().enumerate() {
        let role = match role {
            Role::User => "user",
            Role::Assistant => "assistant",
        };
        // The data and the user's words, two blocks of one message: the
        // roles still take turns.
        if at == last && !request.data.is_empty() {
            messages.push(json!({"role": role, "content": [
                {"type": "text", "text": request.data},
                {"type": "text", "text": text},
            ]}));
        } else {
            messages.push(json!({"role": role, "content": text}));
        }
    }
    json!({
        "model": model,
        "system": request.system,
        "messages": messages,
        "stream": true,
        "max_tokens": request.budget.unwrap_or(1024),
        "tools": [{
            "type": SEARCH_TYPE,
            "name": "web_search",
            "max_uses": engine::MOST_SEARCHES,
        }],
    })
}

/// curl's configuration for `request`, as written on its stdin.
pub fn config(endpoint: &Endpoint, request: &Request) -> String {
    let url = format!("{}/messages", endpoint.base.trim().trim_end_matches('/'));
    let mut lines = vec![
        format!("url = {}", quoted(&url)),
        format!("header = {}", quoted("Content-Type: application/json")),
        format!("header = {}", quoted("Accept: text/event-stream")),
        format!(
            "header = {}",
            quoted(&format!("anthropic-version: {VERSION}"))
        ),
    ];
    if let Some(key) = endpoint.key.as_ref().filter(|k| !k.trim().is_empty()) {
        lines.push(format!(
            "header = {}",
            quoted(&format!("x-api-key: {}", key.trim()))
        ));
    }
    let body = body(request, &endpoint.model).to_string();
    lines.push(format!("data-binary = {}", quoted(&body)));
    lines.join("\n") + "\n"
}

/// What a block of the stream is.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Block {
    Text,
    /// A web search, its words coming in pieces.
    Search(String),
    Other,
}

/// What the stream of server-sent events adds up to. Tolerant: an event
/// or a block of a shape it does not know is let go.
#[derive(Debug, Default)]
pub struct Reader {
    /// The answer so far.
    pub text: String,
    /// What was not an event: an error body; at most `engine::MAX_ANSWER`.
    rest: String,
    /// The answer went past `engine::MAX_ANSWER`, or its stream did.
    pub cut: bool,
    /// The message ended (`message_stop`).
    done: bool,
    /// The stream stopped on its own before the answer's end.
    paused: bool,
    /// An error event, in the server's words.
    error: Option<String>,
    /// The blocks open, by index.
    blocks: Vec<(u64, Block)>,
    /// The last block opened was not text: the next text starts a
    /// paragraph of its own.
    after_tool: bool,
    /// The web searches started.
    pub searches: usize,
    /// Their words, since [`take_searching`](Self::take_searching).
    searching: Vec<String>,
    /// The pages the answer cites, in the order cited.
    pub cited: Vec<Source>,
}

impl Reader {
    /// The words of the searches started since asked last.
    pub fn take_searching(&mut self) -> Vec<String> {
        std::mem::take(&mut self.searching)
    }

    fn block(&mut self, index: u64) -> Option<&mut Block> {
        self.blocks
            .iter_mut()
            .find(|(at, _)| *at == index)
            .map(|(_, block)| block)
    }

    /// One line of the response; true when the answer grew.
    pub fn line(&mut self, line: &str) -> bool {
        let line = line.trim_end_matches('\r');
        let Some(data) = line.strip_prefix("data:") else {
            if !line.starts_with(':') && !line.starts_with("event:") && !line.is_empty() {
                engine::grow(&mut self.rest, line);
                engine::grow(&mut self.rest, "\n");
            }
            return false;
        };
        let Ok(event) = serde_json::from_str::<Json>(data.trim()) else {
            return false;
        };
        let index = event["index"].as_u64().unwrap_or(u64::MAX);
        match event["type"].as_str() {
            Some("content_block_start") => {
                let block = &event["content_block"];
                let kind = match block["type"].as_str() {
                    Some("text") => {
                        if self.after_tool && !self.text.trim().is_empty() {
                            self.cut |= !engine::grow(&mut self.text, "\n\n");
                        }
                        self.after_tool = false;
                        Block::Text
                    }
                    Some("server_tool_use") if block["name"] == "web_search" => {
                        self.after_tool = true;
                        self.searches += 1;
                        // Its words may come whole here, or in pieces.
                        match block["input"]["query"].as_str() {
                            Some(words) if !words.trim().is_empty() => {
                                self.searching.push(words.trim().to_string());
                                Block::Other
                            }
                            _ => Block::Search(String::new()),
                        }
                    }
                    _ => {
                        self.after_tool = true;
                        Block::Other
                    }
                };
                self.blocks.retain(|(at, _)| *at != index);
                self.blocks.push((index, kind));
            }
            Some("content_block_delta") => {
                let delta = &event["delta"];
                match delta["type"].as_str() {
                    Some("text_delta") => {
                        let piece = delta["text"].as_str().unwrap_or_default();
                        if self.cut || piece.is_empty() {
                            return false;
                        }
                        self.cut = !engine::grow(&mut self.text, piece);
                        return true;
                    }
                    Some("input_json_delta") => {
                        let piece = delta["partial_json"].as_str().unwrap_or_default();
                        if let Some(Block::Search(words)) = self.block(index)
                            && words.len() < 4096
                        {
                            words.push_str(piece);
                        }
                    }
                    Some("citations_delta") => {
                        let cited = &delta["citation"];
                        if cited["type"] == "web_search_result_location" {
                            sources::add(
                                &mut self.cited,
                                cited["title"].as_str().unwrap_or_default(),
                                cited["url"].as_str().unwrap_or_default(),
                            );
                        }
                    }
                    _ => {}
                }
            }
            Some("content_block_stop") => {
                if let Some(Block::Search(json)) = self.block(index) {
                    let json = std::mem::take(json);
                    if let Ok(input) = serde_json::from_str::<Json>(&json)
                        && let Some(words) = input["query"].as_str()
                        && !words.trim().is_empty()
                    {
                        self.searching.push(words.trim().to_string());
                    }
                }
                self.blocks.retain(|(at, _)| *at != index);
            }
            Some("message_delta") => {
                if event["delta"]["stop_reason"] == "pause_turn"
                    || event["delta"]["stop_reason"] == "max_tokens"
                {
                    self.paused = true;
                }
            }
            Some("message_stop") => self.done = true,
            Some("error") => {
                self.error = Some(
                    event["error"]["message"]
                        .as_str()
                        .or_else(|| event["error"]["type"].as_str())
                        .unwrap_or("the server said no")
                        .to_string(),
                );
            }
            _ => {}
        }
        false
    }

    /// The answer with the pages it cites at its end, or why there is
    /// none, once the response ended.
    pub fn finish(self, ok: bool, stderr: &str) -> Result<String, String> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if !self.text.trim().is_empty() {
            // The pages it cites first, then those it listed itself.
            let (text, listed) = sources::split(&self.text);
            let mut found = self.cited;
            for source in &listed {
                sources::add(&mut found, &source.title, &source.url);
            }
            let text = sources::join(&text, &found);
            return Ok(if self.cut || self.paused || !self.done {
                text + engine::CUT
            } else {
                text
            });
        }
        let rest = self.rest.trim();
        if let Ok(whole) = serde_json::from_str::<Json>(rest)
            && let Some(message) = whole["error"]["message"].as_str()
        {
            return Err(message.to_string());
        }
        if !ok && !stderr.is_empty() {
            return Err(stderr.to_string());
        }
        if !rest.is_empty() {
            return Err(rest.chars().take(200).collect());
        }
        Err(super::trouble::SILENT.to_string())
    }
}

/// Anthropic's Messages API with its web search, asked through curl.
pub struct Native {
    pub endpoint: Endpoint,
    /// Where its key is read from when `endpoint` has none.
    pub key_from: Option<(Arc<dyn Secrets + Send + Sync>, String)>,
    /// curl, `/usr/bin/curl` but in tests.
    pub curl: PathBuf,
}

impl Native {
    pub fn new(endpoint: Endpoint) -> Native {
        Native {
            endpoint,
            key_from: None,
            curl: PathBuf::from(CURL),
        }
    }

    fn ask(
        &self,
        endpoint: &Endpoint,
        request: &Request,
        partial: &mut dyn FnMut(&str),
        searching: &mut dyn FnMut(&str),
        stop: &Stop,
        checked: openai::Checked,
    ) -> Result<String, String> {
        let limit = TIME_LIMIT.as_secs().to_string();
        let args = openai::curl_args(checked, &limit);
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
                for words in reader.take_searching() {
                    searching(&words);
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

impl Engine for Native {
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
        if self.endpoint.model.trim().is_empty() {
            return Err("no model named".to_string());
        }
        // Its key goes to Anthropic over HTTPS only.
        let checked = match openai::check(&self.endpoint.base) {
            Ok(checked) if checked.https => checked,
            _ => return Err("this address may not be asked".to_string()),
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
        self.ask(&endpoint, request, partial, searching, stop, checked)
            .map_err(|why| scrub(&why, key.as_deref()))
    }
}
