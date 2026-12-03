//! What stood in the way of an answer, read from what the engine said
//! (curl's errors, a server's error message, Claude Code's result), so the
//! creature says it in plain words with the fix: offline, a server on this
//! Mac not started, a key refused, a quota reached, a model unknown, a
//! sign-in needed. Pure.

/// What an engine says when it ended without a word: a code, put in the
/// user's words by the brain.
pub const SILENT: &str = "wibble:silent";

/// Why there is no answer, as the user can act on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The Mac is offline, or the server's name does not resolve.
    Offline,
    /// The server on this Mac does not answer: it is not started.
    NotRunning,
    /// The key was refused, or none is in the Keychain any more.
    KeyRefused,
    /// The plan's quota or rate limit is reached.
    Quota,
    /// The server is busy (overloaded, or failing for a moment).
    Busy,
    /// The server does not know the model named.
    UnknownModel,
    /// Claude Code wants the user to sign in.
    SignIn,
    /// It took longer than the time limit.
    Slow,
    /// It was stopped after the most web searches, before a word.
    SearchCapped,
    /// The engine ended without a word.
    Silent,
    /// The program is no longer where it was found (moved, reinstalled).
    Gone,
    /// Something else, in the engine's own words.
    Other(String),
}

/// What `why` (an engine's error) is about; `local`: the server is on
/// this Mac.
pub fn of(why: &str, local: bool) -> Trouble {
    let lower = why.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    if why == SILENT {
        return Trouble::Silent;
    }
    if why == super::engine::CAPPED_SILENT {
        return Trouble::SearchCapped;
    }
    if has(&["no such file or directory", "os error 2)"]) {
        return Trouble::Gone;
    }
    if has(&["took too long", "timed out", "curl: (28)"]) {
        return Trouble::Slow;
    }
    if has(&[
        "/login",
        "not logged in",
        "please log in",
        "please run claude",
        "oauth token",
        "invalid bearer",
    ]) {
        return Trouble::SignIn;
    }
    if has(&[
        "curl: (6)",
        "could not resolve host",
        "network is unreachable",
        "no route to host",
        "curl: (35)",
        "curl: (56)",
        "internet connection appears to be offline",
        "connection reset",
        // Claude Code's own words (Node's) when the Mac is offline.
        "connection error",
        "fetch failed",
        "enotfound",
        "eai_again",
        "etimedout",
        "econnreset",
        "socket hang up",
        "network error",
    ]) {
        return Trouble::Offline;
    }
    if has(&[
        "curl: (7)",
        "failed to connect",
        "connection refused",
        "couldn't connect",
        "econnrefused",
    ]) {
        return if local {
            Trouble::NotRunning
        } else {
            Trouble::Offline
        };
    }
    if has(&[
        "usage limit",
        "rate limit",
        "rate_limit",
        "quota",
        "credit balance",
        "insufficient_quota",
        "too many requests",
        "error: 429",
        "limit reached",
        "billing",
    ]) {
        return Trouble::Quota;
    }
    if has(&[
        "invalid x-api-key",
        "incorrect api key",
        "invalid api key",
        "invalid_api_key",
        "authentication_error",
        "authentication failed",
        "unauthorized",
        "permission_error",
        "error: 401",
        "error: 403",
        "no longer in the keychain",
    ]) {
        return Trouble::KeyRefused;
    }
    let model_gone =
        lower.contains("model") && (lower.contains("not found") || lower.contains("not exist"));
    if model_gone
        || has(&[
            "model_not_found",
            "model not found",
            "does not exist",
            "unknown model",
            "no such model",
            "not_found_error",
            "error: 404",
        ])
    {
        return Trouble::UnknownModel;
    }
    if has(&[
        "overloaded",
        "error: 500",
        "error: 502",
        "error: 503",
        "error: 529",
        "service unavailable",
        "bad gateway",
        "internal server error",
    ]) {
        return Trouble::Busy;
    }
    Trouble::Other(short(why))
}

/// An engine's words kept short for a sentence: their first line, at
/// most 120 letters, without a final full stop.
fn short(why: &str) -> String {
    let line = why
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let line = line.strip_prefix("curl: ").unwrap_or(line);
    let kept: String = line.chars().take(120).collect();
    kept.trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stood_in_the_way_is_read_from_the_engines_words() {
        assert_eq!(
            of("curl: (6) Could not resolve host: api.openai.com", false),
            Trouble::Offline
        );
        assert_eq!(
            of("curl: (7) Failed to connect to localhost port 11434", true),
            Trouble::NotRunning
        );
        assert_eq!(
            of("curl: (7) Failed to connect to example.com", false),
            Trouble::Offline
        );
        assert_eq!(of("invalid x-api-key", false), Trouble::KeyRefused);
        assert_eq!(
            of(
                "Incorrect API key provided: sk-…. You can find your API key at",
                false
            ),
            Trouble::KeyRefused
        );
        assert_eq!(
            of("the API key is no longer in the Keychain", false),
            Trouble::KeyRefused
        );
        assert_eq!(
            of(
                "You exceeded your current quota, please check your plan",
                false
            ),
            Trouble::Quota
        );
        assert_eq!(
            of("Claude AI usage limit reached|1731340800", false),
            Trouble::Quota
        );
        assert_eq!(
            of("rate_limit_error: Number of requests", false),
            Trouble::Quota
        );
        assert_eq!(
            of("Invalid API key · Please run /login", false),
            Trouble::SignIn
        );
        assert_eq!(
            of("model 'llama9' not found, try pulling it first", true),
            Trouble::UnknownModel
        );
        assert_eq!(
            of("The model `gpt-9` does not exist", false),
            Trouble::UnknownModel
        );
        assert_eq!(of("Overloaded", false), Trouble::Busy);
        assert_eq!(of("it took too long", false), Trouble::Slow);
        assert_eq!(
            of("something odd happened.\nmore", false),
            Trouble::Other("something odd happened".into())
        );
    }
}
