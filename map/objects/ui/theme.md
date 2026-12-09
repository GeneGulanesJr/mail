---
type: object
cluster: ui
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: src/theme.rs
description: Light/dark mode, palette presets and custom colours, held in AppTheme and set from Rust
---

# theme

The app's appearance: a **mode** (system / light / dark), a **preset** (default / teal / green / purple / custom) and ten custom colours. They live in the `AppTheme` global (`ui/design-system.slint:156`) and are set from Rust (`src/startup.rs:1079`, `src/theme.rs`).

## Why this shape

Mode and palette are separate preferences, so any preset can follow the OS. Each preset is defined by only five foundation colours per scheme; every other token is derived from them in Slint, so adding a component never adds to the saved theme (`ui/design-system.slint:156`). Because Slint gives no other way to see which scheme the OS chose, `AppTheme.dark` is read off the background's lightness.

## Shape

- Mode → `Palette.color-scheme` (`ui/app.slint:2101`); "system" maps to `ColorScheme.unknown`.
- Preset colours are conditionals inside `AppTheme` (`ui/design-system.slint:156`). The theme editor previews by writing `AppTheme` directly (`ui/components/theme-editor.slint:425`, `:526`).
- How the settings are saved: `settings.theme` stores `carbon` / `snow` / `system` for dark / light / system (`src/mail.rs:2196`), `settings.theme_preset` (`src/mail.rs:2206`) and `custom_theme` hex strings (`src/mail.rs:2304`).
- Rust helpers: strict `#RRGGBB` parsing (`src/theme.rs:7`); `copy_look` keeps pop-out windows in step (`src/theme.rs:45`).
- Contrast is tested: every preset meets WCAG AA in both schemes (`src/theme.rs`, test `preset_core_colors_meet_wcag_aa_in_both_schemes`).
- Synced across devices by Flectar Mail Sync, which re-applies it (`src/sync_controller.rs:1206`).

## Connected to

- **owns:** appearance state.
- **owned-by:** settings, saved through `CoreMailSource` (`src/mail.rs:500`).
- **joins:** [design-system](design-system.md); [device-sync](../engine/device-sync.md), which carries the theme preferences.
- **looks-like-but-is-not:** `MessageColors`, the message-appearance setting for email bodies, which has its own setting.

## If you change this

- **Hits:** adding a preset means touching the conditionals in `AppTheme`, the allow-lists at `src/startup.rs:1090` and `src/mail.rs:2206`, the preset cards in `ui/components/theme-editor.slint:621`, and the WCAG test. Renaming an `AppTheme` property breaks `apply_theme` and `copy_look`. Changing the saved names (`carbon`/`snow`) breaks existing users' settings and synced devices.
- **Does not hit:** the email renderer's dark mode, which follows `MessageColors` and the renderer's own colour scheme (`src/renderer.rs:477`).

## Surfaces

| Surface | Role |
|---|---|
| theme editor (`ui/components/theme-editor.slint`) | previews and saves |
| `src/settings_controller.rs` | saves (`:436`, `:531`, `:738`) |
| `src/startup.rs`, `src/sync_controller.rs` | apply |

## See

- Source: `src/theme.rs`, `ui/design-system.slint`
- Process: [theme-apply](../../processes/theme-apply.md)
