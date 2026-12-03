//! What a sample of the Mac says, from the raw counters the system calls
//! give (`probe.rs`): pure, tested without a Mac.

use std::collections::HashMap;

/// The processor's tick counters, summed over every core: user, system,
/// idle, nice (`host_statistics`, `HOST_CPU_LOAD_INFO`). They wrap at
/// `u32::MAX`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ticks(pub(crate) [u32; 4]);

const USER: usize = 0;
const SYSTEM: usize = 1;
const IDLE: usize = 2;
const NICE: usize = 3;

/// How busy the processor was between two readings, 0 to 1 of the whole
/// Mac; `None` when no tick passed.
pub(crate) fn cpu_busy(before: Ticks, after: Ticks) -> Option<f32> {
    let delta = |i: usize| u64::from(after.0[i].wrapping_sub(before.0[i]));
    let busy = delta(USER) + delta(SYSTEM) + delta(NICE);
    let total = busy + delta(IDLE);
    (total > 0).then(|| (busy as f64 / total as f64) as f32)
}

/// The page counts of `host_statistics64` (`HOST_VM_INFO64`) that make up
/// what Activity Monitor calls memory used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pages {
    pub(crate) internal: u64,
    pub(crate) purgeable: u64,
    pub(crate) wired: u64,
    pub(crate) compressed: u64,
}

/// Memory used, in bytes: app memory (internal pages that cannot be
/// purged), wired memory and what the compressor holds.
pub(crate) fn memory_used(pages: Pages, page_size: u64) -> u64 {
    let app = pages.internal.saturating_sub(pages.purgeable);
    (app + pages.wired + pages.compressed).saturating_mul(page_size)
}

/// How tight memory is, as macOS judges it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pressure {
    Normal,
    Warn,
    Critical,
}

/// `kern.memorystatus_vm_pressure_level`: 1 normal, 2 warn, 4 critical.
pub(crate) fn pressure(level: i32) -> Option<Pressure> {
    match level {
        1 => Some(Pressure::Normal),
        2 => Some(Pressure::Warn),
        4 => Some(Pressure::Critical),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Memory {
    pub(crate) used: u64,
    pub(crate) total: u64,
    pub(crate) pressure: Option<Pressure>,
}

/// How warm the Mac is (`NSProcessInfo.thermalState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Thermal {
    Cool,
    Warm,
    Hot,
    VeryHot,
}

/// `NSProcessInfoThermalState`: nominal, fair, serious, critical.
pub(crate) fn thermal(state: isize) -> Option<Thermal> {
    match state {
        0 => Some(Thermal::Cool),
        1 => Some(Thermal::Warm),
        2 => Some(Thermal::Hot),
        3 => Some(Thermal::VeryHot),
        _ => None,
    }
}

impl Thermal {
    /// Hot enough to say so on the card and want the pocket's free place.
    pub(crate) fn is_hot(self) -> bool {
        self >= Thermal::Hot
    }
}

/// An app's share of the whole Mac's processor over the last sample.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AppLoad {
    pub(crate) name: String,
    /// 0 to 1 of every core together.
    pub(crate) share: f32,
    /// Its bundle, for its icon, when it is an app.
    pub(crate) bundle: Option<String>,
}

/// One sample of the Mac.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sample {
    /// 0 to 1 of the whole processor.
    pub(crate) cpu: Option<f32>,
    pub(crate) memory: Option<Memory>,
    pub(crate) thermal: Option<Thermal>,
    /// The busiest apps, busiest first (empty when not asked).
    pub(crate) top: Vec<AppLoad>,
    /// How busy each kind of core was, on a Mac that has two kinds.
    pub(crate) cores: Option<Cores>,
    /// What the disks read and wrote, bytes a second (when asked).
    pub(crate) disk: Option<Flow>,
    /// What came down and went up the network, bytes a second (when asked).
    pub(crate) network: Option<Flow>,
    /// The battery, on a Mac that has one (only while the panel shows).
    pub(crate) battery: Option<Power>,
}

/// How busy the performance and the efficiency cores were, 0 to 1 each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cores {
    pub(crate) performance: f32,
    pub(crate) efficiency: f32,
}

/// Bytes a second, one way and the other: read and written, or down
/// and up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Flow {
    pub(crate) one: f64,
    pub(crate) other: f64,
}

impl Flow {
    pub(crate) fn total(self) -> f64 {
        self.one + self.other
    }
}

/// The battery as the panel shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Power {
    /// 0 to 100.
    pub(crate) percent: u8,
    pub(crate) charging: bool,
    pub(crate) plugged: bool,
}

/// How busy each kind of core was between two readings of every core's
/// ticks (`host_processor_info`), the first `efficiency` cores being the
/// efficiency ones (as macOS numbers them on Apple silicon); `None` on a
/// Mac with one kind, or when no tick passed.
pub(crate) fn cores(before: &[Ticks], after: &[Ticks], efficiency: usize) -> Option<Cores> {
    if efficiency == 0 || before.len() != after.len() || after.len() <= efficiency {
        return None;
    }
    let share = |from: usize, to: usize| {
        let (mut busy, mut total) = (0u64, 0u64);
        for (b, a) in before[from..to].iter().zip(&after[from..to]) {
            let delta = |i: usize| u64::from(a.0[i].wrapping_sub(b.0[i]));
            let used = delta(USER) + delta(SYSTEM) + delta(NICE);
            busy += used;
            total += used + delta(IDLE);
        }
        (total > 0).then(|| (busy as f64 / total as f64) as f32)
    };
    Some(Cores {
        efficiency: share(0, efficiency)?,
        performance: share(efficiency, after.len())?,
    })
}

/// Bytes a second between two counts `secs` apart; a count that went
/// back (a disk gone, the counters set again) reads as nothing.
pub(crate) fn per_second(before: u64, after: u64, secs: f64) -> f64 {
    if secs <= 0.0 || !secs.is_finite() || after < before {
        return 0.0;
    }
    (after - before) as f64 / secs
}

/// The last `count` of `values` (oldest first), the first of them
/// repeated before them when there are fewer: a chart of a steady
/// length, which moves on by one step with each new reading. Empty
/// without readings. Pure.
pub(crate) fn last(values: &[f32], count: usize) -> Vec<f32> {
    let Some(&first) = values.first() else {
        return Vec::new();
    };
    let shown = &values[values.len().saturating_sub(count)..];
    let mut out = vec![first; count - shown.len()];
    out.extend_from_slice(shown);
    out
}

/// `values` to the nearest `1 / steps`: what a chart can show, so a
/// reading a hair different draws (and says) nothing new. Pure.
pub(crate) fn steady(values: Vec<f32>, steps: f32) -> Vec<f32> {
    values
        .into_iter()
        .map(|v| (v * steps).round() / steps)
        .collect()
}

/// The top of a chart of rates whose highest is `most`: a little over
/// it, and never under `least`, so a quiet disk does not draw mountains
/// out of a few bytes. Pure.
pub(crate) fn chart_top(most: f64, least: f64) -> f64 {
    (most * 1.15).max(least)
}

/// The app bundle a path belongs to (so Chrome's helpers count as
/// Chrome), or the framework an XPC service comes with; `None` for a plain
/// executable.
pub(crate) fn bundle_name(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    if let Some(app) = parts.iter().find_map(|p| p.strip_suffix(".app")) {
        return Some(app.to_string());
    }
    let xpc = parts.iter().position(|p| p.ends_with(".xpc"))?;
    let framework = parts[..xpc]
        .iter()
        .rev()
        .find_map(|p| p.strip_suffix(".framework"));
    framework
        .or_else(|| parts[xpc].strip_suffix(".xpc"))
        .map(str::to_string)
}

/// The app bundle a path belongs to, up to its `.app` ("/Applications/
/// Google Chrome.app" for one of Chrome's helpers), for its icon; `None`
/// outside an app. Pure.
pub(crate) fn bundle_path(path: &str) -> Option<String> {
    let at = path
        .find(".app/")
        .map(|i| i + 4)
        .or_else(|| path.ends_with(".app").then_some(path.len()))?;
    Some(path[..at].to_string())
}

/// The bundle of the app a process counts for (as [`owner_name`] finds
/// it), for its icon. Pure.
pub(crate) fn owner_bundle(chain: &[String]) -> Option<String> {
    chain
        .iter()
        .find(|path| bundle_name(path).is_some())
        .and_then(|path| bundle_path(path))
}

/// The name people know a process by, from the executable paths of the
/// process and of its parents, nearest first: the first app among them (a
/// compiler started from Terminal counts as Terminal), or else the
/// process's own executable name.
pub(crate) fn owner_name(chain: &[String]) -> Option<String> {
    chain.iter().find_map(|path| bundle_name(path)).or_else(|| {
        let own = chain.first()?;
        own.rsplit('/').find(|p| !p.is_empty()).map(str::to_string)
    })
}

/// An app's share of the processor below this is not worth naming.
const SHARE_SHOWN: f32 = 0.005;

/// The `count` busiest apps from the processor time each process used
/// since the last sample (`(app, nanoseconds)`, several per app), out of
/// `capacity` nanoseconds (the time elapsed times the number of cores).
pub(crate) fn top_apps(used: &[(String, u64)], capacity: u64, count: usize) -> Vec<AppLoad> {
    if capacity == 0 {
        return Vec::new();
    }
    let mut by_app: HashMap<&str, u64> = HashMap::new();
    for (app, ns) in used {
        *by_app.entry(app.as_str()).or_default() += ns;
    }
    let mut apps: Vec<AppLoad> = by_app
        .into_iter()
        .map(|(name, ns)| AppLoad {
            name: name.to_string(),
            share: ((ns as f64 / capacity as f64) as f32).min(1.0),
            bundle: None,
        })
        .filter(|app| app.share >= SHARE_SHOWN)
        .collect();
    apps.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.name.cmp(&b.name)));
    apps.truncate(count);
    apps
}

/// How busy the processor is, in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Load {
    Resting,
    Light,
    Busy,
    Hard,
}

/// The words for a processor busy `cpu` (0 to 1).
pub(crate) fn load(cpu: f32) -> Load {
    if cpu < 0.15 {
        Load::Resting
    } else if cpu < 0.40 {
        Load::Light
    } else if cpu < 0.75 {
        Load::Busy
    } else {
        Load::Hard
    }
}

/// A share (0 to 1) as a whole percent, at least 1 when not zero.
pub(crate) fn percent(share: f32) -> u32 {
    let percent = (share.clamp(0.0, 1.0) * 100.0).round() as u32;
    if share > 0.0 { percent.max(1) } else { 0 }
}

/// Bytes as gigabytes with one decimal ("11.2"), with a comma in French.
pub(crate) fn gigabytes(bytes: u64, comma: bool) -> String {
    let gb = bytes as f64 / (1u64 << 30) as f64;
    let text = if (gb - gb.round()).abs() < 0.05 {
        format!("{}", gb.round() as u64)
    } else {
        format!("{gb:.1}")
    };
    if comma { text.replace('.', ",") } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_processor_load_comes_from_tick_deltas() {
        let before = Ticks([100, 50, 850, 0]);
        let after = Ticks([160, 70, 1060, 10]);
        // 90 busy of 300.
        assert_eq!(cpu_busy(before, after), Some(0.3));
        assert_eq!(cpu_busy(after, after), None, "no tick passed");
    }

    #[test]
    fn tick_counters_that_wrap_still_read_right() {
        let before = Ticks([u32::MAX - 9, 0, u32::MAX - 29, 0]);
        let after = Ticks([10, 0, 10, 0]);
        // 20 busy, 40 idle.
        let busy = cpu_busy(before, after).unwrap();
        assert!((busy - 1.0 / 3.0).abs() < 1e-6, "{busy}");
    }

    #[test]
    fn memory_used_is_app_wired_and_compressed() {
        let pages = Pages {
            internal: 500,
            purgeable: 100,
            wired: 200,
            compressed: 50,
        };
        assert_eq!(memory_used(pages, 16384), 650 * 16384);
        let odd = Pages {
            internal: 10,
            purgeable: 20,
            ..Pages::default()
        };
        assert_eq!(memory_used(odd, 4096), 0, "never below zero");
    }

    #[test]
    fn pressure_and_warmth_read_their_levels() {
        assert_eq!(pressure(1), Some(Pressure::Normal));
        assert_eq!(pressure(2), Some(Pressure::Warn));
        assert_eq!(pressure(4), Some(Pressure::Critical));
        assert_eq!(pressure(0), None);
        assert_eq!(thermal(0), Some(Thermal::Cool));
        assert_eq!(thermal(3), Some(Thermal::VeryHot));
        assert_eq!(thermal(7), None);
        assert!(!Thermal::Warm.is_hot());
        assert!(Thermal::Hot.is_hot() && Thermal::VeryHot.is_hot());
    }

    #[test]
    fn a_process_counts_for_the_app_it_belongs_to() {
        let chrome = "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome \
                      Framework.framework/Versions/1/Helpers/Google Chrome Helper \
                      (Renderer).app/Contents/MacOS/Google Chrome Helper (Renderer)";
        assert_eq!(bundle_name(chrome).as_deref(), Some("Google Chrome"));
        assert_eq!(
            bundle_name("/System/Applications/Mail.app/Contents/MacOS/Mail").as_deref(),
            Some("Mail")
        );
        let webkit = "/System/Library/Frameworks/WebKit.framework/Versions/A/XPCServices/\
                      com.apple.WebKit.WebContent.xpc/Contents/MacOS/com.apple.WebKit.WebContent";
        assert_eq!(bundle_name(webkit).as_deref(), Some("WebKit"));
        assert_eq!(
            bundle_name("/usr/libexec/Things.xpc/Contents/MacOS/Things").as_deref(),
            Some("Things")
        );
        assert_eq!(bundle_name("/opt/homebrew/bin/node"), None);
    }

    #[test]
    fn a_tool_counts_for_the_app_it_was_started_from() {
        let chain =
            |paths: &[&str]| -> Vec<String> { paths.iter().map(|p| p.to_string()).collect() };
        let rustc = chain(&[
            "/Users/me/.rustup/toolchains/stable/bin/rustc",
            "/Users/me/.cargo/bin/cargo",
            "/bin/zsh",
            "/usr/bin/login",
            "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal",
        ]);
        assert_eq!(owner_name(&rustc).as_deref(), Some("Terminal"));
        let daemon = chain(&["/usr/libexec/mediaanalysisd", "/sbin/launchd"]);
        assert_eq!(owner_name(&daemon).as_deref(), Some("mediaanalysisd"));
        let helper = chain(&[
            "/Applications/Slack.app/Contents/Frameworks/Slack Helper.app/Contents/MacOS/Slack Helper",
            "/Applications/Slack.app/Contents/MacOS/Slack",
        ]);
        assert_eq!(
            owner_name(&helper).as_deref(),
            Some("Slack"),
            "its own app first"
        );
        assert_eq!(owner_name(&[]), None);
    }

    #[test]
    fn the_busiest_apps_add_up_their_processes() {
        let used = vec![
            ("Google Chrome".to_string(), 300),
            ("Code".to_string(), 250),
            ("Google Chrome".to_string(), 100),
            ("Slack".to_string(), 30),
            ("Notes".to_string(), 2),
            ("Music".to_string(), 50),
        ];
        let top = top_apps(&used, 1000, 3);
        let names: Vec<&str> = top.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Google Chrome", "Code", "Music"]);
        assert!((top[0].share - 0.4).abs() < 1e-6);
        assert!(top_apps(&used, 0, 3).is_empty());
        let few = top_apps(&used, 1000, 10);
        assert!(
            few.iter().all(|a| a.name != "Notes"),
            "under half a percent is not named"
        );
    }

    #[test]
    fn equal_apps_come_in_name_order() {
        let used = vec![("b".to_string(), 10), ("a".to_string(), 10)];
        let names: Vec<String> = top_apps(&used, 100, 3)
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(names, ["a", "b"]);
    }

    #[test]
    fn loads_have_words_and_percents() {
        assert_eq!(load(0.05), Load::Resting);
        assert_eq!(load(0.2), Load::Light);
        assert_eq!(load(0.5), Load::Busy);
        assert_eq!(load(0.9), Load::Hard);
        assert_eq!(percent(0.0), 0);
        assert_eq!(percent(0.001), 1);
        assert_eq!(percent(0.424), 42);
        assert_eq!(percent(1.7), 100);
    }

    #[test]
    fn each_kind_of_core_reads_its_own_ticks() {
        let before = vec![Ticks([0, 0, 0, 0]); 4];
        let after = vec![
            Ticks([10, 0, 90, 0]),
            Ticks([30, 0, 70, 0]),
            Ticks([80, 10, 10, 0]),
            Ticks([60, 0, 40, 0]),
        ];
        let cores = cores(&before, &after, 2).unwrap();
        assert!((cores.efficiency - 0.2).abs() < 1e-6, "{cores:?}");
        assert!((cores.performance - 0.75).abs() < 1e-6, "{cores:?}");
        assert_eq!(super::cores(&before, &after, 0), None, "one kind");
        assert_eq!(
            super::cores(&before, &after, 4),
            None,
            "no performance core"
        );
        assert_eq!(
            super::cores(&before[..3], &after, 2),
            None,
            "a core came or went"
        );
        assert_eq!(super::cores(&before, &before, 2), None, "no tick passed");
    }

    #[test]
    fn a_rate_is_bytes_over_seconds_and_nothing_for_a_counter_set_again() {
        assert_eq!(per_second(1000, 3000, 2.0), 1000.0);
        assert_eq!(per_second(3000, 1000, 2.0), 0.0);
        assert_eq!(per_second(0, 10, 0.0), 0.0);
        assert_eq!(per_second(0, 10, f64::NAN), 0.0);
    }

    #[test]
    fn a_chart_keeps_its_length_and_moves_on_by_one() {
        assert_eq!(last(&[0.1, 0.2, 0.3], 2), vec![0.2, 0.3]);
        assert_eq!(last(&[0.1, 0.2], 4), vec![0.1, 0.1, 0.1, 0.2]);
        assert!(last(&[], 4).is_empty());
        assert_eq!(steady(vec![0.621, 0.618], 100.0), vec![0.62, 0.62]);
    }

    #[test]
    fn a_chart_of_rates_keeps_a_little_room_and_a_floor() {
        assert_eq!(chart_top(0.0, 1e6), 1e6);
        assert!((chart_top(1e7, 1e6) - 1.15e7).abs() < 1.0);
    }

    #[test]
    fn an_app_is_known_by_its_bundle_for_its_icon() {
        let chrome = "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome \
                      Framework.framework/Versions/1/Helpers/Google Chrome Helper \
                      (Renderer).app/Contents/MacOS/Google Chrome Helper (Renderer)";
        assert_eq!(
            bundle_path(chrome).as_deref(),
            Some("/Applications/Google Chrome.app")
        );
        assert_eq!(
            bundle_path("/System/Applications/Mail.app").as_deref(),
            Some("/System/Applications/Mail.app")
        );
        assert_eq!(bundle_path("/opt/homebrew/bin/node"), None);
        let chain = vec![
            "/opt/homebrew/bin/node".to_string(),
            "/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal".to_string(),
        ];
        assert_eq!(
            owner_bundle(&chain).as_deref(),
            Some("/Applications/Utilities/Terminal.app")
        );
    }

    #[test]
    fn gigabytes_read_like_people_write_them() {
        let gb = 1u64 << 30;
        assert_eq!(gigabytes(16 * gb, false), "16");
        assert_eq!(gigabytes(gb * 112 / 10, false), "11.2");
        assert_eq!(gigabytes(gb * 112 / 10, true), "11,2");
    }
}
