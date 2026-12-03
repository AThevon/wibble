//! The coding agents module, against fixtures: files written under the
//! temporary folder in the shapes Claude Code and Codex write theirs, never
//! this Mac's own.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use super::ask::{self, Asking};
use super::lines::{self, ClaudeLine, Span, Tail, Window};
use super::scan::{Account, Roots, Scanner, Snapshot, Usage};
use super::statusline::{self, Back, Hook, Shared, Tap, Target};
use super::{
    ASK, Agents, CLAUDE_CARD, CODEX_CARD, COPY_BACK, COPY_LINE, CRITICAL_AT, INSTALL, ON, ORIGINAL,
    PORTABLE, REMOVE, START, STEP_IN,
};
use crate::module::{Card, Gesture, Host, Module, Tone, Value};
use crate::modules::agenda::kit::day_start;
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, panel_outline, press};

/// A new, empty folder for one test.
fn fixture(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("wibble-agents-{}-{n}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("make the fixture folder");
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// RFC 3339 in UTC, as the tools write it.
fn iso(at: u64) -> String {
    let days = (at / 86_400) as i64;
    let secs = at % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.123Z",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

/// A transcript line of a reply, in Claude Code's shape.
fn reply(id: &str, request: &str, at: u64, input: u64, output: u64, cache: u64) -> String {
    format!(
        concat!(
            r#"{{"parentUuid":"p","isSidechain":false,"requestId":"{request}","type":"assistant","#,
            r#""uuid":"u","timestamp":"{ts}","message":{{"model":"claude-opus-5-5","id":"{id}","#,
            r#""type":"message","role":"assistant","content":[{{"type":"text","text":"{{\"type\":\"assistant\"}}"}}],"#,
            r#""usage":{{"input_tokens":{input},"cache_creation_input_tokens":{cache},"#,
            r#""cache_read_input_tokens":99999,"output_tokens":{output},"service_tier":"standard"}}}},"#,
            r#""sessionId":"s","version":"2.1.322"}}"#
        ),
        request = request,
        ts = iso(at),
        id = id,
        input = input,
        output = output,
        cache = cache,
    )
}

/// A reply refused for the 5-hour quota, as Claude Code logs it.
fn refused(at: u64, resets_at: u64) -> String {
    format!(
        concat!(
            r#"{{"type":"assistant","timestamp":"{ts}","requestId":"req_x","message":{{"id":"m","#,
            r#""model":"<synthetic>","usage":{{"input_tokens":0,"output_tokens":0}},"#,
            r#""content":[{{"type":"text","text":"You've hit your 5-hour limit"}}]}},"#,
            r#""apiError":"usage_limit_reached","quotaLimits":{{"status":"rejected","#,
            r#""resetsAt":{resets_at},"rateLimitType":"five_hour","overageStatus":"rejected"}}}}"#
        ),
        ts = iso(at),
        resets_at = resets_at,
    )
}

/// A Codex `token_count` event, the recent shape (`resets_at`).
fn codex_count(at: u64, total: u64, primary: f64, secondary: f64, now: u64) -> String {
    format!(
        concat!(
            r#"{{"timestamp":"{ts}","type":"event_msg","payload":{{"type":"token_count","#,
            r#""info":{{"total_token_usage":{{"input_tokens":1,"cached_input_tokens":0,"#,
            r#""output_tokens":1,"reasoning_output_tokens":0,"total_tokens":{total}}},"#,
            r#""last_token_usage":{{"input_tokens":1,"cached_input_tokens":0,"output_tokens":1,"#,
            r#""reasoning_output_tokens":0,"total_tokens":2}},"model_context_window":272000}},"#,
            r#""rate_limits":{{"limit_id":"codex","primary":{{"used_percent":{primary},"#,
            r#""window_minutes":300,"resets_at":{r1}}},"secondary":{{"used_percent":{secondary},"#,
            r#""window_minutes":10080,"resets_at":{r2}}},"credits":null,"plan_type":"plus"}}}}}}"#
        ),
        ts = iso(at),
        total = total,
        primary = primary,
        secondary = secondary,
        r1 = now + 3600,
        r2 = now + 4 * 86_400,
    )
}

fn roots(home: &Path) -> Roots {
    Roots {
        home: home.to_path_buf(),
        support: home.join("Library/Application Support/Wibble"),
        moved: false,
        claude_env: None,
        codex_env: None,
        extra: Vec::new(),
    }
}

fn now() -> u64 {
    crate::daytime::now_secs()
}

#[test]
fn times_read_as_seconds_since_the_epoch() {
    assert_eq!(
        lines::epoch("2026-11-11T00:09:32.322Z"),
        Some(1_794_355_772)
    );
    assert_eq!(
        lines::epoch("2026-11-11T01:09:32+01:00"),
        Some(1_794_355_772)
    );
    assert_eq!(lines::epoch("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(lines::epoch("2000-02-29T23:59:59Z"), Some(951_868_799));
    assert_eq!(lines::epoch("yesterday"), None);
    assert_eq!(lines::epoch("2026-13-01T00:00:00Z"), None);
    let at = 1_794_355_772;
    assert_eq!(lines::epoch(&iso(at)), Some(at));
}

#[test]
fn a_reply_counts_once_with_its_tokens_and_a_refusal_tells_the_reset() {
    let line = reply("msg_1", "req_1", 1_794_355_772, 2, 486, 41_279);
    assert_eq!(
        lines::claude_line(&line),
        Some(ClaudeLine::Reply {
            id: "msg_1/req_1".to_string(),
            at: 1_794_355_772,
            tokens: 2 + 486 + 41_279,
        })
    );
    assert_eq!(
        lines::claude_line(&refused(1_794_355_772, 1_794_369_600)),
        Some(ClaudeLine::Limited {
            span: Span::FiveHours,
            resets_at: 1_794_369_600,
            at: 1_794_355_772,
        })
    );
    let user = r#"{"type":"user","timestamp":"2026-11-11T00:09:32Z","message":{"role":"user","content":"assistant"}}"#;
    assert_eq!(lines::claude_line(user), None);
    assert_eq!(lines::claude_line("{not json"), None);
}

#[test]
fn codex_counts_read_in_both_shapes() {
    let now = 1_794_355_772;
    let count = lines::codex_line(&codex_count(now, 5000, 12.0, 40.5, now)).unwrap();
    assert_eq!(count.total_tokens, Some(5000));
    assert_eq!(
        count.windows,
        [
            Window {
                span: Span::FiveHours,
                used: 12.0,
                resets_at: Some(now + 3600),
            },
            Window {
                span: Span::Week,
                used: 40.5,
                resets_at: Some(now + 4 * 86_400),
            },
        ]
    );
    // The older shape: seconds after the event, a 299-minute window.
    let old = format!(
        r#"{{"timestamp":"{}","type":"event_msg","payload":{{"type":"token_count","info":null,"rate_limits":{{"primary":{{"used_percent":3.0,"window_minutes":299,"resets_in_seconds":600}},"secondary":null}}}}}}"#,
        iso(now)
    );
    let count = lines::codex_line(&old).unwrap();
    assert_eq!(count.total_tokens, None);
    assert_eq!(
        count.windows,
        [Window {
            span: Span::FiveHours,
            used: 3.0,
            resets_at: Some(now + 600),
        }]
    );
    let other = r#"{"timestamp":"2026-11-11T00:09:32Z","type":"event_msg","payload":{"type":"agent_message","message":"token_count"}}"#;
    assert_eq!(lines::codex_line(other), None);
}

#[test]
fn the_quotas_written_down_read_back() {
    let text = r#"{"at":1794355772,"rate_limits":{"seven_day":{"used_percentage":41.2,"resets_at":1794857600},"five_hour":{"used_percentage":23.5,"resets_at":1794369600},"spend_limit":{"used_percentage":5}}}"#;
    let (windows, at) = lines::claude_limits(text).unwrap();
    assert_eq!(at, Some(1_794_355_772));
    assert_eq!(windows.len(), 2);
    assert_eq!(windows[0].span, Span::FiveHours);
    assert_eq!(windows[0].resets_at, Some(1_794_369_600));
    assert!((windows[1].used - 41.2).abs() < 0.01);
    // A window past its reset reads as fresh.
    assert_eq!(windows[0].used_at(1_794_369_600), 0.0);
    assert!(windows[0].reset_by(1_794_369_601));
}

#[test]
fn a_tail_reads_only_whole_new_lines() {
    let dir = fixture("tail");
    let path = dir.join("t.jsonl");
    write(&path, "one\ntwo\nthr");
    let mut tail = Tail::default();
    assert_eq!(tail.read_new(&path, 1 << 20), ["one", "two"]);
    assert!(tail.read_new(&path, 1 << 20).is_empty());
    fs::write(&path, "one\ntwo\nthree\nfour\n").unwrap();
    assert_eq!(tail.read_new(&path, 1 << 20), ["three", "four"]);
    // A big file the first time: only its last bytes, from a whole line.
    let big: String = (0..1000).map(|i| format!("line {i:04}\n")).collect();
    fs::write(&path, &big).unwrap();
    let mut fresh = Tail::default();
    assert_eq!(fresh.read_new(&path, 25), ["line 0998", "line 0999"]);
    // A file that shrank is read again.
    fs::write(&path, "new\n").unwrap();
    assert_eq!(fresh.read_new(&path, 1 << 20), ["new"]);
    assert_eq!(lines::last_lines(&path, 1 << 20), ["new"]);
}

/// A home with Claude Code (two accounts, a session and one of its
/// agents) and Codex, as of `now`.
fn home_with_agents(now: u64) -> PathBuf {
    let home = fixture("home");
    let project = home.join(".claude/projects/-Users-me-projects-app");
    let early = now - 600;
    let session = [
        reply("m1", "r1", early, 10, 1000, 0),
        // The same reply, written again for its next block.
        reply("m1", "r1", early, 10, 1000, 0),
        reply("m2", "r2", now - 300, 5, 2000, 3000),
        // Ten days ago: not today.
        reply("m0", "r0", now - 10 * 86_400, 5, 7000, 0),
    ]
    .join("\n");
    write(&project.join("sess.jsonl"), &format!("{session}\n"));
    write(
        &project.join("sess/subagents/agent-a1.jsonl"),
        &format!("{}\n", reply("m3", "r3", now - 200, 1, 500, 0)),
    );
    write(
        &home.join(".claude/settings.json"),
        "{\n  \"model\": \"opus\",\n  \"statusLine\": {\n    \"type\": \"command\",\n    \"command\": \"echo old line\"\n  }\n}\n",
    );
    fs::create_dir_all(home.join(".claude-perso/projects")).unwrap();
    write(&home.join(".claude-perso/settings.json"), "{}\n");
    let day = home.join(".codex/sessions/2026/11/11");
    let rollout = [
        r#"{"timestamp":"2026-11-11T09:00:00Z","type":"session_meta","payload":{"id":"x","cwd":"/"}}"#.to_string(),
        codex_count(now - 100, 4000, 10.0, 20.0, now),
        codex_count(now - 50, 9000, 12.0, 21.0, now),
        r#"{"timestamp":"2026-11-11T09:00:02Z","type":"response_item","payload":{"type":"message"}}"#.to_string(),
    ]
    .join("\n");
    write(
        &day.join("rollout-2026-11-11T09-00-00-x.jsonl"),
        &format!("{rollout}\n"),
    );
    home
}

#[test]
fn a_look_finds_the_usage_the_quotas_and_the_status_line() {
    let now = now();
    let today = day_start(now, 0).unwrap();
    let home = home_with_agents(now);
    let roots = roots(&home);
    write(
        &roots.folder().join("claude-.claude.json"),
        &format!(
            r#"{{"at":{now},"rate_limits":{{"five_hour":{{"used_percentage":62,"resets_at":{}}}}}}}"#,
            now + 2 * 3600
        ),
    );
    let mut scanner = Scanner::new(roots.clone());
    let snapshot = scanner.look(now, today);
    assert_eq!(snapshot.claude.len(), 2);
    let main = &snapshot.claude[0];
    assert_eq!(main.label, None);
    assert_eq!(snapshot.claude[1].label.as_deref(), Some("perso"));
    // m1 once, m2, the agent's m3 (if they fall today); never m0.
    let in_today: u64 = [(now - 600, 1010), (now - 300, 5005), (now - 200, 501)]
        .iter()
        .filter(|(at, _)| *at >= today)
        .map(|(_, t)| t)
        .sum();
    assert_eq!(main.today.tokens, in_today);
    assert_eq!(main.last_at, Some(now - 200));
    assert_eq!(
        main.windows,
        [Window {
            span: Span::FiveHours,
            used: 62.0,
            resets_at: Some(now + 2 * 3600),
        }]
    );
    // The window's start comes from its reset: five hours before.
    let (start, used) = main.stretch.unwrap();
    assert_eq!(start, now + 2 * 3600 - 5 * 3600);
    assert_eq!(used.count, 3);
    assert_eq!(
        snapshot.claude[0].hook,
        Some(Hook::Ready {
            file: home.join(".claude/settings.json"),
            before: Some("\"command\": \"echo old line\"".to_string()),
            after: format!(
                "\"command\": {}",
                serde_json::to_string(&statusline::guard("echo old line")).unwrap()
            ),
            shared: None,
        })
    );
    let codex = snapshot.codex.as_ref().unwrap();
    assert_eq!(codex.windows[0].used, 12.0);
    assert_eq!(codex.windows[1].span, Span::Week);
    assert_eq!(
        codex.today,
        Usage {
            tokens: 9000,
            count: 1
        }
    );
    // Nothing new: the files read on are not read again.
    assert!(!scanner.changed());
    let again = scanner.look(now, today);
    assert_eq!(again.claude[0].today, main.today);
    // A new reply is read on from where the last look stopped.
    let path = home.join(".claude/projects/-Users-me-projects-app/sess.jsonl");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str(&format!("{}\n", reply("m4", "r4", now - 10, 0, 40, 0)));
    fs::write(&path, text).unwrap();
    let later = scanner.look(now, today);
    assert_eq!(later.claude[0].today.tokens, in_today + 40);
}

#[test]
fn a_refused_request_reads_as_a_full_window_until_its_reset() {
    let now = now();
    let today = day_start(now, 0).unwrap();
    let home = fixture("refused");
    let project = home.join(".claude/projects/-p");
    write(
        &project.join("s.jsonl"),
        &format!("{}\n", refused(now - 60, now + 1800)),
    );
    let mut scanner = Scanner::new(roots(&home));
    let snapshot = scanner.look(now, today);
    assert_eq!(
        snapshot.claude[0].windows,
        [Window {
            span: Span::FiveHours,
            used: 100.0,
            resets_at: Some(now + 1800),
        }]
    );
    // After its reset it is gone.
    let later = scanner.look(now + 1801, today);
    assert!(later.claude[0].windows.is_empty());
    // No Codex here, and a settings file to be made.
    assert_eq!(snapshot.codex, None);
    assert!(matches!(
        snapshot.claude[0].hook,
        Some(Hook::Ready { before: None, .. })
    ));
}

#[test]
fn nothing_is_found_in_an_empty_home() {
    let home = fixture("empty");
    let mut scanner = Scanner::new(roots(&home));
    let snapshot = scanner.look(now(), day_start(now(), 0).unwrap());
    assert_eq!(snapshot, Snapshot::default());
}

/// Which JSON reader the tap finds on the `PATH`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reader {
    /// Neither jq nor python3: the tap's own reading in awk.
    Awk,
    Python,
    Jq,
}

/// A program on this test's `PATH` (or in the usual folders).
fn tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(["/bin", "/usr/bin"].map(PathBuf::from))
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
}

/// A folder of the few programs a status line needs, with `reader`'s:
/// the `PATH` Claude Code would give the line. `None` when this machine
/// lacks that reader.
fn bin(home: &Path, reader: Reader) -> Option<PathBuf> {
    let dir = home.join(format!("bin-{reader:?}"));
    fs::create_dir_all(&dir).unwrap();
    let mut names = vec!["cat", "rm", "mv", "date", "awk", "mktemp"];
    match reader {
        Reader::Awk => {}
        Reader::Python => names.push("python3"),
        Reader::Jq => names.push("jq"),
    }
    for name in names {
        let found = tool(name)?;
        let link = dir.join(name);
        if !link.exists() {
            std::os::unix::fs::symlink(found, link).unwrap();
        }
    }
    Some(dir)
}

/// Runs `command` as Claude Code runs its status line, with `json` on its
/// input, `/bin/sh -c` in a bare environment: the home folder `home`, the
/// account `config` and the programs of `bin`. Its output and exit code,
/// once the tap's recording in the background is over too.
fn run_line(home: &Path, config: &Path, bin: &Path, command: &str, json: &str) -> (String, i32) {
    let (out, code, _) = run_line_timed(home, config, bin, command, json);
    (out, code)
}

/// The tap's recording, in the background, over: no input of its left
/// in Wibble's folder (it goes last).
fn settle(folder: &Path) {
    let busy = || {
        fs::read_dir(folder).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with(".tap-in."))
        })
    };
    let start = std::time::Instant::now();
    while busy() && start.elapsed() < std::time::Duration::from_secs(20) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!busy(), "the tap's recording never ended");
}

/// [`run_line`], with the time the line took to give its output and end
/// (the tap's recording may go on after it).
fn run_line_timed(
    home: &Path,
    config: &Path,
    bin: &Path,
    command: &str,
    json: &str,
) -> (String, i32, std::time::Duration) {
    use std::io::Write;
    let start = std::time::Instant::now();
    let mut child = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(command)
        .env_clear()
        .env("HOME", home)
        .env("PATH", bin)
        .env("CLAUDE_CONFIG_DIR", config)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("run the status line");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(json.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let took = start.elapsed();
    settle(&roots(home).folder());
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        out.status.code().unwrap_or(-1),
        took,
    )
}

/// What Claude Code hands its status line: the quotas among the rest,
/// with a `rate_limits` inside a string and inside another object, that
/// are not the quotas.
fn status_json(now: u64) -> String {
    format!(
        concat!(
            r#"{{"session_id":"s","cwd":"/x/\"rate_limits\": {{","model":{{"id":"claude-opus-5-5"}},"#,
            r#""workspace":{{"rate_limits":{{"five_hour":{{"used_percentage":1}}}}}},"#,
            r#""rate_limits":{{"five_hour":{{"used_percentage":91.50,"resets_at":{}}},"#,
            r#""seven_day":{{"resets_at":{}.0,"used_percentage":30.0}},"spend_limit":null,"#,
            r#""other":{{"used_percentage":"5"}}}}}}"#
        ),
        now + 600,
        now + 86_400
    )
}

/// The place of this copy's files in `home`.
fn place(home: &Path) -> statusline::Place {
    roots(home).place()
}

/// A settings file with `command` as its status line.
fn settings_with(command: &str) -> String {
    format!(
        "{{\n  \"model\": \"opus\",\n  \"statusLine\": {{\n    \"type\": \"command\",\n    \"command\": {},\n    \"padding\": 0\n  }}\n}}\n",
        serde_json::to_string(command).unwrap()
    )
}

/// The fake status line of the tests: it reads all its input, prints a
/// fixed line with the input's length, and exits with 3.
const FAKE: &str = r#"x=$(cat); printf 'fixed line %s\n' "${#x}"; exit 3"#;

#[test]
fn the_line_runs_the_command_alone_without_the_tap_and_through_it_with() {
    let now = now();
    let home = fixture("line");
    let config = home.join(".claude");
    let json = status_json(now);
    let line = statusline::guard(FAKE);
    let alone = run_line(
        &home,
        &config,
        &bin(&home, Reader::Awk).unwrap(),
        FAKE,
        &json,
    );
    assert_eq!(alone, (format!("fixed line {}\n", json.len()), 3));
    // No tap (another Mac, Linux, a container): the command, nothing more.
    for reader in [Reader::Awk, Reader::Jq] {
        let Some(bin) = bin(&home, reader) else {
            continue;
        };
        assert_eq!(run_line(&home, &config, &bin, &line, &json), alone);
    }
    assert!(!home.join("Library").exists(), "nothing written");
    // With the tap: the same output and exit code, and the quotas noted.
    let place = place(&home);
    statusline::write_tap(&place).unwrap();
    let mut files = Vec::new();
    for reader in [Reader::Awk, Reader::Python, Reader::Jq] {
        let Some(bin) = bin(&home, reader) else {
            eprintln!("no {reader:?} here: that reading is not tried");
            continue;
        };
        let record = place.folder.join("claude-.claude.json");
        let _ = fs::remove_file(&record);
        assert_eq!(
            run_line(&home, &config, &bin, &line, &json),
            alone,
            "{reader:?}"
        );
        let text = fs::read_to_string(&record).unwrap_or_else(|_| panic!("{reader:?}"));
        let (windows, at) = lines::claude_limits(&text).unwrap();
        assert!(at.is_some_and(|at| at >= now), "{reader:?}");
        assert_eq!(windows[0].used, 91.5, "{reader:?}");
        assert_eq!(windows[0].resets_at, Some(now + 600), "{reader:?}");
        assert!(!text.contains("cwd") && !text.contains("other"), "{text}");
        let at = text.split(',').next().unwrap().to_string();
        files.push((reader, text.replacen(&at, "{\"at\":0", 1)));
    }
    // Each reader writes the very same file.
    assert!(files.iter().any(|(r, _)| *r == Reader::Awk));
    for (reader, text) in &files {
        assert_eq!(text, &files[0].1, "{reader:?}");
    }
    assert_eq!(
        files[0].1,
        format!(
            "{{\"at\":0,\"rate_limits\":{{\"five_hour\":{{\"used_percentage\":91.5,\"resets_at\":{}}},\"seven_day\":{{\"used_percentage\":30,\"resets_at\":{}}}}}}}\n",
            now + 600,
            now + 86_400
        )
    );
    // Its own temporary files are gone.
    let left: Vec<String> = fs::read_dir(&place.folder)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(left, ["claude-.claude.json"]);
    // Another account (CLAUDE_CONFIG_DIR, a trailing slash) has its own file.
    let bin = bin(&home, Reader::Awk).unwrap();
    let perso = home.join(".claude-perso/");
    run_line(&home, &perso, &bin, &line, &json);
    assert!(place.folder.join("claude-.claude-perso.json").exists());
    // Input without quotas (an API key), or not JSON: only the command.
    for odd in ["{\"model\":{}}", "not json {", ""] {
        let _ = fs::remove_file(place.folder.join("claude-.claude.json"));
        assert_eq!(
            run_line(&home, &config, &bin, &line, odd),
            (format!("fixed line {}\n", odd.len()), 3)
        );
        assert!(!place.folder.join("claude-.claude.json").exists(), "{odd}");
    }
    // Wibble's folder gone: the tap only hands the input on.
    fs::remove_dir_all(&place.folder).unwrap();
    assert_eq!(run_line(&home, &config, &bin, &line, &json), alone);
    assert!(!place.folder.exists());
}

#[test]
fn a_slow_reader_never_holds_the_status_line_back() {
    let home = fixture("slow");
    let config = home.join(".claude");
    let json = status_json(now());
    let place = place(&home);
    statusline::write_tap(&place).unwrap();
    // A jq that takes its time (a slow shim on the PATH, a busy Mac).
    let bin = bin(&home, Reader::Awk).unwrap();
    write(&bin.join("jq"), "#!/bin/sh\n/bin/sleep 3\nexit 1\n");
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(bin.join("jq"), fs::Permissions::from_mode(0o755)).unwrap();
    let line = statusline::guard(FAKE);
    let (out, code, took) = run_line_timed(&home, &config, &bin, &line, &json);
    assert_eq!((out, code), (format!("fixed line {}\n", json.len()), 3));
    assert!(
        took < std::time::Duration::from_millis(1500),
        "the line waited for the tap's reader: {took:?}"
    );
    // The recording ended on its own, after the line, and left nothing.
    let left: Vec<String> = fs::read_dir(&place.folder)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn remove_puts_back_the_very_bytes_of_any_file_shape() {
    let home = fixture("shapes");
    let place = place(&home);
    let compact = r#"{"statusLine":{"type":"command","command":"echo a"}}"#;
    let spaced = "{\"statusLine\" : {\"command\" :  \"echo a\" , \"type\":\"command\"}}\n";
    let blank = r#"{"statusLine": {"type": "command", "command": "", "padding": 0}}"#;
    let texts = [
        compact.to_string(),
        spaced.to_string(),
        "{}\n".to_string(),
        "{}".to_string(),
        "{ }".to_string(),
        "{\n}\n".to_string(),
        "{\"a\":1}".to_string(),
        blank.to_string(),
        settings_with(""),
        settings_with("   "),
        settings_with(":"),
    ];
    for (n, text) in texts.iter().enumerate() {
        let settings = home.join(format!("s{n}/settings.json"));
        write(&settings, text);
        let was: serde_json::Value = serde_json::from_str(text).unwrap();
        let command = was["statusLine"]["command"].as_str().unwrap_or("");
        statusline::connect(&settings, &place).unwrap();
        let installed: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
        assert_eq!(
            installed["statusLine"]["command"],
            statusline::guard(command).as_str(),
            "{text}"
        );
        if was.get("statusLine").is_some() {
            let raw = serde_json::to_string(command).unwrap();
            match statusline::hook(&settings, &place) {
                Hook::Connected { back, .. } => assert_eq!(back, Back::Command(raw), "{text}"),
                other => panic!("{other:?}"),
            }
        }
        // What a tap cut short would have left: it goes too.
        write(&place.folder.join(".tap-in.Ab12Cd"), "{}");
        write(&place.folder.join(format!("claude-s{n}.json.Ef34Gh")), "{");
        statusline::disconnect(&settings, &place).unwrap();
        assert_eq!(&fs::read_to_string(&settings).unwrap(), text, "{n}");
        assert!(
            fs::read_dir(&place.folder).map_or(true, |mut e| e.next().is_none()),
            "{n}"
        );
    }
}

#[test]
fn the_old_script_stays_while_a_settings_file_still_runs_it() {
    // A shared file shown connected, the old line back in it (a pull)
    // before Stop: nothing is deleted, the line keeps working.
    let (home, settings, _) = home_with_old_line("old-back");
    let repo = home.join(".dotfiles");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let real = repo.join("claude/settings.json");
    fs::create_dir_all(real.parent().unwrap()).unwrap();
    fs::rename(&settings, &real).unwrap();
    std::os::unix::fs::symlink(&real, &settings).unwrap();
    let old = fs::read_to_string(&real).unwrap();
    let place = place(&home);
    statusline::write_tap(&place).unwrap();
    assert!(statusline::disconnect(&settings, &place).is_err());
    assert_eq!(fs::read_to_string(&real).unwrap(), old);
    for name in ["statusline.sh", "previous.sh", "statusline-install.json"] {
        assert!(place.folder.join(name).exists(), "{name}");
    }

    // A second account still on the old line: the first one's migration
    // and Remove leave the script it runs.
    let (home, main, before) = home_with_old_line("old-two");
    let perso = home.join(".claude-perso/settings.json");
    write(&perso, &fs::read_to_string(&main).unwrap());
    let place = self::place(&home);
    assert_eq!(place.others, std::slice::from_ref(&perso));
    statusline::migrate(&main, &place, Target::Portable).unwrap();
    assert!(place.folder.join("statusline.sh").exists());
    assert!(place.folder.join("previous.sh").exists());
    statusline::disconnect(&main, &place).unwrap();
    assert_eq!(fs::read_to_string(&main).unwrap(), before);
    assert!(place.folder.join("statusline.sh").exists());
    assert!(place.folder.join("previous.sh").exists());
    // Its own way back still knows the command, then the script goes.
    statusline::migrate(&perso, &place, Target::Original).unwrap();
    assert_eq!(fs::read_to_string(&perso).unwrap(), before);
    assert!(!place.folder.join("statusline.sh").exists());
    assert!(!place.folder.join("previous.sh").exists());
}

#[test]
fn any_command_runs_through_the_line_as_it_runs_alone() {
    // macOS's /bin/sh is bash 3.2: a `)` in a heredoc inside `$( )` once
    // broke an older script, a `#` would swallow the closing parenthesis.
    let commands = [
        r#"x=$(cat); case "$x" in *Opus*) echo opus;; *) echo other;; esac"#,
        r#"echo "it's \"quoted\" $(echo inner) \$HOME" 'single'"#,
        r"printf '%s|%s\n' 'back\slash' 'a\\b'",
        "echo \"h\u{e9}llo \u{2713} \u{65e5}\u{672c}\"",
        "cat <<'EOF'\nline )\nWIBBLE_PREVIOUS_COMMAND\nEOF\necho done",
        "echo ')' \"$(printf '%s' ')')\"; exit 0",
        "echo one # a comment )",
        "for d in \"$HOME/a b\" /nowhere/*/x; do echo \"[$d]\"; done; exit 4",
        "cat",
        "echo a; echo b >&2; false",
        "echo $((1 + 2)) ${HOME:+home}",
        "echo slash \\",
    ];
    let home = fixture("nasty");
    let config = home.join(".claude");
    let input = r#"{"model":{"display_name":"Opus"},"rate_limits":{"five_hour":{"used_percentage":5,"resets_at":9}}}"#;
    let bin = bin(&home, Reader::Awk).unwrap();
    let place = place(&home);
    for (n, old) in commands.iter().enumerate() {
        let line = statusline::guard(old);
        assert_eq!(statusline::unguard(&line), Some(*old), "{old}");
        let alone = run_line(&home, &config, &bin, old, input);
        assert!(!alone.0.is_empty(), "{old}");
        let _ = fs::remove_file(&place.tap);
        assert_eq!(run_line(&home, &config, &bin, &line, input), alone, "{old}");
        statusline::write_tap(&place).unwrap();
        assert_eq!(run_line(&home, &config, &bin, &line, input), alone, "{old}");
        // Installed in a plain file and removed: the same bytes.
        let settings = home.join(format!("s{n}/settings.json"));
        let text = settings_with(old);
        write(&settings, &text);
        statusline::connect(&settings, &place).unwrap();
        let installed = fs::read_to_string(&settings).unwrap();
        let back: serde_json::Value = serde_json::from_str(&installed).unwrap();
        assert_eq!(back["statusLine"]["command"], line.as_str());
        statusline::disconnect(&settings, &place).unwrap();
        assert_eq!(fs::read_to_string(&settings).unwrap(), text, "{old}");
    }
}

#[test]
fn install_writes_the_one_line_and_remove_puts_back_the_very_bytes() {
    let now = now();
    let home = home_with_agents(now);
    let place = place(&home);
    let settings = home.join(".claude/settings.json");
    // An escape the file had its own way: it comes back as it was written.
    let before = "{\n  \"model\": \"opus\",\n  \"statusLine\": {\n    \"type\": \"command\",\n    \"command\": \"echo old\\u0020line\"\n  }\n}\n";
    fs::write(&settings, before).unwrap();
    statusline::connect(&settings, &place).expect("installed");
    let after = fs::read_to_string(&settings).unwrap();
    let line = statusline::guard("echo old line");
    assert_eq!(
        after,
        before.replace(
            "\"echo old\\u0020line\"",
            &serde_json::to_string(&line).unwrap()
        )
    );
    assert!(
        !after.contains(&home.display().to_string()),
        "no path of this Mac"
    );
    assert_eq!(
        fs::read_to_string(home.join(".claude/settings.json.wibble-backup")).unwrap(),
        before
    );
    assert!(matches!(
        statusline::hook(&settings, &place),
        Hook::Connected {
            tap: Tap::Ready,
            shared: None,
            ours: true,
            ..
        }
    ));
    // Installing again does not wrap the line twice.
    assert!(statusline::connect(&settings, &place).is_err());
    let bin = bin(&home, Reader::Awk).unwrap();
    let json = status_json(now);
    let (out, code) = run_line(&home, &home.join(".claude"), &bin, &line, &json);
    assert_eq!((out.as_str(), code), ("old line\n", 0));
    assert!(place.folder.join("claude-.claude.json").exists());

    statusline::disconnect(&settings, &place).expect("removed");
    assert_eq!(fs::read_to_string(&settings).unwrap(), before);
    assert!(!place.tap.exists());
    assert!(!place.folder.join("claude-.claude.json").exists());
    assert!(home.join(".claude/settings.json.wibble-backup").exists());
}

#[test]
fn install_adds_a_status_line_where_there_was_none_and_takes_it_out_again() {
    let home = fixture("none");
    let place = place(&home);
    let settings = home.join(".claude/settings.json");
    let before = "{\n  \"theme\": \"dark\"\n}\n";
    write(&settings, before);
    statusline::connect(&settings, &place).unwrap();
    let after = fs::read_to_string(&settings).unwrap();
    assert!(after.contains("\"theme\": \"dark\",\n  \"statusLine\": {\"type\": \"command\""));
    let line = statusline::guard(statusline::NOTHING);
    let bin = bin(&home, Reader::Awk).unwrap();
    assert_eq!(
        run_line(&home, &home.join(".claude"), &bin, &line, "{}"),
        (String::new(), 0)
    );
    statusline::disconnect(&settings, &place).unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), before);
    // No file at all: made, then gone again.
    let made = home.join(".claude-x/settings.json");
    statusline::connect(&made, &place).unwrap();
    assert!(made.exists());
    statusline::disconnect(&made, &place).unwrap();
    assert!(!made.exists());
}

#[test]
fn a_linked_settings_file_is_never_written_the_page_gives_the_line() {
    let now = now();
    let home = home_with_agents(now);
    let settings = home.join(".claude/settings.json");
    // The settings kept in a dotfiles folder, linked: shared with other machines.
    let real = home.join("dotfiles/claude/settings.json");
    fs::create_dir_all(real.parent().unwrap()).unwrap();
    fs::rename(&settings, &real).unwrap();
    std::os::unix::fs::symlink(&real, &settings).unwrap();
    let before = fs::read_to_string(&real).unwrap();
    let place = place(&home);
    let line = format!(
        "\"command\": {}",
        serde_json::to_string(&statusline::guard("echo old line")).unwrap()
    );
    match statusline::hook(&settings, &place) {
        Hook::Ready {
            after,
            shared: Some(Shared::Link(target)),
            ..
        } => {
            assert_eq!(after, line);
            assert_eq!(target, fs::canonicalize(&real).unwrap());
        }
        other => panic!("{other:?}"),
    }
    assert!(statusline::connect(&settings, &place).is_err());
    assert_eq!(fs::read_to_string(&real).unwrap(), before);

    let roots = roots(&home);
    let mut rig = Rig::on(Some(roots.clone()));
    let mut scanner = Scanner::new(roots);
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains(
            "~/.claude/settings.json is a link to ~/dotfiles/claude/settings.json, a file \
             shared with other machines: Wibble does not change it itself. [Copy the line]\n\
             Fold: The line to change by hand\n  \
             Say: Put this line there, in place of the one below."
        ),
        "{page}"
    );
    assert!(
        page.contains("Action copy_line: Claude Code's quotas | "),
        "{page}"
    );
    assert!(page.contains(&format!("  Code: {line}\n")), "{page}");
    // The main account's file is shared: no install for it; the second
    // account's own file can be installed, on its own row.
    assert!(!page.contains("Action install:"), "{page}");
    assert!(page.contains("Action install["), "{page}");
    // Copy: the line on the pasteboard, the tap on this Mac, the file untouched.
    press(&mut rig.agents, &mut rig.host, INSTALL, Value::Press);
    assert_eq!(fs::read_to_string(&real).unwrap(), before);
    press(&mut rig.agents, &mut rig.host, COPY_LINE, Value::Press);
    assert_eq!(super::last_copied(), Some(line.clone()));
    assert!(place.tap.exists());
    assert_eq!(fs::read_to_string(&real).unwrap(), before);
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(page.contains("[Copy the line]\nSay: Copied.\n"), "{page}");
    // The user puts it in: connected, the way back shown to copy.
    fs::write(
        &real,
        before.replace("\"command\": \"echo old line\"", &line),
    )
    .unwrap();
    let mut scanner = Scanner::new(self::roots(&home));
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains(
            "Action remove: Claude Code's quotas | Connected: the status line in \
             ~/.claude/settings.json hands Claude Code's quotas to Wibble."
        ),
        "{page}"
    );
    assert!(
        page.contains(
            "Action copy_back: Without Wibble's line | ~/.claude/settings.json is a link to \
             ~/dotfiles/claude/settings.json, a file shared with other machines: Wibble does not \
             change it itself. [Copy your command]\n"
        ),
        "{page}"
    );
    assert!(
        page.contains(
            "  Say: To take Wibble's line out of it, put your own back:\n  \
             Code: \"command\": \"echo old line\"\n"
        ),
        "{page}"
    );
    press(&mut rig.agents, &mut rig.host, COPY_BACK, Value::Press);
    assert_eq!(
        super::last_copied().as_deref(),
        Some("\"command\": \"echo old line\"")
    );
    // Stop on this Mac: the tap goes, the shared file stays as the user left it.
    let pasted = fs::read_to_string(&real).unwrap();
    assert!(
        page.contains(
            "Stop deletes Wibble's small script on this Mac: the line then runs your command \
             alone. [Stop on this Mac]\n"
        ),
        "{page}"
    );
    press(&mut rig.agents, &mut rig.host, REMOVE, Value::Press);
    assert!(!place.tap.exists());
    assert_eq!(fs::read_to_string(&real).unwrap(), pasted);
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains(
            "Action start: Claude Code's quotas | Wibble's line is in ~/.claude/settings.json, \
             but this Mac does not note the quotas yet: its small script is not in \
             ~/.local/share/wibble. [Note them on this Mac]\n"
        ),
        "{page}"
    );
    press(&mut rig.agents, &mut rig.host, START, Value::Press);
    assert!(place.tap.exists());
}

#[test]
fn a_settings_file_in_a_git_work_tree_is_never_written() {
    let home = fixture("git");
    let place = place(&home);
    // ~/.claude itself a link into a dotfiles repository.
    let repo = home.join(".dotfiles");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let text = settings_with("echo mine");
    write(&repo.join("claude/settings.json"), &text);
    std::os::unix::fs::symlink(repo.join("claude"), home.join(".claude")).unwrap();
    let settings = home.join(".claude/settings.json");
    assert!(matches!(
        statusline::hook(&settings, &place),
        Hook::Ready {
            shared: Some(Shared::Git(_)),
            ..
        }
    ));
    assert!(statusline::connect(&settings, &place).is_err());
    assert_eq!(fs::read_to_string(&settings).unwrap(), text);
    // A worktree's `.git` is a file: shared too.
    let tree = home.join("tree");
    write(&tree.join(".git"), "gitdir: /elsewhere\n");
    write(&tree.join("settings.json"), &text);
    assert!(matches!(
        statusline::shared(&tree.join("settings.json")),
        Some(Shared::Git(_))
    ));
    // Pasted there by hand: Remove never writes it either.
    let pasted = settings_with(&statusline::guard("echo mine"));
    fs::write(&settings, &pasted).unwrap();
    statusline::write_tap(&place).unwrap();
    statusline::disconnect(&settings, &place).unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), pasted);
    assert!(!place.tap.exists());
}

#[test]
fn a_command_that_calls_wibble_already_is_never_wrapped_again() {
    let home = fixture("no-loop");
    let place = place(&home);
    let settings = home.join(".claude/settings.json");
    // The portable line, twice over: connected, Remove unwraps to the command.
    let twice = statusline::guard(&statusline::guard("echo mine"));
    write(&settings, &settings_with(&twice));
    match statusline::hook(&settings, &place) {
        Hook::Connected { back, .. } => {
            assert_eq!(back, Back::Command("\"echo mine\"".to_string()))
        }
        other => panic!("{other:?}"),
    }
    assert!(statusline::connect(&settings, &place).is_err());
    statusline::disconnect(&settings, &place).unwrap();
    assert_eq!(
        fs::read_to_string(&settings).unwrap(),
        settings_with("echo mine")
    );
    // The tap called some other way: left alone, not wrapped.
    let odd = "~/.local/share/wibble/statusline-tap | my-line";
    write(&settings, &settings_with(odd));
    assert!(matches!(
        statusline::hook(&settings, &place),
        Hook::Blocked { .. }
    ));
    assert!(statusline::connect(&settings, &place).is_err());
    // The old line whose previous.sh holds the portable line: the command
    // inside it, never Wibble's line as "previous".
    let old = format!("{}/agents/statusline.sh", home.join("old").display());
    write(
        Path::new(&old),
        "#!/bin/sh\n# Written by Wibble (Settings).\n",
    );
    write(
        &home.join("old/agents/previous.sh"),
        &format!("{}\n", statusline::guard("echo mine")),
    );
    write(&settings, &settings_with(&format!("/bin/sh '{old}'")));
    match statusline::hook(&settings, &place) {
        Hook::Old { back, portable, .. } => {
            assert_eq!(back, Back::Command("\"echo mine\"".to_string()));
            assert_eq!(
                portable,
                Some(format!(
                    "\"command\": {}",
                    serde_json::to_string(&statusline::guard("echo mine")).unwrap()
                ))
            );
        }
        other => panic!("{other:?}"),
    }
}

/// The owner's kind of status line: a loop over the places a dotfiles
/// folder may be, on a Mac, on Linux and in a container.
const LOOP: &str = r#"for d in "$HOME/.dotfiles/claude/scripts" /home/*/.dotfiles/claude/scripts /workspace/.dotfiles/claude/scripts; do if [ -x "$d/tokeneater-status.sh" ]; then exec "$d/tokeneater-status.sh"; fi; done"#;

/// A home where an earlier Wibble installed its old line over [`LOOP`]:
/// the old script, its `previous.sh` and record, the copy of the file.
fn home_with_old_line(name: &str) -> (PathBuf, PathBuf, String) {
    let home = fixture(name);
    let folder = roots(&home).folder();
    let settings = home.join(".claude/settings.json");
    let before = settings_with(LOOP);
    write(&settings, &before);
    write(&settings.with_extension("json.wibble-backup"), &before);
    let script = folder.join("statusline.sh");
    write(
        &script,
        &format!(
            "#!/bin/sh\n# Written by Wibble (Settings, Coding agents). Claude Code runs it as its\n\
             folder='{}'\nprintf '%s' \"$input\" | /bin/sh \"$folder/previous.sh\"\n",
            folder.display()
        ),
    );
    write(&folder.join("previous.sh"), &format!("{LOOP}\n"));
    write(
        &folder.join("statusline-install.json"),
        &serde_json::to_string_pretty(&serde_json::json!({
            "settings": settings,
            "previous": serde_json::to_string(LOOP).unwrap(),
            "added": false,
            "created": false,
        }))
        .unwrap(),
    );
    let old = format!("/bin/sh '{}'", script.display());
    fs::write(&settings, settings_with(&old)).unwrap();
    // The script the loop finds, in this home's own dotfiles.
    let found = home.join(".dotfiles/claude/scripts/tokeneater-status.sh");
    write(&found, "#!/bin/sh\ncat >/dev/null\necho 'TE 42%'\n");
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&found, fs::Permissions::from_mode(0o755)).unwrap();
    (home, settings, before)
}

#[test]
fn the_old_line_becomes_the_portable_one_and_remove_still_puts_back_the_first() {
    let (home, settings, before) = home_with_old_line("old-portable");
    let place = place(&home);
    let line = statusline::guard(LOOP);
    match statusline::hook(&settings, &place) {
        Hook::Old {
            back,
            portable,
            shared: None,
            ours: true,
            ..
        } => {
            assert_eq!(back, Back::Command(serde_json::to_string(LOOP).unwrap()));
            assert_eq!(
                portable,
                Some(format!(
                    "\"command\": {}",
                    serde_json::to_string(&line).unwrap()
                ))
            );
        }
        other => panic!("{other:?}"),
    }
    statusline::migrate(&settings, &place, Target::Portable).unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), settings_with(&line));
    assert!(!place.folder.join("statusline.sh").exists());
    assert!(!place.folder.join("previous.sh").exists());
    assert!(place.tap.exists());
    // The loop's script runs through the line, on any machine.
    let bin = bin(&home, Reader::Awk).unwrap();
    let json = status_json(now());
    let config = home.join(".claude");
    assert_eq!(
        run_line(&home, &config, &bin, &line, &json),
        ("TE 42%\n".to_string(), 0)
    );
    assert!(place.folder.join("claude-.claude.json").exists());
    let elsewhere = fixture("old-portable-linux");
    assert_eq!(
        run_line(&elsewhere, &config, &bin, &line, &json),
        (String::new(), 0),
        "no dotfiles there, no tap: the loop finds nothing, as alone"
    );
    // Remove: the file as it was before the very first install.
    statusline::disconnect(&settings, &place).unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), before);
}

#[test]
fn the_old_line_can_go_back_to_the_command_it_replaced() {
    let (home, settings, before) = home_with_old_line("old-original");
    let place = self::place(&home);
    statusline::migrate(&settings, &place, Target::Original).unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), before);
    assert!(!place.folder.join("statusline.sh").exists());
    assert!(!place.folder.join("statusline-install.json").exists());
    assert!(!place.tap.exists());
    // Without its record nor previous.sh, the copy of the file tells.
    let (home, settings, before) = home_with_old_line("old-copy");
    let place = self::place(&home);
    fs::remove_file(place.folder.join("statusline-install.json")).unwrap();
    fs::remove_file(place.folder.join("previous.sh")).unwrap();
    fs::remove_file(place.folder.join("statusline.sh")).unwrap();
    statusline::migrate(&settings, &place, Target::Original).unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), before);
    // Nothing at all says: by hand, and nothing is written.
    let (home, settings, _) = home_with_old_line("old-unknown");
    let place = self::place(&home);
    fs::remove_file(place.folder.join("statusline-install.json")).unwrap();
    fs::remove_file(place.folder.join("previous.sh")).unwrap();
    fs::remove_file(settings.with_extension("json.wibble-backup")).unwrap();
    let old = fs::read_to_string(&settings).unwrap();
    assert!(matches!(
        statusline::hook(&settings, &place),
        Hook::Old {
            back: Back::Unknown,
            portable: None,
            ..
        }
    ));
    assert!(statusline::migrate(&settings, &place, Target::Original).is_err());
    assert!(statusline::migrate(&settings, &place, Target::Portable).is_err());
    assert_eq!(fs::read_to_string(&settings).unwrap(), old);
}

#[test]
fn the_old_line_in_a_shared_file_is_shown_to_change_by_hand() {
    let (home, settings, _) = home_with_old_line("old-shared");
    let repo = home.join(".dotfiles");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let real = repo.join("claude/settings.json");
    fs::rename(&settings, &real).unwrap();
    std::os::unix::fs::symlink(&real, &settings).unwrap();
    let old = fs::read_to_string(&real).unwrap();
    let place = place(&home);
    assert!(statusline::migrate(&settings, &place, Target::Portable).is_err());
    assert!(statusline::migrate(&settings, &place, Target::Original).is_err());
    assert_eq!(fs::read_to_string(&real).unwrap(), old);

    let now = now();
    let roots = roots(&home);
    let mut rig = Rig::on(Some(roots.clone()));
    let mut scanner = Scanner::new(roots);
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    let line = format!(
        "\"command\": {}",
        serde_json::to_string(&statusline::guard(LOOP)).unwrap()
    );
    assert!(
        page.contains(
            "Action copy_line: Claude Code's quotas | One line in its status line lets Wibble \
             follow them during a session. ~/.claude/settings.json has the line an \
             earlier Wibble wrote"
        ),
        "{page}"
    );
    assert!(
        page.contains(&format!(
            "  Say: The portable line, your command inside:\n  Code: {line}\n"
        )),
        "{page}"
    );
    assert!(
        page.contains(
            "~/.dotfiles/claude/settings.json, a file shared with other machines: \
             Wibble does not change it itself. [Copy the line]\n\
             Action copy_back: Without Wibble's line [Copy your command]\n"
        ),
        "{page}"
    );
    assert!(
        !page.contains("Action portable") && !page.contains("Action original"),
        "{page}"
    );
    press(&mut rig.agents, &mut rig.host, PORTABLE, Value::Press);
    press(&mut rig.agents, &mut rig.host, COPY_LINE, Value::Press);
    assert_eq!(super::last_copied(), Some(line));
    assert_eq!(fs::read_to_string(&real).unwrap(), old);
    assert!(place.tap.exists());
}

#[test]
fn the_tap_an_older_wibble_wrote_is_written_again_and_a_foreign_one_stays() {
    let home = fixture("upkeep");
    let place = place(&home);
    assert!(
        !statusline::upkeep(&place).unwrap(),
        "no tap, nothing written"
    );
    assert!(!place.tap.exists());
    statusline::write_tap(&place).unwrap();
    assert!(!statusline::upkeep(&place).unwrap(), "fresh already");
    write(
        &place.tap,
        "#!/bin/sh\n# Written by Wibble (Settings, Coding agents): wibble-tap 0.\nexec cat\n",
    );
    assert_eq!(statusline::tap_state(&place), Tap::Stale);
    assert!(statusline::upkeep(&place).unwrap());
    assert_eq!(statusline::tap_state(&place), Tap::Ready);
    write(&place.tap, "#!/bin/sh\nmine\n");
    assert_eq!(statusline::tap_state(&place), Tap::Foreign);
    assert!(statusline::write_tap(&place).is_err());
    assert!(!statusline::upkeep(&place).unwrap());
    assert_eq!(fs::read_to_string(&place.tap).unwrap(), "#!/bin/sh\nmine\n");
}

#[test]
fn the_tap_stays_while_another_account_still_has_the_line() {
    let home = fixture("two-accounts");
    let main = home.join(".claude/settings.json");
    let perso = home.join(".claude-perso/settings.json");
    write(&main, &settings_with("echo main"));
    write(&perso, &settings_with(&statusline::guard("echo perso")));
    let place = place(&home);
    assert_eq!(place.others, std::slice::from_ref(&perso));
    statusline::connect(&main, &place).unwrap();
    statusline::disconnect(&main, &place).unwrap();
    assert!(place.tap.exists());
    assert_eq!(
        fs::read_to_string(&main).unwrap(),
        settings_with("echo main")
    );
}

#[test]
fn a_script_of_the_users_own_of_that_name_is_theirs() {
    let home = fixture("own-script");
    let place = place(&home);
    let own = home.join(".claude/agents/statusline.sh");
    write(&own, "#!/bin/sh\necho mine\n");
    let settings = home.join(".claude/settings.json");
    let command = format!("/bin/sh '{}'", own.display());
    write(&settings, &settings_with(&command));
    assert!(matches!(
        statusline::hook(&settings, &place),
        Hook::Ready {
            before: Some(_),
            ..
        }
    ));
    statusline::connect(&settings, &place).unwrap();
    let bin = bin(&home, Reader::Awk).unwrap();
    let line = statusline::guard(&command);
    assert_eq!(
        run_line(&home, &home.join(".claude"), &bin, &line, "{}"),
        ("mine\n".to_string(), 0)
    );
}

#[test]
fn a_run_with_its_own_support_folder_does_not_install() {
    let now = now();
    let home = home_with_agents(now);
    let moved = Roots {
        moved: true,
        ..roots(&home)
    };
    let mut rig = Rig::on(Some(moved.clone()));
    let mut scanner = Scanner::new(moved);
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(!page.contains("Action install"), "{page}");
    assert!(
        page.contains("Say: This Wibble runs with WIBBLE_SUPPORT_DIR"),
        "{page}"
    );
    press(&mut rig.agents, &mut rig.host, INSTALL, Value::Press);
    assert!(
        fs::read_to_string(home.join(".claude/settings.json"))
            .unwrap()
            .contains("echo old line")
    );
    assert!(!home.join(statusline::TAP).exists());
    assert_eq!(
        rig.host.problems.last(),
        Some(&Some(
            "Wibble runs with WIBBLE_SUPPORT_DIR, so it does not install the status line."
                .to_string()
        ))
    );
}

#[test]
fn the_page_offers_both_ways_out_of_the_old_line() {
    let (home, settings, before) = home_with_old_line("old-page");
    let now = now();
    let roots = roots(&home);
    let mut rig = Rig::on(Some(roots.clone()));
    let mut scanner = Scanner::new(roots);
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains(
            "Action portable: Claude Code's quotas | One line in its status line lets Wibble \
             follow them during a session. ~/.claude/settings.json has the line an \
             earlier Wibble wrote, a path of this Mac \
             (~/Library/Application Support/Wibble/agents/statusline.sh): on any other machine it \
             breaks the status line. Wibble now uses a line that works anywhere. \
             [Use the portable line]\n"
        ),
        "{page}"
    );
    assert!(
        page.contains("Action original: Without Wibble's line [Put back what was there]\n"),
        "{page}"
    );
    press(&mut rig.agents, &mut rig.host, ORIGINAL, Value::Press);
    assert_eq!(fs::read_to_string(&settings).unwrap(), before);
    assert_eq!(rig.host.problems.last(), Some(&None));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains(
            "Action install: Claude Code's quotas | One line in its status line lets Wibble \
             follow them during a session. [Install]\n"
        ),
        "{page}"
    );
}

/// The module on a test host, fed by hand.
struct Rig {
    agents: Agents,
    host: TestHost,
    feed: Sender<Stamped<Snapshot>>,
}

impl Rig {
    fn new(roots: Option<Roots>) -> Rig {
        let (watcher, feed) = Watcher::fed();
        let mut agents = Agents::with_watcher(watcher, roots);
        let mut host = TestHost::new("agents");
        agents.start(&mut host);
        Rig { agents, host, feed }
    }

    fn on(roots: Option<Roots>) -> Rig {
        let mut rig = Rig::new(roots);
        press(&mut rig.agents, &mut rig.host, ON, Value::Set(true));
        rig
    }

    fn feed(&mut self, snapshot: Snapshot) {
        self.feed.send(Stamped::new(now(), snapshot)).unwrap();
        self.agents.poll(&mut self.host, std::time::Instant::now());
    }

    fn cards(&self) -> Vec<Card> {
        self.agents.cards(&self.host.tr)
    }
}

fn claude_at(used: f32, resets_at: u64) -> Snapshot {
    Snapshot {
        claude: vec![Account {
            windows: vec![Window {
                span: Span::FiveHours,
                used,
                resets_at: Some(resets_at),
            }],
            limits_at: Some(now()),
            today: Usage {
                tokens: 1_200_000,
                count: 40,
            },
            last_at: Some(now()),
            dir: Some(PathBuf::from("/h/.claude")),
            hook: Some(Hook::Connected {
                file: PathBuf::from("/h/.claude/settings.json"),
                tap: Tap::Ready,
                back: Back::Command("\"echo mine\"".to_string()),
                shared: None,
                ours: true,
            }),
            ..Account::default()
        }],
        codex: None,
    }
}

#[test]
fn it_starts_off_and_reads_nothing() {
    let mut rig = Rig::new(None);
    rig.feed(claude_at(50.0, now() + 3600));
    assert!(rig.cards().is_empty());
    assert!(rig.host.gestures.is_empty());
    assert_eq!(
        outline(&rig.agents.settings(&rig.host.tr)),
        "== Services: Coding agents (main: on)\n\
         Tile Prompt Apps Off: none\n\
         Switch on=false on: Watch my coding agents | Wibble reads their files on this Mac and sends nothing.\n\
         Say: Wibble is not affiliated with Anthropic or OpenAI, nor endorsed by them.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
    assert_eq!(rig.agents.glance(&rig.host.tr), None);
}

#[test]
fn the_card_says_it_in_words_first() {
    let now = now();
    let mut rig = Rig::on(None);
    rig.feed(claude_at(62.0, now + 3600));
    let card = &rig.cards()[0];
    assert_eq!(card.key, CLAUDE_CARD);
    assert_eq!(card.title, "Claude Code");
    assert_eq!(card.reading, "Plenty left");
    let detail = card.detail.as_deref().unwrap();
    // An hour on, past midnight after 11 pm.
    assert!(
        detail.starts_with("62% of this 5-hour window, resets at ")
            || detail.starts_with("62% of this 5-hour window, resets tomorrow at "),
        "{detail}"
    );
    assert_eq!((card.tone, card.urgency), (Tone::Calm, 0));
    assert_eq!(
        rig.agents.glance(&rig.host.tr).map(|g| g.figure).as_deref(),
        Some("62%")
    );
    rig.feed(claude_at(85.0, now + 3600));
    let card = &rig.cards()[0];
    assert_eq!(
        (card.reading.as_str(), card.tone, card.urgency),
        ("Getting close", Tone::Notice, 0)
    );
    rig.feed(claude_at(93.0, now + 3600));
    let card = &rig.cards()[0];
    assert_eq!(
        (card.reading.as_str(), card.tone, card.urgency),
        ("Almost out", Tone::Notice, 2)
    );
    rig.feed(claude_at(100.0, now + 3600));
    assert_eq!(rig.cards()[0].reading, "All used for now");
    assert_eq!(rig.cards()[0].urgency, 3);
    // In French.
    let french = TestHost::new("agents").french();
    let card = &rig.agents.cards(&french.tr)[0];
    assert_eq!(card.reading, "Épuisé pour l’instant");
    let detail = card.detail.as_deref().unwrap();
    assert!(
        detail.starts_with("100\u{a0}% de cette fenêtre de 5\u{a0}h, repart à ")
            || detail.starts_with("100\u{a0}% de cette fenêtre de 5\u{a0}h, repart demain à "),
        "{detail}"
    );
}

#[test]
fn the_panel_shows_every_window_and_todays_tokens() {
    let now = now();
    let mut rig = Rig::on(None);
    let mut snapshot = claude_at(62.0, now + 3600);
    snapshot.claude[0].windows.push(Window {
        span: Span::Week,
        used: 30.0,
        resets_at: Some(now + 3 * 86_400),
    });
    snapshot.codex = Some(Account {
        today: Usage {
            tokens: 340_000,
            count: 1,
        },
        ..Account::default()
    });
    rig.feed(snapshot);
    let panel = panel_outline(&rig.agents.panel(&rig.host.tr).unwrap());
    let lines: Vec<&str> = panel.lines().collect();
    assert_eq!(lines[..2], ["== Coding agents", "Pace: Claude Code"]);
    // An hour on, past midnight after 11 pm; an hour left of five, 62%
    // used: under an even pace (80%).
    assert!(
        lines[2].starts_with("- 5 hours = 62% | resets at ")
            || lines[2].starts_with("- 5 hours = 62% | resets tomorrow at "),
        "{panel}"
    );
    assert!(lines[2].ends_with(" · under the pace"), "{panel}");
    assert_eq!(
        lines[3..],
        [
            "- Week = 30% | resets in 3 days · well under the pace",
            "Say: Today: 1.2M tokens, 40 replies",
            "Pace: Codex",
            "Empty: Quotas: Codex writes them down itself, they show after its next reply.",
            "Say: Today: 340k tokens, one session",
        ]
    );
    let french = TestHost::new("agents").french();
    let panel = panel_outline(&rig.agents.panel(&french.tr).unwrap());
    assert!(
        panel.contains("- Semaine = 30\u{a0}% | repart dans 3\u{a0}jours · bien sous le rythme\n"),
        "{panel}"
    );
    // Off: no panel.
    press(&mut rig.agents, &mut rig.host, ON, Value::Set(false));
    assert_eq!(rig.agents.panel(&rig.host.tr), None);
}

#[test]
fn without_quotas_the_card_tells_todays_tokens_and_the_one_click() {
    let mut rig = Rig::on(None);
    let mut snapshot = claude_at(0.0, 0);
    snapshot.claude[0].windows.clear();
    snapshot.claude[0].hook = Some(Hook::Ready {
        file: PathBuf::from("/h/.claude/settings.json"),
        before: None,
        after: "\"statusLine\": {}".to_string(),
        shared: None,
    });
    snapshot.codex = Some(Account {
        today: Usage {
            tokens: 340_000,
            count: 1,
        },
        ..Account::default()
    });
    rig.feed(snapshot);
    let cards = rig.cards();
    assert_eq!(cards[0].reading, "1.2M tokens today");
    assert_eq!(
        cards[0].detail.as_deref(),
        Some("Quotas: one click in Settings")
    );
    assert_eq!(cards[1].key, CODEX_CARD);
    assert_eq!(cards[1].reading, "340k tokens today");
    assert_eq!(cards[1].detail.as_deref(), Some("one session"));
    let french = TestHost::new("agents").french();
    assert_eq!(
        rig.agents.cards(&french.tr)[0].reading,
        "1,2\u{a0}M tokens aujourd’hui"
    );
}

#[test]
fn an_old_reading_says_how_old_it_is() {
    // The quotas come only while a session runs: a reading from 40 minutes
    // ago says so on the card and in the panel.
    let now = now();
    let mut rig = Rig::on(None);
    let mut snapshot = claude_at(62.0, now + 3600);
    snapshot.claude[0].limits_at = Some(now - 40 * 60);
    rig.feed(snapshot);
    let detail = rig.cards()[0].detail.clone().unwrap();
    assert!(detail.ends_with(" (read 40 min ago)"), "{detail}");
    let panel = panel_outline(&rig.agents.panel(&rig.host.tr).unwrap());
    assert!(
        panel.contains("Empty: Last reading 40 min ago\n"),
        "{panel}"
    );
    let french = TestHost::new("agents").french();
    let detail = rig.agents.cards(&french.tr)[0].detail.clone().unwrap();
    assert!(detail.ends_with(" (lu il y a 40\u{a0}min)"), "{detail}");
    let mut snapshot = claude_at(62.0, now + 3600);
    snapshot.claude[0].limits_at = Some(now - 3 * 86_400);
    rig.feed(snapshot);
    let detail = rig.cards()[0].detail.clone().unwrap();
    assert!(detail.ends_with(" (read 3 days ago)"), "{detail}");
    // A fresh one says nothing more.
    rig.feed(claude_at(62.0, now + 3600));
    assert!(!rig.cards()[0].detail.clone().unwrap().contains("read"));
}

#[test]
fn the_creature_nudges_once_near_the_limit_and_cheers_at_the_reset() {
    let now = now();
    let mut rig = Rig::on(None);
    rig.feed(claude_at(70.0, now + 3600));
    rig.feed(claude_at(91.0, now + 3600));
    rig.feed(claude_at(95.0, now + 3600));
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    // The window passes its reset: a fresh one, and a cheer.
    rig.feed(claude_at(95.0, now - 1));
    assert_eq!(rig.host.gestures, [Gesture::Nudge, Gesture::Delighted]);
    assert_eq!(rig.cards()[0].reading, "Plenty left");
    assert_eq!(
        rig.cards()[0].detail.as_deref(),
        Some("Back to 0% of this 5-hour window")
    );
    // The next window, read later: no second cheer for the same reset.
    rig.feed(claude_at(5.0, now + 5 * 3600));
    assert_eq!(rig.host.gestures.len(), 2);
    // It can nudge again in the new window.
    rig.feed(claude_at(92.0, now + 5 * 3600));
    assert_eq!(rig.host.gestures.last(), Some(&Gesture::Nudge));
}

#[test]
fn a_quiet_window_resets_without_a_cheer_and_step_in_can_be_off() {
    let now = now();
    let mut rig = Rig::on(None);
    rig.feed(claude_at(30.0, now + 3600));
    rig.feed(claude_at(30.0, now - 1));
    assert!(rig.host.gestures.is_empty());
    press(&mut rig.agents, &mut rig.host, STEP_IN, Value::Set(false));
    rig.feed(claude_at(99.0, now + 7200));
    assert!(rig.host.gestures.is_empty());
}

#[test]
fn the_critical_share_can_be_eighty() {
    let now = now();
    let mut rig = Rig::on(None);
    press(&mut rig.agents, &mut rig.host, CRITICAL_AT, Value::Pick(0));
    let (saved, _) = rig.host.prefs().read::<super::AgentsPrefs>();
    assert_eq!(saved.critical, 80);
    rig.feed(claude_at(84.0, now + 3600));
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    assert_eq!(rig.cards()[0].urgency, 2);
    assert_eq!(rig.cards()[0].reading, "Getting close");
}

#[test]
fn the_page_shows_the_change_before_the_install() {
    let now = now();
    let home = home_with_agents(now);
    let roots = roots(&home);
    let mut rig = Rig::on(Some(roots.clone()));
    let mut scanner = Scanner::new(roots.clone());
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    let line = format!(
        "  Code: \"command\": {}\n",
        serde_json::to_string(&statusline::guard("echo old line")).unwrap()
    );
    assert!(
        page.contains(
            "Say: To read the quotas, Wibble changes one line of ~/.claude/settings.json:\n"
        ),
        "{page}"
    );
    assert!(page.contains(&line), "{page}");
    assert!(
        page.contains("Say: In place of:\n  Code: \"command\": \"echo old line\"\n"),
        "{page}"
    );
    assert!(
        page.contains(
            "Action install: Claude Code's quotas | One line in its status line lets Wibble \
             follow them during a session. [Install]\n"
        ),
        "{page}"
    );
    assert!(
        !page.contains("found"),
        "what they used is not a setting: {page}"
    );
    let panel = panel_outline(&rig.agents.panel(&rig.host.tr).unwrap());
    assert!(panel.contains("Pace: Codex\n"), "{panel}");
    assert!(panel.contains("Pace: Claude Code · Perso\n"), "{panel}");
    // Each account's card opens on that account alone, named in its header.
    let whole = rig.agents.panel(&rig.host.tr).unwrap();
    let cards = rig.agents.cards(&rig.host.tr);
    assert!(cards.len() >= 2, "{}", cards.len());
    for card in &cards {
        let own = whole.for_card(card.key);
        assert_eq!(own.title, card.title);
        let paces: Vec<&crate::module::ui::Pace> = own
            .blocks
            .iter()
            .filter_map(|block| match block {
                crate::module::Block::Pace(pace) => Some(pace),
                _ => None,
            })
            .collect();
        assert_eq!(paces.len(), 1, "{}", panel_outline(&own));
        assert!(paces[0].title.is_empty(), "the header names it");
    }
    assert!(page.contains(
        "Switch on=true step_in: Step in at critical moments | When a quota is nearly used up, and when it resets.\n\
         Pick chosen=1 critical: Critical from [80%, 90%] | From there the card asks for a \
         place in the pocket, and Wibble steps in once.\n\
         Say: Wibble is not affiliated with Anthropic or OpenAI, nor endorsed by them.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    ));
    // Nothing touched the file before the click.
    let settings = home.join(".claude/settings.json");
    assert!(
        fs::read_to_string(&settings)
            .unwrap()
            .contains("echo old line")
    );
    press(&mut rig.agents, &mut rig.host, INSTALL, Value::Press);
    assert!(
        fs::read_to_string(&settings)
            .unwrap()
            .contains("statusline-tap\\\" 2>/dev/null || cat; } | ( echo old line )")
    );
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains(
            "Action remove: Claude Code's quotas | Connected: the status line in \
             ~/.claude/settings.json hands Claude Code's quotas to Wibble. Remove puts your \
             command back as it was. [Remove]\n"
        ),
        "{page}"
    );
    press(&mut rig.agents, &mut rig.host, REMOVE, Value::Press);
    assert!(
        fs::read_to_string(&settings)
            .unwrap()
            .contains("echo old line")
    );
    assert_eq!(rig.host.problems.last(), Some(&None));
}

#[test]
fn without_roots_install_says_why_and_touches_nothing() {
    let mut rig = Rig::on(None);
    rig.feed(claude_at(10.0, now() + 3600));
    press(&mut rig.agents, &mut rig.host, INSTALL, Value::Press);
    assert_eq!(
        rig.host.problems.last(),
        Some(&Some(
            "Wibble touches no file outside its folder in a safe boot.".to_string()
        ))
    );
}

#[test]
fn turning_it_off_forgets_the_look() {
    let mut rig = Rig::on(None);
    rig.feed(claude_at(95.0, now() + 3600));
    assert_eq!(rig.cards().len(), 1);
    press(&mut rig.agents, &mut rig.host, ON, Value::Set(false));
    assert!(rig.cards().is_empty());
    let (saved, _) = rig.host.prefs().read::<super::AgentsPrefs>();
    assert!(!saved.on);
}

#[test]
fn the_sample_is_full_and_reads_nothing() {
    let mut agents = Agents::sample(true);
    let mut host = TestHost::new("agents");
    agents.start(&mut host);
    press(&mut agents, &mut host, ON, Value::Set(true));
    let cards = agents.cards(&host.tr);
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].reading, "Getting close");
    assert_eq!(cards[1].title, "Codex");
    assert_eq!(
        agents.glance(&host.tr).map(|g| g.figure).as_deref(),
        Some("84%")
    );
}

#[test]
fn a_card_placed_big_shows_a_gauge_for_each_window_and_today() {
    let mut host = crate::modules::testing::TestHost::new("agents");
    let mut agents = Agents::sample(true);
    agents.start(&mut host);
    crate::modules::testing::press(
        &mut agents,
        &mut host,
        crate::module::ControlKey::new("on"),
        crate::module::Value::Set(true),
    );
    let cards = agents.cards(&host.tr);
    let claude = agents.card_more(cards[0].key, &host.tr);
    assert!(
        matches!(&claude[..], [crate::module::Block::Meters(meters), crate::module::Block::Facts(_)] if meters.len() == 2),
        "{claude:?}"
    );
}

#[test]
fn its_readings_are_each_window_as_it_stands_and_the_last_reply() {
    use crate::module::watch::{self, Reading};
    let mut host = TestHost::new("agents");
    let mut module = Agents::sample(true);
    module.start(&mut host);
    assert_eq!(module.readings(), [], "off: nothing");
    press(&mut module, &mut host, ON, Value::Set(true));
    let now = module.now;
    let readings = module.readings();
    let quota = |tool, span| {
        readings.iter().find_map(|r| match r {
            Reading::Quota {
                tool: t,
                span: s,
                used,
                resets_at,
                account: 0,
            } if *t == tool && *s == span => Some((*used, *resets_at)),
            _ => None,
        })
    };
    let (used, resets_at) = quota(watch::Tool::Claude, watch::Span::FiveHours).unwrap();
    assert_eq!(used, 84.0);
    assert!(resets_at.is_some_and(|at| at > now));
    assert_eq!(
        quota(watch::Tool::Claude, watch::Span::Week).unwrap().0,
        41.0
    );
    assert_eq!(
        quota(watch::Tool::Codex, watch::Span::Week).unwrap().0,
        15.0
    );
    let replies: Vec<_> = readings
        .iter()
        .filter_map(|r| match r {
            Reading::Agent { tool, last_at, .. } => Some((*tool, *last_at)),
            _ => None,
        })
        .collect();
    assert_eq!(replies.len(), 2);
    assert_eq!(replies[0].0, watch::Tool::Claude);
    assert!(replies[0].1.is_some_and(|at| at <= now));
    // A window past its reset reads as fresh.
    if let Some(snapshot) = &mut module.snapshot {
        snapshot.claude[0].windows[0].resets_at = Some(now - 1);
    }
    let fresh = module.readings();
    assert!(matches!(
        fresh[0],
        Reading::Quota { used, .. } if used == 0.0
    ));
}

#[test]
fn the_pace_mark_is_how_much_of_the_window_went_by() {
    // A 5-hour window resetting in an hour: four fifths gone.
    assert_eq!(super::pace_mark(5 * 3600, 10_000 + 3600, 10_000), Some(0.8));
    assert_eq!(super::pace_mark(5 * 3600, 10_000, 10_000), None, "reset");
    assert_eq!(super::pace_mark(5 * 3600, 10_000 + 6 * 3600, 10_000), None);
    assert_eq!(super::pace_mark(0, 20_000, 10_000), None);
}

#[test]
fn a_window_stands_under_on_or_ahead_of_its_pace() {
    use super::{Rhythm, rhythm};
    assert_eq!(rhythm(0.07, 0.6), Rhythm::WellUnder);
    assert_eq!(rhythm(0.20, 0.30), Rhythm::Under);
    assert_eq!(rhythm(0.50, 0.51), Rhythm::On);
    assert_eq!(rhythm(0.94, 0.70), Rhythm::Ahead);
}

/// A home with three Claude Code folders: `~/.claude`, `~/.claude-perso`
/// and `~/.claude-work`, each with a settings file of its own.
fn home_with_accounts(name: &str) -> PathBuf {
    let home = fixture(name);
    for dir in [".claude", ".claude-perso", ".claude-work"] {
        write(
            &home.join(dir).join("settings.json"),
            &settings_with(&format!("echo {dir}")),
        );
        fs::create_dir_all(home.join(dir).join("projects")).unwrap();
    }
    home
}

#[test]
fn an_account_keeps_its_id_whatever_else_is_found() {
    let home = home_with_accounts("ids");
    let roots = roots(&home);
    let ids = |roots: &Roots| -> Vec<(String, u32)> {
        roots
            .claude_dirs()
            .iter()
            .map(|d| {
                (
                    d.file_name().unwrap().to_string_lossy().to_string(),
                    roots.account_id(d),
                )
            })
            .collect()
    };
    let all = ids(&roots);
    assert_eq!(all[0], (".claude".to_string(), 0), "the main one is 0");
    let perso = all.iter().find(|(n, _)| n == ".claude-perso").unwrap().1;
    let work = all.iter().find(|(n, _)| n == ".claude-work").unwrap().1;
    assert!(perso != 0 && work != 0 && perso != work);
    // One folder gone: the others keep theirs.
    fs::remove_dir_all(home.join(".claude-perso")).unwrap();
    let fewer = ids(&roots);
    assert_eq!(
        fewer.iter().find(|(n, _)| n == ".claude-work").unwrap().1,
        work
    );
    // A folder added by hand, outside the home's names: its own id too.
    let other = home.join("elsewhere/claude-config");
    write(&other.join("settings.json"), "{}\n");
    let with_extra = Roots {
        extra: vec![other.clone()],
        ..roots.clone()
    };
    let more = ids(&with_extra);
    assert_eq!(more.len(), 3);
    assert_eq!(
        more.iter().find(|(n, _)| n == ".claude-work").unwrap().1,
        work
    );
    assert_eq!(with_extra.account_id(&other), roots.account_id(&other));
}

#[test]
fn without_the_main_folder_the_first_account_keeps_the_old_card() {
    let home = fixture("no-main");
    write(&home.join(".claude-work/settings.json"), "{}\n");
    let now = now();
    let mut scanner = Scanner::new(roots(&home));
    let snapshot = scanner.look(now, day_start(now, 0).unwrap());
    assert_eq!(snapshot.claude.len(), 1);
    assert_eq!(
        snapshot.claude[0].id, 0,
        "the card \"agents/claude\" placed before"
    );
}

/// Two Claude Code accounts with quotas, the second named "perso".
fn two_accounts(perso: u32) -> Snapshot {
    let mut snapshot = claude_at(40.0, now() + 3600);
    let mut second = snapshot.claude[0].clone();
    second.id = perso;
    second.label = Some("perso".to_string());
    second.dir = Some(PathBuf::from("/h/.claude-perso"));
    second.windows[0].used = 85.0;
    snapshot.claude.push(second);
    snapshot
}

#[test]
fn each_account_has_its_card_to_place_and_its_card_follows_it() {
    let mut rig = Rig::on(None);
    // Off and never looked: the one card an earlier Wibble offered.
    let first = rig.agents.catalogue(&rig.host.tr);
    assert_eq!(first[0].key, CLAUDE_CARD);
    assert_eq!(first[0].title, "Claude Code");
    rig.feed(two_accounts(77));
    let offered = rig.agents.catalogue(&rig.host.tr);
    let titles: Vec<(&str, u32)> = offered
        .iter()
        .map(|c| (c.title.as_str(), c.key.item))
        .collect();
    assert_eq!(
        titles,
        [
            ("Claude Code · Default", 0),
            ("Claude Code · Perso", 77),
            ("Codex", 0)
        ]
    );
    // The cards go by the same keys, in whatever order the accounts come.
    let keys = |cards: Vec<Card>| -> Vec<(u32, String)> {
        cards
            .iter()
            .map(|c| (c.key.item, c.title.clone()))
            .collect()
    };
    let shown = keys(rig.cards());
    assert!(
        shown.contains(&(77, "Claude Code · Perso".to_string())),
        "{shown:?}"
    );
    assert!(
        shown.contains(&(0, "Claude Code · Default".to_string())),
        "{shown:?}"
    );
    let mut swapped = two_accounts(77);
    swapped.claude.reverse();
    rig.feed(swapped);
    assert_eq!(keys(rig.cards()).len(), 2);
    let perso = rig
        .cards()
        .into_iter()
        .find(|c| c.key == CLAUDE_CARD.item(77))
        .unwrap();
    assert_eq!(perso.reading, "Getting close", "85% is the perso account's");
    // Off again: the accounts written down still give their cards to place.
    press(&mut rig.agents, &mut rig.host, ON, Value::Set(false));
    let later = rig.agents.catalogue(&rig.host.tr);
    assert_eq!(later.len(), 3);
    assert!(later.iter().any(|c| c.key == CLAUDE_CARD.item(77)));
    assert!(later.iter().any(|c| c.key == CLAUDE_CARD));
}

#[test]
fn an_account_takes_the_name_the_user_gives() {
    let mut rig = Rig::on(None);
    rig.feed(two_accounts(77));
    press(
        &mut rig.agents,
        &mut rig.host,
        super::LABEL.item(0),
        Value::Text("  Boulot  ".to_string()),
    );
    let titles: Vec<String> = rig.cards().into_iter().map(|c| c.title).collect();
    assert!(
        titles.contains(&"Claude Code · Boulot".to_string()),
        "{titles:?}"
    );
    assert!(
        titles.contains(&"Claude Code · Perso".to_string()),
        "{titles:?}"
    );
    // Emptied: back to the main account's name among several.
    press(
        &mut rig.agents,
        &mut rig.host,
        super::LABEL.item(0),
        Value::Text(String::new()),
    );
    let titles: Vec<String> = rig.cards().into_iter().map(|c| c.title).collect();
    assert!(
        titles.contains(&"Claude Code · Default".to_string()),
        "{titles:?}"
    );
}

#[test]
fn each_account_connects_and_disconnects_its_own_file_only() {
    let now = now();
    let home = home_with_accounts("connect-each");
    let roots = roots(&home);
    let perso = roots.account_id(&home.join(".claude-perso"));
    let mut rig = Rig::on(Some(roots.clone()));
    let mut scanner = Scanner::new(roots.clone());
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains("Write value=\"\" label: Claude Code · Default |"),
        "{page}"
    );
    assert!(
        page.contains(&format!("Write value=\"\" label[{perso}]: Claude Code · Perso | ~/.claude-perso · Quotas: not connected yet")),
        "{page}"
    );
    press(
        &mut rig.agents,
        &mut rig.host,
        INSTALL.item(perso),
        Value::Press,
    );
    assert_eq!(rig.host.problems.last(), Some(&None));
    let perso_file = home.join(".claude-perso/settings.json");
    assert!(
        fs::read_to_string(&perso_file)
            .unwrap()
            .contains("statusline-tap")
    );
    for other in [".claude", ".claude-work"] {
        assert_eq!(
            fs::read_to_string(home.join(other).join("settings.json")).unwrap(),
            settings_with(&format!("echo {other}")),
            "{other} untouched"
        );
    }
    // The main one too, then the perso one out: the main one's record and
    // quotas stay.
    press(&mut rig.agents, &mut rig.host, INSTALL, Value::Press);
    let folder = roots.folder();
    write(&folder.join("claude-.claude.json"), "{}");
    write(&folder.join("claude-.claude-perso.json"), "{}");
    press(
        &mut rig.agents,
        &mut rig.host,
        REMOVE.item(perso),
        Value::Press,
    );
    assert_eq!(
        fs::read_to_string(&perso_file).unwrap(),
        settings_with("echo .claude-perso")
    );
    assert!(folder.join("claude-.claude.json").exists());
    assert!(!folder.join("claude-.claude-perso.json").exists());
    assert!(
        home.join(statusline::TAP).exists(),
        "the main one still has the line"
    );
    press(&mut rig.agents, &mut rig.host, REMOVE, Value::Press);
    assert_eq!(
        fs::read_to_string(home.join(".claude/settings.json")).unwrap(),
        settings_with("echo .claude")
    );
    assert!(!home.join(statusline::TAP).exists());
}

#[test]
fn a_folder_added_by_hand_becomes_an_account() {
    let now = now();
    let home = home_with_accounts("add-folder");
    let elsewhere = home.join("elsewhere/claude-config");
    write(&elsewhere.join("settings.json"), "{}\n");
    let empty = home.join("elsewhere/empty");
    fs::create_dir_all(&empty).unwrap();
    let roots = roots(&home);
    let mut rig = Rig::on(Some(roots.clone()));
    let mut scanner = Scanner::new(roots.clone());
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    // A folder without Claude Code's files: said so, nothing added.
    super::CHOSEN.with(|c| *c.borrow_mut() = Some(empty));
    press(
        &mut rig.agents,
        &mut rig.host,
        super::ADD_FOLDER,
        Value::Press,
    );
    assert!(rig.host.problems.last().unwrap().is_some());
    super::CHOSEN.with(|c| *c.borrow_mut() = Some(elsewhere.clone()));
    press(
        &mut rig.agents,
        &mut rig.host,
        super::ADD_FOLDER,
        Value::Press,
    );
    let roots = Roots {
        extra: vec![elsewhere.clone()],
        ..roots
    };
    let mut scanner = Scanner::new(roots.clone());
    rig.feed(scanner.look(now, day_start(now, 0).unwrap()));
    let id = roots.account_id(&elsewhere);
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(
        page.contains(&format!("Action drop_folder[{id}]")),
        "{page}"
    );
    assert_eq!(rig.agents.catalogue(&rig.host.tr).len(), 5);
    press(
        &mut rig.agents,
        &mut rig.host,
        super::DROP_FOLDER.item(id),
        Value::Press,
    );
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(!page.contains("drop_folder["), "{page}");
}

#[test]
fn among_several_accounts_the_glance_names_the_one_filling_up() {
    let mut rig = Rig::on(None);
    rig.feed(two_accounts(77));
    let glance = rig.agents.glance(&rig.host.tr).unwrap();
    assert!(
        glance
            .words
            .starts_with("Claude Code · Perso has used 85% of its quota"),
        "{}",
        glance.words
    );
    let mut rig = Rig::on(None);
    rig.feed(claude_at(85.0, now() + 3600));
    let glance = rig.agents.glance(&rig.host.tr).unwrap();
    assert!(
        glance
            .words
            .starts_with("Your coding agents have used 85% of their quota"),
        "{}",
        glance.words
    );
}

/// An answer of Claude Code to what `ask` sends it.
fn usage_answer(usage: &str) -> String {
    format!(
        r#"{{"type":"control_response","response":{{"subtype":"success","request_id":"wibble-usage","response":{usage}}}}}"#
    )
}

#[test]
fn the_answer_gives_the_windows_of_the_plan_and_nothing_else() {
    use super::ask::{Said, said};
    // Ultra: no 5-hour window; a model's own week and the credits left out.
    let ultra = usage_answer(
        r#"{"session":{"total_cost_usd":0},"subscription_type":"ultra","rate_limits_available":true,
        "rate_limits":{"five_hour":null,"seven_day":{"utilization":67.5,"resets_at":"2026-12-02T00:00:00.123456+00:00"},
        "seven_day_opus":{"utilization":99,"resets_at":null},
        "model_scoped":[{"display_name":"Fable","utilization":100,"resets_at":null}],
        "extra_usage":{"is_enabled":false,"monthly_limit":null,"used_credits":null,"utilization":null}},"behaviors":null}"#,
    )
    .replace('\n', "");
    let Some(Said::Quotas(windows)) = said(&ultra) else {
        panic!("{:?}", said(&ultra));
    };
    let record = format!(r#"{{"at":7,"rate_limits":{windows}}}"#);
    assert_eq!(
        lines::claude_limits(&record),
        Some((
            vec![Window {
                span: Span::Week,
                used: 67.5,
                resets_at: lines::epoch("2026-12-02T00:00:00Z"),
            }],
            Some(7)
        ))
    );
    // Both windows, for Pro and Max.
    let max = usage_answer(
        r#"{"rate_limits_available":true,"rate_limits":{"five_hour":{"utilization":12,"resets_at":"2026-11-25T05:00:00Z"},"seven_day":{"utilization":30,"resets_at":null}}}"#,
    );
    let Some(Said::Quotas(windows)) = said(&max) else {
        panic!("{:?}", said(&max));
    };
    assert_eq!(windows["five_hour"]["used_percentage"], 12.0);
    assert_eq!(windows["seven_day"].get("resets_at"), None);
}

#[test]
fn anything_unexpected_in_the_answer_is_no_quota_at_all() {
    use super::ask::{Said, said};
    let no_plan = usage_answer(r#"{"rate_limits_available":false,"rate_limits":null}"#);
    assert_eq!(said(&no_plan), Some(Said::NoPlan));
    for nothing in [
        r#"{"rate_limits_available":true,"rate_limits":null}"#,
        r#"{"rate_limits_available":true,"rate_limits":{}}"#,
        r#"{"rate_limits_available":true,"rate_limits":{"seven_day":{"utilization":"67"}}}"#,
        r#"{"rate_limits_available":true,"rate_limits":{"seven_day":{"utilization":-4}}}"#,
        r#"{}"#,
    ] {
        assert_eq!(
            said(&usage_answer(nothing)),
            Some(Said::Nothing),
            "{nothing}"
        );
    }
    // An older one does not know the question.
    let older = r#"{"type":"control_response","response":{"subtype":"error","request_id":"wibble-usage","error":"Unsupported control request subtype: get_usage"}}"#;
    assert_eq!(said(older), Some(Said::Unknown));
    // Other lines are not the answer.
    for other in [
        "",
        "wibble-usage",
        r#"{"type":"system","subtype":"init","note":"wibble-usage"}"#,
        r#"{"type":"control_response","response":{"subtype":"success","request_id":"wibble-open","response":{}}}"#,
    ] {
        assert_eq!(said(other), None, "{other}");
    }
}

#[test]
fn asking_reaches_no_model_and_runs_apart() {
    use crate::modules::brain::cli::Isolation;
    let args = ask::args(Isolation::SafeMode).unwrap();
    for flag in [
        "-p",
        "--safe-mode",
        "--no-session-persistence",
        "--strict-mcp-config",
    ] {
        assert!(args.iter().any(|a| a == flag), "{flag}");
    }
    let tools = args.iter().position(|a| a == "--tools").unwrap();
    assert_eq!(args[tools + 1], "");
    assert_eq!(ask::args(Isolation::Unsure), None);
    for line in ask::input().lines() {
        let sent: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(sent["type"], "control_request");
    }
    assert!(!ask::input().contains("\"user\""));
}

/// A `claude` of this test's, printing what `body` does.
fn fake_claude(home: &Path, body: &str) -> crate::modules::brain::cli::Found {
    use std::os::unix::fs::PermissionsExt;
    let path = home.join("bin/claude");
    write(&path, &format!("#!/bin/sh\n{body}\n"));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    crate::modules::brain::cli::Found {
        path,
        isolation: crate::modules::brain::cli::Isolation::SafeMode,
        auth: true,
    }
}

#[test]
fn the_one_asked_is_heard_before_its_input_is_closed() {
    let home = fixture("ask");
    let answer = usage_answer(
        r#"{"rate_limits_available":true,"rate_limits":{"seven_day":{"utilization":67,"resets_at":"2026-12-02T00:00:00Z"}}}"#,
    );
    // It answers only while its input is open (a read past the two lines
    // waits), then writes down that it was closed.
    let seen = home.join("seen");
    let body = format!(
        "read a; read b\nprintf '%s\\n' \"$b\" >'{seen}'\nprintf '%s\\n' \"${{CLAUDE_CONFIG_DIR-none}}\" >>'{seen}'\n\
         (sleep 0.2) ; printf '%s\\n' '{answer}'\nif read c; then echo more; else echo closed; fi >>'{seen}'",
        seen = seen.display(),
    );
    let tool = fake_claude(&home, &body);
    let stop = crate::modules::brain::process::Stop::default();
    let work = home.join("work");
    let perso = home.join(".claude-perso");
    let (state, windows) = ask::ask_tool(&tool, Some(&perso), &work, &stop);
    assert_eq!(state, Asking::Answered);
    assert_eq!(windows.unwrap()["seven_day"]["used_percentage"], 67.0);
    let seen = fs::read_to_string(&seen).unwrap();
    let mut seen = seen.lines();
    assert!(seen.next().unwrap().contains("get_usage"));
    assert_eq!(seen.next(), Some(perso.to_str().unwrap()));
    assert_eq!(seen.next(), Some("closed"));
    // The default account runs without the variable.
    let body = format!(
        "read a; read b\nprintf '%s\\n' \"${{CLAUDE_CONFIG_DIR-none}}\" >'{0}/which'\nexit 1",
        home.display()
    );
    let tool = fake_claude(&home, &body);
    let (state, windows) = ask::ask_tool(&tool, None, &work, &stop);
    assert_eq!((state, windows), (Asking::Silent, None));
    assert_eq!(
        fs::read_to_string(home.join("which")).unwrap().trim(),
        "none"
    );
}

#[test]
fn asking_keeps_to_the_pace_of_the_account() {
    use super::ask::Turn;
    let now = 1_795_567_500;
    let never = Turn::default();
    assert!(never.due(now, None, None));
    let answered = never.after(Asking::Answered, now);
    let busy = Some(now + 200);
    assert!(!answered.due(now + 299, busy, None));
    assert!(answered.due(now + 300, busy, None));
    // Quiet for an hour, then unused today.
    let quiet = Some(now - 3600);
    assert!(!answered.due(now + 300, quiet, None));
    assert!(answered.due(now + 1800, quiet, None));
    assert!(!answered.due(now + 1800, None, None));
    assert!(answered.due(now + 3600, None, None));
    // A window that starts afresh is asked again at once, once.
    assert!(!answered.due(now + 100, quiet, Some(now + 90)));
    assert!(answered.due(now + 120, quiet, Some(now + 90)));
    let again = answered.after(Asking::Answered, now + 120);
    assert!(!again.due(now + 130, quiet, Some(now + 90)));
    // Failures, further and further apart, then no more than an hour.
    let mut turn = never;
    let mut waits = Vec::new();
    for _ in 0..6 {
        turn = turn.after(Asking::Silent, now);
        waits.push(
            (0..=7200)
                .step_by(60)
                .find(|s| turn.due(now + s, busy, None))
                .unwrap(),
        );
    }
    assert_eq!(waits, [300, 600, 1200, 2400, 3600, 3600]);
    assert_eq!(turn.after(Asking::Answered, now).failures, 0);
    // No plan, too old: rarely, sooner when it is in use.
    for state in [Asking::NoPlan, Asking::Older, Asking::Missing] {
        let turn = never.after(state, now);
        assert!(!turn.due(now + 3600, None, None));
        assert!(turn.due(now + 6 * 3600, None, None));
        assert!(turn.due(now + 3600, Some(now + 3500), None));
    }
    // The clock put back.
    assert!(answered.due(now - 10, quiet, None));
}

#[test]
fn a_look_reads_what_claude_code_answered_over_idle_sessions() {
    let now = now();
    let today = day_start(now, 0).unwrap();
    let home = home_with_agents(now);
    let roots = roots(&home);
    let end = now + 86_400;
    let record = |at: u64, used: u32| {
        format!(
            r#"{{"at":{at},"rate_limits":{{"seven_day":{{"used_percentage":{used},"resets_at":{end}}}}}}}"#
        )
    };
    let tap = roots.folder().join("claude-.claude.json");
    write(&tap, &record(now - 30, 30));
    write(&ask::file(&roots.folder(), 0), &record(now - 10, 67));
    let mut scanner = Scanner::new(roots.clone());
    let snapshot = scanner.look(now, today);
    assert_eq!(snapshot.claude[0].windows[0].used, 67.0);
    assert_eq!(snapshot.claude[0].limits_at, Some(now - 10));
    assert_eq!(snapshot.claude[0].active_at, snapshot.claude[0].last_at);
    assert!(snapshot.claude[1].windows.is_empty());
    // A new answer is a reason to look.
    assert!(!scanner.changed());
    write(&ask::file(&roots.folder(), 0), &record(now, 100));
    assert!(scanner.changed());
    // An idle session writing on changes nothing.
    write(&tap, &record(now + 5, 30));
    assert_eq!(
        scanner.look(now + 5, today).claude[0].windows[0].used,
        100.0
    );
}

#[test]
fn turned_off_asking_takes_its_answers_away() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    let home = fixture("ask-off");
    let roots = roots(&home);
    let answer = ask::file(&roots.folder(), 12);
    write(&answer, "{}");
    let kept = roots.folder().join("claude-.claude.json");
    write(&kept, "{}");
    let on = Arc::new(AtomicBool::new(false));
    let mut asker = ask::Asker::new(roots, Arc::clone(&on));
    let mut snapshot = Snapshot {
        claude: vec![Account::default()],
        codex: None,
    };
    asker.tick(&mut snapshot, now());
    assert_eq!(snapshot.claude[0].asking, Asking::Off);
    assert!(!answer.exists());
    assert!(kept.exists());
}

#[test]
fn what_taps_left_is_swept_once_old() {
    let home = fixture("sweep");
    let folder = roots(&home).folder();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    let age = |name: &str| {
        let path = folder.join(name);
        write(&path, "x");
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(old).unwrap();
        path
    };
    let left = [age(".tap-in.AbC123"), age("claude-.claude.json.Zz1")];
    let kept = [age("claude-.claude.json"), age("asked-0.json")];
    let fresh = folder.join(".tap-in.now");
    write(&fresh, "x");
    statusline::sweep(&folder);
    assert!(left.iter().all(|p| !p.exists()));
    assert!(kept.iter().all(|p| p.exists()));
    assert!(fresh.exists());
}

#[test]
fn an_account_claude_code_answers_for_needs_no_line() {
    let home = home_with_agents(now());
    let roots = roots(&home);
    let mut rig = Rig::on(Some(roots.clone()));
    let now = now();
    let mut snapshot = Scanner::new(roots).look(now, day_start(now, 0).unwrap());
    for account in &mut snapshot.claude {
        account.asking = Asking::Answered;
    }
    rig.feed(snapshot.clone());
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(page.contains("Ask Claude Code its quotas"), "{page}");
    assert!(page.contains("Wibble never sees its sign-in"), "{page}");
    assert!(!page.contains("Action install"), "{page}");
    assert!(page.contains("checks them with Anthropic"), "{page}");
    // Not answered: why, and the line as another way.
    for (asking, why) in [
        (Asking::NoPlan, "signed out, or an API key"),
        (Asking::Older, "update it, or connect its status line"),
        (Asking::Missing, "was not found on this Mac"),
        (Asking::Silent, "Wibble will ask again"),
    ] {
        snapshot.claude[0].asking = asking;
        rig.feed(snapshot.clone());
        let page = outline(&rig.agents.settings(&rig.host.tr));
        assert!(page.contains(why), "{page}");
        assert!(page.contains("Action install: "), "{page}");
    }
    // Turned off: the line alone, kept for the next run.
    press(&mut rig.agents, &mut rig.host, ASK, Value::Set(false));
    let page = outline(&rig.agents.settings(&rig.host.tr));
    assert!(page.contains("Action install["), "{page}");
    assert!(!page.contains("checks them with Anthropic"), "{page}");
    assert!(!rig.host.prefs().read::<super::AgentsPrefs>().0.ask);
}
