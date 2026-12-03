//! Things given to the creature and taken back: a drag over its body, a
//! drop on it, what it holds dragged out. The body's window tells the
//! core (`Signal::Drag`); the module that takes the drops
//! (`Module::catcher`, one at most) is handed them and says what the
//! creature holds (`Host::carry`), which the window draws and lets go.

use crate::creature::Reaction;
use crate::module::{Host, Module};
use crate::ui::creature_window::Carried;
use crate::ui::design::motion;
use crate::ui::drag::DragEvent;

use super::core::Core;

impl Core {
    /// Runs `f` on the module that takes the drops, if there is one.
    fn with_catcher(&mut self, f: impl FnOnce(&mut dyn Module, &mut dyn Host)) {
        let Some(id) = self.catcher() else {
            return;
        };
        let mut f = Some(f);
        self.each_module(|module, host| {
            if module.id() == id
                && let Some(f) = f.take()
            {
                f(module, host);
            }
        });
    }

    pub(crate) fn dragged(&mut self, event: DragEvent) {
        match event {
            // It sees something come and gets ready for it, its own way
            // (docs/animations.md, "Carrying"); a look with Reduce Motion.
            DragEvent::Over { .. } if motion::reduced() => self.creature.react(Reaction::Curious),
            DragEvent::Over { .. } => self.creature.expect(true),
            // The drag went elsewhere: it lets it be.
            DragEvent::Gone => self.creature.expect(false),
            DragEvent::PullBegan => {}
            DragEvent::Dropped(dropped) => {
                // The catch itself plays once the module says what it now
                // holds (`serve_carry`); nothing kept, it stops waiting.
                self.with_catcher(|module, host| module.caught(dropped, host));
                self.creature.expect(false);
            }
            // Cancelled, macOS slides the lot back to it: it simply has
            // it again, with no catch of its own to play.
            DragEvent::PullEnded(given) => {
                self.with_catcher(|module, host| module.gave(given, host));
            }
        }
    }

    /// A click on what the creature holds: its pocket opens, on the card
    /// of the module that holds it when the pocket shows it. As a click
    /// on the creature, a second one closes what the first one opened.
    pub(crate) fn held_tapped(&mut self) {
        if self.creature.is_hidden() {
            self.come_back();
            return;
        }
        if self.welcome_tap() {
            return;
        }
        // As a click on the creature (`alert::tap`): an alert out over its
        // head is seen first, and nothing opens this once.
        match super::alert::tap(
            self.expression.alert_out(),
            self.pocket.is_editing(),
            self.pocket.is_visible(),
            self.detail.is_visible(),
        ) {
            super::alert::Tap::Seen => return self.alert_seen(),
            super::alert::Tap::NudgePocket => return self.pocket.nudge(),
            super::alert::Tap::ClosePocket => return self.pocket.hide(),
            super::alert::Tap::CloseDetail => return self.detail.hide(),
            super::alert::Tap::OpenPocket => {}
        }
        self.with_catcher(|module, host| module.carry_tapped(host));
        let Some(id) = self.catcher() else {
            return;
        };
        self.detail.hide();
        self.expression.put_away();
        self.set_ask();
        let picked = self.render_pocket();
        let head = self.head();
        self.pocket.show(head);
        if let Some(index) = picked.shown.iter().position(|(module, _)| *module == id) {
            self.pocket.open_card(index);
        }
    }

    /// The body's window is told whether drops are taken, and what the
    /// creature holds when the module said it changed.
    pub(crate) fn serve_carry(&mut self) {
        let catcher = self.slots.iter().find_map(|slot| slot.module.catcher());
        self.windows.body.set_catching(catcher);
        if let Some(carry) = self.requests.carry.take() {
            let reaction = match self.windows.body.set_carry(carry.as_ref()) {
                Carried::Same => None,
                // With Reduce Motion nothing flies: it is glad, no more.
                Carried::Caught(_) if motion::reduced() => Some(Reaction::Delighted),
                Carried::Caught(1) => Some(Reaction::Catch),
                Carried::Caught(_) => Some(Reaction::CatchMany),
                Carried::Given if motion::reduced() => None,
                Carried::Given => Some(Reaction::Gave),
            };
            if let Some(reaction) = reaction {
                self.creature.react(reaction);
            }
        }
    }
}
