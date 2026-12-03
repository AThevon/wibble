//! For `examples/voice_sampler.rs` and `examples/brain_bench.rs` alone: asks the brain configured in
//! `settings.json` one question in one kind's voice, for real (over the
//! network, and the Keychain may ask for the key), the way the brain asks
//! (`prompt::system`, the context fenced as data), less its own reference
//! line for that question. Never used by the app.

use std::sync::Arc;

use super::engine::{Engine, Request, Role, Stop};
use super::voice;
use super::{BrainPrefs, EngineKind, Flair, Isolation, Keychain, SharedSecrets, Spec, Tool};
use super::{cli, nonce, prompt, real_engine};
use crate::i18n::{Address, Lang};

/// One question, as one kind asked in one register.
pub struct Asked<'a> {
    /// `creature::kind::Kind::id`.
    pub kind: &'a str,
    pub lang: Lang,
    pub address: Address,
    pub flair: Flair,
    pub question: &'a str,
    /// What the modules would show, as data.
    pub context: &'a str,
}

/// The engine the brain's saved settings choose (`settings` is the whole
/// `settings.json`), or why there is none.
pub fn engine(settings: &serde_json::Value) -> Result<Box<dyn Engine>, String> {
    // Voices: Auto without reading the plan, the lightest, and no web.
    chosen(settings, false, false).map(|chosen| chosen.engine)
}

/// The brain's saved settings, the engine they choose and what it was
/// built from.
pub(crate) struct Chosen {
    pub prefs: BrainPrefs,
    pub spec: Spec,
    pub engine: Box<dyn Engine>,
}

/// The engine the saved settings choose (`settings` is the whole
/// `settings.json`); `search`: it may search the web, when it can;
/// `plan`: Auto picks from the plan last read, as the app does, else the
/// lightest.
pub(crate) fn chosen(
    settings: &serde_json::Value,
    search: bool,
    plan: bool,
) -> Result<Chosen, String> {
    let saved = settings.get("brain").cloned().unwrap_or_default();
    let prefs: BrainPrefs =
        serde_json::from_value(saved).map_err(|why| format!("the brain's settings: {why}"))?;
    let search = search && prefs.can_search();
    let spec = match prefs.engine {
        EngineKind::Claude => {
            let found = cli::find(Tool::Claude, true).ok_or("Claude Code is not on this Mac")?;
            if found.isolation == Isolation::Unsure {
                return Err("Claude Code cannot be kept apart from the user's setup".into());
            }
            Spec::Cli {
                tool: Tool::Claude,
                program: found.path,
                isolation: found.isolation,
                dir: std::env::temp_dir(),
                config: prefs.claude_config(super::home_dir().as_deref()),
                model: prefs
                    .claude_model
                    .resolve(if plan { prefs.claude_plan } else { None }),
                search,
            }
        }
        EngineKind::Api if search && prefs.api_preset == super::ApiPreset::Anthropic => {
            let preset = prefs.api_preset.id();
            if !prefs.keys.contains(preset) {
                return Err("no API key saved for this preset".into());
            }
            Spec::Native {
                endpoint: super::Endpoint {
                    base: prefs.api_base(),
                    model: prefs.api_model(),
                    key: None,
                },
                key: Some(preset.to_string()),
            }
        }
        EngineKind::Api => {
            let preset = prefs.api_preset.id();
            if !prefs.keys.contains(preset) {
                return Err("no API key saved for this preset".into());
            }
            Spec::Compatible {
                endpoint: super::Endpoint {
                    base: prefs.api_base(),
                    model: prefs.api_model(),
                    key: None,
                },
                key: Some(preset.to_string()),
            }
        }
        EngineKind::Local => Spec::Compatible {
            endpoint: super::Endpoint {
                base: prefs.local_base(),
                model: prefs.local_model(),
                key: None,
            },
            key: None,
        },
        EngineKind::Codex => return Err("Codex is no longer offered".into()),
    };
    let secrets: SharedSecrets = Arc::new(Keychain::wibble());
    let engine = real_engine(&spec, &secrets);
    Ok(Chosen {
        prefs,
        spec,
        engine,
    })
}

/// What `engine` answers to `asked`, its JSON block (an action, a thing
/// to remember) taken off as the brain would.
pub fn ask(engine: &dyn Engine, asked: &Asked<'_>) -> Result<String, String> {
    let who = prompt::Persona {
        name: crate::i18n::DEFAULT_NAME,
        voice: voice::of(asked.kind),
        lang: asked.lang,
        address: asked.address,
        flair: asked.flair,
        own: None,
    };
    let mut system = prompt::system(&who, true);
    // Its own reference line for the very question asked stays out of the
    // examples: the answer would only echo it.
    let example = format!("\n- To \"{}\": ", asked.question);
    if let Some(at) = system.find(&example) {
        let end = system[at + 1..]
            .find('\n')
            .map_or(system.len(), |e| at + 1 + e);
        system.replace_range(at..end, "");
    }
    let request = Request {
        system,
        data: prompt::fence(asked.context, &nonce()),
        messages: vec![(Role::User, asked.question.to_string())],
        budget: None,
    };
    let answer = engine.run(&request, &mut |_| {}, &Stop::default())?;
    let (visible, proposal) = prompt::parse(&answer);
    Ok(match proposal {
        Some(proposal) => format!("{visible}  [{proposal:?}]"),
        None => visible,
    })
}
