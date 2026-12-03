//! What serves the module the user talks to (the brain): the survey it
//! reads, the other modules' controls it uses once the user said yes, its
//! answers, its conversation shown in the pocket's Ask field, the Talk
//! place and the speech bubble; and the pocket's keyboard shortcut, which
//! opens the pocket on the chat when it shows one.
//!
//! The pocket's chat and Talk show an answer word after word as it
//! comes; the speech bubble never does: it shows three dots while the
//! answer the user asked for is on its way (what is being done beside
//! them, a web search), and the answer grows out of them whole once it
//! came, where the rules for a long one are decided on all of it. What
//! the bubble owes the user is kept until they saw it (`app::owed`):
//! covered or put away, it shows again as soon as it can.
//!
//! Generic: the core heeds the first module that holds a conversation
//! (`Module::conversation`), whatever it is; without one, none of this
//! shows and the shortcut opens the pocket on its cards.

use std::rc::Rc;

use crate::module::pocket::{Ask, Keys};
use crate::module::talk::{aired, is_long, preview};
use crate::module::{ControlKey, Conversation, Input, Long, Survey, Surveyed, Value};
use crate::ui::detail::flow::Place;
use crate::ui::hotkey::Hotkey;
use crate::ui::speech::Choice;

use super::core::Core;
use super::expression::Typing;
use super::signals::Signal;

/// Where the user asked the question being answered: the answer shows
/// there while it is short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// The pocket's Ask field (or the shortcut): the speech bubble.
    Bubble,
    /// The chat in the pocket.
    Chat,
    /// The Talk place, in the big window.
    Talk,
}

/// Where an answer of `long` length shows, asked from `origin`, with the
/// conversation's `policy`; `talk_open`: the big window shows Talk now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shown {
    /// Where it was asked, whole.
    There,
    /// Its start where it was asked, with a button to read it all.
    Offered,
    /// On in the big window.
    Moved,
    /// The big window shows it already.
    InTalk,
}

/// Where an answer goes. Pure.
pub(crate) fn shown(origin: Origin, long: bool, policy: Long, talk_open: bool) -> Shown {
    if talk_open || origin == Origin::Talk {
        return Shown::InTalk;
    }
    match (long, policy) {
        (false, _) => Shown::There,
        (true, Long::Move) => Shown::Moved,
        (true, Long::Offer) => Shown::Offered,
    }
}

/// The most of a long answer the bubble shows before its button.
const BUBBLE_PREVIEW: usize = 240;

/// Whether `text` is long where it was asked: the bubble holds what fits
/// it, up to ten lines with its paragraphs and lists
/// (`speech::too_long`); the chat and the big window go by
/// `module::talk::is_long`.
fn long_at(origin: Origin, text: &str) -> bool {
    match origin {
        Origin::Bubble => crate::ui::speech::too_long(text),
        Origin::Chat | Origin::Talk => is_long(text),
    }
}

#[derive(Default)]
pub(crate) struct Talking {
    /// The module holding the conversation, and the conversation.
    pub held: Option<(&'static str, Conversation)>,
    /// Where the question being answered was asked.
    origin: Option<Origin>,
    /// The user asked (a question, a yes or a no) and its answer has not
    /// come yet: what the module works on is theirs, not a check of its
    /// own.
    awaiting: bool,
    /// The conversation was seen working on what was asked since: until
    /// then, a refresh where nothing comes yet does not end the wait.
    saw_coming: bool,
    /// The pocket's shortcut, while registered, with its keys.
    hotkey: Option<(Keys, Hotkey)>,
    /// The same keys with Shift: the big window on Talk, while a
    /// conversation is held; the keys tried, registered or not.
    talk_hotkey: Option<(Keys, Option<Hotkey>)>,
    /// The keys that could not be registered (another app holds them):
    /// not tried again on every setup, only once let go or changed.
    hotkey_failed: Option<Keys>,
}

/// What to do with the shortcut, from the keys wanted (`None`: off), the
/// keys registered and the keys that failed. Pure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShortcutStep {
    /// Let it go, and forget a failure.
    Drop,
    /// Leave things as they are.
    Keep,
    /// Let go of what is registered, and try to register the keys wanted.
    Try,
}

fn shortcut_step(
    wanted: Option<Keys>,
    registered: Option<Keys>,
    failed: Option<Keys>,
) -> ShortcutStep {
    match wanted {
        None => ShortcutStep::Drop,
        Some(keys) if registered == Some(keys) || failed == Some(keys) => ShortcutStep::Keep,
        Some(_) => ShortcutStep::Try,
    }
}

impl Talking {
    /// Another app holds the shortcut's keys.
    pub(crate) fn shortcut_taken(&self) -> bool {
        self.hotkey_failed.is_some()
    }

    /// The conversation, if a module holds one.
    pub(crate) fn conversation(&self) -> Option<&Conversation> {
        self.held.as_ref().map(|(_, conversation)| conversation)
    }

    /// The module holding it.
    pub(crate) fn owner(&self) -> Option<&'static str> {
        self.held.as_ref().map(|(owner, _)| *owner)
    }
}

impl Core {
    /// A new survey of every module, when one was asked for: before the
    /// modules poll, so the one that asked reads it then.
    pub(crate) fn gather_survey(&mut self) {
        if !std::mem::take(&mut self.requests.survey) {
            return;
        }
        let tr = &self.tr;
        let modules = self
            .slots
            .iter()
            .map(|slot| {
                let module = &slot.module;
                Surveyed {
                    id: module.id(),
                    name: module.name(tr),
                    cards: module.cards(tr),
                    glance: module.glance(tr),
                    menu: module.menu(tr),
                    readings: module.readings(),
                }
            })
            .collect();
        self.survey = Some(Survey { modules });
    }

    /// What the modules asked for in this round: the controls used for
    /// another module, the answers said, the Talk place opened, a window
    /// of the core's (the report, the move to Applications).
    pub(crate) fn serve_requests(&mut self) {
        let acts = std::mem::take(&mut self.requests.acts);
        for (module, input) in acts {
            self.input(module, input);
        }
        let answers = std::mem::take(&mut self.requests.answers);
        let mut open_talk = std::mem::take(&mut self.requests.open_talk);
        if !answers.is_empty() {
            // Come: its dots make way for it.
            self.talking.awaiting = false;
            self.expression.set_typing(None);
        }
        let policy = self.talking.conversation().map_or(Long::Move, |c| c.long);
        for text in answers {
            // The chat in the pocket shows the answer among its turns.
            let pocket_chat = self.pocket.is_visible() && self.pocket_look().ask == Ask::Chat;
            let origin = match self.talking.origin {
                _ if pocket_chat => Origin::Chat,
                Some(Origin::Chat) => Origin::Bubble,
                Some(origin) => origin,
                None => Origin::Bubble,
            };
            let talk_open = self.detail.is_visible() && self.detail.place() == Place::Talk;
            // The big window open on Settings: it stays there (the user may
            // be typing); Talk's entry says an answer waits, and the bubble
            // still owes it, for when the window goes back in.
            if self.detail.is_visible() && !talk_open {
                self.detail.set_waiting(Place::Talk, true);
                if origin == Origin::Bubble {
                    self.owe_in_bubble(&text, policy);
                }
                continue;
            }
            // Talk and the pocket's chat show it among their turns, where
            // VoiceOver would not hear it come: it is told.
            if talk_open {
                crate::ui::speech::announce(self.detail.talk().view(), &text);
            } else if origin == Origin::Chat {
                crate::ui::speech::announce(self.pocket.view(), &text);
            }
            match shown(origin, long_at(origin, &text), policy, talk_open) {
                Shown::InTalk => {}
                Shown::There | Shown::Offered if origin == Origin::Chat => {}
                Shown::There | Shown::Offered => self.owe_in_bubble(&text, policy),
                Shown::Moved => open_talk = true,
            }
        }
        if open_talk && self.talking.held.is_some() {
            self.move_to_talk();
        }
        self.seen_elsewhere();
        self.back_to_answer();
        for sheet in std::mem::take(&mut self.requests.sheets) {
            match sheet {
                crate::module::Sheet::Report => self.open_report(),
                crate::module::Sheet::Move => self.offer_move(),
            }
        }
    }

    /// `text`, the answer asked from the bubble, owed there: whole while
    /// it is short, else its start with a button to read it all (when
    /// long answers stay small; else it moved on to the big window).
    fn owe_in_bubble(&mut self, text: &str, policy: Long) {
        match shown(Origin::Bubble, long_at(Origin::Bubble, text), policy, false) {
            Shown::There => self.expression.answer(text),
            Shown::Offered => {
                let button = self.read_all_button();
                self.expression
                    .answer_offering(&preview(&aired(text), BUBBLE_PREVIEW), button);
            }
            Shown::Moved | Shown::InTalk => {}
        }
    }

    /// The conversation in sight where it is read whole (the big window
    /// on Talk, the pocket's chat): an answer the bubble owed is seen.
    fn seen_elsewhere(&mut self) {
        if !self.expression.has_answer() {
            return;
        }
        let talk = self.detail.is_visible() && self.detail.place() == Place::Talk;
        let chat = self.pocket.is_visible() && self.pocket_look().ask == Ask::Chat;
        if talk || chat {
            self.expression.seen_elsewhere();
        }
    }

    /// Hidden with an answer for the bubble, it comes back to say it: the
    /// user asked. (The big window calls it back by itself.) Not in the
    /// middle of a call or a Focus: the answer waits for its end.
    fn back_to_answer(&mut self) {
        if self.expression.has_answer() && self.creature.is_hidden() && !self.creature.is_hushed() {
            self.come_back();
        }
    }

    /// The big window on Talk, the answer carrying on there: the pocket
    /// and the bubble go back in as it comes out of the head.
    fn move_to_talk(&mut self) {
        self.talking.origin = Some(Origin::Talk);
        self.open_detail(Place::Talk);
    }

    /// The bubble's button to the big window.
    fn read_all_button(&self) -> crate::ui::speech::Choice {
        let post = self.post.clone();
        (
            self.tr.get("core.talk.read_all").to_string(),
            Rc::new(move || post.send(Signal::OpenDetail(Place::Talk))) as Rc<dyn Fn()>,
        )
    }

    /// An answer coming word after word, shown where it was asked: the
    /// chat in the pocket or the big window follow it as it grows; the
    /// bubble shows its dots meanwhile (`tend_typing`), and the answer
    /// whole once it came. A long one asked from the Ask field goes on
    /// into the big window as soon as it grows long, when long answers
    /// move there.
    fn follow_answer(&mut self) {
        self.follow_long_answer();
        self.tend_typing();
    }

    fn follow_long_answer(&mut self) {
        let Some(conversation) = self.talking.conversation() else {
            return;
        };
        if !conversation.streaming {
            return;
        }
        let Some(text) = conversation.turns.last().map(|turn| turn.text.clone()) else {
            return;
        };
        let policy = conversation.long;
        let origin = self.answer_origin();
        let talk_open = self.detail.is_visible() && self.detail.place() == Place::Talk;
        if self.detail.is_visible() && !talk_open {
            return;
        }
        if shown(origin, long_at(origin, &text), policy, talk_open) == Shown::Moved {
            self.move_to_talk();
        }
    }

    /// Where the answer coming shows: the chat in the pocket when it is
    /// out, else where it was asked (the bubble for the Ask field or the
    /// chat, the pocket gone back in).
    fn answer_origin(&self) -> Origin {
        let pocket_chat = self.pocket.is_visible() && self.pocket_look().ask == Ask::Chat;
        match self.talking.origin {
            _ if pocket_chat => Origin::Chat,
            Some(Origin::Chat) | None => Origin::Bubble,
            Some(origin) => origin,
        }
    }

    /// The bubble's dots while the answer the user asked for is on its
    /// way and will show there; none otherwise (it came, it was stopped,
    /// a question waits for a yes or no, the chat or the big window shows
    /// it).
    fn tend_typing(&mut self) {
        let coming = self
            .talking
            .conversation()
            .is_some_and(|c| (c.thinking || c.streaming) && c.confirm.is_none());
        // Done (come, stopped, a question waiting) once it was seen
        // working on it: never before it began.
        if coming {
            self.talking.saw_coming = true;
        } else if self.talking.saw_coming {
            self.talking.awaiting = false;
        }
        let in_bubble = self.answer_origin() == Origin::Bubble && !self.detail.is_visible();
        let typing = self
            .talking
            .conversation()
            .filter(|_| typing_shown(self.talking.awaiting, coming, in_bubble))
            .map(|conversation| Typing {
                note: conversation.activity.clone(),
                label: format!("{}: {}", self.tr.name(), self.tr.get("core.talk.thinking")),
            });
        self.expression.set_typing(typing);
    }

    /// The conversation asked again where a module said it changed; the
    /// Ask field, the Talk place, the shortcut and the places follow it.
    pub(crate) fn refresh_conversation(&mut self) {
        if !self.slots.iter().any(|slot| slot.dirty.conversation) {
            return;
        }
        let mut held = None;
        for slot in &mut self.slots {
            slot.dirty.conversation = false;
            if held.is_none()
                && let Some(conversation) = slot.module.conversation(&self.tr)
            {
                held = Some((slot.module.id(), conversation));
            }
        }
        let was = self.talking.held.is_some();
        self.talking.held = held;
        let changed = was != self.talking.held.is_some();
        if changed {
            self.set_places();
            self.refresh_talk_shortcut();
        }
        self.set_ask();
        if let Some(conversation) = self.talking.conversation() {
            self.detail.talk().render(conversation, &self.tr);
        }
        self.follow_answer();
        self.expression.set_voice(
            self.talking
                .held
                .as_ref()
                .and_then(|(owner, c)| c.voice.map(|key| (*owner, key))),
        );
        // The pocket's cards follow too, when a conversation comes or goes:
        // its arrangement with the chat applies only while one is held. Not
        // on every word of an answer coming.
        if changed {
            for slot in &mut self.slots {
                slot.dirty.cards = true;
            }
        }
    }

    /// The pocket's Ask field or its chat, as the profile in use shows the
    /// conversation, with the conversation in it.
    pub(crate) fn set_ask(&mut self) {
        self.pocket.set_look(self.pocket_look());
        self.pocket.set_conversation(self.talking.conversation());
    }

    /// The name of the macOS Focus on, for the pocket that follows it.
    /// Nothing tells it yet (the `focus` module knows only whether a Focus
    /// is on): `None`, and the pocket in use is the one chosen. See
    /// ARCHITECTURE.md, the pocket's profiles.
    pub(crate) fn focus_name(&self) -> Option<&str> {
        None
    }

    /// The detail view's places: Talk too while a module holds a conversation.
    pub(crate) fn set_places(&mut self) {
        // The welcome holds the window alone while it runs.
        if self.welcome.is_some() {
            return;
        }
        let places: Vec<Place> = if self.talking.held.is_some() {
            vec![Place::Talk, Place::Settings]
        } else {
            vec![Place::Settings]
        };
        self.detail.set_places(&places, &self.tr);
    }

    /// What the user wrote in the Ask field or the Talk place, to the
    /// module holding the conversation.
    pub(crate) fn ask(&mut self, text: String) {
        let text = text.trim().to_string();
        let Some((owner, key)) = self.talking.held.as_ref().map(|(o, c)| (*o, c.ask)) else {
            return;
        };
        if text.is_empty() {
            return;
        }
        // Where it was asked: the answer shows there while it is short.
        let talk_open = self.detail.is_visible() && self.detail.place() == Place::Talk;
        let pocket_chat = self.pocket.is_visible() && self.pocket_look().ask == Ask::Chat;
        self.talking.origin = Some(if talk_open {
            Origin::Talk
        } else if pocket_chat {
            Origin::Chat
        } else {
            Origin::Bubble
        });
        // A new question: the bubble may speak again, its dots first.
        self.expression.listen();
        self.talking.awaiting = true;
        self.talking.saw_coming = false;
        // Asked from the Ask field, the pocket goes back in for the answer;
        // the chat in the pocket stays to show it.
        if self.pocket_look().ask != Ask::Chat {
            self.pocket.hide();
        }
        self.input(
            owner,
            Input {
                key,
                value: Value::Text(text),
            },
        );
    }

    /// The pocket's shortcut: the pocket out, on its chat (its field
    /// taking the keyboard) when the profile in use shows it and the
    /// conversation lets the shortcut ask, else on its cards (the first
    /// one taking the keyboard).
    pub(crate) fn summon(&mut self) {
        // The welcome under way: its window back over everything (the
        // wibble waits out of sight, no pocket yet).
        if self.welcome_tap() {
            return;
        }
        // On its way in after the welcome: its window is not where it
        // will be, the pocket would open at the edge of the screen.
        if self.creature.is_arriving() {
            return;
        }
        // Hidden, the shortcut calls it back first.
        if self.creature.is_hidden() {
            self.come_back();
            return;
        }
        // The shortcut typed while new keys are being recorded: the keys
        // stay as they are, and the page stays.
        let editor = self.detail.settings().pocket_editor();
        if self.detail.is_visible() && editor.is_listening() {
            editor.stop_listening();
            return;
        }
        if self.detail.is_visible() {
            self.detail.hide();
        }
        if !self.pocket.is_visible() {
            self.open_pocket(super::core::Opening::Cards);
        }
        let chat = self.talking.held.is_some();
        let asks = self.talking.conversation().is_some_and(|c| c.shortcut);
        let shown = self.setup.pocket.profile(self.focus_name()).ask(chat) != Ask::None;
        if asks && shown {
            self.pocket.focus_ask();
        } else {
            self.pocket.focus_card(0);
        }
    }

    /// The pocket's keys with Shift: the big window on Talk, unless new
    /// keys are being recorded (then the keys stay as they are, and the
    /// page stays, as for the pocket's own shortcut).
    pub(crate) fn talk_shortcut(&mut self) {
        let editor = self.detail.settings().pocket_editor();
        if self.detail.is_visible() && editor.is_listening() {
            editor.stop_listening();
            return;
        }
        self.open_detail(Place::Talk);
    }

    /// Cmd+N: a new conversation where one shows, as the "New
    /// conversation" pebble there starts it (the pocket's chat when the
    /// pocket is out, else the big window on Talk); nothing elsewhere.
    pub(crate) fn new_talk(&mut self) {
        if self.pocket.is_visible() {
            self.pocket.start_afresh();
        } else if self.detail.is_visible() && self.detail.place() == Place::Talk {
            self.detail.talk().start_afresh();
        }
    }

    /// The pocket's shortcut registered with its keys while it is on; a
    /// failure is kept (the pocket's page says it) and not tried again
    /// until the shortcut is let go or its keys change.
    pub(crate) fn refresh_shortcut(&mut self) {
        let shortcut = self.setup.pocket.shortcut;
        let wanted = shortcut.on.then_some(shortcut.keys);
        let talking = &mut self.talking;
        let registered = talking.hotkey.as_ref().map(|(keys, _)| *keys);
        match shortcut_step(wanted, registered, talking.hotkey_failed) {
            ShortcutStep::Drop => {
                talking.hotkey = None;
                talking.hotkey_failed = None;
            }
            ShortcutStep::Keep => {}
            ShortcutStep::Try => {
                let Some(keys) = wanted else { return };
                talking.hotkey = None;
                let post = self.post.clone();
                // Keys macOS answers itself (the input sources' switch on
                // Control-Option-Space, when turned on) never reach the
                // app: taken, said as such, rather than doing nothing.
                let hotkey =
                    if crate::safe_boot::enabled() || !crate::ui::hotkey::system_holds(keys) {
                        Hotkey::register(keys, Rc::new(move || post.send(Signal::Summon)))
                    } else {
                        None
                    };
                let failed = hotkey.is_none();
                self.talking.hotkey = hotkey.map(|hotkey| (keys, hotkey));
                self.talking.hotkey_failed = failed.then_some(keys);
                if failed {
                    crate::log::warning!(
                        "the keyboard shortcut could not be registered (another app \
                         may hold it)"
                    );
                }
            }
        }
        self.refresh_talk_shortcut();
    }

    /// The pocket's keys with Shift open the big window on Talk, while a
    /// conversation is held that lets the shortcut ask (its own setting,
    /// "Opens the Ask field" on Pocket › Shortcut, turns both off) and
    /// the pocket's shortcut is registered without Shift. Tried once for
    /// given keys: another app holding them only means this one does
    /// nothing.
    pub(crate) fn refresh_talk_shortcut(&mut self) {
        let asks = self.talking.conversation().is_some_and(|c| c.shortcut);
        let wanted = self
            .talking
            .hotkey
            .as_ref()
            .map(|(keys, _)| *keys)
            .filter(|keys| !keys.shift && self.talking.held.is_some() && asks)
            .map(|keys| Keys {
                shift: true,
                ..keys
            });
        let tried = self.talking.talk_hotkey.as_ref().map(|(keys, _)| *keys);
        if wanted == tried {
            return;
        }
        self.talking.talk_hotkey = None;
        if let Some(keys) = wanted {
            let post = self.post.clone();
            let hotkey =
                Hotkey::register_as(keys, 2, Rc::new(move || post.send(Signal::TalkShortcut)));
            self.talking.talk_hotkey = Some((keys, hotkey));
        }
    }

    /// A button of the conversation's question, pressed: to its module.
    pub(crate) fn reply(&mut self, key: ControlKey) {
        // A yes or a no is the user speaking again: what follows may show.
        self.expression.listen();
        self.talking.awaiting = true;
        self.talking.saw_coming = false;
        if let Some(owner) = self.talking.owner() {
            self.input(
                owner,
                Input {
                    key,
                    value: Value::Press,
                },
            );
        }
    }

    /// The question waiting for a yes or no, and its buttons for the bubble.
    pub(crate) fn confirm_buttons(&self) -> Option<(String, Vec<Choice>)> {
        let confirm = self.talking.conversation()?.confirm.as_ref()?;
        let press = |key| {
            let post = self.post.clone();
            Rc::new(move || post.send(Signal::Reply(key))) as Rc<dyn Fn()>
        };
        Some((
            confirm.question.clone(),
            vec![
                (confirm.yes_title.clone(), press(confirm.yes)),
                (confirm.no_title.clone(), press(confirm.no)),
            ],
        ))
    }
}

/// Whether the bubble shows its dots: the user `awaiting` an answer, one
/// `coming`, and the bubble where it will show (`in_bubble`). Pure.
fn typing_shown(awaiting: bool, coming: bool, in_bubble: bool) -> bool {
    awaiting && coming && in_bubble
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_that_failed_is_not_tried_again_until_let_go_or_changed() {
        use ShortcutStep::*;
        let keys = Keys::default();
        let other = Keys::from_code("control+command+k");
        assert_eq!(shortcut_step(Some(keys), None, None), Try);
        // Taken by another app: every refresh after keeps it as it is.
        assert_eq!(shortcut_step(Some(keys), None, Some(keys)), Keep);
        assert_eq!(shortcut_step(Some(keys), Some(keys), None), Keep);
        // Other keys: the old ones let go, the new ones tried.
        assert_eq!(shortcut_step(other, Some(keys), None), Try);
        assert_eq!(shortcut_step(other, None, Some(keys)), Try);
        // Turned off: forgotten, tried again when wanted again.
        assert_eq!(shortcut_step(None, None, Some(keys)), Drop);
        assert_eq!(shortcut_step(None, Some(keys), None), Drop);
    }

    #[test]
    fn a_short_answer_stays_where_it_was_asked_a_long_one_moves_or_is_offered() {
        use Origin::*;
        assert_eq!(shown(Bubble, false, Long::Move, false), Shown::There);
        assert_eq!(shown(Chat, false, Long::Offer, false), Shown::There);
        assert_eq!(shown(Bubble, true, Long::Move, false), Shown::Moved);
        assert_eq!(shown(Chat, true, Long::Move, false), Shown::Moved);
        assert_eq!(shown(Bubble, true, Long::Offer, false), Shown::Offered);
        assert_eq!(shown(Chat, true, Long::Offer, false), Shown::Offered);
        // Asked in the big window, or with it open on Talk: it is there.
        assert_eq!(shown(Talk, true, Long::Offer, false), Shown::InTalk);
        assert_eq!(shown(Bubble, false, Long::Move, true), Shown::InTalk);
    }

    #[test]
    fn the_bubble_shows_dots_only_for_an_answer_the_user_awaits_there() {
        // Asked from the Ask field, on its way: the dots.
        assert!(typing_shown(true, true, true));
        // A check of the module's own (nobody asked): nothing.
        assert!(!typing_shown(false, true, true));
        // Come, or stopped: nothing.
        assert!(!typing_shown(true, false, true));
        // The chat or the big window shows it as it comes: not the bubble.
        assert!(!typing_shown(true, true, false));
    }

    #[test]
    fn the_bubble_decides_on_the_whole_answer() {
        use Origin::*;
        // The bubble never streams: what it says is decided on the answer
        // once it came, short there, long offered with its button or moved.
        let start = "Here is what I found about the tides.";
        let whole = format!("{start} {}", "More about the tides. ".repeat(12));
        assert!(!is_long(start) && is_long(&whole));
        assert_eq!(
            shown(Bubble, is_long(start), Long::Offer, false),
            Shown::There
        );
        assert_eq!(
            shown(Bubble, is_long(&whole), Long::Offer, false),
            Shown::Offered
        );
        assert_eq!(
            shown(Bubble, is_long(&whole), Long::Move, false),
            Shown::Moved
        );
    }

    #[test]
    fn a_long_answer_or_one_of_many_lines_goes_to_the_talk_place() {
        assert!(!is_long("It's 14:05, and your next meeting is at 15:00."));
        assert!(is_long(&"word ".repeat(60)));
        assert!(is_long("One\nTwo\nThree\nFour"));
        assert!(!is_long("One\n\nTwo"));
    }
}
