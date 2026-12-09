---
type: object
cluster: engine
universe: live
status: stub
entity: crates/flectar-mail-core/src/calendar/
description: Calendars (CalDAV, Google, Graph) and contacts (CardDAV)
---

# calendar-contacts

Calendars (CalDAV, Google, Microsoft) and contacts (CardDAV, Google), synced into the calendar database.

- Owns: `crates/flectar-mail-core/src/calendar/mod.rs:1`, `crates/flectar-mail-core/src/caldav/`, `crates/flectar-mail-core/src/carddav/`, `crates/flectar-mail-core/src/googlecal.rs`, `crates/flectar-mail-core/src/graphcal.rs`
- Redesign: calendar and contacts screens; layout is app-side in `src/calendar.rs` and `src/calendar_layout.rs`, data through [controllers](../bridge/controllers.md).
