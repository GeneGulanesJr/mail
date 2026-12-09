---
type: object
cluster: ui
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: ui/models.slint
description: Structs, enums and globals the Rust side fills for the UI (EmailRow, SidebarRow, MailboxRow…)
---

# slint-models

`ui/models.slint`: the shared data types (51 exported structs, enums and globals) that Rust builds and the views display. Feature screens also declare their own small global next to their page (`AgentAccess`, `Network`, `Translation`, `SyncUi`…; about 50 globals across `ui/*.slint`).

## Why this shape

The types live outside `app.slint` so feature components can use them without depending on the main window (`ui/models.slint:1`). The rows are already formatted for display (initials, time strings, avatar tone), so Slint never does date maths or byte maths. The Slint types are not the engine's types: the [bridge](../bridge/view-models.md) maps one to the other.

## Shape

- `LocalizedMessage` (`ui/models.slint:5`): a Rust message key plus up to three arguments, translated by `ui-message` in [app-window](app-window.md).
- `EmailRow` (`ui/models.slint:182`): one list row, already formatted for display (sender, initials, `avatar_tone`, favicon, flags, labels, `verification_code_spelled` for screen readers, `selected`/`checked`).
- `MailListEntry` (`:231`): headers and rows share one virtualised `ListView`.
- `MailboxRow` / `MailboxRole` (`:70`–`:81`), `SidebarRow` (`:161`), `MessageDetails` (`:285`), `AccountStatus` (`:45`).
- Globals Rust drives: `MailListNavigation` (`:253`), `OpenMessages` (`:333`), `EmailReader` (`:702`), `MailAttachments` (`:760`), `MailDragApi` (`:26`).
- Filled with `ModelRc`/`VecModel` (for example `src/main.rs:2474`). After a change Rust bumps `mail_list_revision` (`src/mail_view_model.rs:228`).

## Connected to

- **owns:** the shapes the UI receives.
- **owned-by:** none.
- **joins:** [view-models](../bridge/view-models.md), which build them from [core-models](../engine/core-models.md).
- **looks-like-but-is-not:** `flectar_mail_core::models` (`MessageSummary`, `Label`). Those are the engine's types, and a field added there does not show up here.

## If you change this

- **Hits:** adding, renaming or removing a field breaks every Rust constructor of that struct (`src/mail_view_model.rs`, `src/sidebar_model.rs`, `src/main.rs`) and the tests in `tests/` that build rows. Data a new screen needs has to be added here and in the bridge.
- **Does not hit:** the database or the sync engine. Data the engine doesn't already supply means extending [core-facade](../engine/core-facade.md), which is a separate change.

## Surfaces

| Surface | Role |
|---|---|
| `src/mail_view_model.rs`, `src/sidebar_model.rs`, `src/main.rs` | write |
| `ui/views/`, `ui/components/` | read |

## See

- Source: `ui/models.slint`
