---
type: object
cluster: ui
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: ui/
description: The panes, pages and dialogs: ui/views, ui/dialogs and the feature pages in ui/*.slint
---

# screens

All the screens a user sees, in three places: whole panes in `ui/views/`, modal dialogs in `ui/dialogs/`, and feature pages, each with its own global, in the 42 top-level `ui/*.slint` files.

## Why this shape

Each feature page in `ui/*.slint` pairs a component with an `export global` (for example `Network` with `NetworkPage`, `ui/network.slint:21` and `:232`). The feature's Rust module installs itself against that global, as in `network::install` at `src/main.rs:7033`, without adding more to `AppWindow`. Mail, calendar, contacts and files are the main panes; settings is a full screen that replaces the one it was opened from (`tests/settings_screen.rs:1`).

## Shape

- Panes (`ui/views/`): `mail-view.slint`, `mail-list-pane.slint` (1,997 lines), `mail-reading-pane.slint` (2,747; `MailReadingPane` `:507`), `contacts-view.slint`, `files-view.slint`, `onboarding-view.slint`. The calendar pane is `ui/components/calendar.slint`.
- Dialogs (`ui/dialogs/`, 15): the biggest is `settings-dialog.slint` (5,749 lines; `SettingsDialog` `:416`). Others include compose, move, folder, import, OAuth setup and calendar event.
- Feature pages and their globals: `agent-access`, `ai`, `device-sync` (`SyncUi`, `SyncSettingsPage` `ui/device-sync.slint:557`), `network`, `translation`, `rules`, `read-receipts`, `folder-roles`, `folder-visibility`, `window-chrome`, `shortcuts`, and more.
- Pop-out windows: `ReaderWindow` (`ui/reader-window.slint:21`) and `ComposerWindow` (`ui/app.slint:1087`). Tray: `FlectarTray` (`ui/tray.slint:5`), compiled separately at `build.rs:108`.
- Phone layout: the compact navigation and pages live in the same files; [app-window](app-window.md) switches to them below 980 px.

## Connected to

- **owns:** layout and flow.
- **owned-by:** [app-window](app-window.md).
- **joins:** [components](components.md), [slint-models](slint-models.md), [controllers](../bridge/controllers.md), which install against the feature globals.
- **looks-like-but-is-not:** `ui/components/`. A pane like `calendar.slint` lives there, but the folder is meant for reusable parts.

## If you change this

- **Hits:** the feature global's property and callback names, used by its `src/<feature>.rs` installer. Every user-visible string must stay `@tr(...)`: changing or moving strings means running `scripts/update-translation-template.sh` and committing only `lang/flectar-mail.pot`, because Weblate owns `lang/*/LC_MESSAGES/` (`CONTRIBUTING.md`, Translations). Releases need complete `es` and `ru` (`scripts/check-translation-completeness.sh`). Keyboard navigation and focus order are tested in `tests/mail_keyboard_navigation.rs` and `tests/focus_visibility.rs`.
- **Does not hit:** the tokens in [design-system](design-system.md). Moving a screen around doesn't change a token.

## Surfaces

| Surface | Role |
|---|---|
| users | see them |
| `src/<feature>.rs` installers | drive the feature globals |
| `tests/*.rs` | interaction tests per screen |

## See

- Source: `ui/views/`, `ui/dialogs/`
