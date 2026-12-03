//! Which model Claude Code answers with: the user's choice (Auto at
//! first), what Auto picks from the user's Claude plan, and the plan as
//! read from `claude auth status --json`, of which only the
//! `subscriptionType` and `loggedIn` fields are ever read. Pure.

use serde::{Deserialize, Serialize};

/// The model the user chose for Claude Code, saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelChoice {
    /// From the user's Claude plan (see [`ModelChoice::resolve`]).
    #[default]
    Auto,
    Haiku,
    Sonnet,
    Opus,
    Fable,
}

/// The choices offered, in the page's order.
pub const CHOICES: [ModelChoice; 5] = [
    ModelChoice::Auto,
    ModelChoice::Haiku,
    ModelChoice::Sonnet,
    ModelChoice::Opus,
    ModelChoice::Fable,
];

/// What `--model` is given: the CLI's aliases, which follow the latest
/// version of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Haiku,
    Sonnet,
    Opus,
    Fable,
}

impl Model {
    /// Its alias for `claude --model`.
    pub fn alias(self) -> &'static str {
        match self {
            Model::Haiku => "haiku",
            Model::Sonnet => "sonnet",
            Model::Opus => "opus",
            Model::Fable => "fable",
        }
    }

    /// The key of its name.
    pub fn name_key(self) -> &'static str {
        match self {
            Model::Haiku => "brain.model_haiku",
            Model::Sonnet => "brain.model_sonnet",
            Model::Opus => "brain.model_opus",
            Model::Fable => "brain.model_fable",
        }
    }
}

/// The user's Claude plan, as Claude Code says it: nothing else is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Pro,
    Max,
    Team,
    Enterprise,
    /// Above Max, with no 5-hour window.
    Ultra,
    /// Not said, not one of these, not read (signed in with an API key, an
    /// older CLI, no answer in time).
    Unknown,
}

impl Plan {
    /// The key of its name, for a known one.
    pub fn name_key(self) -> Option<&'static str> {
        match self {
            Plan::Pro => Some("brain.plan_pro"),
            Plan::Max => Some("brain.plan_max"),
            Plan::Team => Some("brain.plan_team"),
            Plan::Enterprise => Some("brain.plan_enterprise"),
            Plan::Ultra => Some("brain.plan_ultra"),
            Plan::Unknown => None,
        }
    }
}

impl ModelChoice {
    /// The model it answers with. Auto: Haiku with Pro, Sonnet with Max,
    /// Ultra, Team and Enterprise, Haiku when the plan is not known (or not read
    /// yet), the lightest when in doubt.
    pub fn resolve(self, plan: Option<Plan>) -> Model {
        match self {
            ModelChoice::Auto => match plan {
                Some(Plan::Max | Plan::Ultra | Plan::Team | Plan::Enterprise) => Model::Sonnet,
                Some(Plan::Pro | Plan::Unknown) | None => Model::Haiku,
            },
            ModelChoice::Haiku => Model::Haiku,
            ModelChoice::Sonnet => Model::Sonnet,
            ModelChoice::Opus => Model::Opus,
            ModelChoice::Fable => Model::Fable,
        }
    }

    /// A model far bigger than a chat needs, that uses the quota much
    /// faster: asked about before it is applied.
    pub fn heavy(self) -> bool {
        matches!(self, ModelChoice::Opus | ModelChoice::Fable)
    }

    /// The key of its option's name.
    pub fn name_key(self) -> &'static str {
        match self {
            ModelChoice::Auto => "brain.model_auto",
            ModelChoice::Haiku => "brain.model_haiku",
            ModelChoice::Sonnet => "brain.model_sonnet",
            ModelChoice::Opus => "brain.model_opus",
            ModelChoice::Fable => "brain.model_fable",
        }
    }
}

/// What `claude auth status --json` says of an account: whether it is
/// signed in, and its plan. Nothing else of it is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    /// `loggedIn`, when it is said (`None`: not said, or not a yes or no).
    pub signed_in: Option<bool>,
    pub plan: Plan,
}

impl Status {
    /// Nothing said: not JSON, or neither field in it.
    pub const UNSAID: Status = Status {
        signed_in: None,
        plan: Plan::Unknown,
    };
}

/// The two fields of `claude auth status --json` read: serde skips the
/// others without keeping them, and one of the two in another shape does
/// not hide the other.
#[derive(Deserialize)]
struct Said {
    #[serde(rename = "loggedIn", default, deserialize_with = "lenient")]
    signed_in: Option<bool>,
    #[serde(rename = "subscriptionType", default, deserialize_with = "lenient")]
    subscription: Option<String>,
}

/// A field of the shape expected, or nothing.
fn lenient<'de, D, T>(input: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(input)?;
    Ok(T::deserialize(value).ok())
}

/// What `claude auth status --json` printed, of which two fields are
/// read: `loggedIn` (a yes or a no) and `subscriptionType`, the plan
/// ("max", "pro", "team", "enterprise", "ultra", any case, a suffix such as
/// "max_20x" or a "claude_" before it allowed; anything else, missing or
/// not JSON is Unknown). An account signed out has no plan, whatever is
/// printed.
pub fn status_of(printed: &str) -> Status {
    let text = printed.trim();
    // Some line printed before or after the object (a notice) is left out.
    let object = match (text.find('{'), text.rfind('}')) {
        (Some(start), Some(end)) if start < end => &text[start..=end],
        _ => return Status::UNSAID,
    };
    let Ok(said) = serde_json::from_str::<Said>(object) else {
        return Status::UNSAID;
    };
    let kind = said.subscription.unwrap_or_default().to_ascii_lowercase();
    let word = kind
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|word| !word.is_empty() && *word != "claude")
        .unwrap_or("");
    let plan = match word {
        "pro" => Plan::Pro,
        "max" => Plan::Max,
        "team" => Plan::Team,
        "enterprise" => Plan::Enterprise,
        "ultra" => Plan::Ultra,
        _ => Plan::Unknown,
    };
    Status {
        signed_in: said.signed_in,
        plan: if said.signed_in == Some(false) {
            Plan::Unknown
        } else {
            plan
        },
    }
}
