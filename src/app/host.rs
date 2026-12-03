//! A module's slot in the core, and the host it is handed for one call.

use crate::i18n::Tr;
use crate::module::{Alert, Gesture, Host, Input, Module, Part, Remark, Setup, Stance, Survey};
use crate::prefs::{ModulePrefs, Prefs};

use super::stances::Stances;

/// The only module whose setup the core honours.
pub(crate) const SETUP_MODULE: &str = "creature";

pub(crate) struct Slot {
    pub module: Box<dyn Module>,
    /// What it last said is wrong, shown above its settings.
    pub problem: Option<String>,
    /// The alert it holds until the user saw it (`Host::alert`).
    pub alert: Option<Alert>,
    /// What it described anew since the core last asked.
    pub dirty: Dirty,
}

impl Slot {
    pub fn new(module: Box<dyn Module>) -> Slot {
        Slot {
            module,
            problem: None,
            alert: None,
            // Every glance and conversation is asked once at the start.
            dirty: Dirty {
                glance: true,
                conversation: true,
                ..Dirty::default()
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Dirty {
    pub settings: bool,
    pub menu: bool,
    /// Read by the pocket.
    pub cards: bool,
    /// Read by the glance over the creature's head.
    pub glance: bool,
    /// Read by the pocket's Ask field, the Talk place and the bubble.
    pub conversation: bool,
}

/// What the modules asked of the core in this round, done after it: a
/// survey, another module's control used, an answer said, the Talk place.
#[derive(Debug, Default)]
pub(crate) struct Requests {
    pub survey: bool,
    pub acts: Vec<(&'static str, Input)>,
    pub answers: Vec<String>,
    pub open_talk: bool,
    /// What the creature holds changed: `Some(None)` nothing any more.
    pub carry: Option<Option<crate::module::Carry>>,
    /// The core's windows asked for (`Host::show`).
    pub sheets: Vec<crate::module::Sheet>,
}

/// What a module may reach while one of its methods runs: borrowed from
/// the core's fields, bound to that module's id.
pub(crate) struct ModuleHost<'a> {
    pub id: &'static str,
    pub prefs: &'a mut Prefs,
    pub tr: &'a Tr,
    pub stances: &'a mut Stances,
    pub gestures: &'a mut Vec<Gesture>,
    pub setup: &'a mut Option<Setup>,
    /// What modules would say, with who says it, for the tick.
    pub remarks: &'a mut Vec<(&'static str, Remark)>,
    pub problem: &'a mut Option<String>,
    /// The alert this module holds.
    pub alert: &'a mut Option<Alert>,
    pub dirty: &'a mut Dirty,
    /// The survey gathered last.
    pub survey: Option<&'a Survey>,
    pub requests: &'a mut Requests,
    /// This module's panel is open in the pocket.
    pub panel_open: bool,
    /// The page of Settings on view.
    pub page_shown: Option<crate::module::Page>,
    /// This module is the one that takes what is dropped on the creature.
    pub catches: bool,
}

impl Host for ModuleHost<'_> {
    fn carry(&mut self, carry: Option<crate::module::Carry>) {
        // Only the module that takes the drops says what it holds.
        if self.catches {
            self.requests.carry = Some(carry);
        }
    }

    fn panel_open(&self) -> bool {
        self.panel_open
    }

    fn page_shown(&self) -> Option<crate::module::Page> {
        self.page_shown
    }

    fn in_call(&self) -> bool {
        self.stances.is_quiet()
    }

    fn prefs(&mut self) -> ModulePrefs<'_> {
        self.prefs.for_module(self.id)
    }

    fn tr(&self) -> &Tr {
        self.tr
    }

    fn gesture(&mut self, gesture: Gesture) {
        self.gestures.push(gesture);
    }

    fn stance(&mut self, stance: Option<Stance>) {
        self.stances.hold(self.id, stance);
    }

    fn changed(&mut self, part: Part) {
        match part {
            Part::Settings => self.dirty.settings = true,
            Part::Menu => self.dirty.menu = true,
            Part::Cards => self.dirty.cards = true,
            Part::Glance => self.dirty.glance = true,
            Part::Conversation => self.dirty.conversation = true,
        }
    }

    fn problem(&mut self, text: Option<String>) {
        if *self.problem != text {
            *self.problem = text;
            self.dirty.settings = true;
        }
    }

    fn setup(&mut self, setup: &Setup) {
        if self.id == SETUP_MODULE {
            *self.setup = Some(setup.clone());
        }
    }

    fn remark(&mut self, mut remark: Remark) {
        // Only the creature itself says hello.
        remark.welcome &= self.id == SETUP_MODULE;
        self.remarks.push((self.id, remark));
    }

    fn alert(&mut self, alert: Option<Alert>) {
        *self.alert = alert;
    }

    fn survey(&self) -> Option<&Survey> {
        self.survey
    }

    fn want_survey(&mut self) {
        self.requests.survey = true;
    }

    fn act(&mut self, module: &'static str, input: Input) {
        // A module never drives itself this way: it has its own input.
        if module != self.id {
            self.requests.acts.push((module, input));
        }
    }

    fn answer(&mut self, text: &str) {
        self.requests.answers.push(text.to_string());
    }

    fn open_talk(&mut self) {
        self.requests.open_talk = true;
    }

    fn show(&mut self, sheet: crate::module::Sheet) {
        if !self.requests.sheets.contains(&sheet) {
            self.requests.sheets.push(sheet);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creature::Reaction;
    use crate::i18n::Lang;

    struct Parts {
        prefs: Prefs,
        tr: Tr,
        stances: Stances,
        gestures: Vec<Gesture>,
        setup: Option<Setup>,
        remarks: Vec<(&'static str, Remark)>,
        problem: Option<String>,
        alert: Option<Alert>,
        dirty: Dirty,
        requests: Requests,
    }

    impl Parts {
        fn new() -> Parts {
            Parts {
                prefs: Prefs::in_memory(),
                tr: Tr::new(Lang::En, &[&crate::i18n::core::STRINGS]),
                stances: Stances::default(),
                gestures: Vec::new(),
                setup: None,
                remarks: Vec::new(),
                problem: None,
                alert: None,
                dirty: Dirty::default(),
                requests: Requests::default(),
            }
        }

        fn host(&mut self, id: &'static str) -> ModuleHost<'_> {
            ModuleHost {
                id,
                prefs: &mut self.prefs,
                tr: &self.tr,
                stances: &mut self.stances,
                gestures: &mut self.gestures,
                setup: &mut self.setup,
                remarks: &mut self.remarks,
                problem: &mut self.problem,
                alert: &mut self.alert,
                dirty: &mut self.dirty,
                survey: None,
                requests: &mut self.requests,
                panel_open: false,
                page_shown: None,
                catches: id == "shelf",
            }
        }
    }

    #[test]
    fn a_module_asks_for_a_survey_acts_on_others_and_answers() {
        use crate::module::{ControlKey, Value};
        let mut parts = Parts::new();
        let press = Input {
            key: ControlKey::new("start"),
            value: Value::Press,
        };
        let mut host = parts.host("brain");
        assert_eq!(host.survey(), None);
        host.want_survey();
        host.act("timer", press.clone());
        host.act("brain", press.clone());
        host.answer("Done!");
        host.open_talk();
        host.show(crate::module::Sheet::Report);
        host.show(crate::module::Sheet::Report);
        assert_eq!(parts.requests.sheets, [crate::module::Sheet::Report]);
        assert!(parts.requests.survey && parts.requests.open_talk);
        assert_eq!(parts.requests.acts, vec![("timer", press)], "never itself");
        assert_eq!(parts.requests.answers, vec!["Done!".to_string()]);
    }

    #[test]
    fn only_the_module_that_takes_the_drops_says_what_it_holds() {
        use crate::module::Carry;
        let mut parts = Parts::new();
        let three = Carry {
            count: 3,
            ..Carry::default()
        };
        parts.host("note").carry(Some(three.clone()));
        assert_eq!(parts.requests.carry, None);
        parts.host("shelf").carry(Some(three.clone()));
        assert_eq!(parts.requests.carry, Some(Some(three)));
        parts.host("shelf").carry(None);
        assert_eq!(parts.requests.carry, Some(None));
    }

    #[test]
    fn only_the_creature_module_sets_the_setup() {
        let mut parts = Parts::new();
        let small = Setup {
            size: 0.6,
            ..Setup::default()
        };
        parts.host("music").setup(&small);
        assert_eq!(parts.setup, None);
        parts.host(SETUP_MODULE).setup(&small);
        assert_eq!(parts.setup, Some(small));
    }

    #[test]
    fn a_problem_and_a_change_mark_what_to_draw_again() {
        let mut parts = Parts::new();
        parts.host("calls").problem(Some("unreadable".into()));
        assert_eq!(parts.problem.as_deref(), Some("unreadable"));
        assert!(parts.dirty.settings && !parts.dirty.menu);
        parts.dirty = Dirty::default();
        parts.host("calls").problem(Some("unreadable".into()));
        assert_eq!(parts.dirty, Dirty::default(), "the same problem again");
        parts.host("calls").changed(Part::Menu);
        assert!(parts.dirty.menu && !parts.dirty.settings);
    }

    #[test]
    fn stances_and_gestures_are_kept_for_the_tick() {
        let mut parts = Parts::new();
        parts.host("calls").stance(Some(Stance::Quiet));
        parts.host("apps").gesture(Gesture::Curious);
        assert_eq!(parts.gestures, vec![Gesture::Curious]);
        assert_eq!(parts.stances.settle().reactions, vec![Reaction::Quiet]);
    }

    #[test]
    fn every_module_knows_a_call_is_on_once_the_tick_settled_it() {
        let mut parts = Parts::new();
        parts.host("calls").stance(Some(Stance::Out));
        assert!(!parts.host("clipboard").in_call(), "not settled yet");
        parts.stances.settle();
        assert!(parts.host("clipboard").in_call());
        parts.host("calls").stance(None);
        parts.stances.settle();
        assert!(!parts.host("clipboard").in_call());
    }

    #[test]
    fn only_the_creature_module_says_hello() {
        let mut parts = Parts::new();
        let hello = Remark {
            text: "Hi".into(),
            welcome: true,
            asked: false,
        };
        parts.host("timer").remark(hello.clone());
        parts.host(SETUP_MODULE).remark(hello.clone());
        assert_eq!(
            parts.remarks,
            vec![("timer", Remark::new("Hi".into())), (SETUP_MODULE, hello)]
        );
    }

    #[test]
    fn an_alert_is_held_until_its_module_lets_go() {
        use crate::module::{Call, ControlKey};
        let mut parts = Parts::new();
        let alert = Alert {
            serial: 1,
            text: "The battery is at 80%.".into(),
            call: Call::Cheer,
            renudge: true,
            seen: ControlKey::new("seen"),
        };
        parts.host("watches").alert(Some(alert.clone()));
        assert_eq!(parts.alert, Some(alert));
        parts.host("watches").alert(None);
        assert_eq!(parts.alert, None);
    }

    #[test]
    fn a_glance_change_marks_only_the_glance() {
        let mut parts = Parts::new();
        parts.host("battery").changed(Part::Glance);
        assert!(parts.dirty.glance && !parts.dirty.cards);
    }

    #[test]
    fn a_module_reads_back_what_it_wrote() {
        let mut parts = Parts::new();
        let mut host = parts.host("apps");
        host.prefs().write(&vec![1, 2]).unwrap();
        let (read, trouble): (Vec<i32>, _) = host.prefs().read();
        assert_eq!(read, vec![1, 2]);
        assert_eq!(trouble, None);
    }
}
