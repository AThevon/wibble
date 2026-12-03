//! "Report a problem": the text a user reads, copies and sends by hand.
//! It says what a developer needs to place a problem (Wibble's version,
//! macOS, the Mac's model, where the app runs from, a few settings that
//! are choices among a list, which services are on, the last crash and
//! the last lines of the log) and nothing personal: no name (the user's,
//! the wibble's, the Mac's), no file's content, no calendar or reminder
//! title, nothing of the clipboard, of a note, of a conversation. The
//! caller hands [`Facts`] made of ids and figures only; [`compose`]
//! writes them down and scrubs the whole once more (`log::scrub`).
//!
//! Nothing here sends anything: the report is shown, and the user copies
//! it.

use crate::log::{self, Mac, Who};

/// Where a report is to be sent: the project's public address, shown on
/// the sheet. `None` would make the sheet say to send it to whoever gave
/// the user Wibble. docs/modules/report.md names this constant.
pub const ADDRESS: Option<&str> = Some("hello@wibble.pet");

/// The lines of the log a report carries.
pub const LOG_LINES: usize = 60;

/// What a report says. Ids, figures and choices among a list only: never
/// a text the user wrote.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// Wibble's version.
    pub version: String,
    pub mac: Mac,
    /// Where the app runs from, in a word ("Applications", "disk image").
    pub seat: String,
    pub safe_boot: bool,
    /// Choices among a list, as `(what, which)`: the kind of wibble, the
    /// language, the quality.
    pub choices: Vec<(String, String)>,
    /// The ids of the services that are on, and of those that are off.
    pub on: Vec<String>,
    pub off: Vec<String>,
    /// What the last crash left, whichever run it was: kept until
    /// another crash replaces it.
    pub crash: Option<String>,
    /// The last lines of the log, oldest first.
    pub log: Vec<String>,
}

/// The report, as plain text.
pub fn compose(facts: &Facts, who: &Who) -> String {
    let list = |ids: &[String]| {
        if ids.is_empty() {
            "none".to_string()
        } else {
            ids.join(", ")
        }
    };
    let mut text = String::from("Wibble problem report\n\n");
    text.push_str(&format!("Wibble: {}\n", facts.version));
    text.push_str(&format!("Mac: {}\n", facts.mac.line()));
    text.push_str(&format!("Runs from: {}\n", facts.seat));
    text.push_str(&format!(
        "Safe boot: {}\n",
        if facts.safe_boot { "yes" } else { "no" }
    ));
    for (what, which) in &facts.choices {
        text.push_str(&format!("{what}: {which}\n"));
    }
    text.push_str(&format!("Services on: {}\n", list(&facts.on)));
    text.push_str(&format!("Services off: {}\n", list(&facts.off)));
    text.push('\n');
    match &facts.crash {
        Some(crash) => {
            text.push_str("Last crash:\n");
            for line in crash.lines() {
                text.push_str(&format!("  {}\n", line.trim_end()));
            }
        }
        None => text.push_str("Last crash: none kept\n"),
    }
    text.push('\n');
    // The crash is in the log too: said once, above.
    let said: Vec<&str> = facts
        .crash
        .iter()
        .flat_map(|crash| crash.lines())
        .map(str::trim)
        .collect();
    let lines: Vec<&String> = facts
        .log
        .iter()
        .filter(|line| !said.contains(&line.trim()))
        .collect();
    if lines.is_empty() {
        text.push_str("Log: empty\n");
    } else {
        text.push_str(&format!("Log, last {} lines:\n", lines.len()));
        for line in lines {
            text.push_str(&format!("  {}\n", line.trim_end()));
        }
    }
    log::scrub(&text, who)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ada() -> Who {
        Who {
            home: "/Users/ada".to_string(),
            user: "ada".to_string(),
        }
    }

    fn facts() -> Facts {
        Facts {
            version: "0.1.0".to_string(),
            mac: Mac {
                os: "15.1".to_string(),
                build: "24B83".to_string(),
                model: "Mac14,2".to_string(),
                arch: "aarch64".to_string(),
            },
            seat: "Applications".to_string(),
            safe_boot: false,
            choices: vec![
                ("Kind".to_string(), "tiggy".to_string()),
                ("Language".to_string(), "fr".to_string()),
            ],
            on: vec!["agenda".to_string(), "timer".to_string()],
            off: vec!["brain".to_string()],
            crash: None,
            log: vec![
                "== 2026-11-14 10:22:03Z Wibble 0.1.0, macOS 15.1 (24B83), Mac14,2, aarch64 =="
                    .to_string(),
                "2026-11-14 10:22:09Z warn   the timer settings were not saved: denied".to_string(),
            ],
        }
    }

    #[test]
    fn a_report_reads_top_down_what_where_and_the_log() {
        assert_eq!(
            compose(&facts(), &ada()),
            "Wibble problem report\n\
             \n\
             Wibble: 0.1.0\n\
             Mac: macOS 15.1 (24B83), Mac14,2, aarch64\n\
             Runs from: Applications\n\
             Safe boot: no\n\
             Kind: tiggy\n\
             Language: fr\n\
             Services on: agenda, timer\n\
             Services off: brain\n\
             \n\
             Last crash: none kept\n\
             \n\
             Log, last 2 lines:\n  \
             == 2026-11-14 10:22:03Z Wibble 0.1.0, macOS 15.1 (24B83), Mac14,2, aarch64 ==\n  \
             2026-11-14 10:22:09Z warn   the timer settings were not saved: denied\n"
        );
    }

    #[test]
    fn an_empty_report_still_says_so() {
        let text = compose(&Facts::default(), &Who::default());
        assert!(text.contains("Services on: none\n"), "{text}");
        assert!(text.contains("Services off: none\n"), "{text}");
        assert!(text.contains("Log: empty\n"), "{text}");
        assert!(text.contains("Mac: macOS ? (?), ?, ?\n"), "{text}");
    }

    /// Whatever reached the log or the crash file (an older version's
    /// line, a system error that names a path), the report is scrubbed
    /// once more: no home folder, no account, no address, no volume.
    #[test]
    fn nothing_that_names_the_user_survives_in_a_report() {
        let mut facts = facts();
        facts.safe_boot = true;
        facts.crash = Some(
            "2026-11-13 09:00:00Z crash  Wibble 0.1.0\n  at: /Users/ada/dev/wibble/src/app/tick.rs:42\n  \
             message: no calendar for ada@example.com"
                .to_string(),
        );
        facts.log = vec![
            "t warn   could not read /Users/ada/Library/Application Support/Wibble/memory.json"
                .to_string(),
            "t warn   the copy from /Volumes/Ada's Mac/Wibble.app failed".to_string(),
            "t warn   owner ada refused".to_string(),
        ];
        let text = compose(&facts, &ada());
        for secret in ["ada", "Ada", "/Users/", "example.com", "@"] {
            assert!(!text.contains(secret), "{secret:?} in:\n{text}");
        }
        assert!(text.contains("Safe boot: yes\n"), "{text}");
        assert!(
            text.contains("Last crash:\n  2026-11-13 09:00:00Z crash"),
            "{text}"
        );
        assert!(
            text.contains("  at: ~/dev/wibble/src/app/tick.rs:42\n"),
            "{text}"
        );
        assert!(
            text.contains("message: no calendar for <email>\n"),
            "{text}"
        );
        assert!(
            text.contains("~/Library/Application Support/Wibble/memory.json"),
            "{text}"
        );
        assert!(text.contains("/Volumes/…/Wibble.app failed"), "{text}");
        assert!(text.contains("owner <user> refused"), "{text}");
    }

    #[test]
    fn a_crash_is_said_once_not_again_in_the_log() {
        let mut facts = facts();
        let crash = "t crash  Wibble 0.1.0\n  at: src/app/tick.rs:42\n  message: boom";
        facts.crash = Some(crash.to_string());
        facts.log.extend(crash.lines().map(str::to_string));
        facts.log.push("t note   quit".to_string());
        let text = compose(&facts, &ada());
        assert_eq!(text.matches("message: boom").count(), 1, "{text}");
        assert!(text.contains("Log, last 3 lines:\n"), "{text}");
        assert!(text.ends_with("  t note   quit\n"), "{text}");
    }

    #[test]
    fn the_address_is_one_constant_and_not_made_up() {
        // Without one, the sheet says to send it to whoever gave the user
        // Wibble; with one, it is a real address.
        if let Some(address) = ADDRESS {
            assert!(address.contains('@') && !address.contains(' '), "{address}");
            assert!(!address.ends_with(".invalid") && !address.contains("example"));
        }
    }
}
