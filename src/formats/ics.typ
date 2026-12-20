// iCalendar (.ics), readable by most calendar apps.

#import "../utility.typ": encode as cbor-arg, plugin

/// A calendar.
/// - events: array of dictionaries with `summary` and `start` (datetime) and
///   optionally `end` (exclusive for dates), `description`, `location`, `url`,
///   `categories`, `status`, `rrule` (e.g. "FREQ=WEEKLY;COUNT=10"),
///   `alarm` (minutes before) and `uid`. Dates without a time are all-day events.
/// - name: calendar name.
/// - timezone: none (floating local times), "UTC", or an IANA name like "Europe/Berlin".
/// - stamp: creation time of the events (auto: today).
#let encode(events, name: none, timezone: none, stamp: auto, prodid: none) = plugin.ics_encode(cbor-arg((
  events: events,
  name: name,
  timezone: timezone,
  stamp: if stamp == auto { datetime.today() } else { stamp },
  prodid: prodid,
)))
