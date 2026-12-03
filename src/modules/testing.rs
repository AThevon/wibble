//! A host for testing modules without the app: it records what a module
//! asked of it, and a few helpers to read and use a module's settings.

use std::fmt::Write as _;

use crate::i18n::{Lang, Strings, Tr};
use crate::module::{
    Alert, Block, CardAction, Control, ControlKey, Gesture, Host, Input, Module, Panel, Part,
    PickStyle, Remark, Section, Setup, Stance, Survey, Value,
};
use crate::prefs::{ModulePrefs, Prefs};

pub struct TestHost {
    /// `Prefs::in_memory()`.
    pub prefs: Prefs,
    pub id: &'static str,
    /// English, with every module's tables.
    pub tr: Tr,
    pub gestures: Vec<Gesture>,
    pub stances: Vec<Option<Stance>>,
    pub changed: Vec<Part>,
    pub problems: Vec<Option<String>>,
    pub setups: Vec<Setup>,
    pub remarks: Vec<Remark>,
    /// The alert held now.
    pub alert: Option<Alert>,
    /// How many times the alert held changed.
    pub alerts_set: usize,
    /// What `Host::survey` gives.
    pub survey: Option<Survey>,
    /// How many times a survey was asked for.
    pub surveys_wanted: usize,
    /// Other modules' controls used.
    pub acts: Vec<(&'static str, Input)>,
    pub answers: Vec<String>,
    pub talks_opened: usize,
    /// The core's windows asked for (`Host::show`).
    pub sheets: Vec<crate::module::Sheet>,
    /// What `Host::panel_open` says.
    pub panel_open: bool,
    /// What `Host::page_shown` says.
    pub page_shown: Option<crate::module::Page>,
    /// What the module said the creature holds, each time it said so.
    pub carries: Vec<Option<crate::module::Carry>>,
    /// What `Host::in_call` says.
    pub in_call: bool,
}

/// The core's table and every module's.
fn every_table() -> Vec<&'static Strings> {
    let mut tables = vec![&crate::i18n::core::STRINGS];
    tables.extend(crate::modules::all().iter().map(|m| m.strings()));
    tables
}

impl TestHost {
    /// A host for the module `id`, in English, with nothing recorded yet.
    pub fn new(id: &'static str) -> Self {
        TestHost {
            prefs: Prefs::in_memory(),
            id,
            tr: Tr::new(Lang::En, &every_table()),
            gestures: Vec::new(),
            stances: Vec::new(),
            changed: Vec::new(),
            problems: Vec::new(),
            setups: Vec::new(),
            remarks: Vec::new(),
            alert: None,
            alerts_set: 0,
            survey: None,
            surveys_wanted: 0,
            acts: Vec::new(),
            answers: Vec::new(),
            talks_opened: 0,
            sheets: Vec::new(),
            panel_open: false,
            page_shown: None,
            carries: Vec::new(),
            in_call: false,
        }
    }

    /// The same host, in French.
    pub fn french(mut self) -> Self {
        let name = self.tr.name().to_string();
        let (kind, address) = (self.tr.kind(), self.tr.address());
        self.tr = Tr::new(Lang::Fr, &every_table());
        self.tr.set_name(&name);
        self.tr.set_kind(kind);
        self.tr.set_address(address);
        self
    }

    /// The last stance set.
    pub fn stance_now(&self) -> Option<Stance> {
        self.stances.last().copied().flatten()
    }
}

impl Host for TestHost {
    fn prefs(&mut self) -> ModulePrefs<'_> {
        self.prefs.for_module(self.id)
    }

    fn tr(&self) -> &Tr {
        &self.tr
    }

    fn gesture(&mut self, gesture: Gesture) {
        self.gestures.push(gesture);
    }

    fn stance(&mut self, stance: Option<Stance>) {
        self.stances.push(stance);
    }

    fn changed(&mut self, part: Part) {
        self.changed.push(part);
    }

    fn problem(&mut self, text: Option<String>) {
        self.problems.push(text);
    }

    fn setup(&mut self, setup: &Setup) {
        self.setups.push(setup.clone());
    }

    fn carry(&mut self, carry: Option<crate::module::Carry>) {
        self.carries.push(carry);
    }

    fn remark(&mut self, remark: Remark) {
        self.remarks.push(remark);
    }

    fn alert(&mut self, alert: Option<Alert>) {
        if alert != self.alert {
            self.alerts_set += 1;
        }
        self.alert = alert;
    }

    fn panel_open(&self) -> bool {
        self.panel_open
    }

    fn in_call(&self) -> bool {
        self.in_call
    }

    fn page_shown(&self) -> Option<crate::module::Page> {
        self.page_shown
    }

    fn survey(&self) -> Option<&Survey> {
        self.survey.as_ref()
    }

    fn want_survey(&mut self) {
        self.surveys_wanted += 1;
    }

    fn act(&mut self, module: &'static str, input: Input) {
        self.acts.push((module, input));
    }

    fn answer(&mut self, text: &str) {
        self.answers.push(text.to_string());
    }

    fn open_talk(&mut self) {
        self.talks_opened += 1;
    }

    fn show(&mut self, sheet: crate::module::Sheet) {
        self.sheets.push(sheet);
    }
}

/// A control's key as the outline writes it: `on`, or `ignore[2]` for an
/// item of a repeated control.
fn key_text(key: ControlKey) -> String {
    if key.item == 0 {
        key.id.to_string()
    } else {
        format!("{}[{}]", key.id, key.item)
    }
}

/// `sections` as text, to compare in a test: one line per section, its
/// page (`== Reactions: Calls`, and its main switch: `(main: on)`), its
/// tile if any, then one per control, its kind, state, key and title (a
/// text box's lines, when more than one; `(row)` for a choice shown as
/// one row), and its explanation after a `|`; a fold's controls under it,
/// indented:
///
/// ```text
/// == Reactions: Calls (main: on)
/// Tile Calendar Apps On: Your calendar
/// Switch on=true on: Quiet during calls | It stays still while you talk.
/// Pick chosen=1 size: Size [Tiny, Small, Standard] (row)
/// Write value="buy milk" note: Note [4 lines]
/// Press ignore[2]: Ignore Zoom
/// Say: In a call since 14:05
/// Link Page(Layout): Its card in the pocket | Edit the pocket to put it there.
/// Fold: What Wibble changes
///   Say: ~/.claude/settings.json
/// ```
pub fn outline(sections: &[Section]) -> String {
    let mut text = String::new();
    for part in sections {
        let main = part
            .main
            .map(|key| format!(" (main: {})", key_text(key)))
            .unwrap_or_default();
        let _ = writeln!(text, "== {:?}: {}{main}", part.page, part.title);
        if let Some(tile) = &part.tile {
            let permission = tile.permission.as_deref().unwrap_or("none");
            let _ = writeln!(
                text,
                "Tile {:?} {:?} {:?}: {permission}",
                tile.icon, tile.shelf, tile.status
            );
        }
        outline_controls(&mut text, &part.controls, "");
    }
    text
}

/// A line per control of `controls`, after `indent`; a fold's under it,
/// indented.
fn outline_controls(text: &mut String, controls: &[Control], indent: &str) {
    for control in controls {
        let about = |about: &Option<String>| {
            about
                .as_ref()
                .map(|a| format!(" | {a}"))
                .unwrap_or_default()
        };
        let line = match control {
            Control::Switch {
                key,
                title,
                on,
                about: a,
            } => format!("Switch on={on} {}: {title}{}", key_text(*key), about(a)),
            Control::Pick {
                key,
                title,
                options,
                chosen,
                about: a,
                style,
            } => {
                let chosen = chosen.map_or("none".to_string(), |i| i.to_string());
                let row = if matches!(style, PickStyle::Row(_)) {
                    " (row)"
                } else {
                    ""
                };
                format!(
                    "Pick chosen={chosen} {}: {title} [{}]{row}{}",
                    key_text(*key),
                    options.join(", "),
                    about(a)
                )
            }
            Control::Secret {
                key,
                title,
                hint,
                about: a,
            } => format!(
                "Secret hint={hint:?} {}: {title}{}",
                key_text(*key),
                about(a)
            ),
            Control::Write {
                key,
                title,
                value,
                about: a,
                lines,
                max,
                ..
            } => {
                // A box of one line says nothing more.
                let tall = if *lines > 1 {
                    format!(" [{lines} lines]")
                } else {
                    String::new()
                };
                let most = if *max > 0 {
                    format!(" [at most {max}]")
                } else {
                    String::new()
                };
                format!(
                    "Write value={value:?} {}: {title}{tall}{most}{}",
                    key_text(*key),
                    about(a)
                )
            }
            Control::Press { key, title } => format!("Press {}: {title}", key_text(*key)),
            Control::Action {
                key,
                title,
                about: a,
                button,
            } => format!("Action {}: {title}{} [{button}]", key_text(*key), about(a)),
            Control::Options {
                key,
                title,
                options,
                chosen,
                about: a,
            } => {
                let options: Vec<String> = options
                    .iter()
                    .map(|o| {
                        let state = o.state.as_ref().map(|s| format!(" ({s})"));
                        let note = o.note.as_ref().map(|n| format!(": {n}"));
                        format!(
                            "{}{}{}",
                            o.name,
                            state.unwrap_or_default(),
                            note.unwrap_or_default()
                        )
                    })
                    .collect();
                format!(
                    "Options chosen={} {}: {title} [{}]{}",
                    chosen.map_or("none".to_string(), |c| c.to_string()),
                    key_text(*key),
                    options.join(" / "),
                    about(a)
                )
            }
            Control::Kinds {
                key,
                title,
                options,
                chosen,
            } => {
                let options: Vec<String> = options
                    .iter()
                    .map(|o| format!("{} ({}, {})", o.name, o.kind, o.character))
                    .collect();
                format!(
                    "Kinds chosen={} {}: {title} [{}]",
                    chosen.map_or("none".to_string(), |c| c.to_string()),
                    key_text(*key),
                    options.join(", ")
                )
            }
            Control::Say(said) => format!("Say: {said}"),
            Control::State { title, about } => format!("State: {title}: {about}"),
            Control::Code(code) => format!("Code: {code}"),
            Control::Pane(pane) => format!("Pane: {pane:?}"),
            Control::Scene(scene) => format!("Scene: {scene:?}"),
            Control::Link {
                title,
                about: a,
                to,
                dot,
            } => {
                let dot = dot.map_or(String::new(), |d| format!(" ({d:?})"));
                format!("Link {to:?}{dot}: {title}{}", about(a))
            }
            Control::Fold { title, controls } => {
                let _ = writeln!(text, "{indent}Fold: {}", title.as_deref().unwrap_or("more"));
                outline_controls(text, controls, &format!("{indent}  "));
                continue;
            }
        };
        text.push_str(indent);
        text.push_str(&line);
        text.push('\n');
    }
}

/// `panel` as text, a line per line it shows: "Rows:", "- title | detail
/// [Done]", "Facts:", "- label = value", "Label: ...", "Buttons: [a] [b]",
/// "Say: ...", "Empty: ...", "Editor: ...", "Figure: ...".
pub fn panel_outline(panel: &Panel) -> String {
    let buttons = |actions: &[CardAction]| {
        actions
            .iter()
            .map(|a| format!("[{}]", a.title))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut text = format!("== {}\n", panel.title);
    for block in &panel.blocks {
        match block {
            Block::Editor { value, .. } => text.push_str(&format!("Editor: {value:?}\n")),
            Block::Rows(rows) => {
                text.push_str("Rows:\n");
                for row in rows {
                    let detail = row
                        .detail
                        .as_ref()
                        .map_or(String::new(), |d| format!(" | {d}"));
                    let end = if row.buttons.is_empty() {
                        String::new()
                    } else {
                        format!(" {}", buttons(&row.buttons))
                    };
                    text.push_str(&format!("- {}{detail}{end}\n", row.title));
                }
            }
            Block::Facts(facts) => {
                text.push_str("Facts:\n");
                for fact in facts {
                    text.push_str(&format!("- {} = {}\n", fact.label, fact.value));
                }
            }
            Block::Figure { figure, .. } => text.push_str(&format!("Figure: {figure}\n")),
            Block::Buttons(actions) => text.push_str(&format!("Buttons: {}\n", buttons(actions))),
            Block::Label(said) => text.push_str(&format!("Label: {said}\n")),
            Block::Say(said) => text.push_str(&format!("Say: {said}\n")),
            Block::Empty(said) => text.push_str(&format!("Empty: {said}\n")),
            Block::Graph(graph) => text.push_str(&format!(
                "Graph: {} = {} {} ({} readings)\n",
                graph.label,
                graph.words,
                graph.figure,
                graph.values.len()
            )),
            Block::Meters(meters) => {
                text.push_str("Meters:\n");
                for meter in meters {
                    text.push_str(&format!(
                        "- {} = {} {} [{:.2}]\n",
                        meter.label, meter.words, meter.figure, meter.fill
                    ));
                }
            }
            Block::Shares(shares) => {
                text.push_str("Shares:\n");
                for share in shares {
                    text.push_str(&format!("- {} = {}\n", share.title, share.figure));
                }
            }
            Block::Cup(cup) => text.push_str(&format!(
                "Cup: {} {} [{:.2}]{} {}\n",
                cup.caption,
                cup.figure,
                cup.left,
                if cup.awake { " awake" } else { "" },
                buttons(std::slice::from_ref(&cup.toggle))
            )),
            Block::Segments {
                options, chosen, ..
            } => {
                let shown: Vec<String> = options
                    .iter()
                    .enumerate()
                    .map(|(i, o)| {
                        if i == *chosen {
                            format!("({o})")
                        } else {
                            o.clone()
                        }
                    })
                    .collect();
                text.push_str(&format!("Segments: {}\n", shown.join(" ")));
            }
            Block::Switch { title, on, .. } => {
                text.push_str(&format!(
                    "Switch: {title} = {}\n",
                    if *on { "on" } else { "off" }
                ));
            }
            Block::Sentences(sentences) => {
                text.push_str("Sentences:\n");
                for sentence in sentences {
                    let said = sentence
                        .pieces
                        .iter()
                        .map(|piece| match piece {
                            crate::module::Piece::Words(words) => words.trim().to_string(),
                            crate::module::Piece::Pill { text, .. } => format!("[{text}]"),
                        })
                        .filter(|piece| !piece.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let detail = sentence
                        .detail
                        .as_ref()
                        .map_or(String::new(), |d| format!(" | {d}"));
                    let draft = if sentence.draft { " (draft)" } else { "" };
                    text.push_str(&format!("- {said}{detail}{draft}\n"));
                }
            }
            Block::Prompt { lead, suggestions } => {
                text.push_str(&format!("Prompt: {lead} {}\n", buttons(suggestions)));
            }
            Block::Pulse(pulse) => text.push_str(&format!(
                "Pulse: {} {} | {} ({} readings)\n",
                pulse.figure,
                pulse.words,
                pulse.caption,
                pulse.values.len()
            )),
            Block::Bars(bars) => {
                text.push_str("Bars:\n");
                for bar in bars {
                    match &bar.trace {
                        Some(trace) => text.push_str(&format!(
                            "- {} = {} ({} readings over, {} under)\n",
                            bar.label,
                            bar.caption,
                            trace.above.len(),
                            trace.below.len()
                        )),
                        None => text.push_str(&format!(
                            "- {} = {} [{:.2}]\n",
                            bar.label, bar.caption, bar.fill
                        )),
                    }
                }
            }
            Block::Busiest(shares) => {
                text.push_str("Busiest:\n");
                for share in shares {
                    text.push_str(&format!("- {} = {}\n", share.title, share.figure));
                }
            }
            Block::Charge(charge) => text.push_str(&format!(
                "Charge: {} {} [{:.2}]{}\n",
                charge.figure,
                charge.words,
                charge.level,
                if charge.charging { " charging" } else { "" }
            )),
            Block::Chips(facts) => {
                text.push_str("Chips:\n");
                for fact in facts {
                    text.push_str(&format!("- {} = {}\n", fact.label, fact.value));
                }
            }
            Block::Flows(flows) => text.push_str(&format!(
                "Flows: down {} {} ({} readings), up {} {} ({} readings) | {} | {}\n",
                flows.down.figure,
                flows.down.unit,
                flows.down.values.len(),
                flows.up.figure,
                flows.up.unit,
                flows.up.values.len(),
                flows.caption,
                flows.span
            )),
            Block::Capacity(capacity) => text.push_str(&format!(
                "Capacity: {} | {} [{:.2}] marks {:?} | {} | {}\n",
                capacity.words,
                capacity.detail,
                capacity.fill,
                capacity.marks,
                capacity.used,
                capacity.names
            )),
            Block::Checks(checks) => {
                text.push_str("Checks:\n");
                for check in checks {
                    let detail = check
                        .detail
                        .as_ref()
                        .map_or(String::new(), |d| format!(" | {d}"));
                    let late = check
                        .late
                        .as_ref()
                        .map_or(String::new(), |l| format!(" ({l})"));
                    let done = check
                        .done
                        .as_ref()
                        .map_or(String::new(), |d| format!(" [{}]", d.title));
                    text.push_str(&format!("- {}{detail}{late}{done}\n", check.title));
                }
            }
            Block::Day(day) => {
                text.push_str(&format!(
                    "Day: {} {} ({} hours)\n",
                    day.title,
                    day.date,
                    day.hours.len()
                ));
                for event in &day.events {
                    text.push_str(&format!(
                        "- {} {}-{}\n",
                        event.title, event.start, event.end
                    ));
                }
            }
            Block::Dial(dial) => text.push_str(&format!(
                "Dial: {} {} [{:.2}]{}\n",
                dial.figure,
                dial.caption,
                dial.left,
                dial.main
                    .as_ref()
                    .map_or(String::new(), |m| format!(" [{}]", m.title))
            )),
            Block::Pace(pace) => {
                text.push_str(&format!("Pace: {}\n", pace.title));
                for window in &pace.windows {
                    text.push_str(&format!(
                        "- {} = {} | {}{}\n",
                        window.label,
                        window.figure,
                        window.note,
                        if window.ahead { " (ahead)" } else { "" }
                    ));
                }
            }
            Block::Note(note) => text.push_str(&format!("Note: {:?}\n", note.value)),
            Block::Clips(clips) => {
                if let Some(note) = &clips.note {
                    text.push_str(&format!("Say: {note}\n"));
                }
                text.push_str(&format!(
                    "Clips: {} [{}] {}\n",
                    clips.last.text, clips.again.title, clips.when
                ));
                for clip in &clips.others {
                    text.push_str(&format!("- {}\n", clip.text));
                }
                text.push_str(&format!("Kept: {} [{}]\n", clips.kept, clips.clear.title));
            }
            Block::Stall(stall) => {
                text.push_str("Stall:\n");
                for tile in &stall.tiles {
                    text.push_str(&format!("- {} | {}\n", tile.name, tile.detail));
                }
                text.push_str(&format!("Buttons: {}\n", buttons(&stall.actions)));
            }
        }
    }
    text
}

/// The control of `sections` with `key`, if any.
pub fn find(sections: &[Section], key: ControlKey) -> Option<&Control> {
    sections
        .iter()
        .flat_map(|section| section.all_controls())
        .find(|control| control_key(control) == Some(key))
}

fn control_key(control: &Control) -> Option<ControlKey> {
    match control {
        Control::Switch { key, .. }
        | Control::Pick { key, .. }
        | Control::Write { key, .. }
        | Control::Secret { key, .. }
        | Control::Kinds { key, .. }
        | Control::Options { key, .. }
        | Control::Press { key, .. }
        | Control::Action { key, .. } => Some(*key),
        Control::Say(_)
        | Control::State { .. }
        | Control::Code(_)
        | Control::Pane(_)
        | Control::Scene(_)
        | Control::Link { .. }
        | Control::Fold { .. } => None,
    }
}

/// Uses the control `key` of `module` as the user would, with `value`.
pub fn press(module: &mut dyn Module, host: &mut TestHost, key: ControlKey, value: Value) {
    module.input(Input { key, value }, host);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::Page;
    use serde::{Deserialize, Serialize};
    use std::time::Instant;

    /// A small module: one switch, saved in its settings.
    struct Lamp {
        on: bool,
    }

    #[derive(Serialize, Deserialize)]
    #[serde(default)]
    struct LampPrefs {
        on: bool,
    }

    impl Default for LampPrefs {
        fn default() -> Self {
            LampPrefs { on: true }
        }
    }

    static LAMP_STRINGS: Strings = Strings {
        en: &[("lamp.title", "Lamp")],
        fr: &[("lamp.title", "Lampe")],
    };

    const ON: ControlKey = ControlKey::new("on");

    impl Module for Lamp {
        fn id(&self) -> &'static str {
            "lamp"
        }
        fn strings(&self) -> &'static Strings {
            &LAMP_STRINGS
        }
        fn name(&self, _tr: &Tr) -> String {
            "Lamp".into()
        }
        fn start(&mut self, host: &mut dyn Host) {
            let (prefs, why) = host.prefs().read::<LampPrefs>();
            self.on = prefs.on;
            host.problem(why);
        }
        fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
            host.stance(self.on.then_some(Stance::Calm));
        }
        fn input(&mut self, input: Input, host: &mut dyn Host) {
            if let (ON, Value::Set(on)) = (input.key, input.value) {
                self.on = on;
                let _ = host.prefs().write(&LampPrefs { on });
                host.gesture(Gesture::Delighted);
                host.changed(Part::Settings);
            }
        }
        fn settings(&self, _tr: &Tr) -> Vec<Section> {
            vec![Section::new(
                Page::Reactions,
                "Lamp",
                vec![
                    Control::Switch {
                        key: ON,
                        title: "Glows".into(),
                        on: self.on,
                        about: Some("At night.".into()),
                    },
                    Control::Pick {
                        key: ControlKey::new("tone"),
                        title: "Tone".into(),
                        options: vec!["Warm".into(), "Cold".into()],
                        chosen: Some(1),
                        about: None,
                        style: PickStyle::Segments,
                    },
                    Control::Write {
                        key: ControlKey::new("label"),
                        title: "Label".into(),
                        hint: "A name".into(),
                        value: "desk".into(),
                        about: None,
                        lines: 1,
                        max: 0,
                    },
                    Control::Press {
                        key: ControlKey::new("forget").item(2),
                        title: "Forget".into(),
                    },
                    Control::Say("Lit since 14:05".into()),
                ],
            )]
        }
    }

    #[test]
    fn the_host_records_what_a_module_asks() {
        let mut host = TestHost::new("lamp");
        let mut lamp = Lamp { on: false };
        lamp.start(&mut host);
        assert!(lamp.on, "the defaults");
        assert_eq!(host.problems, vec![None]);
        lamp.poll(&mut host, Instant::now());
        assert_eq!(host.stance_now(), Some(Stance::Calm));
        press(&mut lamp, &mut host, ON, Value::Set(false));
        lamp.poll(&mut host, Instant::now());
        assert_eq!(host.stance_now(), None);
        assert_eq!(host.gestures, vec![Gesture::Delighted]);
        assert_eq!(host.changed, vec![Part::Settings]);
        // Saved in its own settings.
        let (saved, _) = host.prefs.read::<LampPrefs>("lamp");
        assert!(!saved.on);
        host.setup(&Setup::default());
        assert_eq!(host.setups, vec![Setup::default()]);
    }

    #[test]
    fn the_outline_and_find_read_the_sections() {
        let lamp = Lamp { on: true };
        let tr = TestHost::new("lamp").tr;
        let sections = lamp.settings(&tr);
        assert_eq!(
            outline(&sections),
            "== Reactions: Lamp\n\
             Switch on=true on: Glows | At night.\n\
             Pick chosen=1 tone: Tone [Warm, Cold]\n\
             Write value=\"desk\" label: Label\n\
             Press forget[2]: Forget\n\
             Say: Lit since 14:05\n"
        );
        assert!(matches!(
            find(&sections, ON),
            Some(Control::Switch { on: true, .. })
        ));
        assert!(find(&sections, ControlKey::new("forget").item(2)).is_some());
        assert!(find(&sections, ControlKey::new("forget")).is_none());
    }

    #[test]
    fn french_keeps_the_name_and_reads_the_core_table() {
        let mut host = TestHost::new("lamp");
        host.tr.set_name("Plume");
        let host = host.french();
        assert_eq!(host.tr.lang(), Lang::Fr);
        assert_eq!(host.tr.name(), "Plume");
        assert_eq!(host.tr.get("core.group.privacy"), "Confidentialité");
    }
}
