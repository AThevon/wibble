//! The pocket shortcut's key combination, pure: saved as
//! "control+option+space", read leniently, drawn as macOS draws one
//! ("⌃⌥Space").

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The key pressed with the modifiers: Space, a letter or a digit (the
/// keys at the same place on every layout Wibble registers by position).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Space,
    /// 'a' to 'z'.
    Letter(char),
    /// '0' to '9'.
    Digit(char),
}

impl Key {
    /// `text` as a key: "space", one letter or one digit, any case.
    pub fn from_code(text: &str) -> Option<Key> {
        let text = text.trim().to_ascii_lowercase();
        if text == "space" {
            return Some(Key::Space);
        }
        let mut chars = text.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return None;
        };
        match c {
            'a'..='z' => Some(Key::Letter(c)),
            '0'..='9' => Some(Key::Digit(c)),
            _ => None,
        }
    }

    pub fn code(self) -> String {
        match self {
            Key::Space => "space".to_string(),
            Key::Letter(c) | Key::Digit(c) => c.to_string(),
        }
    }
}

/// A key and its modifiers: two of Control, Option and Command at least
/// (Shift aside), and none macOS keeps for itself ([`Keys::valid`]). A
/// shortcut registered takes its keys from every app: Command alone is
/// what apps use (⌘C, ⌘Q, ⌘Z), Option alone types letters (⌥E, ⌥A),
/// Control alone moves the caret in text (⌃A, ⌃E, ⌃K).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Keys {
    pub control: bool,
    pub option: bool,
    pub command: bool,
    pub shift: bool,
    pub key: Key,
}

impl Default for Keys {
    /// Control, Option and Space.
    fn default() -> Self {
        Keys {
            control: true,
            option: true,
            command: false,
            shift: false,
            key: Key::Space,
        }
    }
}

impl Keys {
    /// "control+option+space" (also "ctrl", "alt", "opt", "cmd", "⌃⌥",
    /// in any order and case), when it names a key and modifiers
    /// [`Keys::valid`] takes.
    pub fn from_code(text: &str) -> Option<Keys> {
        let mut keys = Keys {
            control: false,
            option: false,
            command: false,
            shift: false,
            key: Key::Space,
        };
        let mut key = None;
        for part in text.split(['+', '-']).map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "" => continue,
                "control" | "ctrl" | "⌃" => keys.control = true,
                "option" | "opt" | "alt" | "⌥" => keys.option = true,
                "command" | "cmd" | "⌘" => keys.command = true,
                "shift" | "⇧" => keys.shift = true,
                other => {
                    if key.is_some() {
                        return None;
                    }
                    key = Some(Key::from_code(other)?);
                }
            }
        }
        keys.key = key?;
        keys.valid().then_some(keys)
    }

    /// Whether it may be the shortcut: two of Control, Option and Command
    /// at least, and not one macOS uses (the emoji picker, locking the
    /// screen, full screen, Finder's search, hiding the Dock or the
    /// others, minimising or closing every window).
    pub fn valid(self) -> bool {
        let held = [self.control, self.option, self.command]
            .iter()
            .filter(|on| **on)
            .count();
        held >= 2 && !self.reserved()
    }

    /// One macOS keeps for itself.
    fn reserved(self) -> bool {
        let (control, option, command) = (self.control, self.option, self.command);
        let letter = |c: char| self.key == Key::Letter(c);
        let two = |a: bool, b: bool| {
            a && b && [control, option, command].iter().filter(|on| **on).count() == 2
        };
        (two(control, command) && (self.key == Key::Space || letter('q') || letter('f')))
            || (two(option, command)
                && (self.key == Key::Space || ['d', 'h', 'm', 'w'].into_iter().any(letter)))
    }

    /// How it is saved: "control+option+space", modifiers in macOS order.
    pub fn code(self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for (on, name) in [
            (self.control, "control"),
            (self.option, "option"),
            (self.shift, "shift"),
            (self.command, "command"),
        ] {
            if on {
                parts.push(name.to_string());
            }
        }
        parts.push(self.key.code());
        parts.join("+")
    }

    /// As macOS menus draw it: "⌃⌥Space", "⌘⇧K"; `space` is Space's name
    /// in the user's language.
    pub fn label(self, space: &str) -> String {
        let mut label = String::new();
        for (on, sign) in [
            (self.control, '⌃'),
            (self.option, '⌥'),
            (self.shift, '⇧'),
            (self.command, '⌘'),
        ] {
            if on {
                label.push(sign);
            }
        }
        match self.key {
            Key::Space => label.push_str(space),
            Key::Letter(c) | Key::Digit(c) => label.push(c.to_ascii_uppercase()),
        }
        label
    }
}

impl Serialize for Keys {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&self.code())
    }
}

impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(input)?;
        Ok(value.as_str().and_then(Keys::from_code).unwrap_or_default())
    }
}
