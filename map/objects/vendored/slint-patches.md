---
type: object
cluster: vendored
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: patches/
description: Patched Slint crates (core, winit, software renderer, android)
---

# slint-patches

Four Slint 1.19.0 crates copied into `crates/` with ordered patches. The UI you redesign runs on these, not on crates.io Slint.

## Why this shape

Slint 1.19 crashes or misbehaves in ways the app hits every day. Patching a pinned copy keeps every fix exact and checkable. Each crate is the published archive at Slint revision `e436f546…` plus patches. A `scripts/verify-*.py` downloads the checksum-pinned archive, re-applies the patches and compares every file, and CI runs it.

## Shape

| Crate (`crates/…`) | Patched in | Why | Drop when |
|---|---|---|---|
| `i-slint-core` | `Cargo.toml:28` | flings stop dead under reduced motion (Slint #13630); offscreen layers above the GPU texture limit abort the app (Slint #15025); 4 patches, all ours (`patches/slint-core/README.md`) | a Slint release keeps flings with reduced motion and reports the texture limit |
| `i-slint-backend-winit` | `Cargo.toml:21` | Wayland file drops (winit 0.30), frame pacing, Windows DXGI present and window placement; 7 patches (`patches/slint-winit/README.md`) | Slint on winit 0.31 for drops; the frame and window patches stay until Slint does the same |
| `i-slint-renderer-software` | `Cargo.toml:25` | rounded clip > 32767 px out of view panics in CPU mode (the default) on long threads; 1 patch (`patches/slint-renderer-software/README.md`) | a Slint release fixes it (upstream master already has it) |
| `i-slint-backend-android-activity` | `platform/android/Cargo.toml:20` | mouse/touchpad scroll hits `todo!()` (Slint #14494, fix #14495); Back sent as a close request; 2 patches (`patches/slint-android-activity/README.md`) | Slint ships #14495 and the app takes Back as a key |

The Slint version pin is `Cargo.toml:148` (`1.19.0`). The same patches are mirrored in `platform/android/Cargo.toml` and `platform/ohos/Cargo.toml:33`.

Verify: `python3 scripts/verify-slint-core.py`, `verify-slint-winit.py`, `verify-slint-renderer-software.py`, `verify-slint-android-activity.py`.

## Connected to

- **owns:** nothing in the app
- **owned-by:** root `Cargo.toml` `[patch.crates-io]` (`Cargo.toml:15`)
- **joins:** [app-window](../ui/app-window.md), [components](../ui/components.md): every screen renders through them; [other-patches](other-patches.md): smithay-clipboard pairs with the winit drop patch
- **looks-like-but-is-not:** [render-patches](render-patches.md): those patch the *email body* renderer, not Slint

## If you change this

- **Hits:** upgrading Slint past 1.19.0 means re-deciding every patch above, updating three lockfiles (root, Android, OHOS) and `packaging/flatpak/cargo-sources.json`, the verifiers and their CI steps, and `THIRD_PARTY_NOTICES.md`. Editing a vendored file without regenerating its patch fails the verifier.
- **Does not hit:** `.slint` UI code. A redesign that uses ordinary Slint features needs no patch change, but expect the redesign to keep running on Slint 1.19 behaviour (reduced-motion flings, layer limits).

## Surfaces

| Surface | Role |
|---|---|
| CI | runs the verifiers |
| every platform build | compiles the patched copies |

## See

- Source: `patches/slint-core/README.md`, `patches/slint-winit/README.md`, `patches/slint-renderer-software/README.md`, `patches/slint-android-activity/README.md`
