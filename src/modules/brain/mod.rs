//! The brain: Wibble's optional AI. Off by default; turned on in
//! Settings, it answers what the user asks (in the pocket's Ask field, the
//! Talk place or after the keyboard shortcut), reads what the other
//! modules show, offers to use their actions or to remember something
//! (always after a yes in a bubble), and may say the modules' remarks in
//! its own words.
//!
//! Three kinds of engine (`engine::Engine`), each on a thread of its own:
//! a local model or an API key, both through one OpenAI-compatible client
//! (`openai`), or, offered last and never picked in the user's place, the
//! Claude Code CLI as installed (`cli`, with the account chosen among
//! those of this Mac, `accounts`). Turned on for the first time, the page
//! says what it finds on this Mac for each and picks only what works
//! already (a local model whose Ollama is ready, `ollama`); else nobody
//! answers until the user chooses. The
//! key is kept in the Keychain (`secrets`), what it remembers in a small
//! structured file (`memory`), the conversations in another (`history`).
//! What stands in the way of an answer is said in words with its fix
//! (`trouble`). Nothing goes over the network while it is off.
//!
//! "Search the web" (off by default, for Claude Code and the Anthropic
//! key only) lets an answer search the web: Claude Code with its web
//! search alone, the Anthropic key through its own Messages API
//! (`messages`), at most three searches a question, shown while they run,
//! the pages cited kept as sources under the answer (`sources`).

mod accounts;
/// For `examples/brain_bench.rs` only.
#[doc(hidden)]
pub mod bench;
pub(crate) mod cli;
mod engine;
mod history;
mod memory;
mod messages;
mod model;
mod ollama;
mod openai;
pub(crate) mod process;
mod prompt;
/// For `examples/voice_sampler.rs` and `examples/brain_bench.rs` only.
#[doc(hidden)]
pub mod sampler;
mod secrets;
mod sources;
mod strings;
mod trouble;
/// Each kind's voice, public for `examples/voice_sampler.rs`.
#[doc(hidden)]
pub mod voice;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::i18n::{Strings, Tr};
use crate::module::watch::{self, Repeat, Rule};
use crate::module::{
    Confirm, Control, ControlKey, Conversation, Drawings, History, Host, Input, Link, MenuItem,
    MenuKind, MenuPlace, Module, Offer, Page, Part, Past, PickStyle, Remark, Section, Speaker,
    Survey, Turn, Value,
};
use crate::modules::watches;

pub use accounts::ReadStatus;
pub use cli::{Found, Isolation, Tool};
pub use engine::{Canned, Engine, Event, Request, Role, Stop};
pub use memory::Memory;
pub use model::{Model, ModelChoice, Plan, Status};
pub use ollama::{Progress, State as OllamaState};
pub use openai::Endpoint;
pub use secrets::{InMemory, Keychain, Secrets};

/// "Give it a brain".
const ON: ControlKey = ControlKey::new("on");
const ENGINE: ControlKey = ControlKey::new("engine");
const API_PRESET: ControlKey = ControlKey::new("api_preset");
const LOCAL_PRESET: ControlKey = ControlKey::new("local_preset");
const URL: ControlKey = ControlKey::new("url");
const MODEL: ControlKey = ControlKey::new("model");
const KEY: ControlKey = ControlKey::new("key");
const FORGET_KEY: ControlKey = ControlKey::new("forget_key");
const LOOK: ControlKey = ControlKey::new("look");
/// "Search the web".
const SEARCH: ControlKey = ControlKey::new("search");
/// The guide to Ollama, under the local model: its download page, the
/// app opened, the model downloaded (and that stopped), a new look.
const OLLAMA_GET: ControlKey = ControlKey::new("ollama_get");
const OLLAMA_OPEN: ControlKey = ControlKey::new("ollama_open");
const OLLAMA_PULL: ControlKey = ControlKey::new("ollama_pull");
const OLLAMA_STOP: ControlKey = ControlKey::new("ollama_stop");
const OLLAMA_CHECK: ControlKey = ControlKey::new("ollama_check");
/// "Check again" beside each of the guide's buttons: its id starts with
/// that button's, so both join the guide's line.
const OLLAMA_CHECKS: [ControlKey; 5] = [
    OLLAMA_CHECK,
    ControlKey::new("ollama_get_check"),
    ControlKey::new("ollama_open_check"),
    ControlKey::new("ollama_pull_check"),
    // Under "Who answers" while nobody is chosen: what is found on this
    // Mac looked at again.
    ControlKey::new("engine_check"),
];
/// Claude Code's account, among those of this Mac, and the folder written
/// by hand for one elsewhere.
const ACCOUNT: ControlKey = ControlKey::new("claude_account");
const CLAUDE_CONFIG: ControlKey = ControlKey::new("claude_config");
/// Claude Code's model, and the answers to the warning before a heavy one
/// (their ids start with the choice's, so both buttons join the warning).
const MODEL_CHOICE: ControlKey = ControlKey::new("claude_model");
const MODEL_YES: ControlKey = ControlKey::new("claude_model_yes");
const MODEL_NO: ControlKey = ControlKey::new("claude_model_yes_not");
const REMARKS: ControlKey = ControlKey::new("remarks");
const SHORTCUT: ControlKey = ControlKey::new("shortcut");
const TALK: ControlKey = ControlKey::new("talk");
/// The menu's Brain submenu: who answers, as a place among
/// [`MIND_OFF`], [`MIND_LOCAL`], [`MIND_API`], then the Claude Code
/// accounts from [`MIND_CLAUDE`] on.
const MIND: ControlKey = ControlKey::new("menu_mind");
const MIND_OFF: usize = 0;
const MIND_LOCAL: usize = 1;
const MIND_API: usize = 2;
const MIND_CLAUDE: usize = 10;
const LONG: ControlKey = ControlKey::new("long");
const FLAIR: ControlKey = ControlKey::new("flair");
/// "How it speaks": "Customize", the text written in place of its kind's
/// voice, and back to that voice (its id starts with the text's, so the
/// button joins the box).
const VOICE_OWN: ControlKey = ControlKey::new("voice_own");
const VOICE_TEXT: ControlKey = ControlKey::new("voice_text");
const VOICE_BACK: ControlKey = ControlKey::new("voice_text_back");
/// The longest text kept for a voice, in characters: room for its kind's
/// voice as the user reads it (about 2,500 at most, the caillou's marked,
/// written in French) and some more.
pub(crate) const VOICE_MAX: usize = 3000;
/// The voice's box, in lines.
const VOICE_LINES: u8 = 10;
/// Memory: the consent, a thing written anew (item: its id), forgotten,
/// one added, a proposal kept or dropped (item: its place), everything.
const REMEMBER: ControlKey = ControlKey::new("remember");
const MEM_ITEM: ControlKey = ControlKey::new("mem_item");
/// A thing to write anew, and to forget (the forget's id starts with the
/// edit's, so both buttons join the thing's note).
const MEM_EDIT: ControlKey = ControlKey::new("mem_edit");
const MEM_ITEM_FORGET: ControlKey = ControlKey::new("mem_edit_forget");
const MEM_ADD: ControlKey = ControlKey::new("mem_add");
const MEM_KEEP: ControlKey = ControlKey::new("mem_keep");
/// Its id starts with the keep's, so both buttons join their note.
const MEM_DROP: ControlKey = ControlKey::new("mem_keep_not");
const FORGET: ControlKey = ControlKey::new("forget");
/// "Keep them": the erase asked about, not done.
const FORGET_NOT: ControlKey = ControlKey::new("forget_not");
/// Conversations: how long they are kept, when one starts afresh, a new
/// one, a past one reopened or forgotten (item: its place), all of them.
const KEEP: ControlKey = ControlKey::new("keep");
const FRESH: ControlKey = ControlKey::new("fresh");
const FRESH_TALK: ControlKey = ControlKey::new("fresh_talk");
const REOPEN: ControlKey = ControlKey::new("reopen");
const FORGET_TALK: ControlKey = ControlKey::new("forget_talk");
const FORGET_TALKS: ControlKey = ControlKey::new("forget_talks");
/// What the user asks, from the core.
const ASK: ControlKey = ControlKey::new("ask");
/// The answers to the question waiting.
const YES: ControlKey = ControlKey::new("yes");
const NO: ControlKey = ControlKey::new("no");
/// A remark to say again, from the core.
const REWORD: ControlKey = ControlKey::new("reword");

/// The earlier turns sent with a question.
const TURNS_SENT: usize = 8;
/// How long the conversation rests before the small check for something
/// to remember, and the least the user said since for it to run.
const PAUSE: Duration = Duration::from_secs(4 * 60);
const CHECK_WORDS: usize = 6;
/// The most tokens and letters of that check.
const CHECK_BUDGET: u32 = 160;
const CHECK_LETTERS: usize = 1200;
/// How long a question waits for the user's yes or no.
const CONFIRM_FOR: Duration = Duration::from_secs(120);
/// The polls a question waits for the survey before going without it.
const SURVEY_POLLS: u32 = 3;
/// How long the plan read stays fresh for the brain's page opened again,
/// and for a question.
const PLAN_FRESH: Duration = Duration::from_secs(2 * 60);
const PLAN_OLD: Duration = Duration::from_secs(6 * 60 * 60);
/// How long after the accounts' list changed an option picked is checked
/// against the list before: a sheet opened on that one may still be up.
const PICK_GUARD: Duration = Duration::from_secs(1);
/// A read Claude Code did not answer: how long before it is tried again,
/// and how many times in a row by itself (after that, with a question or
/// when the page opens).
const PLAN_RETRY: Duration = Duration::from_secs(30);
const PLAN_TRIES: u32 = 3;
/// How long what was found on this Mac stays fresh for the brain's page
/// opened again.
const SCOUT_FRESH: Duration = Duration::from_secs(5);
/// "Open Ollama" pressed: how often it is looked at again while it
/// starts, and how many times.
const RECHECK_EVERY: Duration = Duration::from_secs(2);
const RECHECK_TRIES: u32 = 10;
/// "Check again" pressed: how long the page says it looks, at least, so
/// a look that finds the same shows it was made.
const CHECK_SHOWN: Duration = Duration::from_millis(700);

/// Which engine thinks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineKind {
    /// The Claude Code CLI as the user installed it: never the engine a
    /// new install starts with, and the last one offered.
    Claude,
    /// No longer offered (it could read the user's files): kept so that
    /// settings saved with it still read, and say so instead of thinking
    /// elsewhere without a word.
    Codex,
    Api,
    /// A model running on this Mac: nothing then leaves it. The one
    /// picked for the user when it works already (see
    /// [`BrainPrefs::engine_set`]).
    #[default]
    Local,
}

/// The engines offered, in the page's order: Claude Code last.
const ENGINES: [EngineKind; 3] = [EngineKind::Local, EngineKind::Api, EngineKind::Claude];

/// The API servers offered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiPreset {
    #[default]
    Anthropic,
    OpenAi,
    Custom,
}

const API_PRESETS: [ApiPreset; 3] = [ApiPreset::Anthropic, ApiPreset::OpenAi, ApiPreset::Custom];

impl ApiPreset {
    fn id(self) -> &'static str {
        match self {
            ApiPreset::Anthropic => "anthropic",
            ApiPreset::OpenAi => "openai",
            ApiPreset::Custom => "custom",
        }
    }

    /// Its base URL; `None` for one the user writes.
    fn base(self) -> Option<&'static str> {
        match self {
            ApiPreset::Anthropic => Some("https://api.anthropic.com/v1"),
            ApiPreset::OpenAi => Some("https://api.openai.com/v1"),
            ApiPreset::Custom => None,
        }
    }

    fn model(self) -> &'static str {
        match self {
            ApiPreset::Anthropic => "claude-sonnet-5-5",
            ApiPreset::OpenAi => "gpt-5-mini",
            ApiPreset::Custom => "",
        }
    }
}

/// The local servers offered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalPreset {
    #[default]
    Ollama,
    LmStudio,
    Custom,
}

const LOCAL_PRESETS: [LocalPreset; 3] = [
    LocalPreset::Ollama,
    LocalPreset::LmStudio,
    LocalPreset::Custom,
];

impl LocalPreset {
    fn base(self) -> Option<&'static str> {
        match self {
            LocalPreset::Ollama => Some("http://localhost:11434/v1"),
            LocalPreset::LmStudio => Some("http://localhost:1234/v1"),
            LocalPreset::Custom => None,
        }
    }

    fn model(self) -> &'static str {
        match self {
            LocalPreset::Ollama => "llama3.2",
            LocalPreset::LmStudio => "local-model",
            LocalPreset::Custom => "",
        }
    }
}

/// How often it says the modules' remarks in its own words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Intensity {
    Off,
    /// Every other remark: for a small quota.
    #[default]
    Sometimes,
    Always,
}

const INTENSITIES: [Intensity; 3] = [Intensity::Off, Intensity::Sometimes, Intensity::Always];

/// Whether it keeps new things it learns about the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Remember {
    /// It proposes, and keeps after a yes ("Shall I remember that...?").
    #[default]
    Ask,
    Auto,
    Never,
}

const REMEMBERS: [Remember; 3] = [Remember::Ask, Remember::Auto, Remember::Never];

/// Where a long answer goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LongAnswers {
    #[default]
    Move,
    Offer,
}

const LONGS: [LongAnswers; 2] = [LongAnswers::Move, LongAnswers::Offer];

/// How marked its character is when it answers: the same voice either
/// way, plainer when subtle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Flair {
    Discreet,
    #[default]
    Marked,
}

const FLAIRS: [Flair; 2] = [Flair::Discreet, Flair::Marked];

/// What the user wrote for one kind's voice ("How it speaks").
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct OwnVoice {
    /// "Customize" is on: the text speaks in place of its kind's voice.
    pub(crate) on: bool,
    /// Empty: its kind's voice, as the prompt has it.
    pub(crate) text: String,
}

/// A voice's text as it is kept: trimmed, at most [`VOICE_MAX`]
/// characters.
pub(crate) fn tidy_voice(text: &str) -> String {
    let kept: String = text.trim().chars().take(VOICE_MAX).collect();
    kept.trim_end().to_string()
}

/// How long past conversations are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keep {
    Week,
    #[default]
    Month,
    Always,
    Never,
}

const KEEPS: [Keep; 4] = [Keep::Week, Keep::Month, Keep::Always, Keep::Never];

impl Keep {
    /// How long, in seconds; `None`: whatever their age.
    fn seconds(self) -> Option<u64> {
        match self {
            Keep::Week => Some(7 * DAY),
            Keep::Month => Some(31 * DAY),
            Keep::Always | Keep::Never => None,
        }
    }
}

/// When a conversation left a while starts afresh at the next question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fresh {
    #[default]
    HalfHour,
    Day,
    Never,
}

const FRESHES: [Fresh; 3] = [Fresh::HalfHour, Fresh::Day, Fresh::Never];

impl Fresh {
    fn seconds(self) -> Option<u64> {
        match self {
            Fresh::HalfHour => Some(30 * 60),
            Fresh::Day => Some(DAY),
            Fresh::Never => None,
        }
    }
}

const DAY: u64 = 24 * 60 * 60;

/// The brain's settings. The key is never here: only which presets have
/// one in the Keychain. Read leniently, field by field (see its
/// `Deserialize`): a value this build does not know keeps the default for
/// that field alone, and is written back as it was until the user changes
/// that very field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct BrainPrefs {
    pub(crate) on: bool,
    pub(crate) engine: EngineKind,
    /// Who answers was chosen: by the user, or by Wibble from what works
    /// on this Mac when the brain was first turned on. Until then nobody
    /// answers and the page shows none chosen. Saved before this was
    /// kept, a brain that was on, or set to something else than what a
    /// brain comes with or once came with (Claude Code, off and never
    /// used), counts as chosen.
    pub(crate) engine_set: bool,
    pub(crate) api_preset: ApiPreset,
    pub(crate) api_url: String,
    /// Empty: the preset's model.
    pub(crate) api_model: String,
    /// The API presets whose key is in the Keychain.
    pub(crate) keys: BTreeSet<String>,
    pub(crate) local_preset: LocalPreset,
    pub(crate) local_url: String,
    pub(crate) local_model: String,
    /// How often remarks are said its way, once chosen: see
    /// [`BrainPrefs::remarks`].
    pub(crate) remarks: Intensity,
    /// Whether the user picked `remarks` (saved before this, a choice
    /// other than the old default counts as one).
    pub(crate) remarks_chosen: bool,
    pub(crate) shortcut: bool,
    /// Claude Code's account: the folder it keeps its login and settings
    /// in, passed as `CLAUDE_CONFIG_DIR`; empty: the default account
    /// (`~/.claude`), run without that variable whatever the app was
    /// started with.
    pub(crate) claude_config: String,
    /// The model Claude Code answers with.
    pub(crate) claude_model: ModelChoice,
    /// The Claude plan as last read (its name alone, when it has one), so
    /// Auto picks from it at the next launch until it is read again.
    pub(crate) claude_plan: Option<Plan>,
    pub(crate) remember: Remember,
    pub(crate) long: LongAnswers,
    /// How marked its character is in its answers.
    pub(crate) flair: Flair,
    /// "How it speaks" written by the user, by kind of wibble
    /// (`creature::kind::Kind::id`): another kind chosen keeps it, and
    /// finds it again when chosen back.
    pub(crate) voices: BTreeMap<String, OwnVoice>,
    pub(crate) keep: Keep,
    pub(crate) fresh: Fresh,
    /// An answer may search the web, where the engine can (Claude Code,
    /// the Anthropic key): off until the user turns it on.
    pub(crate) search: bool,
    /// The saved values this build could not read, by field, as they were.
    #[serde(skip)]
    pub(crate) foreign: serde_json::Map<String, serde_json::Value>,
}

impl<'de> Deserialize<'de> for BrainPrefs {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        use serde::de::{DeserializeOwned, Error};
        use serde_json::{Map, Value};
        fn field<T: DeserializeOwned>(
            map: &Map<String, Value>,
            key: &str,
            slot: &mut T,
            foreign: &mut Map<String, Value>,
        ) {
            if let Some(value) = map.get(key) {
                match T::deserialize(value) {
                    Ok(read) => *slot = read,
                    Err(_) => {
                        foreign.insert(key.to_string(), value.clone());
                    }
                }
            }
        }
        let Value::Object(map) = Value::deserialize(input)? else {
            return Err(D::Error::custom("not an object"));
        };
        let mut p = BrainPrefs::default();
        let mut f = Map::new();
        field(&map, "on", &mut p.on, &mut f);
        field(&map, "engine", &mut p.engine, &mut f);
        // A brain turned on before any engine was written thought with
        // Claude Code, the engine it then came with: it keeps it.
        if p.on && !map.contains_key("engine") {
            p.engine = EngineKind::Claude;
        }
        field(&map, "api_preset", &mut p.api_preset, &mut f);
        field(&map, "api_url", &mut p.api_url, &mut f);
        field(&map, "api_model", &mut p.api_model, &mut f);
        field(&map, "keys", &mut p.keys, &mut f);
        field(&map, "local_preset", &mut p.local_preset, &mut f);
        field(&map, "local_url", &mut p.local_url, &mut f);
        field(&map, "local_model", &mut p.local_model, &mut f);
        field(&map, "remarks", &mut p.remarks, &mut f);
        field(&map, "remarks_chosen", &mut p.remarks_chosen, &mut f);
        field(&map, "shortcut", &mut p.shortcut, &mut f);
        field(&map, "claude_config", &mut p.claude_config, &mut f);
        field(&map, "claude_model", &mut p.claude_model, &mut f);
        field(&map, "claude_plan", &mut p.claude_plan, &mut f);
        field(&map, "remember", &mut p.remember, &mut f);
        field(&map, "long", &mut p.long, &mut f);
        field(&map, "flair", &mut p.flair, &mut f);
        field(&map, "voices", &mut p.voices, &mut f);
        field(&map, "keep", &mut p.keep, &mut f);
        field(&map, "fresh", &mut p.fresh, &mut f);
        field(&map, "search", &mut p.search, &mut f);
        field(&map, "engine_set", &mut p.engine_set, &mut f);
        // A brain already set to an engine keeps it.
        if !map.contains_key("engine_set") {
            // Claude Code was once what a brain came with: off, with
            // nothing of Claude Code ever read or chosen, it was written
            // there by Wibble, not picked by the user. It is offered
            // again, never picked in their place.
            let came_with_claude = !p.on
                && p.engine == EngineKind::Claude
                && p.claude_plan.is_none()
                && p.claude_config.is_empty()
                && p.claude_model == ModelChoice::default();
            if came_with_claude {
                p.engine = EngineKind::default();
            }
            p.engine_set = p.on
                || p.engine != EngineKind::Local
                || p.local_preset != LocalPreset::Ollama
                || !p.local_url.is_empty()
                || !p.local_model.is_empty();
        }
        p.foreign = f;
        Ok(p)
    }
}

impl Default for BrainPrefs {
    fn default() -> Self {
        Self {
            on: false,
            engine: EngineKind::default(),
            engine_set: false,
            api_preset: ApiPreset::Anthropic,
            api_url: String::new(),
            api_model: String::new(),
            keys: BTreeSet::new(),
            local_preset: LocalPreset::Ollama,
            local_url: String::new(),
            local_model: String::new(),
            remarks: Intensity::Sometimes,
            remarks_chosen: false,
            shortcut: true,
            claude_config: String::new(),
            claude_model: ModelChoice::Auto,
            claude_plan: None,
            remember: Remember::Ask,
            long: LongAnswers::Move,
            flair: Flair::Marked,
            voices: BTreeMap::new(),
            keep: Keep::Month,
            fresh: Fresh::HalfHour,
            search: false,
            foreign: serde_json::Map::new(),
        }
    }
}

impl BrainPrefs {
    /// The text the user wrote for the voice of `kind`, while "Customize"
    /// is on and it is not blank.
    pub(crate) fn own_voice(&self, kind: &str) -> Option<&str> {
        self.voices
            .get(kind)
            .filter(|own| own.on && !own.text.trim().is_empty())
            .map(|own| own.text.as_str())
    }

    /// How often it says remarks its way: what the user chose, else Off
    /// with Claude Code (each rewording spends some of the user's quota)
    /// and Sometimes with the other engines.
    pub(crate) fn remarks(&self) -> Intensity {
        if self.remarks_chosen || self.remarks != Intensity::Sometimes {
            return self.remarks;
        }
        match self.engine {
            EngineKind::Claude => Intensity::Off,
            _ => Intensity::Sometimes,
        }
    }

    fn api_model(&self) -> String {
        or(&self.api_model, self.api_preset.model())
    }

    fn local_model(&self) -> String {
        or(&self.local_model, self.local_preset.model())
    }

    fn api_base(&self) -> String {
        self.api_preset
            .base()
            .map_or_else(|| self.api_url.trim().to_string(), str::to_string)
    }

    fn local_base(&self) -> String {
        self.local_preset
            .base()
            .map_or_else(|| self.local_url.trim().to_string(), str::to_string)
    }

    /// The config folder of the account chosen for Claude Code, `~`
    /// opened on `home`; `None`: the default account.
    fn claude_config(&self, home: Option<&std::path::Path>) -> Option<PathBuf> {
        accounts::folder_of(&self.claude_config, home)
    }

    /// Whether the engine chosen can search the web: Claude Code, or a
    /// key with the Anthropic preset. A local model never: nothing leaves
    /// the Mac.
    pub(crate) fn can_search(&self) -> bool {
        match self.engine {
            EngineKind::Claude => true,
            EngineKind::Api => self.api_preset == ApiPreset::Anthropic,
            EngineKind::Codex | EngineKind::Local => false,
        }
    }

    /// Whether an answer searches the web: turned on, and the engine can.
    fn searches(&self) -> bool {
        self.search && self.engine_set && self.can_search()
    }

    fn tool(&self) -> Option<Tool> {
        match self.engine {
            EngineKind::Claude if self.engine_set => Some(Tool::Claude),
            _ => None,
        }
    }

    /// The model Ollama is asked about: the local one while Ollama is the
    /// local server, else the one Ollama comes with here.
    fn ollama_model(&self) -> String {
        match self.local_preset {
            LocalPreset::Ollama => self.local_model(),
            _ => LocalPreset::Ollama.model().to_string(),
        }
    }

    /// Whether the local model runs in Ollama on this Mac: the guide's
    /// case.
    fn with_ollama(&self) -> bool {
        self.engine_set
            && self.engine == EngineKind::Local
            && self.local_preset == LocalPreset::Ollama
    }
}

fn or(text: &str, default: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        default.to_string()
    } else {
        text.to_string()
    }
}

/// What to build an engine from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spec {
    Cli {
        tool: Tool,
        program: PathBuf,
        isolation: Isolation,
        dir: PathBuf,
        /// Its `CLAUDE_CONFIG_DIR`; `None`: the default account, run
        /// without that variable.
        config: Option<PathBuf>,
        /// What `--model` is given.
        model: Model,
        /// It may search the web (an answer, "Search the web" on).
        search: bool,
    },
    /// Anthropic's own Messages API with its web search (an answer with
    /// "Search the web" on and the Anthropic key); `key` as for
    /// `Compatible`.
    Native {
        endpoint: Endpoint,
        key: Option<String>,
    },
    /// An OpenAI-compatible server; `key` names the Keychain account its
    /// key is read from, on the engine's thread, when it is asked.
    Compatible {
        endpoint: Endpoint,
        key: Option<String>,
    },
}

/// The key store, shared with the engines' threads.
pub type SharedSecrets = Arc<dyn Secrets + Send + Sync>;

/// Builds the engine of a spec.
pub type Make = Box<dyn Fn(&Spec) -> Box<dyn Engine>>;
/// Looks for a CLI and how it can be kept apart (blocking, on a thread):
/// the tool, and whether the login shell may be asked.
pub type Find = Arc<dyn Fn(Tool, bool) -> Option<Found> + Send + Sync>;
/// Reads the user's Claude plan (blocking, on a thread): the program
/// found, its config folder and the neutral folder it runs in.
pub type ReadPlan = Arc<
    dyn Fn(&std::path::Path, Option<&std::path::Path>, &std::path::Path) -> Option<Plan>
        + Send
        + Sync,
>;

/// What Wibble finds on this Mac for the engines it offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Findings {
    /// Where Ollama stands for the local model.
    pub ollama: OllamaState,
    /// The models Ollama holds, as the user would write them (the first
    /// few): named when the one wanted is not among them.
    pub models: Vec<String>,
    /// Claude Code is in one of the places its installers put it: looked
    /// at by name, never run.
    pub claude: bool,
}

/// What a click on the guide opens outside Wibble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    /// Ollama's download page, in the browser.
    OllamaDownload,
    /// The Ollama app.
    OllamaApp,
}

/// Looks at this Mac for the local model named (blocking, on a thread).
pub type Look = Arc<dyn Fn(&str) -> Findings + Send + Sync>;
/// Downloads the model named through Ollama, its progress told as it
/// moves, until its end or its stop (blocking, on a thread).
pub type Pull =
    Arc<dyn Fn(&str, &mut dyn FnMut(Progress), &Stop) -> Result<(), String> + Send + Sync>;

/// How the brain looks at this Mac and acts on it for the engines: all of
/// it at the user's doing (the brain's page on view, a click), nothing
/// started by itself.
#[derive(Clone)]
pub struct Scout {
    pub look: Look,
    /// Whether Ollama is installed: names looked at, nothing waited for.
    pub installed: Arc<dyn Fn() -> bool + Send + Sync>,
    pub pull: Pull,
    pub open: Arc<dyn Fn(Open) + Send + Sync>,
}

impl Scout {
    /// This Mac: Ollama's usual places and its server on `localhost`,
    /// Claude Code's usual places (never run), the browser and the app
    /// opened by the system.
    pub fn real() -> Scout {
        let curl = || std::path::Path::new(openai::CURL);
        Scout {
            look: Arc::new(move |model| {
                let home = home_dir();
                let installed = ollama::installed(home.as_deref());
                let (ollama, models) = ollama::look(ollama::BASE, model, &installed, curl());
                Findings {
                    ollama,
                    models,
                    claude: home.as_deref().is_some_and(|home| {
                        cli::find_in(&cli::places(home), Tool::Claude.binary()).is_some()
                    }),
                }
            }),
            installed: Arc::new(|| ollama::installed(home_dir().as_deref()).any()),
            pull: Arc::new(move |model, progress, stop| {
                ollama::pull(ollama::BASE, model, curl(), progress, stop)
            }),
            open: Arc::new(|what| {
                let opened = match what {
                    Open::OllamaDownload => crate::ui::open::url(ollama::DOWNLOAD),
                    Open::OllamaApp => ollama::installed(home_dir().as_deref())
                        .app
                        .is_some_and(|app| crate::ui::open::file(&app)),
                };
                if !opened {
                    crate::log::warning!("could not open {what:?}");
                }
            }),
        }
    }

    /// For snapshots and tests: `findings` whatever this Mac holds,
    /// nothing opened, nothing downloaded.
    pub fn fixed(findings: Findings) -> Scout {
        let installed = findings.ollama != OllamaState::Absent;
        Scout {
            look: Arc::new(move |_| findings.clone()),
            installed: Arc::new(move || installed),
            pull: Arc::new(|_, _, _| Err("stopped".to_string())),
            open: Arc::new(|_| {}),
        }
    }

    /// A Mac with nothing on it: no Ollama, no Claude Code.
    pub fn bare() -> Scout {
        Scout::fixed(Findings {
            ollama: OllamaState::Absent,
            models: Vec::new(),
            claude: false,
        })
    }
}

/// What the brain is made with: real ones in the app, fakes in tests.
pub struct Parts {
    pub secrets: SharedSecrets,
    pub memory: Memory,
    /// The neutral folder the CLIs run in.
    pub dir: Option<PathBuf>,
    pub make: Make,
    pub find: Find,
    pub plan: ReadPlan,
    /// The user's home folder, where the accounts are looked for and `~`
    /// opens; `None`: no account is listed but the default one.
    pub home: Option<PathBuf>,
    /// The `CLAUDE_CONFIG_DIR` the app was started with: an account
    /// offered, never one taken without being chosen.
    pub inherited: Option<PathBuf>,
    /// Asks Claude Code about one account of the list.
    pub status: ReadStatus,
    /// Looks at this Mac for the engines, and acts on it at a click.
    pub scout: Scout,
}

impl Parts {
    /// The Keychain, the memory file and the folder in the support folder,
    /// the real engines.
    pub fn real() -> Parts {
        let support = crate::paths::support_dir();
        let secrets: SharedSecrets = Arc::new(Keychain::wibble());
        let make: Make = {
            let secrets = Arc::clone(&secrets);
            Box::new(move |spec| real_engine(spec, &secrets))
        };
        Parts {
            secrets,
            memory: Memory::in_dir(support.as_deref()),
            dir: support.map(|dir| dir.join("brain")),
            make,
            find: Arc::new(cli::find),
            // A safe boot runs nothing of Claude Code by itself.
            plan: Arc::new(|program, config, dir| {
                if crate::safe_boot::enabled() {
                    Some(Plan::Unknown)
                } else {
                    cli::read_plan(program, config, dir)
                }
            }),
            home: home_dir(),
            inherited: std::env::var_os(cli::CONFIG_DIR)
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from),
            status: Arc::new(|program, config, dir, stop| {
                if crate::safe_boot::enabled() {
                    None
                } else {
                    cli::read_status(program, config, dir, stop)
                }
            }),
            scout: Scout::real(),
        }
    }
}

/// The user's home folder, from `HOME`.
/// What the welcome's brain step says of this Mac: whether Ollama (its
/// app or its command) and Claude Code (its command) are where their
/// installers put them. Names looked at only: nothing is opened, run or
/// asked, and nothing waits.
pub fn found_here() -> (bool, bool) {
    let home = home_dir();
    let ollama = ollama::installed(home.as_deref()).any();
    let claude = home
        .as_deref()
        .is_some_and(|home| cli::find_in(&cli::places(home), Tool::Claude.binary()).is_some());
    (ollama, claude)
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
}

/// What answers, in a few words for the engine: "Claude Sonnet by
/// Anthropic, through Claude Code", "gpt-5 through an API", "qwen3, a
/// model running on this Mac".
pub fn engine_words(spec: &Spec, kind: EngineKind) -> String {
    match spec {
        Spec::Cli { model, .. } => {
            let alias = model.alias();
            let mut name = alias[..1].to_uppercase();
            name.push_str(&alias[1..]);
            format!("Claude {name} by Anthropic, through Claude Code")
        }
        Spec::Native { endpoint, .. } => {
            format!("{} by Anthropic, through its API", endpoint.model)
        }
        Spec::Compatible { endpoint, .. } if kind == EngineKind::Local => {
            format!("{}, a model running on this Mac", endpoint.model)
        }
        Spec::Compatible { endpoint, .. } => format!("{}, through an API", endpoint.model),
    }
}

/// The Mac's time zone and region, for the data: "Europe/Paris time,
/// region France" (the region's name in English; macOS 14 has
/// `regionCode`).
pub fn mac_place() -> String {
    use objc2_foundation::{NSLocale, NSString, NSTimeZone};
    let zone = NSTimeZone::localTimeZone().name().to_string();
    let english = NSLocale::localeWithLocaleIdentifier(&NSString::from_str("en_US"));
    let region = NSLocale::currentLocale()
        .regionCode()
        .map(|code| {
            english
                .localizedStringForCountryCode(&code)
                .map_or_else(|| code.to_string(), |name| name.to_string())
        })
        .unwrap_or_default();
    prompt::place_words(&zone, &region)
}

fn real_engine(spec: &Spec, secrets: &SharedSecrets) -> Box<dyn Engine> {
    match spec {
        Spec::Cli {
            program,
            isolation,
            dir,
            config,
            model,
            search,
            ..
        } => Box::new(cli::Cli {
            program: program.clone(),
            isolation: *isolation,
            model: *model,
            config: config.clone(),
            dir: dir.clone(),
            search: *search,
        }),
        Spec::Native { endpoint, key } => {
            let mut engine = messages::Native::new(endpoint.clone());
            engine.key_from = key
                .as_ref()
                .map(|account| (Arc::clone(secrets), account.clone()));
            Box::new(engine)
        }
        Spec::Compatible { endpoint, key } => {
            let mut engine = openai::Compatible::new(endpoint.clone());
            engine.key_from = key
                .as_ref()
                .map(|account| (Arc::clone(secrets), account.clone()));
            Box::new(engine)
        }
    }
}

/// Where a CLI was looked for.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Lookup {
    Looking,
    Found(Found),
    Missing,
}

/// What is known of an account of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// Not asked (Claude Code not found yet, or not one that can say).
    Unasked,
    /// Claude Code is being asked.
    Asking,
    Said(Status),
    /// It did not answer.
    Silent,
}

/// What a running engine is for.
enum Purpose {
    Answer,
    Reword {
        original: String,
    },
    /// The small check for something to remember; `asked`: the user
    /// asked to remember (kept at once, whatever the consent).
    Check {
        asked: bool,
    },
}

/// An engine at work; dropping it kills what it runs (a new question in
/// place of the one before, the brain turned off).
struct Job {
    purpose: Purpose,
    running: engine::Running,
    /// The answer so far, from its pieces.
    so_far: String,
    /// The words of the web search under way, until the answer goes on.
    searching: Option<String>,
}

impl Job {
    fn new(purpose: Purpose, running: engine::Running) -> Job {
        Job {
            purpose,
            running,
            so_far: String::new(),
            searching: None,
        }
    }
}

/// What a download under way says.
enum Pulled {
    Progress(Progress),
    Ended(Result<(), String>),
}

/// A model being downloaded through Ollama, at the user's click; dropping
/// it stops it (Cancel, the brain turned off, another engine or model).
struct Download {
    model: String,
    events: Receiver<Pulled>,
    stop: Stop,
    progress: Progress,
}

impl Drop for Download {
    fn drop(&mut self) {
        self.stop.stop();
    }
}

/// What waits for the user's yes or no.
#[derive(Clone, Debug, PartialEq)]
enum Pending {
    Act {
        offer: Offer,
        question: String,
    },
    Remember {
        thing: String,
        kind: memory::Kind,
        question: String,
    },
    /// A watch to set: the question is made from the rule itself. A
    /// clock one asked "in N minutes" keeps its delay (`within`), counted
    /// again from the yes.
    Watch {
        rule: Rule,
        within: Option<u16>,
        question: String,
    },
}

/// A yes given, checked against a fresh survey before it is done.
#[derive(Clone, Debug, PartialEq)]
enum Checking {
    Act(Offer),
    Watch(Rule, Option<u16>),
    /// A watch handed to the Watches module: what to say once the next
    /// survey shows it there.
    Set(Rule, &'static str),
}

impl Pending {
    fn question(&self) -> &str {
        match self {
            Pending::Act { question, .. }
            | Pending::Remember { question, .. }
            | Pending::Watch { question, .. } => question,
        }
    }
}

pub struct Brain {
    prefs: BrainPrefs,
    /// The names given to Claude Code's accounts and the folders added by
    /// hand, shared with the coding agents' cards.
    names: crate::modules::claude_accounts::Names,
    /// The settings as read at start, to tell a field the user changed
    /// from one still holding a value this build could not read.
    prefs_read: serde_json::Value,
    /// The memory file could not be read: it is moved aside before the
    /// first write, never written over.
    store_unread: bool,
    /// The same for the conversations file.
    book_unread: bool,
    parts: Parts,
    /// What it remembers.
    store: memory::Store,
    /// The conversation going on and the past ones.
    book: history::Book,
    shelf: history::Shelf,
    /// The user's words not yet looked at for something to remember.
    unchecked: Vec<String>,
    /// When the last turn was said: the check waits for a pause.
    last_turn: Option<Instant>,
    /// A natural moment came (a conversation ended, "remember that..."):
    /// the check runs as soon as nothing else does; `true` when the user
    /// asked to remember.
    check_soon: Option<bool>,
    check: Option<Job>,
    /// The letters of memory sent with the last question.
    memory_sent: usize,
    /// What the memory's page says of the last thing written there.
    memory_note: Option<&'static str>,
    /// The thing being written anew on the memory's page.
    editing: Option<u32>,
    /// "Forget everything" pressed once: the page asks to be sure.
    forget_armed: bool,
    /// The proposals already asked about in a conversation: each is asked
    /// once, then waits on the memory's page.
    proposals_asked: Vec<String>,
    /// The answer so far, while one comes.
    partial: String,
    /// The words of the web search shown under it, while one runs.
    searching_shown: Option<String>,
    /// A question waiting for the survey, and the polls it waited.
    question: Option<(String, u32)>,
    answer: Option<Job>,
    reword: Option<Job>,
    /// The offers of the survey the last question was asked with.
    offers: Vec<Offer>,
    pending: Option<(Pending, Instant)>,
    /// When it was asked, on the wall clock (seconds since 1970): an
    /// `Instant` stops while the Mac sleeps, and a question asked before
    /// the lid closed must not wait for a yes the next morning.
    pending_at: u64,
    /// An offer the user said yes to, checked on the next poll against the
    /// survey asked for then.
    checking: Option<Checking>,
    claude: Option<Lookup>,
    lookups: Vec<(Tool, Receiver<Option<Found>>)>,
    /// The user's Claude plan as last read, and when.
    plan: Option<(Plan, Instant)>,
    /// A read of it under way.
    plan_reading: Option<Receiver<Option<Plan>>>,
    /// It is to be read again as soon as Claude Code is found (turned on,
    /// looked for again, another config folder, a sign-in trouble, Auto
    /// chosen again).
    plan_due: bool,
    /// The reads in a row Claude Code did not answer, and when the last
    /// one ended: tried again after [`PLAN_RETRY`].
    plan_missed: Option<(u32, Instant)>,
    /// The Claude Code accounts of this Mac as last listed, the default
    /// one first, and what Claude Code said of each. Empty until the
    /// first look.
    accounts: Vec<(accounts::Account, Told)>,
    /// When the last look at them started.
    accounts_at: Option<Instant>,
    /// A look under way.
    looking: Option<Receiver<accounts::Seen>>,
    /// What stops its runs when nobody waits for it any more.
    halt: accounts::Halt,
    /// The accounts offered before the list last changed, and when: an
    /// option picked right then may come from a sheet opened on them.
    offered_before: Option<(Vec<accounts::Account>, Instant)>,
    /// They are to be looked at again as soon as the page is on view
    /// (turned on, Claude Code found or looked for again, a folder
    /// written by hand).
    accounts_due: bool,
    /// "Another folder" picked: its field shows, the account unchanged
    /// until a folder is written there.
    other_open: bool,
    /// The brain's page of Settings was on view at the last poll: the
    /// plan is read again when it opens, if it is older than
    /// [`PLAN_FRESH`], and so are the accounts.
    page_open: bool,
    /// A heavy model picked, not applied until the user confirms it, and
    /// when: it goes back by itself after [`CONFIRM_FOR`], or when the
    /// page is left.
    model_asked: Option<(ModelChoice, Instant)>,
    /// What this Mac was last seen to hold for the engines, and when.
    findings: Option<(Findings, Instant)>,
    /// A look at it under way.
    scouting: Option<Receiver<Findings>>,
    /// It is to be looked at as soon as the brain's page is on view (the
    /// brain turned on, a local model chosen, its name changed).
    scout_due: bool,
    /// "Open Ollama" pressed: the looks left while it starts, and when
    /// the next one comes.
    recheck: Option<(u32, Instant)>,
    /// "Check again" pressed, and when: the page says it looks until the
    /// look is back, [`CHECK_SHOWN`] at least.
    looking_again: Option<Instant>,
    /// The model being downloaded.
    download: Option<Download>,
    /// Why the last download did not end, and of which model.
    download_failed: Option<(String, String)>,
    /// Who answers was picked by Wibble from what it found, said on the
    /// page until the user chooses.
    picked_here: bool,
    /// Remarks heard: every other one is said again with "Sometimes".
    remarks_heard: u32,
    /// The user asked something since the brain started: until then a
    /// remark is not sent to an API, so its key (and a Keychain prompt)
    /// never comes for something the user did not start.
    asked: bool,
}

impl Brain {
    pub fn new() -> Brain {
        Brain::with(Parts::real())
    }

    pub fn with(parts: Parts) -> Brain {
        let shelf = history::Shelf::in_dir(parts.memory.dir());
        Brain {
            prefs: BrainPrefs::default(),
            prefs_read: serde_json::Value::Null,
            store_unread: false,
            book_unread: false,
            parts,
            store: memory::Store::default(),
            book: history::Book::default(),
            shelf,
            unchecked: Vec::new(),
            last_turn: None,
            check_soon: None,
            check: None,
            memory_sent: 0,
            memory_note: None,
            editing: None,
            forget_armed: false,
            proposals_asked: Vec::new(),
            partial: String::new(),
            searching_shown: None,
            question: None,
            answer: None,
            reword: None,
            offers: Vec::new(),
            pending: None,
            pending_at: 0,
            checking: None,
            claude: None,
            lookups: Vec::new(),
            plan: None,
            plan_reading: None,
            plan_due: true,
            plan_missed: None,
            accounts: Vec::new(),
            accounts_at: None,
            looking: None,
            halt: accounts::Halt::default(),
            names: crate::modules::claude_accounts::Names::default(),
            offered_before: None,
            accounts_due: true,
            other_open: false,
            page_open: false,
            model_asked: None,
            findings: None,
            scouting: None,
            scout_due: true,
            recheck: None,
            looking_again: None,
            download: None,
            download_failed: None,
            picked_here: false,
            remarks_heard: 0,
            asked: false,
        }
    }

    /// The settings written; a field still at what was read keeps the value
    /// this build could not read, so a newer build finds its own again.
    fn save(&self, host: &mut dyn Host) {
        let mut value = serde_json::to_value(&self.prefs).unwrap_or_default();
        if let serde_json::Value::Object(map) = &mut value {
            for (key, raw) in &self.prefs.foreign {
                if map.get(key) == self.prefs_read.get(key) {
                    map.insert(key.clone(), raw.clone());
                }
            }
        }
        if let Err(why) = host.prefs().write(&value) {
            crate::log::warning!("the brain's settings were not saved: {why}");
            let text = host.tr().with("brain.unsaved", &[("why", &why)]);
            host.problem(Some(text));
        }
    }

    fn lookup(&self, tool: Tool) -> Option<&Lookup> {
        match tool {
            Tool::Claude => self.claude.as_ref(),
        }
    }

    fn set_lookup(&mut self, tool: Tool, lookup: Lookup) {
        match tool {
            Tool::Claude => self.claude = Some(lookup),
        }
    }

    /// Looks for the chosen CLI on a thread, unless it is known (or `again`).
    fn look_for_cli(&mut self, again: bool) {
        let Some(tool) = self.prefs.tool() else {
            return;
        };
        if !self.prefs.on || (!again && self.lookup(tool).is_some()) {
            return;
        }
        if self.lookups.iter().any(|(t, _)| *t == tool) {
            return;
        }
        self.set_lookup(tool, Lookup::Looking);
        let (sender, receiver) = std::sync::mpsc::channel();
        let find = Arc::clone(&self.parts.find);
        let shell = !crate::safe_boot::enabled();
        let started = std::thread::Builder::new()
            .name("wibble-brain-find".into())
            .spawn(move || {
                let _ = sender.send(find(tool, shell));
            });
        if started.is_ok() {
            self.lookups.push((tool, receiver));
        } else {
            self.set_lookup(tool, Lookup::Missing);
        }
    }

    /// Looks at this Mac on a thread, unless a look is under way: where
    /// Ollama stands for the local model, whether Claude Code is there.
    fn scout(&mut self, now: Instant) {
        if self.scouting.is_some() {
            return;
        }
        self.scout_due = false;
        let look = Arc::clone(&self.parts.scout.look);
        let model = self.prefs.ollama_model();
        let (sender, receiver) = std::sync::mpsc::channel();
        let started = std::thread::Builder::new()
            .name("wibble-brain-scout".into())
            .spawn(move || {
                let _ = sender.send(look(&model));
            });
        if started.is_ok() {
            self.scouting = Some(receiver);
        }
        // Not asked again at once, whatever comes of it.
        if let Some((_, at)) = &mut self.findings {
            *at = now;
        }
    }

    /// What a look found: kept, and, while nobody answers yet, the one
    /// that works already is picked. A local model whose Ollama is ready
    /// first, then a key already saved; never Claude Code, which waits
    /// for the user's own choice.
    fn found(&mut self, findings: Findings, now: Instant, host: &mut dyn Host) {
        let ollama = findings.ollama;
        if self.ollama() != Some(ollama) {
            // The menu offers the local model once Ollama is ready.
            host.changed(Part::Menu);
        }
        self.findings = Some((findings, now));
        if !matches!(ollama, OllamaState::Closed { .. }) {
            self.recheck = None;
        }
        if self.prefs.on && !self.prefs.engine_set {
            let p = &self.prefs;
            let works = if ollama == OllamaState::Ready && p.local_preset == LocalPreset::Ollama {
                Some(EngineKind::Local)
            } else if p.keys.contains(p.api_preset.id()) {
                Some(EngineKind::Api)
            } else {
                None
            };
            if let Some(engine) = works {
                self.prefs.engine = engine;
                self.prefs.engine_set = true;
                self.picked_here = true;
                self.save(host);
                host.changed(Part::Conversation);
            }
        }
        host.changed(Part::Settings);
    }

    /// Where Ollama stands, as last seen.
    fn ollama(&self) -> Option<OllamaState> {
        self.findings.as_ref().map(|(findings, _)| findings.ollama)
    }

    /// Starts the download of the local model through Ollama, on a
    /// thread: only at the user's click, one at a time.
    fn start_download(&mut self) {
        if self.download.is_some() || !self.prefs.with_ollama() {
            return;
        }
        let model = self.prefs.local_model();
        let pull = Arc::clone(&self.parts.scout.pull);
        let stop = Stop::default();
        let (sender, receiver) = std::sync::mpsc::channel();
        let started = {
            let (model, stop) = (model.clone(), stop.clone());
            std::thread::Builder::new()
                .name("wibble-brain-pull".into())
                .spawn(move || {
                    let told = sender.clone();
                    let ended = pull(
                        &model,
                        &mut |progress| {
                            let _ = told.send(Pulled::Progress(progress));
                        },
                        &stop,
                    );
                    let _ = sender.send(Pulled::Ended(ended));
                })
        };
        self.download_failed = None;
        if started.is_ok() {
            self.download = Some(Download {
                model,
                events: receiver,
                stop,
                progress: Progress::default(),
            });
        }
    }

    /// What the download under way said since the last poll.
    fn hear_download(&mut self, now: Instant, host: &mut dyn Host) {
        let Some(download) = &mut self.download else {
            return;
        };
        let before = download.progress;
        let mut ended = None;
        loop {
            match download.events.try_recv() {
                Ok(Pulled::Progress(progress)) => download.progress = progress,
                Ok(Pulled::Ended(result)) => {
                    ended = Some(result);
                    break;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    ended = Some(Err("the download stopped".to_string()));
                    break;
                }
            }
        }
        let Some(result) = ended else {
            // Said again only when what the page reads of it moved.
            let read = |p: Progress| (p.percent(), p.done / 100_000_000, p.checking);
            if read(download.progress) != read(before) {
                host.changed(Part::Settings);
            }
            return;
        };
        let model = download.model.clone();
        self.download = None;
        match result {
            Ok(()) => {
                // It is there: no need to ask again to know.
                if let Some((findings, at)) = &mut self.findings {
                    findings.ollama = OllamaState::Ready;
                    *at = now;
                }
            }
            Err(why) if why == "stopped" => {}
            Err(why) => {
                // Ollama gone meanwhile: the guide says so after a look.
                self.scout_due = true;
                // Its words may name a file of the user's folder.
                let why = match home_dir() {
                    Some(home) => why.replace(&home.display().to_string(), "~"),
                    None => why,
                };
                self.download_failed = Some((model, why));
            }
        }
        host.changed(Part::Settings);
    }

    /// The download under way given up, and what the last one said.
    fn drop_download(&mut self) {
        self.download = None;
        self.download_failed = None;
    }

    /// The neutral folder the CLI runs in.
    fn cli_dir(&self) -> PathBuf {
        self.parts.dir.clone().unwrap_or_else(std::env::temp_dir)
    }

    /// The config folder of the account chosen; `None`: the default one.
    fn config(&self) -> accounts::Account {
        self.prefs.claude_config(self.parts.home.as_deref())
    }

    /// The accounts the page offers, the default one first: those last
    /// listed (the default one, the `.claude-<name>` folders of the home
    /// folder, the folder the app was started with), and before the first
    /// look the default one and the one chosen if it is named as an
    /// account. A folder elsewhere, written by hand, is not among them:
    /// it shows in its field.
    fn offered(&self) -> Vec<(accounts::Account, Told)> {
        let home = self.parts.home.as_deref();
        let added = &self.names.folders;
        let named = |dir: &std::path::Path| {
            home.is_some_and(|home| accounts::short_name(dir, home).is_some())
                || added.iter().any(|folder| folder == dir)
        };
        if self.accounts.is_empty() {
            let mut list = vec![(None, Told::Unasked)];
            if let Some(dir) = self.config().filter(|dir| named(dir)) {
                list.push((Some(dir), Told::Unasked));
            }
            return list;
        }
        self.accounts
            .iter()
            .filter(|(account, _)| match account {
                None => true,
                Some(dir) => named(dir) || self.parts.inherited.as_deref() == Some(dir),
            })
            .cloned()
            .collect()
    }

    /// The Claude Code accounts the menu offers: those of the page once
    /// looked at, else the folders of this Mac (none when Claude Code was
    /// never used here); the one chosen always among them.
    fn menu_accounts(&self) -> Vec<accounts::Account> {
        let chosen = self.config();
        let mut list = if !self.accounts.is_empty() {
            self.offered_accounts()
        } else if let Some(home) = self.parts.home.as_deref() {
            let found = matches!(self.lookup(Tool::Claude), Some(Lookup::Found(_)));
            let mut list = accounts::candidates_with(
                home,
                self.parts.inherited.as_deref(),
                None,
                &self.names.folders,
            );
            if !found && !accounts::default_dir(home).is_dir() {
                list.retain(Option::is_some);
            }
            list
        } else {
            Vec::new()
        };
        if self.prefs.engine == EngineKind::Claude && !list.contains(&chosen) {
            list.push(chosen);
        }
        list
    }

    /// The Brain submenu's choice: the brain on or off, the engine and
    /// the account, each through the page's own way.
    fn menu_mind(&mut self, pick: usize, host: &mut dyn Host) {
        let account = pick
            .checked_sub(MIND_CLAUDE)
            .and_then(|at| self.menu_accounts().get(at).cloned());
        let engine = match pick {
            MIND_OFF => {
                self.input(
                    Input {
                        key: ON,
                        value: Value::Set(false),
                    },
                    host,
                );
                host.changed(Part::Menu);
                return;
            }
            MIND_LOCAL => 0,
            MIND_API => 1,
            _ if account.is_some() => 2,
            _ => return,
        };
        self.input(
            Input {
                key: ON,
                value: Value::Set(true),
            },
            host,
        );
        self.input(
            Input {
                key: ENGINE,
                value: Value::Pick(engine),
            },
            host,
        );
        if let Some(account) = account {
            let saved = accounts::saved_as(&account, self.parts.home.as_deref());
            self.input(
                Input {
                    key: CLAUDE_CONFIG,
                    value: Value::Text(saved),
                },
                host,
            );
        }
        host.changed(Part::Menu);
    }

    /// What Claude Code said of `account`, if it is listed.
    fn told(&self, account: &accounts::Account) -> Told {
        self.accounts
            .iter()
            .find(|(listed, _)| listed == account)
            .map_or(Told::Unasked, |(_, told)| *told)
    }

    /// Looks at the accounts of this Mac on a thread: their folders
    /// listed by name, then each asked to Claude Code when it can say
    /// (found, kept apart, with `auth`); listed only otherwise.
    fn look_at_accounts(&mut self, now: Instant) {
        let Some(home) = self.parts.home.clone() else {
            return;
        };
        self.load_names();
        self.accounts_due = false;
        self.accounts_at = Some(now);
        self.halt = accounts::Halt::default();
        let program = match self.lookup(Tool::Claude) {
            Some(Lookup::Found(found)) if found.isolation != Isolation::Unsure && found.auth => {
                Some(found.path.clone())
            }
            _ => None,
        };
        let look = accounts::Look {
            home,
            extra: self.names.folders.clone(),
            inherited: self.parts.inherited.clone(),
            saved: self.config(),
            program,
            dir: self.cli_dir(),
            read: Arc::clone(&self.parts.status),
            halt: self.halt.clone(),
        };
        let (sender, receiver) = std::sync::mpsc::channel();
        let started = std::thread::Builder::new()
            .name("wibble-brain-accounts".into())
            .spawn(move || accounts::look(look, sender));
        if started.is_ok() {
            self.looking = Some(receiver);
        }
    }

    /// The look under way given up (the brain off, another engine): what
    /// it runs is stopped, what it would say is not heard.
    fn drop_look(&mut self) {
        self.looking = None;
        self.halt.halt();
    }

    /// The accounts offered, without what is known of each.
    fn offered_accounts(&self) -> Vec<accounts::Account> {
        self.offered()
            .into_iter()
            .map(|(account, _)| account)
            .collect()
    }

    /// What the look under way sent since the last poll.
    fn hear_accounts(&mut self, now: Instant, host: &mut dyn Host) {
        let Some(receiver) = &self.looking else {
            return;
        };
        let mut heard = Vec::new();
        let ended = loop {
            match receiver.try_recv() {
                Ok(seen) => heard.push(seen),
                Err(TryRecvError::Empty) => break false,
                Err(TryRecvError::Disconnected) => break true,
            }
        };
        let asking = matches!(
            self.lookup(Tool::Claude),
            Some(Lookup::Found(found)) if found.isolation != Isolation::Unsure && found.auth
        );
        let before = self.accounts.clone();
        let offered = self.offered_accounts();
        for seen in heard {
            match seen {
                // What was said of an account stays until it is said anew.
                accounts::Seen::List(list) => {
                    self.accounts = list
                        .into_iter()
                        .map(|account| {
                            let told = match self.told(&account) {
                                said @ Told::Said(_) => said,
                                _ if asking => Told::Asking,
                                _ => Told::Unasked,
                            };
                            (account, told)
                        })
                        .collect();
                }
                accounts::Seen::Said(account, said) => {
                    if let Some((_, told)) = self.accounts.iter_mut().find(|(a, _)| *a == account) {
                        *told = said.map_or(Told::Silent, Told::Said);
                    }
                    // The account chosen: its plan, for Auto, without
                    // another run.
                    if let Some(status) = said
                        && account == self.config()
                        && self.prefs.on
                        && self.prefs.engine == EngineKind::Claude
                        && self.prefs.claude_model == ModelChoice::Auto
                        && self.plan_reading.is_none()
                    {
                        self.plan_due = false;
                        self.set_plan(status.plan, now, host);
                    }
                }
            }
        }
        if ended {
            self.looking = None;
            for (_, told) in &mut self.accounts {
                if *told == Told::Asking {
                    *told = Told::Silent;
                }
            }
        }
        if self.offered_accounts() != offered {
            self.offered_before = Some((offered, now));
        }
        if self.accounts != before {
            host.changed(Part::Settings);
            host.changed(Part::Menu);
        }
    }

    /// Another account chosen (its folder as saved, nothing for the
    /// default one): the plan of the one before is forgotten, and the new
    /// one's read, from what Claude Code just said of it until then.
    fn switch_account(&mut self, saved: String) {
        self.prefs.claude_config = saved;
        self.plan = None;
        self.prefs.claude_plan = None;
        self.plan_missed = None;
        self.plan_due = true;
        // A read under way is the plan of the account before: not heard.
        self.plan_reading = None;
        if let Told::Said(status) = self.told(&self.config()) {
            self.prefs.claude_plan = status.plan.name_key().map(|_| status.plan);
        }
    }

    /// The plan Auto picks from: the one read since the launch, until
    /// then the one saved at the last read.
    fn known_plan(&self) -> Option<Plan> {
        self.plan.map(|(plan, _)| plan).or(self.prefs.claude_plan)
    }

    /// The model Claude Code answers with: the one saved, Auto from the
    /// plan last read (Haiku until it is).
    fn model(&self) -> Model {
        self.prefs.claude_model.resolve(self.known_plan())
    }

    /// The plan as read, the page told when it changed, its name saved
    /// for the next launch (nothing for one that is not known).
    fn set_plan(&mut self, plan: Plan, now: Instant, host: &mut dyn Host) {
        let changed = self.known_plan() != Some(plan) || self.plan.is_none();
        self.plan = Some((plan, now));
        self.plan_missed = None;
        let kept = plan.name_key().map(|_| plan);
        if self.prefs.claude_plan != kept {
            self.prefs.claude_plan = kept;
            self.save(host);
        }
        if changed {
            host.changed(Part::Settings);
        }
    }

    /// A read Claude Code did not answer: the plan known stays (none:
    /// not known, so the page stops saying it is being read), and it is
    /// read again a little later.
    fn plan_not_read(&mut self, now: Instant, host: &mut dyn Host) {
        let tries = self.plan_missed.map_or(0, |(tries, _)| tries);
        self.plan_missed = Some((tries.saturating_add(1), now));
        if self.plan.is_none() {
            let plan = self.prefs.claude_plan.unwrap_or(Plan::Unknown);
            self.plan = Some((plan, now));
            host.changed(Part::Settings);
        }
    }

    /// Reads the user's Claude plan on a thread, with Claude Code the
    /// engine and found, unless the last read is fresh and nothing asked
    /// for a new one ([`Brain::plan_due`]). Never with the brain off,
    /// another engine, a model chosen by hand (the plan is only asked to
    /// choose one: it waits for Auto), a CLI that cannot be kept apart or
    /// has no `auth`, or a config folder that does not exist: Unknown
    /// then, nothing run.
    fn read_plan(&mut self, now: Instant, host: &mut dyn Host) {
        if !self.prefs.on
            || self.prefs.engine != EngineKind::Claude
            || self.prefs.claude_model != ModelChoice::Auto
            || self.plan_reading.is_some()
        {
            return;
        }
        let found = match self.lookup(Tool::Claude) {
            Some(Lookup::Found(found)) => found.clone(),
            Some(Lookup::Missing) => {
                self.plan_due = false;
                return self.set_plan(Plan::Unknown, now, host);
            }
            // Read once it is found.
            Some(Lookup::Looking) | None => return,
        };
        let fresh = self
            .plan
            .is_some_and(|(_, at)| now.saturating_duration_since(at) < PLAN_FRESH);
        if fresh && !self.plan_due {
            return;
        }
        self.plan_due = false;
        let config = self.config();
        let config_there = config
            .as_ref()
            .is_none_or(|dir| dir.is_absolute() && dir.is_dir());
        if found.isolation == Isolation::Unsure || !found.auth || !config_there {
            return self.set_plan(Plan::Unknown, now, host);
        }
        let (sender, receiver) = std::sync::mpsc::channel();
        let read = Arc::clone(&self.parts.plan);
        let dir = self.cli_dir();
        let started = std::thread::Builder::new()
            .name("wibble-brain-plan".into())
            .spawn(move || {
                let _ = sender.send(read(&found.path, config.as_deref(), &dir));
            });
        match started {
            Ok(_) => self.plan_reading = Some(receiver),
            Err(_) => self.plan_not_read(now, host),
        }
    }

    /// The engine for what is chosen, or why there is none: for a remark
    /// or a check, never with the web.
    fn spec(&self, host: &dyn Host) -> Result<Spec, String> {
        self.spec_for(host, false)
    }

    /// The engine for what is chosen; `search`: it may search the web.
    fn spec_for(&self, host: &dyn Host, search: bool) -> Result<Spec, String> {
        let tr = host.tr();
        if !self.prefs.engine_set {
            return Err(tr.get("brain.err_no_engine").to_string());
        }
        match self.prefs.engine {
            EngineKind::Codex => Err(tr.get("brain.err_codex_gone").to_string()),
            EngineKind::Claude => {
                let tool = Tool::Claude;
                match self.lookup(tool) {
                    // Never with the user's hooks, plugins or CLAUDE.md.
                    Some(Lookup::Found(found)) if found.isolation == Isolation::Unsure => {
                        Err(tr.with("brain.err_cli_unsafe", &[("tool", tool_name(tool))]))
                    }
                    Some(Lookup::Found(found)) => {
                        let config = self.config();
                        if let Some(config) = &config
                            && !(config.is_absolute() && config.is_dir())
                        {
                            return Err(tr.get("brain.err_config_missing").to_string());
                        }
                        Ok(Spec::Cli {
                            tool,
                            program: found.path.clone(),
                            isolation: found.isolation,
                            dir: self.cli_dir(),
                            config,
                            model: self.model(),
                            search,
                        })
                    }
                    Some(Lookup::Looking) | None => Err(tr.get("brain.err_looking").to_string()),
                    Some(Lookup::Missing) => {
                        Err(tr.with("brain.err_no_cli", &[("tool", tool_name(tool))]))
                    }
                }
            }
            EngineKind::Api => {
                let base = self.prefs.api_base();
                if base.is_empty() {
                    return Err(tr.get("brain.err_no_url").to_string());
                }
                if openai::check(&base).is_err() {
                    return Err(tr.get("brain.err_bad_url").to_string());
                }
                // Which key: it is read on the engine's thread, only
                // when the engine is asked.
                let preset = self.prefs.api_preset.id();
                if !self.prefs.keys.contains(preset) {
                    return Err(tr.get("brain.err_no_key").to_string());
                }
                // Its web search is Anthropic's own API's, not the
                // compatible one's.
                if search && self.prefs.api_preset == ApiPreset::Anthropic {
                    return Ok(Spec::Native {
                        endpoint: Endpoint {
                            base,
                            model: self.prefs.api_model(),
                            key: None,
                        },
                        key: Some(preset.to_string()),
                    });
                }
                Ok(Spec::Compatible {
                    endpoint: Endpoint {
                        base,
                        model: self.prefs.api_model(),
                        key: None,
                    },
                    key: Some(preset.to_string()),
                })
            }
            EngineKind::Local => {
                let base = self.prefs.local_base();
                if base.is_empty() {
                    return Err(tr.get("brain.err_no_url").to_string());
                }
                if openai::check(&base).is_err() {
                    return Err(tr.get("brain.err_bad_url").to_string());
                }
                Ok(Spec::Compatible {
                    endpoint: Endpoint {
                        base,
                        model: self.prefs.local_model(),
                        key: None,
                    },
                    key: None,
                })
            }
        }
    }

    fn push(&mut self, who: Speaker, text: String) {
        self.push_turn(Turn::new(who, text));
    }

    fn push_turn(&mut self, turn: Turn) {
        let who = match turn.who {
            Speaker::User => history::Who::User,
            Speaker::Creature => history::Who::Creature,
        };
        self.book.current.push(
            history::Said {
                who,
                // Its sources kept at its end, as the engine wrote them.
                text: sources::join(&turn.text, &turn.sources),
                trouble: turn.trouble,
            },
            crate::daytime::now_secs(),
        );
        self.last_turn = Some(Instant::now());
        self.save_book();
    }

    /// The conversation going on, as turns.
    fn turns(&self) -> Vec<Turn> {
        self.book
            .current
            .turns
            .iter()
            .map(|said| {
                let (who, (text, sources)) = match said.who {
                    history::Who::User => (Speaker::User, (said.text.clone(), Vec::new())),
                    history::Who::Creature => (Speaker::Creature, sources::split(&said.text)),
                };
                Turn {
                    who,
                    text,
                    trouble: said.trouble,
                    sources,
                }
            })
            .collect()
    }

    /// The conversations written, unless the user chose not to keep them;
    /// a file that could not be read is moved aside first.
    fn save_book(&mut self) {
        if self.prefs.keep == Keep::Never {
            return;
        }
        if self.book_unread {
            if let Some(path) = self.shelf.path()
                && let Err(why) = memory::set_aside(&path)
            {
                crate::log::warning!("the unreadable conversations were not set aside: {why}");
                return;
            }
            self.book_unread = false;
        }
        if let Err(why) = self.shelf.write(&self.book) {
            crate::log::warning!("the conversations were not saved: {why}");
        }
    }

    /// The memory written; a failure said on the page. A file that could
    /// not be read is moved aside first, never written over.
    fn save_store(&mut self, host: &mut dyn Host) {
        if self.store_unread {
            if let Err(why) = self.parts.memory.set_aside() {
                let text = host.tr().with("brain.memory_unsaved", &[("why", &why)]);
                host.problem(Some(text));
                return;
            }
            self.store_unread = false;
        }
        if let Err(why) = self.parts.memory.write(&self.store) {
            let text = host.tr().with("brain.memory_unsaved", &[("why", &why)]);
            host.problem(Some(text));
        }
    }

    /// The conversation going on put with the past ones (dropped when
    /// they are not kept): a natural moment to look for something to
    /// remember in what was said.
    fn end_conversation(&mut self) {
        if !self.unchecked.is_empty() && self.check_soon.is_none() {
            self.check_soon = Some(false);
        }
        self.book.archive();
        if self.prefs.keep == Keep::Never {
            // Not kept: it goes, in memory as on disk.
            self.book.past.clear();
        }
        self.save_book();
    }

    /// Asks the engine `question` with what the modules show now.
    fn start_answer(&mut self, question: &str, host: &mut dyn Host) {
        let search = self.prefs.searches();
        self.searching_shown = None;
        let spec = match self.spec_for(host, search) {
            Ok(spec) => spec,
            Err(why) => {
                // Installed since it was looked for: the next question
                // finds it, without a press on Look again.
                if matches!(
                    self.prefs.tool().and_then(|t| self.lookup(t)),
                    Some(Lookup::Missing)
                ) {
                    self.look_for_cli(true);
                }
                return self.failed(why, host);
            }
        };
        self.asked = true;
        // A plan read long ago: this question goes with it, the next with
        // a new read.
        // (Or none left after a sign-in trouble, or a read Claude Code
        // did not answer.)
        if self.plan.is_none_or(|(_, at)| at.elapsed() >= PLAN_OLD)
            || self
                .plan_missed
                .is_some_and(|(_, at)| at.elapsed() >= PLAN_RETRY)
        {
            self.plan_due = true;
        }
        let survey = host.survey().cloned();
        self.offers = survey
            .as_ref()
            .map(|s| s.offers(self.id()))
            .unwrap_or_default();
        let at = crate::daytime::now_secs();
        let time = match (
            crate::daytime::of(at),
            crate::daytime::date_of(at),
            crate::daytime::weekday_of(at),
        ) {
            (Some(t), Some(date), Some(weekday)) => {
                prompt::now_words(date, weekday, t.hour, t.minute)
            }
            (Some(t), _, _) => format!("{:02}:{:02}", t.hour, t.minute),
            _ => String::new(),
        };
        let turns = self.turns();
        // The turns before this question (the last one is the question).
        let earlier = &turns[..turns.len().saturating_sub(1)];
        // Only what fits the question goes, from what it remembers.
        let around: Vec<&str> = earlier
            .iter()
            .rev()
            .take(2)
            .map(|turn| turn.text.as_str())
            .collect();
        let now = crate::daytime::now_secs();
        let ids = self.store.relevant(question, &around.join("\n"), now);
        let remembered = self.store.lines(&ids);
        self.memory_sent = remembered.chars().count();
        self.store.used(&ids, now);
        let place = mac_place();
        let context = prompt::context(survey.as_ref(), &self.offers, &remembered, &time, &place);
        let mut messages: Vec<(Role, String)> = Vec::new();
        // A note of trouble is not something the engine said, nor is the
        // question it answered one it saw: both stay out.
        let mut sent: Vec<&Turn> = Vec::new();
        for turn in earlier {
            if turn.trouble {
                if sent.last().is_some_and(|last| last.who == Speaker::User) {
                    sent.pop();
                }
                continue;
            }
            sent.push(turn);
        }
        for turn in sent.iter().rev().take(TURNS_SENT).rev() {
            let role = match turn.who {
                Speaker::User => Role::User,
                Speaker::Creature => Role::Assistant,
            };
            messages.push((role, turn.text.clone()));
        }
        let tr = host.tr();
        let web = if search {
            prompt::Web::On
        } else if self.prefs.can_search() {
            prompt::Web::Off
        } else {
            prompt::Web::Never
        };
        let search_at = format!(
            "{} › {} › {}",
            tr.get("core.group.brain"),
            tr.get("core.page.mind"),
            tr.get("brain.search")
        );
        let engine_words = self.engine_words(&spec);
        let who = self.persona(tr);
        let tag = nonce();
        let request = prompt::request(&prompt::Asking {
            who: &who,
            remembers: self.prefs.remember != Remember::Never,
            web,
            search_at: &search_at,
            engine: &engine_words,
            context: &context,
            earlier: &messages,
            question,
            nonce: &tag,
        });
        let engine = (self.parts.make)(&spec);
        self.answer = Some(Job::new(Purpose::Answer, engine::spawn(engine, request)));
    }

    /// No answer: `text` says why, with its fix, as a note of its own.
    fn failed(&mut self, text: String, host: &mut dyn Host) {
        self.answer = None;
        self.partial.clear();
        self.push_turn(Turn {
            who: Speaker::Creature,
            text: text.clone(),
            trouble: true,
            sources: Vec::new(),
        });
        host.answer(&text);
        host.changed(Part::Conversation);
    }

    /// What an engine's error `why` means, in the creature's words with
    /// the fix.
    fn trouble_words(&self, why: &str, tr: &Tr) -> String {
        let p = &self.prefs;
        let (base, model) = match p.engine {
            EngineKind::Local => (p.local_base(), p.local_model()),
            EngineKind::Claude => (p.api_base(), self.model().alias().to_string()),
            _ => (p.api_base(), p.api_model()),
        };
        let local = p.engine == EngineKind::Local
            && openai::check(&base).is_ok_and(|checked| checked.local);
        // The service by its name, never a host name, unless the user
        // wrote the address.
        let server = match (p.engine, p.local_preset, p.api_preset) {
            (EngineKind::Claude, ..) => "Claude".to_string(),
            (EngineKind::Local, LocalPreset::Ollama, _) => "Ollama".to_string(),
            (EngineKind::Local, LocalPreset::LmStudio, _) => "LM Studio".to_string(),
            (EngineKind::Api, _, ApiPreset::Anthropic) => "Claude".to_string(),
            (EngineKind::Api, _, ApiPreset::OpenAi) => "OpenAI".to_string(),
            _ => host_of(&base),
        };
        let claude = p.engine == EngineKind::Claude;
        let program = if claude {
            "Claude Code".to_string()
        } else {
            server.clone()
        };
        // A local model in Ollama: what is missing, and where the guide is.
        let ollama = p.with_ollama() && local;
        match trouble::of(why, local) {
            trouble::Trouble::NotRunning if ollama => {
                if (self.parts.scout.installed)() {
                    tr.with("brain.trouble_ollama_closed", &[])
                } else {
                    tr.with("brain.trouble_ollama_absent", &[])
                }
            }
            trouble::Trouble::UnknownModel if ollama => {
                tr.with("brain.trouble_ollama_model", &[("model", &model)])
            }
            trouble::Trouble::Silent => tr.with("brain.trouble_silent", &[("server", &program)]),
            trouble::Trouble::Gone => tr.with("brain.trouble_gone", &[("server", &program)]),
            trouble::Trouble::Offline => tr.with("brain.trouble_offline", &[("server", &server)]),
            trouble::Trouble::NotRunning => {
                tr.with("brain.trouble_not_running", &[("server", &server)])
            }
            trouble::Trouble::KeyRefused if claude => tr.with("brain.trouble_sign_in", &[]),
            trouble::Trouble::KeyRefused => tr.with("brain.trouble_key", &[]),
            trouble::Trouble::Quota if claude => tr.with("brain.trouble_quota_plan", &[]),
            trouble::Trouble::Quota => tr.with("brain.trouble_quota", &[]),
            trouble::Trouble::Busy => tr.with("brain.trouble_busy", &[]),
            trouble::Trouble::UnknownModel => tr.with("brain.trouble_model", &[("model", &model)]),
            trouble::Trouble::SignIn => tr.with("brain.trouble_sign_in", &[]),
            trouble::Trouble::Slow => tr.with("brain.trouble_slow", &[]),
            trouble::Trouble::SearchCapped => tr.with("brain.trouble_search_capped", &[]),
            trouble::Trouble::Other(why) => tr.with("brain.trouble_other", &[("why", &why)]),
        }
    }

    fn answered(&mut self, answer: &str, host: &mut dyn Host) {
        self.answer = None;
        self.partial.clear();
        // An answer cut short says so, and proposes nothing; one stopped
        // after its searches too.
        let (answer, cut) = match answer.strip_suffix(engine::CUT) {
            Some(kept) => (kept, true),
            None => (answer, false),
        };
        let (answer, capped) = match answer.strip_suffix(engine::CAPPED) {
            Some(kept) => (kept, true),
            None => (answer, false),
        };
        // The pages it drew on, apart: drawn small under it.
        let (answer, found) = sources::split(answer);
        let (visible, proposal) = prompt::parse(&answer);
        let proposal = if cut || capped { None } else { proposal };
        let mut visible = if cut || capped {
            let note = host.tr().get(if capped {
                "brain.search_capped"
            } else {
                "brain.cut_short"
            });
            format!("{} {note}", visible.trim_end()).trim().to_string()
        } else {
            visible
        };
        let question = self
            .book
            .current
            .turns
            .iter()
            .rev()
            .find(|said| said.who == history::Who::User)
            .map(|said| said.text.clone())
            .unwrap_or_default();
        let asked_to_remember = memory::asks_to_remember(&question);
        let watch_proposed = matches!(proposal, Some(prompt::Proposal::Watch(_)));
        // A promise to tell later with no watch behind it: said as it
        // is, since nothing will happen.
        if !watch_proposed && prompt::promises_to_tell(&visible) {
            let note = host.tr().get("brain.watch_none");
            visible = format!("{} {note}", visible.trim_end()).trim().to_string();
        }
        let mut pending = match proposal {
            // The question says what the offer does, never the engine's
            // words: what is asked is what runs.
            Some(prompt::Proposal::Act { id }) => self
                .offers
                .iter()
                .find(|offer| offer.id == id)
                .map(|offer| Pending::Act {
                    offer: offer.clone(),
                    question: question_for(offer, host.tr()),
                }),
            // A watch: one rule of the catalog, read strictly, asked in
            // words made from it. Anything else sets nothing, and the
            // answer says so: never a promise without a watch.
            Some(prompt::Proposal::Watch(json)) => {
                let now = crate::daytime::now_secs();
                let within = Rule::delay(&json);
                match Rule::from_json(&json, watches::words::minute_at(now)) {
                    Some(mut rule) => {
                        delayed(&mut rule, within, now);
                        Some(Pending::Watch {
                            question: watch_question(&rule, within, host.tr()),
                            rule,
                            within,
                        })
                    }
                    None => {
                        let note = host.tr().get("brain.watch_unknown");
                        visible = format!("{} {note}", visible.trim_end()).trim().to_string();
                        None
                    }
                }
            }
            Some(prompt::Proposal::Remember(thing)) => {
                let (pending, note) = self.remember(&thing, asked_to_remember, host);
                if let Some(note) = note {
                    visible = format!("{} {note}", visible.trim_end()).trim().to_string();
                }
                pending
            }
            None => {
                // Asked to remember, and the engine kept nothing: the
                // small check looks at once.
                if asked_to_remember && self.prefs.remember != Remember::Never {
                    self.check_soon = Some(true);
                }
                None
            }
        };
        // Something found earlier and waiting for a yes comes after an
        // answer that asks nothing else.
        if pending.is_none()
            && self.prefs.remember == Remember::Ask
            && let Some(proposed) = self
                .store
                .proposed
                .iter()
                .find(|p| !self.proposals_asked.contains(&p.text))
        {
            let thing = proposed.text.clone();
            self.proposals_asked.push(thing.clone());
            pending = Some(Pending::Remember {
                question: host.tr().with(
                    "brain.ask_remember_later",
                    &[("thing", &memory::inline(&thing))],
                ),
                kind: proposed.kind,
                thing,
            });
        }
        let tr = host.tr();
        let visible = if visible.is_empty() {
            pending.as_ref().map_or_else(
                || tr.get("brain.empty").to_string(),
                |p| p.question().to_string(),
            )
        } else {
            visible
        };
        self.push_turn(Turn {
            sources: found,
            ..Turn::new(Speaker::Creature, visible.clone())
        });
        match pending {
            // The bubble asks the question; a long answer goes to Talk.
            Some(pending) => {
                if crate::module::talk::is_long(&visible) {
                    host.open_talk();
                }
                self.pending = Some((pending, Instant::now()));
                self.pending_at = crate::daytime::now_secs();
            }
            None => host.answer(&visible),
        }
        host.changed(Part::Conversation);
    }

    /// `thing` the engine wants remembered: kept at once when the user
    /// asked or chose Automatically, proposed with Ask me, nothing with
    /// Never; never a secret. What waits for a yes, and a note to add to
    /// the answer.
    fn remember(
        &mut self,
        thing: &str,
        asked: bool,
        host: &mut dyn Host,
    ) -> (Option<Pending>, Option<String>) {
        let tr = host.tr();
        if memory::secret(thing) {
            return (None, Some(tr.get("brain.secret_left").to_string()));
        }
        match self.prefs.remember {
            Remember::Never => (None, None),
            Remember::Ask if !asked => {
                let Some(thing) = memory::clean(thing) else {
                    return (None, None);
                };
                if self.store.known(&thing).is_some() {
                    return (None, None);
                }
                let question = tr.with("brain.ask_remember", &[("thing", &memory::inline(&thing))]);
                (
                    Some(Pending::Remember {
                        kind: memory::Kind::guess(&thing),
                        thing,
                        question,
                    }),
                    None,
                )
            }
            _ => {
                let source = if asked {
                    memory::Source::Asked
                } else {
                    memory::Source::Talk
                };
                let now = crate::daytime::now_secs();
                if let memory::Added::Kept(_) =
                    self.store
                        .add(thing, memory::Kind::guess(thing), source, now)
                {
                    self.save_store(host);
                    host.changed(Part::Settings);
                    if asked {
                        host.gesture(crate::module::Gesture::Delighted);
                    }
                }
                (None, None)
            }
        }
    }

    /// The user's yes or no to what waits.
    fn reply(&mut self, yes: bool, host: &mut dyn Host) {
        let Some((pending, _)) = self.pending.take() else {
            return;
        };
        let said = match pending {
            Pending::Act { .. } | Pending::Watch { .. } if !yes => {
                host.tr().get("brain.declined").to_string()
            }
            // Checked against a fresh survey first (see `poll`).
            Pending::Act { offer, .. } => {
                self.checking = Some(Checking::Act(offer));
                host.want_survey();
                host.changed(Part::Conversation);
                return;
            }
            Pending::Watch { rule, within, .. } => {
                self.checking = Some(Checking::Watch(rule, within));
                host.want_survey();
                host.changed(Part::Conversation);
                return;
            }
            Pending::Remember { thing, kind, .. } => {
                // Proposed earlier or now, it waits no more either way.
                self.store
                    .proposed
                    .retain(|p| !memory::similar(&p.text, &thing));
                let said = if !yes {
                    host.tr().get("brain.not_remembered").to_string()
                } else {
                    let now = crate::daytime::now_secs();
                    self.store.add(&thing, kind, memory::Source::Talk, now);
                    // A little joy: something new to know about the user.
                    host.gesture(crate::module::Gesture::Delighted);
                    host.tr().get("brain.remembered").to_string()
                };
                self.save_store(host);
                host.changed(Part::Settings);
                said
            }
        };
        self.push(Speaker::Creature, said.clone());
        host.answer(&said);
        host.changed(Part::Conversation);
    }

    /// Starts the small check for something to remember, when it is time:
    /// a natural moment came, or the conversation rests since [`PAUSE`];
    /// the user said enough since the last one, nothing else runs, the
    /// consent lets it and the day's checks are not all used.
    fn maybe_check(&mut self, host: &mut dyn Host, now: Instant) {
        if !self.prefs.on
            || self.prefs.remember == Remember::Never
            || self.unchecked.is_empty()
            || self.answer.is_some()
            || self.reword.is_some()
            || self.check.is_some()
            || self.question.is_some()
        {
            return;
        }
        let asked = self.check_soon == Some(true);
        let rested = self
            .last_turn
            .is_some_and(|at| now.saturating_duration_since(at) >= PAUSE);
        if self.check_soon.is_none() && !rested {
            return;
        }
        let words: usize = self
            .unchecked
            .iter()
            .map(|said| said.split_whitespace().count())
            .sum();
        let day = crate::daytime::now_secs() / DAY;
        if !asked && words < CHECK_WORDS {
            // Too little to look at yet: it waits for more words.
            self.check_soon = None;
            return;
        }
        if !self.store.may_check(day) {
            self.unchecked.clear();
            self.check_soon = None;
            return;
        }
        let Ok(spec) = self.spec(host) else {
            return;
        };
        let said = std::mem::take(&mut self.unchecked);
        self.check_soon = None;
        let known: Vec<String> = self
            .store
            .items
            .iter()
            .rev()
            .map(|item| item.text.clone())
            .collect();
        let request = Request {
            system: prompt::extract_system(host.tr().lang(), host.tr().address()),
            data: prompt::extract_data(&said, &known, CHECK_LETTERS, &nonce()),
            messages: vec![(
                Role::User,
                "What is worth remembering, as JSON?".to_string(),
            )],
            budget: Some(CHECK_BUDGET),
        };
        self.store.checked(day);
        self.save_store(host);
        let engine = (self.parts.make)(&spec);
        self.check = Some(Job::new(
            Purpose::Check { asked },
            engine::spawn(engine, request),
        ));
        host.changed(Part::Settings);
    }

    /// What the check found: kept when the user asked or chose
    /// Automatically, else proposed; never a secret.
    fn checked(&mut self, found: &str, asked: bool, host: &mut dyn Host) {
        let now = crate::daytime::now_secs();
        let mut changed = false;
        for memory::Found {
            kind,
            text,
            replaces,
        } in memory::found(found)
        {
            changed |= match self.prefs.remember {
                Remember::Never => false,
                Remember::Ask if !asked => {
                    self.store.propose(&text, kind, now, replaces.as_deref())
                }
                _ => {
                    let source = if asked {
                        memory::Source::Asked
                    } else {
                        memory::Source::Talk
                    };
                    match self.store.add(&text, kind, source, now) {
                        memory::Added::Kept(id) => {
                            if let Some(old) = &replaces {
                                self.store.supersede(old, id);
                            }
                            true
                        }
                        _ => false,
                    }
                }
            };
        }
        if changed {
            self.save_store(host);
            host.changed(Part::Settings);
        }
    }

    /// A yes given to `offer`: it runs only if a fresh survey still offers
    /// the very same thing (same control, value, target and side), else
    /// the user is told it changed and nothing runs.
    fn act_checked(&mut self, offer: Offer, host: &mut dyn Host) {
        let still = host
            .survey()
            .map(|survey| survey.offers(self.id()))
            .unwrap_or_default()
            .iter()
            .any(|fresh| offer.same_as(fresh));
        let said = if still {
            host.act(offer.module, offer.input.clone());
            host.tr().get("brain.done").to_string()
        } else {
            host.tr()
                .with("brain.changed", &[("module", &offer.module_name)])
        };
        self.push(Speaker::Creature, said.clone());
        host.answer(&said);
        host.changed(Part::Conversation);
    }

    /// A yes given to a watch: it is handed to the Watches module only
    /// if a fresh survey shows that module on, the module it reads
    /// reading, and room for it; the Watches module reads the rule again,
    /// strictly. Nothing is said set yet: the next survey says whether it
    /// is there (`watch_set`). A delay ("in 20 minutes") counts from this
    /// yes, not from when it was proposed.
    fn watch_checked(&mut self, mut rule: Rule, within: Option<u16>, host: &mut dyn Host) {
        let now = crate::daytime::now_secs();
        delayed(&mut rule, within, now);
        let said = match host
            .survey()
            .map(|survey| watch_standing(&rule, survey, now))
        {
            None | Some(Standing::Off) => host.tr().get("brain.watches_off").to_string(),
            Some(Standing::SourceOff(module)) => {
                host.tr().with("brain.watch_off", &[("module", &module)])
            }
            Some(Standing::Full) => host
                .tr()
                .with("brain.watch_full", &[("n", &watch::MOST.to_string())]),
            Some(standing) => {
                host.act(
                    watch::MODULE,
                    Input {
                        key: watch::ADD,
                        value: Value::Text(rule.to_json()),
                    },
                );
                let key = match standing {
                    Standing::Same => "brain.watch_same",
                    Standing::Already => "brain.watch_already",
                    Standing::Tomorrow => "brain.watch_set_tomorrow",
                    _ => "brain.watch_set",
                };
                // Said once the Watches module shows it.
                self.checking = Some(Checking::Set(rule, key));
                host.want_survey();
                return;
            }
        };
        self.push(Speaker::Creature, said.clone());
        host.answer(&said);
        host.changed(Part::Conversation);
    }

    /// The watch was handed over: `said` is said only if the survey taken
    /// since shows it among the watches set. Else nothing is promised:
    /// it says the watch is not set.
    fn watch_set(&mut self, rule: Rule, said: &'static str, host: &mut dyn Host) {
        let there = host.survey().is_some_and(|survey| {
            watches::engine::keeper(survey).is_some_and(|keeper| {
                keeper.readings.iter().any(|reading| {
                    matches!(reading, watch::Reading::Watching(set) if set.when == rule.when)
                })
            })
        });
        let said = host
            .tr()
            .get(if there { said } else { "brain.watch_failed" })
            .to_string();
        self.push(Speaker::Creature, said.clone());
        host.answer(&said);
        host.changed(Part::Conversation);
    }

    /// A remark the core is about to say, said again in its voice or as
    /// it was.
    fn reword(&mut self, original: String, host: &mut dyn Host) {
        self.remarks_heard = self.remarks_heard.wrapping_add(1);
        let turn = match self.prefs.remarks() {
            Intensity::Off => false,
            Intensity::Sometimes => self.remarks_heard % 2 == 1,
            Intensity::Always => true,
        };
        let keyed = self.prefs.engine == EngineKind::Api;
        let spec = if turn
            && self.prefs.on
            && (self.asked || !keyed)
            && self.reword.is_none()
            && self.answer.is_none()
        {
            self.spec(host).ok()
        } else {
            None
        };
        let Some(spec) = spec else {
            host.remark(Remark::new(original));
            return;
        };
        let request = Request {
            system: prompt::system(
                &self.persona(host.tr()),
                self.prefs.remember != Remember::Never,
            ),
            data: String::new(),
            messages: vec![(Role::User, prompt::reword(&original, &nonce()))],
            budget: Some(80),
        };
        let engine = (self.parts.make)(&spec);
        self.reword = Some(Job::new(
            Purpose::Reword { original },
            engine::spawn(engine, request),
        ));
    }

    /// Who answers: the wibble `tr` speaks as (its name, its kind's voice,
    /// the language, "tu" or "vous"), as marked as the user chose, in the
    /// words they wrote for its voice if they did.
    /// What answers, for the engine to say when asked: the model and how
    /// it is reached.
    fn engine_words(&self, spec: &Spec) -> String {
        engine_words(spec, self.prefs.engine)
    }

    fn persona<'a>(&'a self, tr: &'a Tr) -> prompt::Persona<'a> {
        prompt::Persona {
            own: self.prefs.own_voice(tr.kind()),
            ..Self::kind_persona(tr, self.prefs.flair)
        }
    }

    /// Who answers in its kind's own voice, as marked as `flair`.
    fn kind_persona(tr: &Tr, flair: Flair) -> prompt::Persona<'_> {
        prompt::Persona {
            name: tr.name(),
            voice: voice::of(tr.kind()),
            lang: tr.lang(),
            address: tr.address(),
            flair,
            own: None,
        }
    }

    /// The events of `job` so far, its pieces added to `so_far`: whether
    /// it grew, and the end if it came.
    fn drain(job: &mut Job) -> (bool, Option<Result<String, String>>) {
        let mut grew = false;
        loop {
            match job.running.events.try_recv() {
                Ok(Event::Partial(piece)) => {
                    engine::grow(&mut job.so_far, &piece);
                    // The answer goes on: the search is over.
                    job.searching = None;
                    grew = true;
                }
                Ok(Event::Searching(words)) => {
                    job.searching = Some(words);
                    grew = true;
                }
                Ok(Event::Done(done)) => return (grew, Some(done)),
                Err(TryRecvError::Empty) => return (grew, None),
                Err(TryRecvError::Disconnected) => {
                    return (grew, Some(Err("the engine stopped".to_string())));
                }
            }
        }
    }

    fn sections_brain(&self, tr: &Tr) -> Section {
        let p = &self.prefs;
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.with("brain.on", &[]),
            on: p.on,
            about: Some(tr.with("brain.on_about", &[])),
        }];
        if p.on {
            controls.push(self.engine_control(tr));
            // Nobody chosen yet: only the three, a new look at this Mac
            // (something installed meanwhile), and whose Claude Code is.
            if !p.engine_set {
                controls.push(Control::Press {
                    key: OLLAMA_CHECKS[4],
                    title: tr.get("brain.ollama_check").to_string(),
                });
                controls.push(Control::Say(tr.get("brain.cli_not_anthropic").to_string()));
            }
            match p.engine {
                _ if !p.engine_set => {}
                EngineKind::Codex => {
                    controls.push(Control::Say(tr.with("brain.codex_gone", &[])));
                }
                EngineKind::Claude => {
                    let tool = Tool::Claude;
                    let name = tool_name(tool);
                    let status = match self.lookup(tool) {
                        Some(Lookup::Found(found)) if found.isolation == Isolation::Unsure => tr
                            .with(
                                "brain.cli_unsafe",
                                &[("tool", name), ("path", &tilde(&found.path))],
                            ),
                        Some(Lookup::Found(found)) => tr.with(
                            "brain.cli_found",
                            &[("tool", name), ("path", &tilde(&found.path))],
                        ),
                        Some(Lookup::Missing) => tr.with("brain.cli_missing", &[("tool", name)]),
                        _ => tr.with("brain.cli_looking", &[("tool", name)]),
                    };
                    // Ready, nothing to do: the line alone. Else the way
                    // to look again (a question looks again by itself too).
                    let ready = matches!(
                        self.lookup(tool),
                        Some(Lookup::Found(found)) if found.isolation != Isolation::Unsure
                    );
                    controls.push(Control::Say(status));
                    if !ready {
                        controls.push(Control::Press {
                            key: LOOK,
                            title: tr.get("brain.look").to_string(),
                        });
                    }
                    controls.extend(self.model_controls(tr));
                    controls.push(Control::Say(tr.with("brain.cli_claude_how", &[])));
                    controls.push(Control::Say(tr.get("brain.cli_not_anthropic").to_string()));
                    controls.extend(self.account_controls(tr));
                }
                EngineKind::Api => {
                    controls.push(Control::Pick {
                        key: API_PRESET,
                        title: tr.get("brain.api_preset").to_string(),
                        options: [
                            "brain.preset_anthropic",
                            "brain.preset_openai",
                            "brain.preset_custom",
                        ]
                        .iter()
                        .map(|k| tr.get(k).to_string())
                        .collect(),
                        chosen: API_PRESETS.iter().position(|x| *x == p.api_preset),
                        about: None,
                        style: PickStyle::Row(Drawings::None),
                    });
                    if p.api_preset == ApiPreset::Custom {
                        controls.push(url_field(tr, &p.api_url, "https://example.com/v1"));
                    }
                    controls.push(model_field(tr, &p.api_model(), p.api_preset.model()));
                    let saved = p.keys.contains(p.api_preset.id());
                    // Never in clear, whoever looks at the screen.
                    controls.push(Control::Secret {
                        key: KEY,
                        title: tr.get("brain.key").to_string(),
                        hint: tr
                            .get(if saved {
                                "brain.key_saved"
                            } else {
                                "brain.key_hint"
                            })
                            .to_string(),
                        about: Some(tr.get("brain.key_about").to_string()),
                    });
                    if saved {
                        controls.push(Control::Press {
                            key: FORGET_KEY,
                            title: tr.get("brain.forget_key").to_string(),
                        });
                    }
                }
                EngineKind::Local => {
                    // What gets Ollama going first: it is what stands
                    // between the user and an answer.
                    if p.local_preset == LocalPreset::Ollama {
                        controls.extend(self.ollama_controls(tr));
                    }
                    controls.push(Control::Pick {
                        key: LOCAL_PRESET,
                        title: tr.get("brain.local_preset").to_string(),
                        options: [
                            "brain.preset_ollama",
                            "brain.preset_lm_studio",
                            "brain.preset_custom",
                        ]
                        .iter()
                        .map(|k| tr.get(k).to_string())
                        .collect(),
                        chosen: LOCAL_PRESETS.iter().position(|x| *x == p.local_preset),
                        // Ollama has its guide above: no server to start
                        // by hand.
                        about: Some(
                            tr.get(if p.local_preset == LocalPreset::Ollama {
                                "brain.local_about_ollama"
                            } else {
                                "brain.local_about"
                            })
                            .to_string(),
                        ),
                        style: PickStyle::Row(Drawings::None),
                    });
                    if p.local_preset == LocalPreset::Custom {
                        controls.push(url_field(tr, &p.local_url, "http://localhost:8080/v1"));
                    }
                    controls.push(model_field(tr, &p.local_model(), p.local_preset.model()));
                }
            }
            // Only where the engine can: never a model on this Mac,
            // never a server that has no web search of its own.
            if p.engine_set && p.can_search() {
                controls.push(Control::Switch {
                    key: SEARCH,
                    title: tr.get("brain.search").to_string(),
                    on: p.search,
                    about: Some(tr.with("brain.search_about", &[])),
                });
            }
            controls.push(Control::Pick {
                key: LONG,
                title: tr.get("brain.long").to_string(),
                options: ["brain.long_move", "brain.long_offer"]
                    .iter()
                    .map(|k| tr.get(k).to_string())
                    .collect(),
                chosen: LONGS.iter().position(|x| *x == p.long),
                about: Some(tr.with("brain.long_about", &[])),
                style: PickStyle::Segments,
            });
        }
        Section::new(Page::Mind, tr.get("brain.title"), controls).with_main(ON)
    }

    /// "How it speaks", while the brain is on: how marked its character
    /// is, and "Customize", which opens its voice as the prompt has it to
    /// write anew, for the kind of wibble on the desktop.
    fn section_voice(&self, tr: &Tr) -> Section {
        let p = &self.prefs;
        let own = p.voices.get(tr.kind()).cloned().unwrap_or_default();
        let written = own.on && !own.text.trim().is_empty();
        let mut controls = vec![
            Control::Pick {
                key: FLAIR,
                title: tr.get("brain.flair").to_string(),
                options: ["brain.flair_discreet", "brain.flair_marked"]
                    .iter()
                    .map(|k| tr.get(k).to_string())
                    .collect(),
                chosen: FLAIRS.iter().position(|x| *x == p.flair),
                // Its own text in its place, the character is its kind's
                // voice's alone: the one it goes back to.
                about: Some(tr.with(
                    if written {
                        "brain.flair_about_own"
                    } else {
                        "brain.flair_about"
                    },
                    &[],
                )),
                style: PickStyle::Segments,
            },
            Control::Switch {
                key: VOICE_OWN,
                title: tr.get("brain.voice_own").to_string(),
                on: own.on,
                about: None,
            },
        ];
        if own.on {
            let value = if written {
                own.text.clone()
            } else {
                // In French when Wibble speaks French: left as it is, the
                // prompt still sends its English, word for word.
                prompt::voice_shown(&Self::kind_persona(tr, p.flair))
            };
            controls.push(Control::Write {
                key: VOICE_TEXT,
                title: tr.get("brain.voice_text").to_string(),
                hint: String::new(),
                value,
                about: Some(tr.with("brain.voice_rules", &[])),
                lines: VOICE_LINES,
                max: VOICE_MAX,
            });
            if written {
                controls.push(Control::Press {
                    key: VOICE_BACK,
                    title: tr.get("brain.voice_back").to_string(),
                });
            }
        }
        Section::new(Page::Mind, tr.with("brain.voice_title", &[]), controls)
    }

    /// Who answers: the three engines stacked, a local model first and
    /// Claude Code last, each with what it is and what Wibble finds of it
    /// on this Mac. None is chosen until the user chooses, or until what
    /// works already was picked for them (never Claude Code).
    fn engine_control(&self, tr: &Tr) -> Control {
        let p = &self.prefs;
        // "Check again" pressed: it says it looks, be it for the same.
        let found = match self.looking_again {
            Some(_) => None,
            None => self.findings.as_ref().map(|(findings, _)| findings),
        };
        let say = |key: &'static str| Some(tr.get(key).to_string());
        let looking = || say("brain.find_looking");
        let local = match (p.local_preset, found) {
            // Another server of the user's own: nothing is asked of it.
            (LocalPreset::LmStudio | LocalPreset::Custom, _) => None,
            (_, None) => looking(),
            (_, Some(found)) => say(match found.ollama {
                OllamaState::Ready => "brain.find_ready",
                OllamaState::NoModel => "brain.find_ollama_model",
                OllamaState::Closed { .. } => "brain.find_ollama_closed",
                OllamaState::Absent => "brain.find_ollama_absent",
            }),
        };
        let key = say(if p.keys.contains(p.api_preset.id()) {
            "brain.find_key_saved"
        } else {
            "brain.find_key_needed"
        });
        // Found where it is run from when it is the engine, else by its
        // name in the usual places: never run to be listed here.
        // A look that found it since counts over an older search that
        // did not. "Not found" is all that is said of the other case: it
        // may be where only its own search (its login shell) finds it.
        let claude = match (self.lookup(Tool::Claude), found) {
            (Some(Lookup::Found(_)), _) => say("brain.find_on_mac"),
            (_, Some(found)) if found.claude => say("brain.find_on_mac"),
            (Some(Lookup::Missing), _) => say("brain.find_not_on_mac"),
            (_, Some(_)) => say("brain.find_not_on_mac"),
            (_, None) => looking(),
        };
        let option =
            |name: &'static str, note: &'static str, state: Option<String>| crate::module::Choice {
                name: tr.get(name).to_string(),
                note: say(note),
                state,
            };
        // Chosen long ago, the choice speaks for itself: no line.
        let about = if p.engine_set && self.picked_here && p.engine == EngineKind::Local {
            say("brain.engine_about_picked")
        } else if p.engine_set && self.picked_here && p.engine == EngineKind::Api {
            say("brain.engine_about_picked_key")
        } else if p.engine_set {
            None
        } else if found.is_none() {
            say("brain.engine_about_looking")
        } else if found.is_some_and(|found| found.claude) {
            say("brain.engine_about_none_claude")
        } else {
            say("brain.engine_about_none")
        };
        Control::Options {
            key: ENGINE,
            title: tr.get("brain.engine").to_string(),
            options: vec![
                option("brain.engine_local", "brain.engine_local_note", local),
                option("brain.engine_api", "brain.engine_api_note", key),
                option("brain.engine_claude", "brain.engine_claude_note", claude),
            ],
            chosen: p
                .engine_set
                .then(|| ENGINES.iter().position(|e| *e == p.engine))
                .flatten(),
            about,
        }
    }

    /// The guide to Ollama, under the local model: where it stands on
    /// this Mac in a few words, what that means under them, and what gets
    /// it going (its download page, the app opened, the model downloaded
    /// with its progress, a new look). Each is a click of the user's:
    /// nothing is installed, opened or downloaded otherwise.
    fn ollama_controls(&self, tr: &Tr) -> Vec<Control> {
        let model = self.prefs.local_model();
        let named = [("model", model.as_str())];
        let press = |key: ControlKey, title: &'static str| Control::Press {
            key,
            title: tr.get(title).to_string(),
        };
        let check = |at: usize| press(OLLAMA_CHECKS[at], "brain.ollama_check");
        let state = |title: &'static str, about: String| Control::State {
            title: tr.with(title, &named),
            about,
        };
        if let Some(download) = &self.download {
            let progress = download.progress;
            let about = match progress.percent() {
                None => tr.get("brain.ollama_pull_starting").to_string(),
                Some(_) if progress.checking => tr.get("brain.ollama_pull_checking").to_string(),
                Some(percent) => tr.with(
                    "brain.ollama_pulling",
                    &[
                        ("percent", &percent.to_string()),
                        ("done", &gigabytes(progress.done, tr)),
                        ("total", &gigabytes(progress.total, tr)),
                    ],
                ),
            };
            return vec![
                Control::State {
                    title: tr.with("brain.ollama_pulling_title", &[("model", &download.model)]),
                    about,
                },
                press(OLLAMA_STOP, "brain.ollama_stop"),
            ];
        }
        let Some((findings, _)) = &self.findings else {
            return vec![Control::Say(tr.get("brain.ollama_looking").to_string())];
        };
        // "Check again" pressed: the same lines, saying it looks, so a
        // look that finds the same still shows it was made.
        let said = |about: String| match self.looking_again {
            Some(_) => tr.get("brain.ollama_checking").to_string(),
            None => about,
        };
        match findings.ollama {
            OllamaState::Absent => vec![
                state(
                    "brain.ollama_absent_title",
                    said(tr.with("brain.ollama_absent", &[])),
                ),
                press(OLLAMA_GET, "brain.ollama_get"),
                check(1),
            ],
            // "Open Ollama" pressed: it starts, and is looked at again
            // without another click.
            OllamaState::Closed { app: true } if self.recheck.is_some() => vec![
                state(
                    "brain.ollama_opening_title",
                    tr.with("brain.ollama_opening", &[]),
                ),
                check(0),
            ],
            OllamaState::Closed { app: true } => vec![
                state(
                    "brain.ollama_closed_title",
                    said(tr.with("brain.ollama_closed", &[])),
                ),
                press(OLLAMA_OPEN, "brain.ollama_open"),
                check(2),
            ],
            OllamaState::Closed { app: false } => vec![
                state(
                    "brain.ollama_closed_command_title",
                    said(tr.with("brain.ollama_closed_command", &[])),
                ),
                check(0),
            ],
            OllamaState::NoModel => {
                let failed = self
                    .download_failed
                    .as_ref()
                    .filter(|(failed, _)| *failed == model)
                    .map(|(_, why)| why.as_str());
                let (title, about) = match failed {
                    Some(why) if ollama_unknown(why) => (
                        "brain.ollama_pull_unknown_title",
                        tr.with("brain.ollama_pull_unknown", &[]),
                    ),
                    Some(why) if ollama_full(why) => (
                        "brain.ollama_pull_failed_title",
                        tr.with("brain.ollama_pull_full", &[]),
                    ),
                    Some(why) if why.contains("it took too long") => (
                        "brain.ollama_pull_failed_title",
                        tr.with("brain.ollama_pull_slow", &[]),
                    ),
                    // Ollama's own words, their end: where it says why.
                    Some(why) if ollama_said(why) => (
                        "brain.ollama_pull_failed_title",
                        tr.with("brain.ollama_pull_failed_why", &[("why", &tail(why, 160))]),
                    ),
                    Some(_) => (
                        "brain.ollama_pull_failed_title",
                        tr.with("brain.ollama_pull_failed", &[]),
                    ),
                    None => {
                        let mut about = tr.with(
                            if model == LocalPreset::Ollama.model() {
                                "brain.ollama_no_model_default"
                            } else {
                                "brain.ollama_no_model"
                            },
                            &[],
                        );
                        // Ollama works already, with other models: one of
                        // them may do, no download needed.
                        if !findings.models.is_empty() {
                            about.push(' ');
                            about.push_str(&tr.with(
                                "brain.ollama_held",
                                &[("models", &findings.models.join(", "))],
                            ));
                        }
                        ("brain.ollama_no_model_title", about)
                    }
                };
                vec![
                    state(title, said(about)),
                    press(OLLAMA_PULL, "brain.ollama_pull"),
                    check(3),
                ]
            }
            OllamaState::Ready => vec![Control::Say(
                tr.with("brain.ollama_ready", &[("model", &model)]),
            )],
        }
    }

    /// Claude Code's model, chosen where the brain is turned on: Auto at
    /// first, the model it picks named under it. A heavy one waits under
    /// it for the user's yes, the warning said by the wibble itself (the
    /// one line of a page of Settings said in its voice).
    fn model_controls(&self, tr: &Tr) -> Vec<Control> {
        let asked = self.model_asked.map(|(asked, _)| asked);
        let shown = asked.unwrap_or(self.prefs.claude_model);
        let model = tr.get(self.model().name_key());
        let about = match self.prefs.claude_model {
            _ if asked.is_some() => None,
            ModelChoice::Auto => Some(match self.known_plan() {
                None => tr.get("brain.model_about_reading").to_string(),
                Some(plan) => match plan.name_key() {
                    Some(name) => tr.with(
                        "brain.model_about_auto",
                        &[("model", model), ("plan", tr.get(name))],
                    ),
                    None => tr.with("brain.model_about_unknown", &[("model", model)]),
                },
            }),
            choice if choice.heavy() => {
                Some(tr.with("brain.model_about_heavy", &[("model", model)]))
            }
            _ => Some(tr.with("brain.model_about_chosen", &[("model", model)])),
        };
        let mut controls = vec![Control::Pick {
            key: MODEL_CHOICE,
            title: tr.get("brain.model").to_string(),
            options: model::CHOICES
                .iter()
                .map(|choice| tr.get(choice.name_key()).to_string())
                .collect(),
            chosen: model::CHOICES.iter().position(|c| *c == shown),
            about,
            style: PickStyle::Row(Drawings::None),
        }];
        if let Some(asked) = asked {
            let name = tr.get(asked.resolve(None).name_key());
            controls.push(Control::Say(
                tr.with("brain.model_warn", &[("model", name)]),
            ));
            controls.push(Control::Press {
                key: MODEL_YES,
                title: tr.get("brain.model_warn_yes").to_string(),
            });
            controls.push(Control::Press {
                key: MODEL_NO,
                title: tr.get("brain.model_warn_no").to_string(),
            });
        }
        controls
    }

    /// With the brain on, on Wibble › Character: its remarks in its own
    /// words.
    fn section_remarks(&self, tr: &Tr) -> Section {
        let p = &self.prefs;
        let remarks_about = match p.engine {
            EngineKind::Claude => "brain.remarks_about_cli",
            _ => "brain.remarks_about",
        };
        let controls = vec![Control::Pick {
            key: REMARKS,
            title: tr.get("brain.remarks").to_string(),
            options: [
                "brain.remarks_off",
                "brain.remarks_sometimes",
                "brain.remarks_always",
            ]
            .iter()
            .map(|k| tr.get(k).to_string())
            .collect(),
            chosen: INTENSITIES.iter().position(|x| *x == p.remarks()),
            about: Some(tr.with(remarks_about, &[])),
            style: PickStyle::Row(Drawings::None),
        }];
        Section::new(Page::Character, tr.get("brain.title"), controls)
    }

    /// What is sent where: nothing while it is off, else what each
    /// question carries and to whom.
    fn section_privacy(&self, tr: &Tr) -> Section {
        let p = &self.prefs;
        let sent = if !p.on {
            tr.with("brain.sent_off", &[])
        } else if !p.engine_set {
            tr.with("brain.sent_unset", &[])
        } else {
            match p.engine {
                EngineKind::Claude => tr.with("brain.sent_cli", &[("tool", "Claude Code")]),
                EngineKind::Codex => tr.with("brain.sent_off", &[]),
                EngineKind::Api => tr.with("brain.sent_api", &[("url", &p.api_base())]),
                // Only an address on this Mac keeps it all here.
                EngineKind::Local if openai::check(&p.local_base()).is_ok_and(|c| c.local) => {
                    tr.with("brain.sent_local", &[("url", &p.local_base())])
                }
                EngineKind::Local => tr.with("brain.sent_api", &[("url", &p.local_base())]),
            }
        };
        let mut controls = vec![Control::Say(sent)];
        if p.on && p.searches() {
            controls.push(Control::Say(tr.with("brain.sent_search", &[])));
        }
        controls.push(Control::Say(tr.with("brain.sent_never", &[])));
        Section::new(Page::Outgoing, tr.get("brain.privacy_title"), controls)
    }

    /// Claude Code's account: the ones of this Mac, each with what Claude
    /// Code says of it (its plan, signed out, being asked), then "Another
    /// folder", which shows the field for one elsewhere. A GUI app does
    /// not get the `CLAUDE_CONFIG_DIR` of the user's shell, and the one it
    /// was started with is never taken without being chosen.
    fn account_controls(&self, tr: &Tr) -> Vec<Control> {
        let home = self.parts.home.as_deref();
        let offered = self.offered();
        let chosen = self.config();
        let at = offered.iter().position(|(account, _)| *account == chosen);
        let mut options: Vec<String> = offered
            .iter()
            .map(|(account, told)| {
                let name = self.account_name(account, tr);
                // The one chosen, not asked about yet: its plan as saved.
                let told = match told {
                    Told::Said(_) => *told,
                    _ if *account == chosen => match self.known_plan() {
                        Some(plan) if plan.name_key().is_some() => Told::Said(Status {
                            signed_in: Some(true),
                            plan,
                        }),
                        _ => *told,
                    },
                    _ => *told,
                };
                match told_words(told, tr) {
                    Some(words) => {
                        tr.with("brain.account_with", &[("account", &name), ("is", &words)])
                    }
                    None => name,
                }
            })
            .collect();
        options.push(tr.get("brain.account_other").to_string());
        let other = self.other_open || at.is_none();
        let mut controls = vec![Control::Pick {
            key: ACCOUNT,
            title: tr.get("brain.account").to_string(),
            options,
            chosen: Some(if other {
                offered.len()
            } else {
                at.unwrap_or(0)
            }),
            about: Some(tr.with("brain.account_about", &[])),
            style: PickStyle::Row(Drawings::None),
        }];
        if other {
            let about = match &chosen {
                Some(dir) if at.is_none() && dir.is_absolute() && dir.is_dir() => {
                    let path = accounts::tilde(dir, home);
                    match told_words(self.told(&chosen), tr) {
                        Some(words) => {
                            tr.with("brain.config_chosen_is", &[("path", &path), ("is", &words)])
                        }
                        None => tr.with("brain.config_chosen", &[("path", &path)]),
                    }
                }
                Some(dir) if at.is_none() => tr.with(
                    "brain.config_missing",
                    &[("path", &accounts::tilde(dir, home))],
                ),
                // Nothing written yet: the account is the one it was.
                _ => tr.with(
                    "brain.config_empty",
                    &[("account", &self.account_name(&chosen, tr))],
                ),
            };
            controls.push(Control::Write {
                key: CLAUDE_CONFIG,
                title: tr.get("brain.config").to_string(),
                hint: tr.get("brain.config_hint").to_string(),
                value: if at.is_some() {
                    String::new()
                } else {
                    self.prefs.claude_config.clone()
                },
                about: Some(about),
                lines: 1,
                max: 0,
            });
        }
        controls
    }

    /// The name of an account in the list: the default one in words, the
    /// name after `.claude-` for a folder of the home folder, its path
    /// for one elsewhere.
    fn account_name(&self, account: &accounts::Account, tr: &Tr) -> String {
        use crate::modules::claude_accounts::{id_of, name_of};
        let home = self.parts.home.as_deref();
        match account {
            None => name_of(&self.names, 0, None)
                .unwrap_or_else(|| tr.get("brain.account_default").to_string()),
            Some(dir) => {
                let id = home.map_or(1, |home| id_of(home, dir));
                let named = home.is_some_and(|home| accounts::short_name(dir, home).is_some())
                    || self.names.folders.iter().any(|folder| folder == dir);
                match name_of(&self.names, id, Some(dir)) {
                    Some(name) if named || self.names.labels.contains_key(&id) => name,
                    _ => accounts::tilde(dir, home),
                }
            }
        }
    }

    /// The names and folders the coding agents' page keeps, read again:
    /// in the support folder, next to the brain's own folder.
    fn load_names(&mut self) {
        if let Some(support) = self.parts.dir.as_deref().and_then(std::path::Path::parent) {
            self.names = crate::modules::claude_accounts::load(support);
        }
    }

    /// AI › Memory: whether it remembers new things, what that costs, and
    /// a link to its memories.
    fn section_memory(&self, tr: &Tr) -> Section {
        let store = &self.store;
        let mut controls = vec![Control::Pick {
            key: REMEMBER,
            title: tr.get("brain.remember").to_string(),
            options: [
                "brain.remember_ask",
                "brain.remember_auto",
                "brain.remember_never",
            ]
            .iter()
            .map(|k| tr.get(k).to_string())
            .collect(),
            chosen: REMEMBERS.iter().position(|x| *x == self.prefs.remember),
            about: Some(tr.with(
                match self.prefs.remember {
                    Remember::Ask => "brain.remember_ask_about",
                    Remember::Auto => "brain.remember_auto_about",
                    Remember::Never => "brain.remember_never_about",
                },
                &[],
            )),
            style: PickStyle::Row(Drawings::None),
        }];
        // What it costs: the little that goes with a question, the checks.
        let day = crate::daytime::now_secs() / DAY;
        let words = self.memory_sent.div_ceil(6).to_string();
        let checks = store.checks_on(day).to_string();
        let most = memory::CHECKS_A_DAY.to_string();
        let sent = memory::SENT_ITEMS.to_string();
        controls.push(Control::Say(tr.with(
            if self.memory_sent == 0 {
                "brain.memory_cost_none"
            } else {
                "brain.memory_cost"
            },
            &[
                ("words", &words),
                ("checks", &checks),
                ("most", &most),
                ("sent", &sent),
            ],
        )));
        let count = store.items.len() + store.proposed.len();
        controls.push(Control::Link {
            title: tr.with("brain.memories", &[("count", &count.to_string())]),
            about: Some(tr.get("brain.memories_about").to_string()),
            to: Link::Page(Page::Memories),
            dot: None,
        });
        Section::new(Page::Memory, tr.with("brain.memory_title", &[]), controls)
    }

    /// AI › Memory › Its memories: what it proposes to keep, what it
    /// keeps, a way to add one and to forget them all.
    fn section_memories(&self, tr: &Tr) -> Section {
        let store = &self.store;
        let mut controls = Vec::new();
        let now = crate::daytime::now_secs();
        let when = self.when_words(tr);
        for (at, proposed) in store.proposed.iter().enumerate() {
            let at = at as u32;
            let date = history::day(proposed.at, now, &when);
            controls.push(Control::Say(tr.with(
                "brain.proposed",
                &[("thing", &proposed.text), ("when", &date)],
            )));
            controls.push(Control::Press {
                key: MEM_KEEP.item(at),
                title: tr.get("brain.proposed_keep").to_string(),
            });
            controls.push(Control::Press {
                key: MEM_DROP.item(at),
                title: tr.get("brain.proposed_drop").to_string(),
            });
        }
        // Newest first: each a note, with its source and day, and its
        // buttons; the one being written anew, a box.
        for item in store.items.iter().rev() {
            let source = match item.source {
                memory::Source::Asked => "brain.source_asked",
                memory::Source::Talk => "brain.source_talk",
                memory::Source::Written => "brain.source_written",
                memory::Source::Earlier => "brain.source_earlier",
            };
            let date = history::day(item.added, now, &when);
            if self.editing == Some(item.id) {
                controls.push(Control::Write {
                    key: MEM_ITEM.item(item.id),
                    title: tr.get("brain.item_editing").to_string(),
                    hint: tr.get("brain.item_hint").to_string(),
                    value: item.text.clone(),
                    about: Some(tr.get("brain.item_editing_about").to_string()),
                    lines: 2,
                    max: 0,
                });
                continue;
            }
            controls.push(Control::Say(tr.with(
                "brain.item",
                &[
                    ("thing", &item.text),
                    ("source", tr.get(source)),
                    ("when", &date),
                ],
            )));
            controls.push(Control::Press {
                key: MEM_EDIT.item(item.id),
                title: tr.get("brain.item_edit").to_string(),
            });
            controls.push(Control::Press {
                key: MEM_ITEM_FORGET.item(item.id),
                title: tr.get("brain.item_forget").to_string(),
            });
        }
        if store.items.is_empty() {
            controls.push(Control::Say(tr.with("brain.memory_empty", &[])));
        }
        controls.push(Control::Write {
            key: MEM_ADD,
            title: tr.get("brain.memory_add").to_string(),
            hint: tr.get("brain.memory_hint").to_string(),
            value: String::new(),
            about: Some(
                tr.get(self.memory_note.unwrap_or("brain.memory_add_about"))
                    .to_string(),
            ),
            lines: 1,
            max: 0,
        });
        if !store.is_empty() {
            // Erasing everything asks once to be sure.
            let about = if self.forget_armed {
                "brain.forget_sure"
            } else {
                "brain.forget_about"
            };
            controls.push(Control::Say(tr.with(about, &[])));
            controls.push(Control::Press {
                key: FORGET,
                title: tr.get("brain.forget").to_string(),
            });
            if self.forget_armed {
                controls.push(Control::Press {
                    key: FORGET_NOT,
                    title: tr.get("brain.forget_not").to_string(),
                });
            }
        }
        Section::new(
            Page::Memories,
            tr.with("brain.memories_title", &[]),
            controls,
        )
    }

    /// AI › Conversations: how long they are kept, when a new one starts,
    /// and, set apart, forgetting them all.
    fn section_talks(&self, tr: &Tr) -> Vec<Section> {
        let controls = vec![
            Control::Pick {
                key: KEEP,
                title: tr.get("brain.keep").to_string(),
                options: [
                    "brain.keep_week",
                    "brain.keep_month",
                    "brain.keep_always",
                    "brain.keep_never",
                ]
                .iter()
                .map(|k| tr.get(k).to_string())
                .collect(),
                chosen: KEEPS.iter().position(|x| *x == self.prefs.keep),
                about: Some(tr.with(
                    if self.prefs.keep == Keep::Never {
                        "brain.keep_never_about"
                    } else {
                        "brain.keep_about"
                    },
                    &[],
                )),
                style: PickStyle::Row(Drawings::None),
            },
            Control::Pick {
                key: FRESH,
                title: tr.get("brain.fresh").to_string(),
                options: ["brain.fresh_half", "brain.fresh_day", "brain.fresh_never"]
                    .iter()
                    .map(|k| tr.get(k).to_string())
                    .collect(),
                chosen: FRESHES.iter().position(|x| *x == self.prefs.fresh),
                about: Some(tr.with("brain.fresh_about", &[])),
                style: PickStyle::Row(Drawings::None),
            },
        ];
        let mut sections = vec![Section::new(
            Page::Conversations,
            tr.get("brain.talks_title"),
            controls,
        )];
        let count = self.book.past.len();
        if count > 0 || !self.book.current.is_empty() {
            let text = match count {
                0 => tr.with("brain.talks_none", &[]),
                1 => tr.with("brain.talks_one", &[]),
                _ => tr.with("brain.talks_many", &[("count", &count.to_string())]),
            };
            // Set apart, quiet: it cannot be undone.
            let about = format!("{text} {}", tr.with("brain.forget_talks_about", &[]));
            sections.push(Section::new(
                Page::Conversations,
                tr.get("brain.forget_talks_title"),
                vec![Control::Action {
                    key: FORGET_TALKS,
                    title: tr.get("brain.forget_talks").to_string(),
                    about: Some(about),
                    button: tr.get("brain.forget_talks_button").to_string(),
                }],
            ));
        }
        sections
    }

    /// The words dates are said with, in the user's language.
    fn when_words(&self, tr: &Tr) -> history::When {
        history::When {
            today: tr.get("brain.when_today").to_string(),
            yesterday_day: tr.get("brain.when_yesterday_day").to_string(),
            yesterday: tr.get("brain.when_yesterday").to_string(),
            day: tr.get("brain.when_day").to_string(),
            year: tr.get("brain.when_year").to_string(),
            months: tr
                .get("brain.months")
                .split(' ')
                .map(str::to_string)
                .collect(),
        }
    }
}

impl Default for Brain {
    fn default() -> Self {
        Self::new()
    }
}

/// A tag of 16 random hex digits for a request's data block.
fn nonce() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos()),
    );
    format!("{:016x}", hasher.finish())
}

/// The question asked before `offer` runs, made by Wibble from the offer
/// alone: its module, its title, the side a switch goes to, what a card's
/// action acts on.
fn question_for(offer: &Offer, tr: &Tr) -> String {
    let module = offer.module_name.as_str();
    let title = offer.title.as_str();
    // "Keep awake: turn off?" rather than "Keep awake: turn off Keep awake?"
    let named = !title.eq_ignore_ascii_case(module);
    match (offer.state, &offer.target) {
        (Some(on), _) => {
            let key = match (on, named) {
                (true, true) => "brain.ask_turn_off",
                (true, false) => "brain.ask_turn_off_plain",
                (false, true) => "brain.ask_turn_on",
                (false, false) => "brain.ask_turn_on_plain",
            };
            tr.with(key, &[("module", module), ("what", title)])
        }
        (None, Some(target)) => tr.with(
            "brain.ask_act_on",
            &[("module", module), ("what", title), ("target", target)],
        ),
        (None, None) => tr.with("brain.ask_act", &[("module", module), ("what", title)]),
    }
}

/// A clock rule asked "in `within` minutes" comes due that long after
/// `now`, at the minute that follows (never sooner than asked, and never
/// a minute already begun, which would be tomorrow's).
fn delayed(rule: &mut Rule, within: Option<u16>, now: u64) {
    if let (Some(within), watch::Condition::Clock { at, .. }) = (within, &mut rule.when) {
        *at = watches::words::minute_at(now + u64::from(within) * 60 + 59);
    }
}

/// The question asked before a watch is set, made by Wibble from the
/// rule alone ("Shall I watch for this: Claude Code quota at 98%?"),
/// "every time" when it is not once, and the delay when it was asked as
/// one ("in 20 min, at 5:20 pm").
fn watch_question(rule: &Rule, within: Option<u16>, tr: &Tr) -> String {
    let mut what = watches::words::rule(rule, tr);
    if let Some(within) = within {
        let n = watches::words::minutes(within, tr);
        what = tr.with("brain.watch_in", &[("n", &n), ("what", &what)]);
    }
    let key = match rule.repeat {
        Repeat::Once => "brain.ask_watch",
        Repeat::Every => "brain.ask_watch_every",
    };
    tr.with(key, &[("what", &what)])
}

/// Where a watch about to be set stands, by a fresh survey.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Standing {
    /// The Watches module is off.
    Off,
    /// The module it reads is off: its name.
    SourceOff(String),
    /// No room for one more.
    Full,
    /// The same condition is watched already (its "once" or "every
    /// time" follows the new one).
    Same,
    /// Its condition holds now: it tells the next time.
    Already,
    /// A clock time already past today: it is tomorrow's.
    Tomorrow,
    Free,
}

fn watch_standing(rule: &Rule, survey: &Survey, now: u64) -> Standing {
    let Some(keeper) = watches::engine::keeper(survey) else {
        return Standing::Off;
    };
    let seen = watches::engine::Seen::of(survey);
    let kind = rule.when.kind();
    if !seen.reads(kind) {
        let name = kind
            .source()
            .and_then(|source| survey.modules.iter().find(|module| module.id == source))
            .map(|module| module.name.clone())
            .unwrap_or_default();
        return Standing::SourceOff(name);
    }
    let set: Vec<&Rule> = keeper
        .readings
        .iter()
        .filter_map(|reading| match reading {
            watch::Reading::Watching(rule) => Some(rule),
            _ => None,
        })
        .collect();
    if set.iter().any(|known| known.when == rule.when) {
        return Standing::Same;
    }
    if set.len() >= watch::MOST {
        return Standing::Full;
    }
    if watches::engine::Watch::set(0, rule.clone(), &seen, now).1 {
        return Standing::Already;
    }
    if let watch::Condition::Clock { at, .. } = &rule.when {
        let day = |moment: u64| crate::daytime::date_of(moment).map(|date| date.day);
        if day(watches::engine::next_due(*at, now)) != day(now) {
            return Standing::Tomorrow;
        }
    }
    Standing::Free
}

/// `bytes` in gigabytes with one decimal, as `tr`'s language writes it.
fn gigabytes(bytes: u64, tr: &Tr) -> String {
    let text = format!("{:.1}", bytes as f64 / 1e9);
    match tr.lang() {
        crate::i18n::Lang::Fr => text.replace('.', ","),
        crate::i18n::Lang::En => text,
    }
}

/// Whether a download failed because Ollama knows no such model.
fn ollama_unknown(why: &str) -> bool {
    let lower = why.to_lowercase();
    ["does not exist", "not found", "invalid model name"]
        .iter()
        .any(|said| lower.contains(said))
}

/// Whether a download failed because the disk has no room left.
fn ollama_full(why: &str) -> bool {
    let lower = why.to_lowercase();
    [
        "no space left",
        "not enough space",
        "disk full",
        "disk is full",
    ]
    .iter()
    .any(|said| lower.contains(said))
}

/// The last `max` characters of `text`, an ellipsis before them when it
/// was longer.
fn tail(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    let kept: String = text.chars().skip(count - max).collect();
    format!("\u{2026}{kept}")
}

/// Whether a download's failure is in Ollama's own words, worth showing:
/// not curl's, nor Wibble's own for a connection that dropped.
fn ollama_said(why: &str) -> bool {
    let lower = why.to_lowercase();
    !["curl:", "the download stopped", "it took too long"]
        .iter()
        .any(|said| lower.contains(said))
}

/// The host of an address, for a sentence ("api.openai.com").
fn host_of(base: &str) -> String {
    let rest = base.split_once("://").map_or(base, |(_, rest)| rest);
    rest.split(['/', '?', '#']).next().unwrap_or("").to_string()
}

fn tool_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Claude => "Claude Code",
    }
}

/// What Claude Code said of an account, in a word or two: its plan,
/// signed in without one, signed out, being asked. Nothing when it was
/// not asked, did not answer or said neither.
fn told_words(told: Told, tr: &Tr) -> Option<String> {
    let key = match told {
        Told::Asking => "brain.account_asking",
        Told::Said(Status {
            signed_in: Some(false),
            ..
        }) => "brain.account_out",
        Told::Said(status) => match (status.plan.name_key(), status.signed_in) {
            (Some(name), _) => name,
            (None, Some(true)) => "brain.account_in",
            (None, _) => return None,
        },
        Told::Unasked | Told::Silent => return None,
    };
    Some(tr.get(key).to_string())
}

/// `path` with the home folder as `~`.
fn tilde(path: &std::path::Path) -> String {
    let shown = path.display().to_string();
    match std::env::var("HOME") {
        Ok(home) if !home.is_empty() && shown.starts_with(&home) => {
            format!("~{}", &shown[home.len()..])
        }
        _ => shown,
    }
}

/// The address field; under it, why the address written may not be
/// asked, if it may not.
fn url_field(tr: &Tr, value: &str, hint: &str) -> Control {
    let about = match openai::check(value) {
        _ if value.trim().is_empty() => "brain.url_about",
        Ok(_) => "brain.url_about",
        Err(openai::BadAddress::Scheme) => "brain.url_scheme",
        Err(openai::BadAddress::Plain) => "brain.url_plain",
        Err(openai::BadAddress::Odd) => "brain.url_odd",
    };
    Control::Write {
        key: URL,
        title: tr.get("brain.url").to_string(),
        hint: hint.to_string(),
        value: value.to_string(),
        about: Some(tr.get(about).to_string()),
        lines: 1,
        max: 0,
    }
}

fn model_field(tr: &Tr, value: &str, default: &str) -> Control {
    Control::Write {
        key: MODEL,
        title: tr.get("brain.model").to_string(),
        hint: if default.is_empty() {
            tr.get("brain.model_hint").to_string()
        } else {
            default.to_string()
        },
        value: value.to_string(),
        about: None,
        lines: 1,
        max: 0,
    }
}

impl Module for Brain {
    fn id(&self) -> &'static str {
        "brain"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("brain.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        self.load_names();
        let (prefs, why) = host.prefs().read::<BrainPrefs>();
        self.prefs = prefs;
        self.prefs_read = serde_json::to_value(&self.prefs).unwrap_or_default();
        // Settings not read as saved: how long to keep conversations is not
        // known, so nothing on disk is erased for it.
        let unsure = why.is_some() || self.prefs.foreign.contains_key("keep");
        if let Some(why) = why {
            let text = host.tr().with("brain.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        let now = crate::daytime::now_secs();
        match self.parts.memory.read(now) {
            Ok(store) => self.store = store,
            Err(why) => {
                self.store_unread = true;
                let text = host.tr().with("brain.memory_unreadable", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
        if !self.store_unread && self.store.expire(now) {
            self.save_store(host);
        }
        if self.prefs.keep == Keep::Never && !unsure {
            let _ = self.shelf.remove();
        } else if self.prefs.keep != Keep::Never {
            match self.shelf.read() {
                Ok(book) => self.book = book,
                Err(why) => {
                    self.book_unread = true;
                    crate::log::warning!("the conversations could not be read: {why}");
                }
            }
            // The latest carries on while it is recent; old ones go.
            let pruned = !unsure && self.book.prune(self.prefs.keep.seconds(), now);
            if !self.book_unread && (self.book.refresh(self.prefs.fresh.seconds(), now) || pruned) {
                self.save_book();
            }
        }
        self.look_for_cli(false);
    }

    fn poll(&mut self, host: &mut dyn Host, now: Instant) {
        let mut found_any = false;
        let mut lookups = std::mem::take(&mut self.lookups);
        lookups.retain(|(tool, receiver)| match receiver.try_recv() {
            Ok(found) => {
                let lookup = found.map_or(Lookup::Missing, Lookup::Found);
                self.set_lookup(*tool, lookup);
                found_any = true;
                false
            }
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Disconnected) => {
                self.set_lookup(*tool, Lookup::Missing);
                found_any = true;
                false
            }
        });
        self.lookups = lookups;
        if found_any {
            host.changed(Part::Settings);
        }

        if let Some(receiver) = &self.plan_reading {
            let read = match receiver.try_recv() {
                Ok(read) => Some(read),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(None),
            };
            if let Some(read) = read {
                self.plan_reading = None;
                match read {
                    Some(plan) => self.set_plan(plan, now, host),
                    None => self.plan_not_read(now, host),
                }
            }
        }
        // Not answered: tried again a little later, a few times.
        if self.plan_missed.is_some_and(|(tries, at)| {
            tries < PLAN_TRIES && now.saturating_duration_since(at) >= PLAN_RETRY
        }) {
            self.plan_due = true;
        }
        // Read when Claude Code is found, when asked for, and when the
        // brain's page opens with a read that is not fresh.
        let page_open = host.page_shown() == Some(Page::Mind);
        let opened = page_open && !self.page_open;
        let left = !page_open && self.page_open;
        self.page_open = page_open;
        // The accounts: looked at while the page shows them, when it
        // opens with a look that is not fresh, and when asked for.
        self.hear_accounts(now, host);
        if found_any {
            self.accounts_due = true;
        }
        let stale = self
            .accounts_at
            .is_none_or(|at| now.saturating_duration_since(at) >= PLAN_FRESH);
        if page_open
            && self.prefs.on
            && self.prefs.engine == EngineKind::Claude
            && self.looking.is_none()
            && (self.accounts_due || (opened && stale))
        {
            self.look_at_accounts(now);
        }
        if left && self.other_open {
            self.other_open = false;
            host.changed(Part::Settings);
        }
        // What this Mac holds for the engines: looked at only with the
        // brain on and its page on view, when it opens with a look that
        // is not fresh, when asked for, and a few times after "Open
        // Ollama" while it starts. Never while a model comes.
        if let Some(receiver) = &self.scouting {
            match receiver.try_recv() {
                Ok(findings) => {
                    self.scouting = None;
                    self.found(findings, now, host);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.scouting = None,
            }
        }
        self.hear_download(now, host);
        if left {
            self.recheck = None;
            self.looking_again = None;
        }
        // "Check again": said for a moment at least, then what was found.
        if self.scouting.is_none()
            && self
                .looking_again
                .is_some_and(|at| now.saturating_duration_since(at) >= CHECK_SHOWN)
        {
            self.looking_again = None;
            host.changed(Part::Settings);
        }
        if left && self.picked_here {
            self.picked_here = false;
            host.changed(Part::Settings);
        }
        let again = self.recheck.is_some_and(|(_, at)| now >= at);
        let stale = self
            .findings
            .as_ref()
            .is_none_or(|(_, at)| now.saturating_duration_since(*at) >= SCOUT_FRESH);
        if page_open
            && self.prefs.on
            && self.scouting.is_none()
            && self.download.is_none()
            && (self.scout_due || (opened && stale) || again)
        {
            if again {
                self.recheck = self
                    .recheck
                    .and_then(|(left, _)| left.checked_sub(1))
                    .filter(|left| *left > 0)
                    .map(|left| (left, now + RECHECK_EVERY));
            }
            self.scout(now);
        }
        if found_any || opened || self.plan_due {
            self.read_plan(now, host);
        }
        // A heavy model asked about and left there (the page left, or
        // two minutes without an answer): back to what was chosen.
        if self
            .model_asked
            .is_some_and(|(_, at)| left || now.saturating_duration_since(at) >= CONFIRM_FOR)
        {
            self.model_asked = None;
            host.changed(Part::Settings);
        }

        match self.checking.take() {
            Some(Checking::Act(offer)) => self.act_checked(offer, host),
            Some(Checking::Watch(rule, within)) => self.watch_checked(rule, within, host),
            Some(Checking::Set(rule, said)) => self.watch_set(rule, said, host),
            None => {}
        }

        if let Some((question, polls)) = self.question.take() {
            if host.survey().is_some() || polls >= SURVEY_POLLS {
                self.start_answer(&question, host);
            } else {
                self.question = Some((question, polls + 1));
            }
        }

        if let Some(job) = &mut self.answer {
            let (grew, done) = Brain::drain(job);
            if grew {
                // What shows of it: never the JSON block coming.
                let shown = job.so_far.split("```").next().unwrap_or("");
                // Nor its sources coming: they show under it once whole.
                let shown = sources::header_at(shown)
                    .map_or(shown, |at| &shown[..at])
                    .trim()
                    .to_string();
                let searching = job.searching.clone();
                if shown != self.partial || searching != self.searching_shown {
                    self.partial = shown;
                    self.searching_shown = searching;
                    host.changed(Part::Conversation);
                }
            }
            match done {
                Some(Ok(text)) => self.answered(&text, host),
                Some(Err(why)) => {
                    let text = self.trouble_words(&why, host.tr());
                    // What the guide says is looked at anew when the page
                    // opens.
                    if self.prefs.with_ollama() {
                        self.scout_due = true;
                    }
                    // Signed out, or in again elsewhere: the plan is read
                    // anew with the next question, or when the page opens.
                    if self.prefs.engine == EngineKind::Claude
                        && matches!(
                            trouble::of(&why, false),
                            trouble::Trouble::SignIn | trouble::Trouble::KeyRefused
                        )
                    {
                        self.plan = None;
                        if self.prefs.claude_plan.take().is_some() {
                            self.save(host);
                        }
                    }
                    // Moved or reinstalled since it was found: found again
                    // for the next question.
                    if trouble::of(&why, false) == trouble::Trouble::Gone {
                        self.look_for_cli(true);
                    }
                    self.failed(text, host);
                }
                None => {}
            }
        }

        if let Some(job) = &mut self.check {
            let (_, done) = Brain::drain(job);
            if let Some(done) = done {
                let asked = matches!(job.purpose, Purpose::Check { asked: true });
                self.check = None;
                // A check that failed says nothing: it was the brain's own idea.
                if let Ok(found) = done {
                    self.checked(&found, asked, host);
                }
            }
        }
        self.maybe_check(host, now);

        if let Some(job) = &mut self.reword {
            let (_, done) = Brain::drain(job);
            if let Some(done) = done {
                let original = match &job.purpose {
                    Purpose::Reword { original } => original.clone(),
                    _ => String::new(),
                };
                self.reword = None;
                let said = done
                    .ok()
                    .and_then(|text| prompt::tidy_remark(&text))
                    .unwrap_or(original);
                host.remark(Remark::new(said));
            }
        }

        let slept =
            crate::daytime::now_secs().saturating_sub(self.pending_at) >= CONFIRM_FOR.as_secs();
        if let Some((_, since)) = &self.pending
            && (now.saturating_duration_since(*since) >= CONFIRM_FOR || slept)
        {
            self.pending = None;
            host.changed(Part::Conversation);
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        let Input { key, value } = input;
        // Anything else done on the way: the erase is not asked any more.
        if key != FORGET && self.forget_armed {
            self.forget_armed = false;
            host.changed(Part::Settings);
        }
        // And a heavy model not confirmed is not taken (a remark to say
        // again comes from the core, not from the user).
        if self.model_asked.is_some() && ![MODEL_CHOICE, MODEL_YES, MODEL_NO, REWORD].contains(&key)
        {
            self.model_asked = None;
            host.changed(Part::Settings);
        }
        match (key, value) {
            (MIND, Value::Pick(pick)) => return self.menu_mind(pick, host),
            (FORGET_NOT, Value::Press) => return,
            (FORGET, Value::Press) if !self.forget_armed => {
                self.forget_armed = true;
                host.changed(Part::Settings);
                return;
            }
            (ASK, Value::Text(text)) => {
                let text = text.trim().to_string();
                if !self.prefs.on || text.is_empty() {
                    return;
                }
                // A new question: the one before is dropped, as is what waited.
                self.answer = None;
                self.pending = None;
                self.partial.clear();
                // A conversation left a while starts afresh.
                let now = crate::daytime::now_secs();
                if !self.book.current.is_empty()
                    && self
                        .prefs
                        .fresh
                        .seconds()
                        .is_some_and(|after| now.saturating_sub(self.book.current.updated) > after)
                {
                    self.end_conversation();
                }
                if self.prefs.remember != Remember::Never {
                    self.unchecked.push(text.clone());
                }
                self.push(Speaker::User, text.clone());
                self.question = Some((text, 0));
                host.want_survey();
                host.changed(Part::Conversation);
                return;
            }
            (YES, Value::Press) => return self.reply(true, host),
            (NO, Value::Press) => return self.reply(false, host),
            (REWORD, Value::Text(text)) => return self.reword(text, host),
            (TALK, Value::Press) => {
                host.open_talk();
                return;
            }
            (LOOK, Value::Press) => {
                self.look_for_cli(true);
                // Updated or signed in again: its plan is read anew.
                self.plan = None;
                self.plan_missed = None;
                self.plan_due = true;
                self.accounts_due = true;
                host.changed(Part::Settings);
                return;
            }
            (OLLAMA_GET, Value::Press) => {
                (self.parts.scout.open)(Open::OllamaDownload);
                return;
            }
            (OLLAMA_OPEN, Value::Press) => {
                (self.parts.scout.open)(Open::OllamaApp);
                // It takes a moment to start: looked at again by itself
                // a few times, while the page stays on view.
                self.recheck = Some((RECHECK_TRIES, Instant::now() + RECHECK_EVERY));
                host.changed(Part::Settings);
                return;
            }
            (key, Value::Press) if OLLAMA_CHECKS.contains(&key) => {
                self.download_failed = None;
                self.recheck = None;
                // Pressed on the page: looked at now, and said so.
                if self.prefs.on && self.download.is_none() {
                    let now = Instant::now();
                    self.scout(now);
                    self.looking_again = Some(now);
                }
                host.changed(Part::Settings);
                return;
            }
            (OLLAMA_PULL, Value::Press) => {
                if self.prefs.on && self.ollama() == Some(OllamaState::NoModel) {
                    self.start_download();
                    host.changed(Part::Settings);
                }
                return;
            }
            (OLLAMA_STOP, Value::Press) => {
                if self.download.take().is_some() {
                    host.changed(Part::Settings);
                }
                return;
            }
            (ACCOUNT, Value::Pick(at)) => {
                let offered = self.offered();
                // The list changed a moment ago and this place is not the
                // same choice in the one before: the sheet may still have
                // shown that one. Nothing is picked; the page shows the
                // list as it is.
                if let Some((before, at_change)) = self.offered_before.take()
                    && at_change.elapsed() < PICK_GUARD
                    && (before.get(at), at == before.len())
                        != (offered.get(at).map(|(a, _)| a), at == offered.len())
                {
                    host.changed(Part::Settings);
                    return;
                }
                let Some((account, _)) = offered.get(at) else {
                    // "Another folder": its field, nothing changed yet.
                    if at == offered.len() && !self.other_open {
                        self.other_open = true;
                        host.changed(Part::Settings);
                    }
                    return;
                };
                let was_open = std::mem::take(&mut self.other_open);
                if *account == self.config() {
                    if was_open {
                        host.changed(Part::Settings);
                    }
                    return;
                }
                let saved = accounts::saved_as(account, self.parts.home.as_deref());
                self.switch_account(saved);
            }
            (MODEL_CHOICE, Value::Pick(at)) => {
                let Some(choice) = model::CHOICES.get(at).copied() else {
                    return;
                };
                if choice == self.prefs.claude_model {
                    if self.model_asked.take().is_some() {
                        host.changed(Part::Settings);
                    }
                    return;
                }
                // Opus and Fable: nothing applied before a yes.
                if choice.heavy() {
                    self.model_asked = Some((choice, Instant::now()));
                    host.changed(Part::Settings);
                    return;
                }
                self.model_asked = None;
                self.prefs.claude_model = choice;
                // Auto again: its plan, not asked for meanwhile, read anew
                // unless it was just read.
                if choice == ModelChoice::Auto
                    && self.plan.is_none_or(|(_, at)| at.elapsed() >= PLAN_FRESH)
                {
                    self.plan_due = true;
                }
            }
            (MODEL_YES, Value::Press) => {
                let Some((choice, _)) = self.model_asked.take() else {
                    return;
                };
                self.prefs.claude_model = choice;
            }
            (MODEL_NO, Value::Press) => {
                if self.model_asked.take().is_some() {
                    host.changed(Part::Settings);
                }
                return;
            }
            (FORGET, Value::Press) => {
                self.forget_armed = false;
                self.store.clear();
                self.memory_note = None;
                self.pending = None;
                // What was said before and the check running on it go
                // too, or it would come back in a moment.
                self.check = None;
                self.unchecked.clear();
                self.check_soon = None;
                self.proposals_asked.clear();
                // Forgetting everything is a choice: the unreadable file
                // and the earlier copy go with it.
                if self.store_unread {
                    self.store_unread = false;
                    if let Some(path) = self.parts.memory.path() {
                        let _ = std::fs::remove_file(path);
                    }
                }
                self.parts.memory.forget_earlier();
                self.save_store(host);
                host.changed(Part::Settings);
                host.changed(Part::Conversation);
                return;
            }
            (key, Value::Text(text)) if key.id == MEM_ITEM.id => {
                let before = self.store.item(key.item).map(|item| item.text.clone());
                if before.as_deref() == Some(text.trim()) {
                    return;
                }
                self.editing = None;
                self.memory_note = if self.store.edit(key.item, &text) {
                    None
                } else {
                    Some("brain.memory_secret")
                };
                self.save_store(host);
                host.changed(Part::Settings);
                return;
            }
            (key, Value::Press) if key.id == MEM_EDIT.id => {
                self.editing = self.store.item(key.item).map(|item| item.id);
                host.changed(Part::Settings);
                return;
            }
            (key, Value::Press) if key.id == MEM_ITEM_FORGET.id => {
                if self.store.remove(key.item) {
                    // A check running now may find it again: it stops.
                    self.check = None;
                    self.save_store(host);
                }
                host.changed(Part::Settings);
                return;
            }
            (MEM_ADD, Value::Text(text)) => {
                let now = crate::daytime::now_secs();
                let added = self.store.add(
                    &text,
                    memory::Kind::guess(&text),
                    memory::Source::Written,
                    now,
                );
                self.memory_note = match added {
                    memory::Added::Kept(_) => None,
                    memory::Added::Known(_) => Some("brain.memory_known"),
                    memory::Added::Secret => Some("brain.memory_secret"),
                    memory::Added::Empty => return,
                };
                self.save_store(host);
                host.changed(Part::Settings);
                return;
            }
            (key, Value::Press) if key.id == MEM_KEEP.id || key.id == MEM_DROP.id => {
                let at = key.item as usize;
                if at >= self.store.proposed.len() {
                    return;
                }
                let proposed = self.store.proposed.remove(at);
                if key.id == MEM_KEEP.id {
                    let now = crate::daytime::now_secs();
                    if let memory::Added::Kept(id) =
                        self.store
                            .add(&proposed.text, proposed.kind, memory::Source::Talk, now)
                        && let Some(old) = &proposed.replaces
                    {
                        self.store.supersede(old, id);
                    }
                }
                // The same question waiting in the conversation goes too.
                if matches!(&self.pending, Some((Pending::Remember { thing, .. }, _)) if *thing == proposed.text)
                {
                    self.pending = None;
                    host.changed(Part::Conversation);
                }
                self.save_store(host);
                host.changed(Part::Settings);
                return;
            }
            (FRESH_TALK, Value::Press) => {
                self.answer = None;
                self.question = None;
                self.pending = None;
                self.partial.clear();
                self.end_conversation();
                host.changed(Part::Conversation);
                host.changed(Part::Settings);
                return;
            }
            (key, Value::Press) if key.id == REOPEN.id => {
                self.answer = None;
                self.question = None;
                self.pending = None;
                self.partial.clear();
                if !self.unchecked.is_empty() && self.check_soon.is_none() {
                    self.check_soon = Some(false);
                }
                if self.book.reopen(key.item as usize) {
                    self.save_book();
                }
                host.changed(Part::Conversation);
                return;
            }
            (key, Value::Press) if key.id == FORGET_TALK.id => {
                if self.book.forget(key.item as usize) {
                    self.save_book();
                    if self.book.past.is_empty() && self.book.current.is_empty() {
                        let _ = self.shelf.remove();
                    }
                }
                host.changed(Part::Conversation);
                host.changed(Part::Settings);
                return;
            }
            (FORGET_TALKS, Value::Press) => {
                self.answer = None;
                self.question = None;
                self.pending = None;
                self.partial.clear();
                self.book = history::Book::default();
                self.unchecked.clear();
                self.book_unread = false;
                if let Err(why) = self.shelf.remove() {
                    crate::log::warning!("the conversations could not be erased: {why}");
                }
                host.changed(Part::Conversation);
                host.changed(Part::Settings);
                return;
            }
            (KEY, Value::Text(text)) => {
                let key = text.trim().to_string();
                if key.is_empty() {
                    return;
                }
                let preset = self.prefs.api_preset.id();
                match self.parts.secrets.set(preset, &key) {
                    Ok(()) => {
                        self.prefs.keys.insert(preset.to_string());
                        host.problem(None);
                    }
                    Err(why) => {
                        let text = host.tr().with("brain.key_unsaved", &[("why", &why)]);
                        host.problem(Some(text));
                        host.changed(Part::Settings);
                        return;
                    }
                }
            }
            (FORGET_KEY, Value::Press) => {
                let preset = self.prefs.api_preset.id();
                if let Err(why) = self.parts.secrets.delete(preset) {
                    let text = host.tr().with("brain.key_unsaved", &[("why", &why)]);
                    host.problem(Some(text));
                }
                self.prefs.keys.remove(preset);
            }
            (ON, Value::Set(on)) => {
                if on == self.prefs.on {
                    return;
                }
                self.prefs.on = on;
                // On: its plan read anew once Claude Code is found, and
                // this Mac looked at for what works already.
                self.plan_due = on;
                self.accounts_due = on;
                self.scout_due = on;
                self.picked_here = false;
                if !on {
                    self.scouting = None;
                    self.recheck = None;
                    self.looking_again = None;
                    self.drop_download();
                    // Off: nothing runs, nothing waits.
                    self.plan_reading = None;
                    self.drop_look();
                    self.other_open = false;
                    self.model_asked = None;
                    self.answer = None;
                    self.reword = None;
                    self.question = None;
                    self.pending = None;
                    self.checking = None;
                    self.partial.clear();
                    self.check = None;
                    self.check_soon = None;
                }
            }
            (ENGINE, Value::Pick(at)) => {
                let Some(engine) = ENGINES.get(at).copied() else {
                    return;
                };
                // Chosen by the user, be it the one picked for them.
                let said_picked = std::mem::take(&mut self.picked_here);
                if engine == self.prefs.engine && self.prefs.engine_set {
                    if said_picked {
                        host.changed(Part::Settings);
                    }
                    return;
                }
                self.prefs.engine = engine;
                self.prefs.engine_set = true;
                self.drop_download();
                self.scout_due = engine == EngineKind::Local;
                self.plan_due = engine == EngineKind::Claude;
                self.accounts_due = engine == EngineKind::Claude;
                if engine != EngineKind::Claude {
                    // Nothing more of Claude Code runs or is waited for.
                    self.plan_reading = None;
                    self.drop_look();
                }
            }
            (API_PRESET, Value::Pick(at)) => {
                let Some(preset) = API_PRESETS.get(at).copied() else {
                    return;
                };
                if preset == self.prefs.api_preset {
                    return;
                }
                self.prefs.api_preset = preset;
                self.prefs.api_model.clear();
            }
            (LOCAL_PRESET, Value::Pick(at)) => {
                let Some(preset) = LOCAL_PRESETS.get(at).copied() else {
                    return;
                };
                if preset == self.prefs.local_preset {
                    return;
                }
                self.prefs.local_preset = preset;
                self.prefs.local_model.clear();
                self.drop_download();
                self.scout_due = preset == LocalPreset::Ollama;
            }
            (URL, Value::Text(text)) => {
                let url = text.trim().to_string();
                let field = match self.prefs.engine {
                    EngineKind::Local => &mut self.prefs.local_url,
                    _ => &mut self.prefs.api_url,
                };
                if *field == url {
                    return;
                }
                *field = url;
            }
            (CLAUDE_CONFIG, Value::Text(text)) => {
                let dir = text.trim().to_string();
                if dir == self.prefs.claude_config {
                    return;
                }
                // Another folder, another account: another plan. It is
                // asked about with the others.
                self.switch_account(dir);
                self.accounts_due = true;
                // An account of the list written by hand: the row shows
                // it as the one picked, its field goes.
                let chosen = self.config();
                if self.offered().iter().any(|(account, _)| *account == chosen) {
                    self.other_open = false;
                }
            }
            (MODEL, Value::Text(text)) => {
                let model = text.trim().to_string();
                let field = match self.prefs.engine {
                    EngineKind::Local => &mut self.prefs.local_model,
                    _ => &mut self.prefs.api_model,
                };
                if *field == model {
                    return;
                }
                *field = model;
                // Another local model: Ollama is asked about that one.
                if self.prefs.engine == EngineKind::Local {
                    self.drop_download();
                    self.scout_due = true;
                }
            }
            (REMARKS, Value::Pick(at)) => {
                let Some(remarks) = INTENSITIES.get(at).copied() else {
                    return;
                };
                if remarks == self.prefs.remarks() && self.prefs.remarks_chosen {
                    return;
                }
                self.prefs.remarks = remarks;
                self.prefs.remarks_chosen = true;
            }
            (REMEMBER, Value::Pick(at)) => {
                let Some(remember) = REMEMBERS.get(at).copied() else {
                    return;
                };
                if remember == self.prefs.remember {
                    return;
                }
                self.prefs.remember = remember;
                if remember == Remember::Never {
                    // Nothing more is looked at, nothing waits.
                    self.unchecked.clear();
                    self.check_soon = None;
                    self.check = None;
                    if matches!(self.pending, Some((Pending::Remember { .. }, _))) {
                        self.pending = None;
                    }
                }
            }
            (FLAIR, Value::Pick(at)) => {
                let Some(flair) = FLAIRS.get(at).copied() else {
                    return;
                };
                if flair == self.prefs.flair {
                    return;
                }
                self.prefs.flair = flair;
            }
            (VOICE_OWN, Value::Set(on)) => {
                let kind = host.tr().kind().to_string();
                let own = self.prefs.voices.entry(kind).or_default();
                if on == own.on {
                    return;
                }
                own.on = on;
            }
            (VOICE_TEXT, Value::Text(text)) => {
                let tr = host.tr();
                let kind = tr.kind().to_string();
                // Its kind's voice as it stands, unchanged, is not kept:
                // it follows the character, the name and the language, and
                // the prompt sends it as it always did.
                let text = tidy_voice(&text);
                let who = Self::kind_persona(tr, self.prefs.flair);
                let unchanged = [prompt::voice_shown(&who), prompt::voice_text(&who)]
                    .iter()
                    .any(|theirs| text == tidy_voice(theirs));
                let text = if unchanged { String::new() } else { text };
                let own = self.prefs.voices.entry(kind).or_default();
                if text == own.text {
                    return;
                }
                own.text = text;
            }
            (VOICE_BACK, Value::Press) => {
                let kind = host.tr().kind();
                let Some(own) = self.prefs.voices.get_mut(kind) else {
                    return;
                };
                if own.text.is_empty() {
                    return;
                }
                own.text.clear();
            }
            (LONG, Value::Pick(at)) => {
                let Some(long) = LONGS.get(at).copied() else {
                    return;
                };
                if long == self.prefs.long {
                    return;
                }
                self.prefs.long = long;
            }
            (KEEP, Value::Pick(at)) => {
                let Some(keep) = KEEPS.get(at).copied() else {
                    return;
                };
                if keep == self.prefs.keep {
                    return;
                }
                self.prefs.keep = keep;
                if keep == Keep::Never {
                    // Nothing on disk from now on: what was kept goes.
                    self.book.past.clear();
                    let _ = self.shelf.remove();
                } else {
                    let now = crate::daytime::now_secs();
                    self.book.prune(keep.seconds(), now);
                    self.save_book();
                }
            }
            (FRESH, Value::Pick(at)) => {
                let Some(fresh) = FRESHES.get(at).copied() else {
                    return;
                };
                if fresh == self.prefs.fresh {
                    return;
                }
                self.prefs.fresh = fresh;
            }
            (SHORTCUT, Value::Set(on)) => {
                if on == self.prefs.shortcut {
                    return;
                }
                self.prefs.shortcut = on;
            }
            (SEARCH, Value::Set(on)) => {
                if on == self.prefs.search {
                    return;
                }
                self.prefs.search = on;
            }
            _ => return,
        }
        self.save(host);
        self.look_for_cli(false);
        host.changed(Part::Settings);
        host.changed(Part::Conversation);
        // The Brain submenu marks who answers, and offers a key once saved.
        if [
            ON,
            ENGINE,
            ACCOUNT,
            CLAUDE_CONFIG,
            KEY,
            FORGET_KEY,
            API_PRESET,
        ]
        .contains(&key)
        {
            host.changed(Part::Menu);
        }
    }

    /// Wibble quits: a model being downloaded stops with it (Ollama
    /// keeps what came), nothing goes on behind the user's back.
    fn quit(&mut self, _host: &mut dyn Host) {
        self.drop_download();
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut sections = vec![self.sections_brain(tr)];
        if self.prefs.on {
            sections.push(self.section_voice(tr));
            sections.push(self.section_remarks(tr));
        }
        // Memory and Conversations stay in the nav with the brain off:
        // a line says how to fill them.
        if self.prefs.on || !self.store.is_empty() {
            sections.push(self.section_memory(tr));
            sections.push(self.section_memories(tr));
        } else {
            sections.push(Section::new(
                Page::Memory,
                tr.with("brain.memory_title", &[]),
                vec![Control::Say(tr.with("brain.memory_off", &[]))],
            ));
        }
        if self.prefs.on || !self.book.past.is_empty() {
            sections.extend(self.section_talks(tr));
        } else {
            sections.push(Section::new(
                Page::Conversations,
                tr.get("brain.talks_title"),
                vec![Control::Say(tr.with("brain.talks_off", &[]))],
            ));
        }
        sections.push(self.section_privacy(tr));
        sections
    }

    /// "Talk with Wibble" while it is on, and the Brain submenu: who
    /// answers, among those set up or found, or nobody.
    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        let mut items = Vec::new();
        if self.prefs.on {
            items.push(MenuItem {
                key: TALK,
                title: tr.with("brain.talk", &[]),
                glyph: Some(crate::ui::creature_menu::Glyph::Icon(
                    crate::module::Icon::Chat,
                )),
                kind: MenuKind::Do,
                place: MenuPlace::Talk,
            });
        }
        let on = self.prefs.on;
        let engine = self.prefs.engine;
        let choice = |title: String, chosen: bool, pick: usize| MenuItem {
            key: MIND,
            title,
            glyph: None,
            kind: MenuKind::Choice { chosen, pick },
            place: MenuPlace::Mind,
        };
        let claude = self.menu_accounts();
        let chosen_account = self.config();
        // As the coding agents' cards say them: the main account without
        // a name given is "Claude Code", the others "Claude Code · Perso".
        let plain = |account: &accounts::Account| {
            account.is_none()
                && crate::modules::claude_accounts::name_of(&self.names, 0, None).is_none()
        };
        for (at, account) in claude.iter().enumerate() {
            let title = if !plain(account) {
                let name = self.account_name(account, tr);
                tr.with("brain.menu_claude_of", &[("account", &name)])
            } else {
                tr.get("brain.engine_claude").to_string()
            };
            let chosen = on && engine == EngineKind::Claude && *account == chosen_account;
            items.push(choice(title, chosen, MIND_CLAUDE + at));
        }
        let local = engine == EngineKind::Local || self.ollama() == Some(OllamaState::Ready);
        if local {
            let chosen = on && engine == EngineKind::Local;
            items.push(choice(
                tr.get("brain.menu_local").to_string(),
                chosen,
                MIND_LOCAL,
            ));
        }
        let p = &self.prefs;
        if engine == EngineKind::Api || p.keys.contains(p.api_preset.id()) {
            let chosen = on && engine == EngineKind::Api;
            items.push(choice(
                tr.get("brain.menu_api").to_string(),
                chosen,
                MIND_API,
            ));
        }
        items.push(choice(tr.get("brain.menu_off").to_string(), !on, MIND_OFF));
        items
    }

    fn conversation(&self, tr: &Tr) -> Option<Conversation> {
        if !self.prefs.on {
            return None;
        }
        let mut turns = self.turns();
        let streaming = self.answer.is_some() && !self.partial.is_empty();
        if streaming {
            turns.push(Turn::new(Speaker::Creature, self.partial.clone()));
        }
        let thinking = self.question.is_some()
            || self.checking.is_some()
            || (self.answer.is_some() && self.partial.is_empty());
        let now = crate::daytime::now_secs();
        let when = self.when_words(tr);
        let past = self
            .book
            .past
            .iter()
            .map(|talk| Past {
                title: talk.title(),
                when: history::when(talk.updated, now, &when),
            })
            .collect();
        let activity = self
            .answer
            .as_ref()
            .and(self.searching_shown.as_deref())
            .map(|words| tr.with("brain.searching", &[("words", words)]));
        Some(Conversation {
            ask: ASK,
            hint: tr.with("brain.hint", &[]),
            turns,
            thinking,
            streaming,
            activity,
            long: match self.prefs.long {
                LongAnswers::Move => crate::module::Long::Move,
                LongAnswers::Offer => crate::module::Long::Offer,
            },
            fresh: Some(FRESH_TALK),
            // Not kept: no past ones to list.
            history: (self.prefs.keep != Keep::Never).then_some(History {
                past,
                reopen: REOPEN,
                forget: FORGET_TALK,
            }),
            confirm: self.pending.as_ref().map(|(pending, _)| Confirm {
                question: pending.question().to_string(),
                yes: YES,
                yes_title: tr.get("brain.yes").to_string(),
                no: NO,
                no_title: tr.get("brain.no").to_string(),
            }),
            voice: (self.prefs.remarks() != Intensity::Off).then_some(REWORD),
            shortcut: self.prefs.shortcut,
            shortcut_switch: Some(SHORTCUT),
        })
    }
}
