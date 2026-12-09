---
type: object
cluster: ui
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: ui/design-system.slint
description: Design tokens (sizes, corners, motion, icon palettes, theme colours) as Slint globals
---

# design-system

`ui/design-system.slint`: the token globals every control reads, written up in `docs/design-system.md`. Typography lives beside it in `ui/typography.slint` (`TypeScale`, `InterfaceText`).

## Why this shape

Views choose a control and a variant, never their own colours, corners or heights (`docs/design-system.md`, "Don't"). That one rule is what makes a reskin cheap: change the tokens and every screen follows. The values are modelled on shadcn/ui `new-york-v4`.

## Shape

- `LayoutMetrics` (`ui/design-system.slint:6`): rail, sidebar and list-pane widths, the 44 px touch target, control heights. Corners derive from `corner-base` (`:60`), which follows the user's choice of default, square or round (`src/corners.rs`).
- `MotionSettings` (`:83`): `enabled` (off for tests and screenshots); `reduced` combines the Reduce motion setting with the system's preference; `movement` is what views check before animating.
- Icon palettes `MailIconPalette` / `FileIconPalette` / `SettingsIconPalette` / `ServiceIconPalette` (`:98`–`:148`): fixed per action and the same in every theme.
- `AppTheme` (`:156`): see [theme](theme.md).
- `ThemeUtilities` (`:321`): WCAG contrast maths in Slint; hex parsing is a Rust callback.
- Guarded by `scripts/check-design-corners.py`, which fails when a file gains a fixed-pixel `border-radius` beyond the allowance in `scripts/design-corners-baseline.json`, and by `tests/design_gallery.rs`, which builds `docs/design-system/gallery.slint` from the real controls.

## Connected to

- **owns:** the tokens.
- **owned-by:** none.
- **joins:** [components](components.md), which consume it; [theme](theme.md), which sets `AppTheme` from Rust.
- **looks-like-but-is-not:** Slint's `std-widgets` `Palette`. The app sets only `Palette.color-scheme`; its colours come from `AppTheme`.

## If you change this

- **Hits:** every component and view at once, which is the point. `theme.rs::copy_look` and `startup::apply_theme` set `AppTheme`, `LayoutMetrics.corners` and `MotionSettings` by name, so renaming those properties breaks them (`src/theme.rs:45`). The design-corners check and the gallery test fail on drift.
- **Does not hit:** how email bodies look. That follows the separate message-appearance setting (`MessageColors`) and the email renderer ([email-renderer](../engine/email-renderer.md)).

## Surfaces

| Surface | Role |
|---|---|
| `ui/components/`, `ui/views/` | read |
| `src/theme.rs`, `src/startup.rs`, `src/corners.rs` | write `AppTheme` / `LayoutMetrics` / `MotionSettings` |
| `docs/design-system.md` | the rules in prose |

## See

- Source: `ui/design-system.slint`
- As-built: `docs/design-system.md`
