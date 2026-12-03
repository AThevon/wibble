//! The incomplete reminders, read from EventKit on the reminders' thread,
//! and marking one done.

use std::sync::mpsc;
use std::time::Duration;

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2_event_kit::{EKEventStore, EKReminder};
use objc2_foundation::{NSArray, NSCalendar, NSDateComponentUndefined, NSPredicate, NSString};

use super::{Due, Reminder};
use crate::modules::agenda::kit;

/// The most reminders read at once.
const MOST: usize = 500;
/// How long the store may take to answer.
const WAIT: Duration = Duration::from_secs(30);

/// Every incomplete reminder of every list, with its due date if it has one.
pub(super) fn reminders(store: &EKEventStore) -> Option<Vec<Reminder>> {
    // SAFETY: no date and no list given: every incomplete reminder.
    let predicate: Retained<NSPredicate> = unsafe {
        store.predicateForIncompleteRemindersWithDueDateStarting_ending_calendars(None, None, None)
    };
    let (tx, rx) = mpsc::channel();
    let block = RcBlock::new(move |found: *mut NSArray<EKReminder>| {
        // SAFETY: EventKit hands a valid array, or nil, for the call.
        let list = unsafe { found.as_ref() }
            .map(|found| {
                found
                    .iter()
                    .take(MOST)
                    .filter_map(|r| reminder(&r))
                    .collect()
            })
            .unwrap_or_default();
        let _ = tx.send(list);
    });
    // SAFETY: a predicate this store made; the block only converts what it
    // is handed and sends it on a channel.
    let _fetch = unsafe { store.fetchRemindersMatchingPredicate_completion(&predicate, &block) };
    rx.recv_timeout(WAIT).ok()
}

fn reminder(reminder: &EKReminder) -> Option<Reminder> {
    // SAFETY: plain getters of a live reminder; the title is read as
    // optional, since a broken item may lack one.
    unsafe {
        let title: Option<Retained<NSString>> = msg_send![reminder, title];
        let id = reminder.calendarItemIdentifier().to_string();
        let due = reminder.dueDateComponents().and_then(|parts| {
            let date = NSCalendar::currentCalendar().dateFromComponents(&parts)?;
            Some(Due {
                at: kit::secs(&date),
                timed: parts.hour() != NSDateComponentUndefined,
            })
        });
        Some(Reminder {
            id,
            title: title.map(|t| t.to_string()).unwrap_or_default(),
            due,
        })
    }
}

/// Marks the reminder `id` done.
pub(super) fn complete(store: &EKEventStore, id: &str) -> Result<(), String> {
    // SAFETY: plain calls on a live store, with an item it handed back.
    unsafe {
        let item = store
            .calendarItemWithIdentifier(&NSString::from_str(id))
            .ok_or_else(|| "it is no longer there".to_string())?;
        let reminder = item
            .downcast::<EKReminder>()
            .map_err(|_| "it is not a reminder".to_string())?;
        reminder.setCompleted(true);
        store
            .saveReminder_commit_error(&reminder, true)
            .map_err(|error| error.localizedDescription().to_string())
    }
}
