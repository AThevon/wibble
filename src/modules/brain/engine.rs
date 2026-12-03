//! What thinks for the brain: an engine takes a request (a system prompt
//! and the turns of the conversation) and answers in text, streaming what
//! it has so far. It runs on a thread of its own; the module drains its
//! events in `poll`, never waiting.

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

pub use super::process::Stop;

/// The longest an engine may take before it is stopped.
pub const TIME_LIMIT: Duration = Duration::from_secs(120);
/// The longest answer kept, in bytes; what goes past is cut.
pub const MAX_ANSWER: usize = 64 * 1024;
/// What ends an answer that was cut short (too long, or its stream
/// stopped): the module says so in words.
pub const CUT: &str = "\n[cut]";
/// What ends an answer whose engine was stopped after [`MOST_SEARCHES`]:
/// the module says so in words, keeping what came.
pub const CAPPED: &str = "\n[searches]";
/// What an engine says when it was stopped after [`MOST_SEARCHES`]
/// before a word of answer: a code, put in the user's words.
pub const CAPPED_SILENT: &str = "wibble:searches";
/// The most web searches for one question: the engine is told (the API's
/// `max_uses`), and one that goes on is stopped (Claude Code).
pub const MOST_SEARCHES: usize = 3;

/// `text` with `piece` added, within [`MAX_ANSWER`]; false when it no
/// longer fits (`text` then ends where it was cut).
pub fn grow(text: &mut String, piece: &str) -> bool {
    let room = MAX_ANSWER.saturating_sub(text.len());
    if piece.len() <= room {
        text.push_str(piece);
        return true;
    }
    let mut end = room;
    while !piece.is_char_boundary(end) {
        end -= 1;
    }
    text.push_str(&piece[..end]);
    false
}

/// Who said a message of the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub system: String,
    /// What the modules show, fenced as untrusted data (`prompt::fence`);
    /// sent as a message of its own just before the user's last words,
    /// never mixed with them. Empty: none.
    pub data: String,
    /// Oldest first; the last is the user's.
    pub messages: Vec<(Role, String)>,
    /// The most tokens the answer may take, for an engine that can be
    /// told (`None`: its usual 1024); a small check asks for little.
    pub budget: Option<u32>,
}

impl Request {
    /// The conversation as one text, for an engine that takes a single
    /// prompt (the CLI), its system prompt given apart: the data first,
    /// then the conversation, so the question follows the turns it
    /// answers and no note of the data comes between them.
    pub fn as_prompt(&self) -> String {
        let mut text = String::new();
        let (last, earlier) = match self.messages.split_last() {
            Some((last, earlier)) => (Some(last), earlier),
            None => (None, &[][..]),
        };
        if !self.data.is_empty() {
            text.push_str(&self.data);
            text.push_str("\n\n");
        }
        if !earlier.is_empty() {
            text.push_str("The conversation so far:\n");
            for (role, said) in earlier {
                let who = match role {
                    Role::User => "User",
                    Role::Assistant => "You",
                };
                text.push_str(&format!("{who}: {said}\n"));
            }
            text.push('\n');
        }
        if let Some((_, said)) = last {
            if !self.data.is_empty() || !earlier.is_empty() {
                text.push_str("The user says now:\n");
            }
            text.push_str(said);
        }
        text
    }
}

/// `text` within [`MAX_ANSWER`], and whether it was cut.
pub fn clip(text: &str) -> (String, bool) {
    let mut kept = String::new();
    let whole = grow(&mut kept, text);
    (kept, !whole)
}

/// What an engine thread says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The answer's next piece, to add to the pieces before.
    Partial(String),
    /// It searches the web for these words (shown while it does).
    Searching(String),
    /// The whole answer, or why there is none.
    Done(Result<String, String>),
}

/// Something that answers a request.
pub trait Engine: Send {
    /// Answers `request`, telling `partial` the answer so far as it grows;
    /// what it runs ends when `stop` is pulled.
    fn run(
        &self,
        request: &Request,
        partial: &mut dyn FnMut(&str),
        stop: &Stop,
    ) -> Result<String, String>;

    /// [`run`](Engine::run), telling `searching` the words of each web
    /// search as it starts: an engine that may search says so.
    fn run_searching(
        &self,
        request: &Request,
        partial: &mut dyn FnMut(&str),
        _searching: &mut dyn FnMut(&str),
        stop: &Stop,
    ) -> Result<String, String> {
        self.run(request, partial, stop)
    }
}

/// An engine at work on a thread of its own: its events arrive on
/// `events`, the last one `Done`. Dropping it stops what it runs.
pub struct Running {
    pub events: Receiver<Event>,
    stop: Stop,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.stop();
    }
}

/// Runs `engine` on `request` on a thread of its own.
pub fn spawn(engine: Box<dyn Engine>, request: Request) -> Running {
    let (sender, receiver) = mpsc::channel();
    let stop = Stop::default();
    let thread_stop = stop.clone();
    let started = std::thread::Builder::new()
        .name("wibble-brain".into())
        .spawn(move || run(engine.as_ref(), &request, &sender, &thread_stop));
    if let Err(e) = started {
        let (sender, receiver) = mpsc::channel();
        let _ = sender.send(Event::Done(Err(e.to_string())));
        return Running {
            events: receiver,
            stop,
        };
    }
    Running {
        events: receiver,
        stop,
    }
}

fn run(engine: &dyn Engine, request: &Request, sender: &Sender<Event>, stop: &Stop) {
    // Only what is new goes: the answer is never copied whole each time.
    let mut sent = 0;
    let mut partial = |so_far: &str| {
        if so_far.len() > sent && so_far.is_char_boundary(sent) {
            let _ = sender.send(Event::Partial(so_far[sent..].to_string()));
            sent = so_far.len();
        }
    };
    let mut searching = |words: &str| {
        let _ = sender.send(Event::Searching(words.to_string()));
    };
    let done = engine.run_searching(request, &mut partial, &mut searching, stop);
    let _ = sender.send(Event::Done(done.map(|text| text.trim().to_string())));
}

/// An engine that gives the same answer every time: for tests.
pub struct Canned(pub Result<String, String>);

impl Engine for Canned {
    fn run(
        &self,
        _request: &Request,
        partial: &mut dyn FnMut(&str),
        _stop: &Stop,
    ) -> Result<String, String> {
        if let Ok(text) = &self.0 {
            partial(text);
        }
        self.0.clone()
    }
}
