---
type: object
cluster: ui
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: ui/app.slint
description: AppWindow, the one root Slint window every screen hangs off
---

# app-window

`AppWindow` in `ui/app.slint`: the main window and the only Rust↔UI surface for the main screen. Desktop also has `ComposerWindow` (same file) and `ReaderWindow` (`ui/reader-window.slint`) for pop-out windows, plus the separate tray (`ui/tray.slint`).

## Why this shape

Rust can only reach what the root component (or an exported global) exposes. So every callback and property the bridge needs is declared on `AppWindow`: 185 `callback` declarations and about 320 `property` declarations (grep counts of `ui/app.slint:1146`–`3553`). The views below take what they need from there. A redesign can redraw everything inside it, but that declared surface is the contract with `src/`.

## Shape

- Root: `ui/app.slint:1146`. Window title `@tr("Flectar Mail")`, font `"Google Sans Flex"` (`ui/app.slint:1153`), and a text size that follows the system's when it is zero.
- Callbacks start at `ui/app.slint:1167` (`select_email` …); Rust installs them as `app.on_<name>` (for example `src/settings_controller.rs:436`).
- Model inputs: `emails`, `mail_list_entries`, `sidebar_rows` (`ui/app.slint:1387`), filled from `src/main.rs:2474`.
- Top-level switch: `active_view` ("mail" / "calendar" / "settings"…, `ui/app.slint:1556`). Views mount at `MailView` `:2235`, `FunctionalCalendarView` `:2394`, `ContactsView` `:2465`, `FilesView` `:2571`, and `OnboardingView` when there's no mail `:3277`.
- Responsive breakpoint: the compact (phone) layout is used below 980 px of usable width (`ui/app.slint:1803`). The same file serves desktop and phones.
- The `ui-message` handler (`ui/app.slint:335`) turns each Rust message key into an explicit `@tr`, so the strings Rust shows stay in the translation catalog.
- Built by `build.rs:120` (`slint_build::compile_with_config("ui/app.slint")`), which bundles translations from `lang/`. Included into Rust at `src/main.rs:166`.

## Connected to

- **owns:** the view tree; [screens](screens.md) mount here.
- **owned-by:** none; [app-wiring](../bridge/app-wiring.md) creates it.
- **joins:** [slint-models](slint-models.md) for the row types; [design-system](design-system.md) and [theme](theme.md) for its look.
- **looks-like-but-is-not:** `ComposerWindow` / `ReaderWindow`. They have their own copies of the globals, which Rust keeps in step with the main window (see [theme-apply](../../processes/theme-apply.md)).

## If you change this

- **Hits:** renaming or removing a callback or property breaks its `on_*` / `set_*` caller in `src/` at compile time ([controllers](../bridge/controllers.md), [view-models](../bridge/view-models.md)). It also breaks the headless UI tests in `tests/`, which import `AppWindow`, `EmailRow` and the other row types and drive the window through accessibility (`tests/settings_screen.rs:5`). Rust-side status text only reaches the screen if its key is listed in `ui-message`; `scripts/check-ui-message-catalog.sh` enforces that.
- **Does not hit:** the engine (`crates/flectar-mail-core`). Nothing in the UI imports it, so a redesign never touches it directly.

## Surfaces

| Surface | Role |
|---|---|
| `src/main.rs`, `src/*_controller.rs` | write properties and models, answer callbacks |
| `tests/*.rs` | drive it headless through accessibility |
| translators | strings via `@tr`, extracted to `lang/flectar-mail.pot` |

## See

- Source: `ui/app.slint`
