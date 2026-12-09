---
type: object
cluster: ui
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: ui/components/
description: The 62 shared controls and composites (button, select, sidebar, tabs, composer parts)
---

# components

`ui/components/`: 62 `.slint` files, about 20k lines. Basic controls (`controls.slint`, `button.slint`, `select.slint`) plus larger composites (sidebar, tabs, composer, calendar, workspace layout).

## Why this shape

Every view builds from the house controls so that focus ring, sizes and theme stay consistent everywhere. They replace Slint's `std-widgets` controls, which draw in Slint's own style, and Slint's `ContextMenuArea`/`Menu`, which are native on Windows and macOS and don't scroll (`docs/design-system.md`, "Don't").

## Shape

- Basic controls in `ui/components/controls.slint`: `TextEdit` `:9`, `Switch` `:111`, `CheckBox` `:279`, `RadioButton` `:370`, `IconButton` `:425`, `LineEdit` `:597`, `TextLink` `:753`, `ToolbarIconButton` `:815`. `Button` is at `ui/components/button.slint:11` and `Select` at `ui/components/select.slint:15`.
- Focus: `focus-ring.slint` and `focus-visible-scope.slint` give every control the same keyboard focus ring (`ACCESSIBILITY.md`).
- The largest composites: `composer-actions.slint` (1,820 lines), `email-composer.slint` (1,521), `calendar.slint` (1,326), `sidebar.slint` (897).
- Layout frame: `workspace-layout.slint`, `workspace-navigation.slint` (`ProductRail`, `CompactProductNav`, `TabsUi`).
- Icons: `ui/icons/lucide/` (outline and filled) plus `ui/icons/brand/`, which holds provider logos and `flectar-mail.svg`.
- Build rule: no shadow, opacity, `visible` or animated colour on a control's root. Slint would then copy the whole control into every place it's used; that grew the generated UI by a quarter and ran the release build out of memory (`docs/design-system.md`, "Don't").

## Connected to

- **owns:** the controls.
- **owned-by:** [screens](screens.md) and [app-window](app-window.md), which place them.
- **joins:** [design-system](design-system.md) (tokens); `ComposerUi` (`ui/components/composer-ui.slint:10`), a global the composer's Rust side drives.
- **looks-like-but-is-not:** `ui/views/`, which holds whole panes, not reusable controls.

## If you change this

- **Hits:** every view that uses the control. Its `accessible-*` roles and labels: there are 855 `accessible-` uses across 75 files, and `tests/` finds controls by role and label. `tests/design_gallery.rs`. Components that expose a callback or global the Rust side uses (`ComposerUi`, `TabsUi`) break their Rust handlers if renamed.
- **Does not hit:** the row data. Row structs live in [slint-models](slint-models.md), so changing how a row looks doesn't change its model.

## Surfaces

| Surface | Role |
|---|---|
| `ui/views/`, `ui/dialogs/`, `ui/app.slint` | use |
| `tests/*.rs` | find by accessible role and label |
| `docs/design-system/gallery.slint` | shows every control |

## See

- Source: `ui/components/`
