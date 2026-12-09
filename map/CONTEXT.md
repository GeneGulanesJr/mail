# map/CONTEXT: how to walk it

Mapped at commit `4624c3aa` of upstream `flectar/mail` (2026-12-08).

## The redesign boundary

```
ui/*.slint  ──callbacks──▶  src/ (bridge)  ──calls──▶  crates/flectar-mail-core (engine)
   ▲                          │
   └──── ui-dispatch ◀────────┘   worker threads push models back to the UI thread
```

- **ui** (`ui/`, `src/theme.rs`): what the redesign rewrites.
- **bridge** (`src/`): the app shell that fills Slint models and answers callbacks. A redesign that changes a screen's data or callbacks changes this layer too.
- **engine** (`crates/flectar-mail-core`): keep. The UI never imports it directly; only `src/` does.

## Universes

| Universe | Meaning |
|---|---|
| live | in force; build against it |
| leftover | still present, not the main path |
| ghost | named but not wired; never build against it |

## Name collisions

- **renderer**: the *email-body* renderer (`src/renderer.rs`, Blitz/Vello) vs Slint's *UI* renderer (software / femtovg-wgpu / skia, chosen in `Cargo.toml` features). Different things.
- **agents**: `src/agents/` is the app's agent-access feature for outside AI agents; `.agents/skills/slint/` is a developer skill for writing Slint.
- **Sync**: "Flectar Mail Sync" = `device_sync` (settings across devices); mail sync = `sync/` (mail from the provider).
- **Core**: `flectar_mail_core::Core` is the engine facade; `CoreMailSource` (`src/mail.rs:470`) is the app's handle on it, with no Slint in it.
- **workspace**: the UI's pane layout (`ui/components/workspace-*.slint`) vs the Cargo workspace.

## Fork obligations

`TRADEMARKS.md` (Modified distributions and forks): a distributed fork needs a new name, its own brand assets, and new app identifiers, and must say it is derived from Flectar Mail. The code stays AGPL-3.0-only (`LICENSE`). See the fork-identity cluster.
