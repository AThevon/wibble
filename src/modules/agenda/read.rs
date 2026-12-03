//! Today's and tomorrow's events, read from EventKit on the agenda's thread.

use objc2::msg_send;
use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSColorSpace};
use objc2_event_kit::{EKEvent, EKEventStatus, EKEventStore, EKParticipantStatus};
use objc2_foundation::{NSArray, NSDate, NSPredicate, NSString};

use super::Event;
use super::kit;
use crate::modules::sensing;

/// The most events read at once: a busy calendar never floods the module.
const MOST: usize = 200;

/// Every event from this morning's midnight to the night after tomorrow,
/// in every calendar the user has, the declined and cancelled ones marked.
pub(super) fn events(store: &EKEventStore) -> Option<Vec<Event>> {
    let now = sensing::now_secs();
    let from = kit::day_start(now, 0)?;
    let to = kit::day_start(now, 2)?;
    // SAFETY: two valid dates, every calendar.
    let predicate: Retained<NSPredicate> = unsafe {
        store.predicateForEventsWithStartDate_endDate_calendars(
            &kit::date(from),
            &kit::date(to),
            None,
        )
    };
    // SAFETY: a predicate this store made; nil reads as no event.
    let found: Option<Retained<NSArray<EKEvent>>> =
        unsafe { msg_send![store, eventsMatchingPredicate: &*predicate] };
    let found = found?;
    Some(found.iter().take(MOST).filter_map(|e| event(&e)).collect())
}

fn event(event: &EKEvent) -> Option<Event> {
    // SAFETY: plain getters; the dates and the title are read as optional,
    // since a broken calendar item may lack them.
    let title: Option<Retained<NSString>> = unsafe { msg_send![event, title] };
    let start: Option<Retained<NSDate>> = unsafe { msg_send![event, startDate] };
    let end: Option<Retained<NSDate>> = unsafe { msg_send![event, endDate] };
    let (start, end) = (start?, end?);
    let (start, end) = (kit::secs(&start), kit::secs(&end));
    // SAFETY: plain getters of a live event.
    let (id, all_day, calendar, color, cancelled) = unsafe {
        let id: Retained<NSString> = event.calendarItemIdentifier();
        let book = event.calendar();
        let calendar = book
            .as_ref()
            .map(|calendar| calendar.title().to_string())
            .unwrap_or_default();
        let color = book.as_ref().and_then(|calendar| color_of(calendar));
        (
            id.to_string(),
            event.isAllDay(),
            calendar,
            color,
            event.status() == EKEventStatus::Canceled,
        )
    };
    Some(Event {
        // The same item repeats on other days: its start tells them apart.
        id: format!("{id}@{start}"),
        title: title.map(|t| t.to_string()).unwrap_or_default(),
        calendar,
        color,
        start,
        end: end.max(start),
        all_day,
        declined: cancelled || declined(event),
    })
}

/// The colour the user gave the calendar, in sRGB (red, green, blue).
fn color_of(calendar: &objc2_event_kit::EKCalendar) -> Option<[u8; 3]> {
    // SAFETY: a plain getter of a live calendar; a new calendar may have
    // none yet.
    let color: Option<Retained<NSColor>> = unsafe { msg_send![calendar, color] };
    let srgb = color?.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
    let channel = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some([
        channel(srgb.redComponent()),
        channel(srgb.greenComponent()),
        channel(srgb.blueComponent()),
    ])
}

/// Whether the user said no to it.
fn declined(event: &EKEvent) -> bool {
    // SAFETY: plain getters of a live event and its attendees.
    unsafe {
        let Some(attendees) = event.attendees() else {
            return false;
        };
        attendees.iter().any(|person| {
            person.isCurrentUser() && person.participantStatus() == EKParticipantStatus::Declined
        })
    }
}
