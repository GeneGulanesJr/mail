---
type: process
status: verified
verified: 2026-12-08 @ 4624c3aa
description: An engine change reaches the Slint models (example - new mail from a sync refreshes the list)
consumes: [../objects/engine/core-facade.md, ../objects/bridge/ui-dispatch.md, ../objects/bridge/view-models.md]
produces: [../objects/ui/slint-models.md]
---

# core-update-to-ui

The engine announces a change on its event bus, the bridge collects events into one pending batch, wakes the UI thread once, reloads the visible page off-thread, and reconciles the result into the Slint models. Traced example: **a sync stores new mail and the open mailbox list updates**.

## Input → Movement → Output

Input: `CoreEvent::MailUpdated { thread_ids }` on Core's broadcast bus. Movement: event listener → `PendingCoreUpdates` → `drain-core-updates` → `CoreMailSource::load_page` on a Tokio task → `drain-mail-list-updates`. Output: `email_rows` / `mail_list_entries` reconciled by id, so only changed rows redraw.

## Why this shape

A sync emits many events quickly. Reloading per event would hammer the database and the UI. So events are merged into one `PendingCoreUpdates` struct, the UI is woken at most once, and the list refresh waits while a user-started load or action is still running, so it can't overwrite a newer view.

## Steps

1. Core emits `CoreEvent::MailUpdated` (enum at `crates/flectar-mail-core/src/events.rs:58`, variant `:65`); `CoreMailSource::subscribe_events` (`src/mail.rs:1812`) hands out the broadcast receiver.
2. `spawn_core_event_listener` (`src/startup.rs:780`, started at `src/main.rs:5258`) records thread IDs into `PendingCoreUpdates` (`src/startup.rs:625`) at `src/startup.rs:817`, then wakes `drain-core-updates` (wake built at `src/main.rs:3894`).
3. `app.on_drain_core_updates` (`src/main.rs:4572`) takes the batch and marks a list refresh. It runs only if the mail view is active and `mail_work` has no action or navigation load pending.
4. It spawns `core.load_page(scope, query, start, limit)` on the runtime and sends a `MailListUpdate` (`src/main.rs:494`) through the mail-list `UiSender` (built at `src/main.rs:3999`).
5. `app.on_drain_mail_list_updates` (`src/main.rs:4383`) drops results for an old scope, query or generation, then calls `apply_background_mail_page` (`src/mail_view_model.rs:106`).
6. The projection reconciles rows into the existing models (`src/mail_view_model.rs:587`, `:593`), and the Slint list redraws only what changed.

## If you change this

- **Hits:** a redesign that shows mail outside the `"mail"` view (step 3 checks `get_active_view() == "mail"`) needs that guard widened; a new list needs its own projection in step 6
- **Does not hit:** the event bus or sync itself (engine); account sync-state badges and calendar refreshes ride the same batch (`PendingCoreUpdates` fields) but take other branches of the drain

## Surfaces

| Surface | Role |
|---|---|
| `flectar-mail-core` event bus | emits |
| `src/startup.rs`, `src/main.rs` | batch, gate, reload |
| Slint mail list | redraws |

## See

- Objects: [ui-dispatch](../objects/bridge/ui-dispatch.md), [view-models](../objects/bridge/view-models.md), [core-facade](../objects/engine/core-facade.md)
- Source: `src/startup.rs`
