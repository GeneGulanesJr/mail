---
type: object
cluster: bridge
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: src/
description: Per-area controllers translating UI callbacks into Core calls
---

# controllers

The ten `src/*_controller.rs` files (~12,500 lines): each registers the `AppWindow` callbacks for one area and turns them into `CoreMailSource` calls. They are pieces split out of [app-wiring](app-wiring.md), not a separate layer.

## Why this shape

`main.rs` grew too large, so areas with their own lifecycle were moved out. Each keeps the same signature as the inline code, `(app: &AppWindow, state: &Rc<RefCell<InboxState>>, runtime)`, so a controller is still bound to the `AppWindow` callback names of the screens it serves. The domain decisions sit underneath, in `CoreMailSource` and the engine. That makes these files mostly glue that a redesign rewrites or renames along with its screens.

## Shape

| File | Registers / owns | Entry |
|---|---|---|
| `settings_controller.rs` | settings preferences, updates, OAuth settings (53 `on_*`) | `src/settings_controller.rs:114`, `:56`, `:1565` |
| `sync_controller.rs` | Flectar Mail Sync page and dialogs (`SyncController`) | `src/sync_controller.rs:44`, `register` `:67` |
| `data_controller.rs` | account config transfer, DB export, local-data reset | `src/data_controller.rs:1299` |
| `import_controller.rs` | import from other mail apps, backups, mbox files | `src/import_controller.rs:872` |
| `window_controller.rs` | window close behaviour, tray, background release | `src/window_controller.rs:444` |
| `renderer_input_controller.rs` | links, selection, reader controls in the email renderer | `src/renderer_input_controller.rs:79` |
| `files_controller.rs` | the Files view, one serialized async session | `src/files_controller.rs:36` |
| `attachment_controller.rs` | attachment list and preview dialog | `src/attachment_controller.rs:396` |
| `account_controller.rs` | account rows projection and host helpers (no `register`; used via `use account_controller::*` at `src/main.rs:172`) | `src/account_controller.rs` |
| `compose_controller.rs` | compose projection helpers; `perform_selected_action` | `src/compose_controller.rs:310` |

- Two call styles to Core: **async** (spawn on the runtime, answer through a [ui-dispatch](ui-dispatch.md) channel), and **blocking** `runtime.block_on(core…)` on the UI thread. Example of the latter: `src/settings_controller.rs:132`. `block_on` counts: settings 46, data 12, window 3, import 2, plus 15 in `main.rs`
- Called from `run()`: `src/main.rs:2500` (files), `:2508` (attachments), `:3895` (sync), `:5758` (window), `:6995`-`:6996` (settings), `:7830`-`:7849` (OAuth, data, import, renderer input)

Citations: `src/settings_controller.rs:114`, `src/settings_controller.rs:132`, `src/sync_controller.rs:67`, `src/main.rs:6995`

## Connected to

- **owns:** the callbacks of their area; `SyncController` state
- **owned-by:** [app-wiring](app-wiring.md) (`run()` calls each register)
- **joins:** [engine/core-facade](../engine/core-facade.md) through `CoreMailSource` (`src/mail.rs:470`); [ui/screens](../ui/screens.md) by callback names; [ui-dispatch](ui-dispatch.md) for async results
- **looks-like-but-is-not:** `mail_work.rs` is the mail-list action/paging worker and behaves like a controller, but is documented under [view-models](view-models.md); `compose_controller.rs` is helpers, not the composer itself (`src/composer.rs`)

## If you change this

- **Hits:** renaming or moving a screen's callbacks (in `ui/`) breaks its controller; a redesign that adds settings screens needs new `on_*` closures here; replacing `block_on` calls with async ones changes when the UI sees the result
- **Does not hit:** what an action means. Archive, notification settings and import rules live in `CoreMailSource` / `flectar-mail-core`; the controller only forwards

## Surfaces

| Surface | Role |
|---|---|
| `AppWindow` callbacks of each area | answered here |
| `CoreMailSource` | called |
| `InboxState` | read, sometimes written |

## See

- Source: `src/settings_controller.rs` (largest, typical pattern)
