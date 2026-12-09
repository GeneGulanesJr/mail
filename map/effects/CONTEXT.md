# effects: open these cards before a change

A catalog, not a waterfall: each card's **If you change this** holds the detail. If this index and a card disagree, fix the card.

| If you are changing | Open first | Then |
|---|---|---|
| how a screen looks (layout, spacing, controls) | [screens](../objects/ui/screens.md), [components](../objects/ui/components.md) | [design-system](../objects/ui/design-system.md) |
| a design token, corner, colour or motion value | [design-system](../objects/ui/design-system.md) | [theme](../objects/ui/theme.md), [theme-apply](../processes/theme-apply.md) |
| adding or renaming a theme preset / property | [theme](../objects/ui/theme.md) | [theme-apply](../processes/theme-apply.md) |
| a callback or property on the main window | [app-window](../objects/ui/app-window.md) | [app-wiring](../objects/bridge/app-wiring.md), [controllers](../objects/bridge/controllers.md) |
| what a row or list shows (fields on `EmailRow`, `SidebarRow`) | [slint-models](../objects/ui/slint-models.md) | [view-models](../objects/bridge/view-models.md) |
| what a button does (archive, delete, settings save) | [ui-action-to-core](../processes/ui-action-to-core.md) | [controllers](../objects/bridge/controllers.md) |
| when new mail / sync results appear on screen | [core-update-to-ui](../processes/core-update-to-ui.md) | [ui-dispatch](../objects/bridge/ui-dispatch.md) |
| data a new screen needs that the engine doesn't give | [core-facade](../objects/engine/core-facade.md) | [core-models](../objects/engine/core-models.md) |
| the reader pane around an email body | [screens](../objects/ui/screens.md) | not [email-renderer](../objects/engine/email-renderer.md): the body is a picture |
| how an email body itself renders | [email-renderer](../objects/engine/email-renderer.md) | [render-patches](../objects/vendored/render-patches.md) |
| the Slint version | [slint-patches](../objects/vendored/slint-patches.md) | [render-patches](../objects/vendored/render-patches.md) (fontique) |
| the app name, icon or logo | [brand-assets](../objects/fork-identity/brand-assets.md) | [screens](../objects/ui/screens.md) (strings stay `@tr`) |
| `com.flectar.mail`, data folders, keyring, OAuth IDs, Sync server | [app-identifiers](../objects/fork-identity/app-identifiers.md) | [core-facade](../objects/engine/core-facade.md) |

## What points in from outside (not visible from inside the tree)

Nothing outside the repo is known to reference it yet. Add each one here as it appears: CI on your fork (`.github/workflows/`: 7 workflows; `ohos.yml` needs a self-hosted OHOS runner, and the store/publish workflows (`google-play*.yml`, `publish-rpm-repository.yml`) expect Flectar's signing setup), OAuth app registrations (redirect URIs), store listings, a Sync server, update-check releases (`src/updates.rs` reads `flectar/mail` releases).
