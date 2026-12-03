//! What AppKit callbacks send the core. A callback never borrows the core
//! (it may run while the tick holds it): it posts a [`Signal`], and the next
//! tick reads every signal posted since, in order.

use std::sync::mpsc;

pub enum Signal {
    /// From the body or suds window.
    Touch(crate::ui::touch::Touch),
    /// A drag over the body, a drop on it, what it holds dragged out.
    Drag(crate::ui::drag::DragEvent),
    /// From the Play submenu.
    Toy(ToyRequest),
    /// A module control used, from the Settings page or the menu.
    Module {
        module: &'static str,
        input: crate::module::Input,
    },
    OpenDetail(crate::ui::detail::flow::Place),
    /// Settings, on the first page of this module (the Settings link of a
    /// card's panel in the pocket).
    OpenSettingsOf(&'static str),
    CloseDetail,
    /// Esc in a Wibble panel (`KeyPanel::cancelOperation:` or the main
    /// menu's Esc item).
    Escape,
    /// The detail panel stopped being key, or the creature menu closed
    /// because another window or app took the keyboard.
    FocusLost,
    /// A click on the speech bubble: it goes away.
    Hush,
    /// What the user wrote in the pocket's Ask field or the Talk place,
    /// for the module holding the conversation.
    Ask(String),
    /// The keyboard shortcut: the pocket and its Ask field.
    Summon,
    /// The keyboard shortcut with Shift: the big window on Talk.
    TalkShortcut,
    /// Cmd+N: a new conversation, where one shows (the Talk place, the
    /// pocket's chat).
    NewTalk,
    /// A button of the conversation (yes or no to its question, a new
    /// one, a past one), pressed in the bubble, the pocket's chat or the
    /// Talk place.
    Reply(crate::module::ControlKey),
    /// What the user did on the welcome page.
    Welcome(crate::ui::welcome::Act),
    /// Out of the way for a while (the menu, the pocket): for this long,
    /// or the setting's.
    Hide(Option<crate::module::HideFor>),
    /// Back from hiding (the menu).
    ComeBack,
    Quit,
}

/// A toy of its kind chosen in the Play submenu: how it plays, and which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToyRequest {
    pub play: crate::creature::kind::ToyPlay,
    pub look: crate::creature::scene::ToyLook,
}

/// The sending end, cloned into every callback.
#[derive(Clone)]
pub struct Post(mpsc::Sender<Signal>);

impl Post {
    /// Ignores a closed channel: once the core is gone nobody listens.
    pub fn send(&self, signal: Signal) {
        let _ = self.0.send(signal);
    }
}

/// The receiving end, read by the tick.
pub struct Inbox(mpsc::Receiver<Signal>);

impl Inbox {
    pub fn new() -> (Inbox, Post) {
        let (sender, receiver) = mpsc::channel();
        (Inbox(receiver), Post(sender))
    }

    /// What was sent since the last call, oldest first, without waiting.
    pub fn take(&self) -> impl Iterator<Item = Signal> + '_ {
        self.0.try_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::{ControlKey, Input, Value};

    fn names(inbox: &Inbox) -> Vec<String> {
        inbox
            .take()
            .map(|signal| match signal {
                Signal::Toy(toy) => format!("toy {:?}", toy.look),
                Signal::Module { module, input } => format!("{module} {}", input.key.id),
                Signal::CloseDetail => "close".to_string(),
                Signal::Quit => "quit".to_string(),
                _ => "other".to_string(),
            })
            .collect()
    }

    #[test]
    fn signals_arrive_once_in_the_order_sent() {
        let (inbox, post) = Inbox::new();
        let from_a_menu = post.clone();
        post.send(Signal::Toy(ToyRequest {
            play: crate::creature::kind::ToyPlay::Marble,
            look: crate::creature::scene::ToyLook::Marble,
        }));
        from_a_menu.send(Signal::Module {
            module: "focus",
            input: Input {
                key: ControlKey::new("focus_now"),
                value: Value::Set(true),
            },
        });
        post.send(Signal::CloseDetail);
        assert_eq!(
            names(&inbox),
            vec!["toy Marble", "focus focus_now", "close"]
        );
        assert!(names(&inbox).is_empty(), "taken signals are gone");
        post.send(Signal::Quit);
        assert_eq!(names(&inbox), vec!["quit"]);
    }

    #[test]
    fn posting_after_the_inbox_is_gone_is_harmless() {
        let (inbox, post) = Inbox::new();
        drop(inbox);
        post.send(Signal::Quit);
    }
}
