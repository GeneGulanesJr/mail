---
type: process
status: verified
verified: 2026-12-08 @ 4624c3aa
consumes: [../objects/ui/theme.md]
produces: [../objects/ui/design-system.md]
---

# theme-apply

How a theme choice gets from saved settings, or from a click, onto every window.

## Input → Movement → Output

The input is the saved `Settings` (`theme`, `theme_preset`, `custom_theme`) or a choice in the theme editor. Rust writes `AppTheme` and `theme_mode`, Slint re-derives every token and sets `Palette.color-scheme`, and a change notification copies the look to the pop-out windows. The output is every window painted in the new theme, with the choice saved.

## Why this shape

Pop-out windows have their own globals, so without the `appearance-changed` hop they would keep the old theme. Saving goes through `CoreMailSource` so that Flectar Mail Sync can carry it to other devices.

## Steps

1. At startup, `apply_theme` maps the saved values onto the window and `AppTheme`, falling back to defaults for unknown values (`src/startup.rs:1079`). It is called at `src/startup.rs:1075`, and again after a sync at `src/sync_controller.rs:1206`.
2. In the editor, choosing a preset writes `AppTheme.preset` straight away (`ui/components/theme-editor.slint:526`); custom colours preview the same way (`:425`).
3. Mode: `theme-mode` changes, and `ui/app.slint:2101` sets `Palette.color-scheme`. `AppTheme.dark` and the derived tokens update.
4. Saving: the `save_theme` / `save_theme_preset` / `save_custom_theme` callbacks (`ui/app.slint:1225`) are handled at `src/settings_controller.rs:436`, `:531` and `:738`, which call `CoreMailSource::set_theme*` (`src/mail.rs:2196`, `:2206`, `:2304`). With no engine yet, the change only lasts the session.
5. Pop-outs: the `Appearance` struct changing fires `appearance-changed` (`ui/app.slint:2120`). Rust handles it at `src/main.rs:7016`, which calls `composer::appearance_changed` and `reader_window::appearance_changed`; they use `theme::copy_look` (`src/theme.rs:45`).

## If you change this

- **Hits:** any new theme property must be added to `apply_theme`, `copy_look`, the `Appearance` struct (`ui/app.slint:2109`) and the saved `CustomTheme`, or pop-outs and the next launch will lose it.
- **Does not hit:** the colours of email bodies (`MessageColors`).

## Surfaces

| Surface | Role |
|---|---|
| user | chooses in settings |
| Flectar Mail Sync | brings a remote change, which re-runs step 1 |

## See

- Objects: [theme](../objects/ui/theme.md), [design-system](../objects/ui/design-system.md), [app-window](../objects/ui/app-window.md)
- Source: `src/startup.rs`, `src/theme.rs`
