//! What Music and Spotify say about themselves: the notices they post for
//! every app to hear when they play, pause, stop or change track, read with
//! pure functions tested without a Mac; and, only when the user allowed it,
//! one question to Music about a song's tempo.

use std::time::Duration;

use crate::modules::sensing;

/// A player Wibble follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Player {
    Music,
    Spotify,
}

impl Player {
    pub(crate) const ALL: [Player; 2] = [Player::Music, Player::Spotify];

    pub(crate) fn index(self) -> usize {
        match self {
            Player::Music => 0,
            Player::Spotify => 1,
        }
    }

    pub(crate) fn bundle_id(self) -> &'static str {
        match self {
            Player::Music => "com.apple.Music",
            Player::Spotify => "com.spotify.client",
        }
    }

    /// The distributed notice the player posts when its playback changes.
    pub(crate) fn notice_name(self) -> &'static str {
        match self {
            Player::Music => "com.apple.Music.playerInfo",
            Player::Spotify => "com.spotify.client.PlaybackStateChanged",
        }
    }

    pub(crate) fn from_bundle_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.bundle_id() == id)
    }
}

/// What a notice says: whether the player plays, and which track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    pub(crate) player: Player,
    pub(crate) playing: bool,
    /// What tells this track from the next, when the notice says.
    pub(crate) track: Option<String>,
}

/// The keys of a notice's `userInfo` Wibble reads, in the order `notice`
/// takes their values.
pub(crate) const KEYS: [&str; 5] = ["Player State", "PersistentID", "Track ID", "Name", "Artist"];

/// A notice from `player` whose `userInfo` held `values` (one per `KEYS`
/// entry, `None` when absent). `None` when it has no player state.
pub(crate) fn notice(player: Player, values: &[Option<String>; 5]) -> Option<Notice> {
    let [state, persistent_id, track_id, name, artist] = values;
    let playing = match state.as_deref()?.trim() {
        "Playing" => true,
        "Paused" | "Stopped" => false,
        _ => return None,
    };
    let track = persistent_id
        .as_ref()
        .or(track_id.as_ref())
        .cloned()
        .or_else(|| match (name, artist) {
            (None, None) => None,
            (name, artist) => Some(format!(
                "{} / {}",
                name.as_deref().unwrap_or(""),
                artist.as_deref().unwrap_or("")
            )),
        });
    Some(Notice {
        player,
        playing,
        track,
    })
}

/// The question to Music; the `is running` test keeps AppleScript from
/// launching Music if it quit meanwhile.
const TEMPO_SCRIPT: &str = r#"if application id "com.apple.Music" is running then
    tell application id "com.apple.Music"
        try
            return bpm of current track
        end try
    end tell
end if
return 0"#;

const TIMEOUT: Duration = Duration::from_secs(5);

/// Asks Music the current song's tempo, with `osascript`: blocks up to a
/// few seconds, so run it off the main thread. `Ok(None)` when Music does
/// not know it.
pub(crate) fn ask_tempo() -> Result<Option<u16>, String> {
    sensing::osascript(TEMPO_SCRIPT, TIMEOUT).map(|out| parse_tempo(&out))
}

/// Whether `osascript` failed because the user did not allow Wibble to send
/// Apple events to the player (error -1743).
pub(crate) fn is_refusal(error: &str) -> bool {
    error.contains("-1743") || error.contains("Not authorized")
}

/// "128", "97.6" or "0": a tempo, `None` for 0 or anything else.
pub(crate) fn parse_tempo(output: &str) -> Option<u16> {
    output
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|bpm| bpm.is_finite() && *bpm >= 1.0 && *bpm < 1000.0)
        .map(|bpm| bpm.round() as u16)
}
