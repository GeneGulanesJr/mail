---
type: object
cluster: bridge
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: src/mail_view_model.rs
description: Mail list and sidebar projections built for the UI
---

# view-models

The projection layer: `mail_view_model.rs`, `sidebar_model.rs`, `mail_groups.rs` and `mail_work.rs` turn the engine's `MailMessage` / mailbox data in `InboxState` into the Slint row structs (`EmailRow`, `MailListEntry`, `SidebarRow`) and keep those models up to date.

## Why this shape

Slint lists are bound to a `VecModel` once, at startup. Replacing the whole model on every sync would reset scroll and selection and redraw every row, so each projection rebuilds a plain `Vec` of rows and then **reconciles** it into the existing model by key, touching only rows that changed. `mail_work` keeps paging and actions off the UI thread and drops stale results with a generation/epoch counter, so a slow load can't overwrite a newer view.

## Shape

- Mail list → models: `render_current` (`src/mail_view_model.rs:409`) reconciles `state.email_rows` and `state.mail_list_entries` by row id at `src/mail_view_model.rs:587`, `:593`; row equality `same_email_row` at `:1139`
- Background sync page applied: `apply_background_mail_page` at `src/mail_view_model.rs:106`; full refresh `refresh_from_source` at `:11`
- Generic reconcile helpers: `reconcile_model_rows` / `reconcile_model_rows_by` at `src/main.rs:340`, `:347`
- Conversation grouping and list projection: `project_mail_list` at `src/mail_groups.rs:112`
- Sidebar: `SidebarModel = RetainedModel<SidebarRow>` at `src/sidebar_model.rs:6`; `refresh_sidebar` at `:280`; batched splices in `src/retained_model.rs`
- The models live in `InboxState` (`email_rows` `src/main.rs:747`, `sidebar_rows` `:764`) and are handed to Slint once: `src/main.rs:2474`-`2478`
- `mail_work`: page loader + action worker registered at `src/mail_work.rs:301`; `enqueue` at `:882`; each operation maps to one `CoreMailSource` call at `:165`; drains `drain-navigation-updates` / `drain-action-updates`
- The row structs are defined in Slint, not Rust: `EmailRow` `ui/models.slint:182`, `MailListEntry` `:231`, `SidebarRow` `:161`

Citations: `src/mail_view_model.rs:409`, `src/mail_view_model.rs:587`, `src/main.rs:347`, `src/mail_work.rs:165`, `ui/models.slint:182`

## Connected to

- **owns:** the projection functions and `mail_work`'s generation/epoch state
- **owned-by:** [app-wiring](app-wiring.md) (`InboxState`, `mail_work::register` at `src/main.rs:2498`)
- **joins:** [ui/slint-models](../ui/slint-models.md) (the row structs it fills), [ui-dispatch](ui-dispatch.md) (results arrive through drains), [engine/core-models](../engine/core-models.md) (via `MailMessage`, `MailPage` in `src/mail.rs`)
- **looks-like-but-is-not:** `src/mail.rs` `MailMessage` / `MailPage` are UI-free app types from `CoreMailSource`; the projection here is the Slint-specific step after them

## If you change this

- **Hits:** adding or renaming a field on `EmailRow` / `SidebarRow` in `ui/models.slint` requires updating the projection that fills it and its `same_*` equality (or the row won't refresh); a new list layout that needs other data needs a new projection here
- **Does not hit:** paging, actions and undo in `mail_work` (UI-shape independent apart from the `drain-*` callbacks), or `CoreMailSource` queries. A redesign can keep those and rewrite only the row-building step

## Surfaces

| Surface | Role |
|---|---|
| Slint list views (`ui/views/mail-list-pane.slint`, sidebar) | read the models |
| `drain-*` callbacks | trigger re-projection |
| `InboxState` | source rows (`messages`, `mailboxes`, `labels`) |

## See

- Source: `src/mail_view_model.rs`
