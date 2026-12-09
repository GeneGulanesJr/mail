---
type: object
cluster: bridge
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: src/ui_dispatch.rs
description: Coalesced worker-thread → UI-thread update queue
---

# ui-dispatch

`src/ui_dispatch.rs`: the one way background work hands results back to Slint's UI thread: a bounded channel plus a coalescing "wake" that invokes an `AppWindow` drain callback.

## Why this shape

Slint models may only be touched on the UI thread, while Core work runs on Tokio workers. Sending each result with its own `invoke_from_event_loop` would flood the event loop and keep unlimited models in memory if the window is suspended. So results go into a channel capped at 16 items, and at most one wake is pending at a time; the drain callback then empties the channel in one pass.

## Shape

- `UI_UPDATE_QUEUE_CAPACITY = 16`, `bounded_ui_channel()`: `src/ui_dispatch.rs:10`, `:16`
- `UiWake { app, pending, invoke }`: `invoke` is a `fn(&AppWindow)` that calls a Slint drain callback, e.g. `app.invoke_drain_mail_list_updates()`: `src/ui_dispatch.rs:21`
- `wake()` skips if a wake is already pending, else `slint::invoke_from_event_loop`; the flag is cleared before the drain so a racing producer schedules one more pass: `src/ui_dispatch.rs:36`, `:46`
- `UiSender<T>::send` = channel send, then `wake()`: `src/ui_dispatch.rs:58`, `:77`
- `enqueue_once` dedupes UI-triggered work by ID and releases the ID if the queue is full: `src/ui_dispatch.rs:86`
- Every drain point is a Slint callback declared on `AppWindow`, e.g. `callback drain-core-updates()` / `drain-mail-list-updates()`: `ui/app.slint:1364`
- About 59 `UiSender::new` / `UiWake::new` sites across `src/` (main, mail_work, startup, tabs, composer, account and data controllers)

Citations: `src/ui_dispatch.rs:16`, `src/ui_dispatch.rs:36`, `src/ui_dispatch.rs:77`, `ui/app.slint:1364`

## Connected to

- **owns:** nothing stateful beyond the pending flag
- **owned-by:** every bridge module that spawns Core work
- **joins:** [app-wiring](app-wiring.md) (creates the channels), [view-models](view-models.md) (what the drains run), [ui/app-window](../ui/app-window.md) (the `drain-*` callbacks)
- **looks-like-but-is-not:** Core's own event bus (`flectar_mail_core::events::CoreEvent`, a Tokio broadcast) is the engine-side signal; `startup::spawn_core_event_listener` turns it into a `PendingCoreUpdates` batch plus one wake through this module

## If you change this

- **Hits:** a redesign that drops an `AppWindow` `drain-*` callback must still give each `UiWake` something to invoke; moving drains to a Slint `global` means changing the `invoke` fns
- **Does not hit:** the engine or `CoreMailSource`; this module is UI-agnostic apart from `AppWindow` in the type of `invoke` and can be kept unchanged under a new UI

## Surfaces

| Surface | Role |
|---|---|
| Tokio tasks in the bridge | send results |
| `AppWindow` `drain-*` callbacks | read and apply them on the UI thread |

## See

- Source: `src/ui_dispatch.rs`
