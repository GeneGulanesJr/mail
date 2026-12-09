---
type: object
cluster: bridge
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: src/main.rs
description: main.rs: builds Core, the window, and wires every callback
---

# app-wiring

`src/main.rs`'s `run()`: one ~6,600-line function that builds the Tokio runtime, the `AppWindow`, the shared `InboxState`, and registers almost every Slint callback as a closure.

## Why this shape

Slint callbacks are closures on the generated `AppWindow`, and they all need the same `Rc<RefCell<InboxState>>` plus the runtime handle, so they are registered where both exist: inside `run()`. Areas that grew large were moved into `register_*` functions in controller files (see [controllers](controllers.md)), but the mail list, reader and much of the shell are still inline. For a redesign this is the main cost: every callback and property name on `AppWindow` is referenced here by its generated `on_*` / `set_*` name.

## Shape

- `slint::include_modules!()` pulls in the generated `AppWindow` from `ui/app.slint`: `src/main.rs:166`; compiled by `build.rs:120`
- `run()` starts at `src/main.rs:1981` and runs to about `src/main.rs:8566`. A Tokio runtime with 2 worker threads is built at `src/main.rs:2003`
- Window created: `src/main.rs:2110` (`AppWindow::new` via the renderer-preference step)
- `InboxState`, the one shared app state (core handle, messages, Slint row models): `src/main.rs:733`; wrapped in `Rc<RefCell<_>>` at `src/main.rs:2479`
- Holds the engine through `CoreMailSource` (field `core`): `src/main.rs:734`; the adapter itself is `src/mail.rs:470` and has no Slint references
- Row models handed to Slint once and then mutated in place: `app.set_emails` / `set_mail_list_entries` at `src/main.rs:2474`
- ~115 `app.on_*` registrations in this file; `AppWindow` declares ~244 callbacks and ~241 properties (`ui/app.slint:1146` onward)
- Controller registration calls: `src/main.rs:2498` (mail_work), `:5758` (window), `:6995` (settings), `:7830` (OAuth), `:7832` (data), `:7846` (import), `:7849` (renderer input)
- Example inline callback: `app.on_message_action_for_email` at `src/main.rs:6660` → `perform_mail_list_action` (`src/main.rs:1238`)

Citations: `src/main.rs:166`, `src/main.rs:733`, `src/main.rs:1981`, `src/main.rs:2479`, `src/main.rs:6660`

## Connected to

- **owns:** `InboxState`, the per-area UI channels ([ui-dispatch](ui-dispatch.md)), all inline callbacks
- **owned-by:** `src/desktop.rs` (`fn main` → `run_desktop` → `run`); the mobile entry points call `run` too
- **joins:** [ui/app-window](../ui/app-window.md) (by generated names), [engine/core-facade](../engine/core-facade.md) (through `CoreMailSource`), [view-models](view-models.md), [controllers](controllers.md)
- **looks-like-but-is-not:** `src/lib.rs` is only `include!("main.rs")` (`src/lib.rs:4`), so every app module is declared in `main.rs`; `src/desktop.rs` is only the binary's `main`

## If you change this

- **Hits:** renaming or removing any callback/property in `ui/app.slint` breaks its `on_*` / `set_*` / `get_*` / `invoke_*` use here (compile error, which is good); moving a screen's callbacks into a component's own global changes which object the closure registers on
- **Does not hit:** the engine. `CoreMailSource` (`src/mail.rs`) and `flectar-mail-core` do not know Slint exists, so a new UI can keep them unchanged

## Surfaces

| Surface | Role |
|---|---|
| `ui/app.slint` (`AppWindow`) | its callbacks are answered here, its properties set here |
| controllers, `mail_work`, `startup` | registered from here with the shared state |
| tests (`src/*_tests.rs`) | build an `AppWindow` and call into this wiring |

## See

- Source: `src/main.rs`
