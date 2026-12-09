---
type: process
status: verified
verified: 2026-12-08 @ 4624c3aa
description: A user action in Slint reaches Core and comes back (example - archive a row)
consumes: [../objects/ui/app-window.md, ../objects/bridge/app-wiring.md, ../objects/bridge/view-models.md, ../objects/engine/core-facade.md]
produces: [../objects/bridge/ui-dispatch.md, ../objects/ui/slint-models.md]
---

# ui-action-to-core

A Slint callback fires, the bridge turns it into a queued Core action off the UI thread, and the result returns through a drain callback that refreshes the list models. Traced example: **archiving one row from the mail list**.

## Input → Movement → Output

Input: the user picks Archive on a mail-list row (`id`, `"archive"`). Movement: Slint callback → `run()` closure → `mail_work` action worker → `CoreMailSource` → `Core::perform_action`. Output: the action is queued in the engine, and the row disappears from the reconciled `email_rows` model.

## Why this shape

The UI thread never awaits Core. A direct `block_on` here would freeze the window on a slow database or a 10,000-message selection, so actions go through a bounded worker queue (8 deep), and IDs stay `pending` so a double-click can't queue the same message twice.

## Steps

1. The row emits `message_action_for_email(id, action)`: declared in `ui/views/mail-list-pane.slint:523`, forwarded by `MailView` (`ui/views/mail-view.slint:157`) to `AppWindow`.
2. `AppWindow` handles it at `ui/app.slint:2355`: `delete_permanently` asks for confirmation first, everything else calls the root callback declared at `ui/app.slint:1197`.
3. Rust closure `app.on_message_action_for_email`: `src/main.rs:6660` → `perform_mail_list_action` at `src/main.rs:1238`. It expands to the checked selection, builds a `MailTarget` per row, and skips local-mail rows for archive and spam.
4. `mail_work::enqueue` at `src/mail_work.rs:882` → `enqueue_request`: rejects empty selections and more than 10,000 rows, then sends an `ActionRequest` to the worker created in `register` (`src/mail_work.rs:301`).
5. The worker runs `Operation::perform` at `src/mail_work.rs:165` → `CoreMailSource::perform_message_action` at `src/mail.rs:2735` (parses `ActionKind`) → `Core::perform_action` at `crates/flectar-mail-core/src/lib.rs:6139`.
6. The result goes back through a `UiSender` (see [ui-dispatch](../objects/bridge/ui-dispatch.md)) to `drain-action-updates` (`ui/app.slint:1371`), handled at `src/mail_work.rs:473`: it clears `pending`, then calls `refresh_rows_only` (`src/mail_view_model.rs:1409`) and `refresh_from_source`, which reconcile the row models.
7. The drain ends with `invoke_drain_core_updates()`, so the engine events the action caused are handled in one batch ([core-update-to-ui](core-update-to-ui.md)).

## If you change this

- **Hits:** renaming `message_action_for_email` or the action strings (`"archive"`, `"trash"`…) breaks steps 2-5; a new row design that emits a different callback needs a new `on_*` closure that still ends in `mail_work::enqueue`
- **Does not hit:** what archive does on the server (engine action queue, `crates/flectar-mail-core/src/queue/`); undo and the "Trash cancels scheduled sends" question stay inside `mail_work`

## Surfaces

| Surface | Role |
|---|---|
| mail list row (Slint) | emits |
| `src/main.rs`, `mail_work` | route and queue |
| `flectar-mail-core` | performs |

## See

- Objects: [app-wiring](../objects/bridge/app-wiring.md), [view-models](../objects/bridge/view-models.md), [core-facade](../objects/engine/core-facade.md)
- Source: `src/mail_work.rs`
