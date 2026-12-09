---
type: object
cluster: vendored
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: patches/
description: Patched jmap-client, smithay-clipboard, spellbook
---

# other-patches

Three non-UI libraries copied in with our own patches: the JMAP client, the Wayland clipboard, and the Hunspell spell checker.

## Why this shape

Each library lacked one capability the app needs for privacy, sandboxing or memory. Same method as the other vendored crates: a pinned archive, an ordered patch set and a verifier that re-applies and compares.

## Shape

| Crate | Wired in | Upstream | Why | Verify | Drop when |
|---|---|---|---|---|---|
| `jmap-client` | `Cargo.toml:37` | 0.4.2 at `aaed9131…` | its own HTTP clients bypass the app's proxy and TLS checks (Android can't reach JMAP otherwise) and ask for gzip with no size limit; 3 patches: proxy, TLS, no-gzip | `python3 scripts/verify-jmap-client.py` | a release lets callers set proxy, TLS and compression |
| `smithay-clipboard` | `Cargo.toml:22` | 0.7.2 at `ca11fd0b…` | Wayland file drops through the clipboard's data device (pairs with the winit patch); 1 patch | `python3 scripts/verify-smithay-clipboard.py` | Slint on winit 0.31; drop with `i-slint-backend-winit` |
| `spellbook` | path dep `crates/flectar-spell/Cargo.toml:13` (not a `[patch]`) | 0.4.2 at `2d278335…` | Linux spell check from Hunspell dictionaries; `0001-word-index.patch` reads stems in place to save 2–18 MiB per dictionary; MPL-2.0 | `scripts/verify-spellbook.py` | upstream gains an in-place word index |

## Connected to

- **owns:** nothing in the app
- **owned-by:** root `Cargo.toml`
- **joins:** [sync-engine](../engine/sync-engine.md) (JMAP), [slint-patches](slint-patches.md) (winit drops), composer spell check via `crates/flectar-spell`
- **looks-like-but-is-not:** `crates/flectar-spell` and `crates/renderer-probe` are the project's own crates (workspace members, `Cargo.toml:2`), not vendored

## If you change this

- **Hits:** JMAP accounts behind a proxy and on Android (jmap-client); drag-and-drop on Linux Wayland and Flatpak (smithay-clipboard); Linux spell check memory (spellbook). Upgrades touch three lockfiles and `packaging/flatpak/cargo-sources.json`.
- **Does not hit:** the UI redesign.

## Surfaces

| Surface | Role |
|---|---|
| JMAP accounts, Linux desktop users | depend on them |
| CI | runs the verifiers |

## See

- Source: `patches/jmap-client/README.md`, `patches/smithay-clipboard/README.md`, `patches/spellbook/README.md`
