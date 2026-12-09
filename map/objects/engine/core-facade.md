---
type: object
cluster: engine
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: crates/flectar-mail-core/src/lib.rs
description: Core: the engine's single public entry point (~213 methods)
---

# core-facade

`Core` (`flectar_mail_core::Core`) is the engine's one handle: the app holds a clone of it and asks it for everything. In the app it sits inside `CoreMailSource` (`src/mail.rs:470`).

## Why this shape

One cloneable struct of `Arc`s (`crates/flectar-mail-core/src/lib.rs:1027`) means every UI thread, worker and platform shell shares one sync engine and three databases, with no second instance racing the first. Mail, calendar and files have separate SQLite stores so a mailbox backfill cannot block the calendar UI (`lib.rs:1031`).

## Shape

- Fields: `db`, `calendar_db`, `files_db` are `pub` (`lib.rs:1030-1035`); `bus: EventBus` is `pub` (`lib.rs:1037`); account sync workers live in `handles` (`lib.rs:1042`).
- Methods: 213 `pub fn` in the main `impl Core` (`lib.rs:1094`–`13066`), plus `impl Core` blocks in ~20 other modules (e.g. `agents.rs:18`, `device_sync/mod.rs:481`, `signatures.rs:392`, `translate/mod.rs:469`).

| Family | Representative |
|---|---|
| start-up | `start` `lib.rs:1096`, `start_mail_ui_with_platform` `lib.rs:1131`, `notify_ui_ready` `lib.rs:3042` |
| accounts | `list_accounts` `lib.rs:1777`, `add_account_password` `lib.rs:2653`, `start_oauth` `lib.rs:3119`, `remove_account` `lib.rs:3817` |
| folders & labels | `list_folders` `lib.rs:5536`, `create_folder` `lib.rs:5573`, `list_labels` `lib.rs:11672` |
| mail read | `list_threads` `lib.rs:4218`, `get_thread` `lib.rs:4475`, `get_body` `lib.rs:4560`, `get_attachment` `lib.rs:8085` |
| actions | `perform_action` `lib.rs:6139`, `undo_last` `lib.rs:6448`, `mark_all_read` `lib.rs:6083` |
| compose & send | `save_draft` `lib.rs:7044`, `queue_send` `lib.rs:7780`, `cancel_send` `lib.rs:6540`, `scheduled_sends` `lib.rs:6763` |
| rules & blocking | `save_mail_rule` `lib.rs:5102`, `block_sender` `lib.rs:5020` |
| contacts | `list_contacts` `lib.rs:8243`, `connect_carddav` `lib.rs:8523` |
| calendar | `list_events` `lib.rs:8770`, `create_event` `lib.rs:8855`, `connect_caldav` `lib.rs:9944` |
| search | `search` `lib.rs:11047`, `search_server` `lib.rs:11149` |
| AI | `ai_summarize` `lib.rs:10823`, `ai_draft` `lib.rs:10877`, `ai_ask` `lib.rs:11403` |
| settings & profiles | `get_settings` `lib.rs:12261`, `update_settings` `lib.rs:12277`, `save_mail_profile` `lib.rs:12373` |
| sync control | `sync_accounts` `lib.rs:4160`, `get_sync_status` `lib.rs:4209`, `calendar_sync_now` `lib.rs:10529` |
| notifications & badges | `dispatch_notifications` `lib.rs:12868`, `unread_badge` `lib.rs:12233` |

**Getting updates out:** requests are `async` calls; everything that changes on its own (new mail, sync progress, account state, calendar, settings, AI streaming deltas) arrives as a `CoreEvent` on a `tokio::sync::broadcast` channel (`crates/flectar-mail-core/src/events.rs:58`, `events.rs:186`, capacity 1024 at `events.rs:179`). Subscribers call `core.bus.subscribe()` (`events.rs:212`, e.g. `src/mail.rs:1813`) and must handle `RecvError::Lagged` by reloading (`src/startup.rs:948`). The bridge then moves results onto the Slint thread through [ui-dispatch](../bridge/ui-dispatch.md).

## Connected to

- **owns:** [mail-database](mail-database.md), [sync-engine](sync-engine.md) workers, [action-queue](action-queue.md), [calendar-contacts](calendar-contacts.md) tasks, [device-sync](device-sync.md) service
- **owned-by:** `CoreMailSource` in [app-wiring](../bridge/app-wiring.md) (`src/mail.rs:663` starts it)
- **joins:** [core-models](core-models.md): every argument and return type
- **looks-like-but-is-not:** `CoreMailSource` (`src/mail.rs:470`) is the app's wrapper, not the engine; `flectar_mail_core::agents` is engine helpers for [agent-access](agent-access.md), whose server lives in `src/agents/`

## If you change this

- **Hits:** every caller in `src/` (controllers, `mail.rs`, `mail_work.rs`, `notifications.rs`, `agents/server.rs`), the Android/iOS/OHOS shells that start it, and the core's own tests inside `lib.rs`.
- **Does not hit:** `ui/*.slint`: the UI never imports the engine. A redesign that only changes screens should not need a `Core` change; if it does, add a method, don't reshape existing ones.

Note: the bridge reaches past the facade into `core.db` directly in three places (`src/mail.rs:6456`, `src/mail_work.rs:1454`, `src/mail_work.rs:1525`). A schema change can break those even though `Core`'s signature is unchanged.

## Surfaces

| Surface | Role |
|---|---|
| `src/` bridge | calls methods, subscribes to `bus` |
| platform shells (`platform/android`, `platform/ios`, `platform/ohos`) | start it |
| `src/agents/server.rs` | calls it on behalf of outside agents |

## See

- Source: `crates/flectar-mail-core/src/lib.rs`, `crates/flectar-mail-core/src/events.rs`
