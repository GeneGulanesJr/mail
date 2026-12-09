---
type: object
cluster: vendored
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: patches/
description: Patched Blitz, Vello and fontique
---

# render-patches

The email-body rendering stack, vendored and patched: Blitz (HTML/CSS layout and paint), Vello (GPU paint) and fontique (font fallback, which Slint shares).

## Why this shape

Email is rendered without a WebView (`README.md`, "Security by architecture"). Blitz 0.3 beta doesn't yet handle email HTML (tables, legacy attributes, line breaking), so the app carries a long patch series to make real mail render. The Vello and fontique patches fix glyphs that disappear or don't slant.

## Shape

| Crate | Patched in | Upstream | Why | Re-apply / verify | Drop when |
|---|---|---|---|---|---|
| `blitz-dom`, `blitz-paint` | `Cargo.toml:16`–`17`; pin `Cargo.toml:93` (`=0.3.0-beta.4`) | 0.3.0-beta.4 at `92b11f1b…` | 42 ordered patches (`patches/blitz/series`): email tables, floats, images, selection, lists, baselines… | `bash scripts/blitz-patches.sh verify`; `stage NEW_VERSION` to rebase | each patch goes once upstream Blitz covers it; `stage` builds pristine and patched trees for a new version and shows the conflicts (`scripts/blitz-patches.sh:19`) |
| `vello` | `Cargo.toml:34` | 0.11.0 at `f3000c8d…` | GPU mode drops Calibri/Cambria letters (bitmap strikes; Vello #2019, Mail #342); 1 patch | `python3 scripts/verify-vello.py`; regression test `src/renderer/regression.rs` | a Vello release with the fix (0.12.0 has the same code) |
| `fontique` | `Cargo.toml:32` | 0.12.0 at `6e1143dd…` | synthesized italics slant the wrong way, so Google Sans Flex stays upright; backport of parley #922 | `python3 scripts/verify-fontique.py` | Slint and Blitz move to Parley 0.13 |

## Connected to

- **owns:** nothing in the app
- **owned-by:** root `Cargo.toml` `[patch.crates-io]`
- **joins:** [email-renderer](../engine/email-renderer.md) (`src/renderer.rs:17` imports `blitz_dom`, `:22` `blitz_paint`); fontique also renders all UI text, so it joins [design-system](../ui/design-system.md) typography
- **looks-like-but-is-not:** [slint-patches](slint-patches.md): the UI toolkit, not the message body

## If you change this

- **Hits:** how every message body lays out and paints; the renderer regression tests (`src/renderer/regression.rs`, `src/reader_validation.rs`); three lockfiles and `packaging/flatpak/cargo-sources.json` on upgrade; fontique changes affect UI text too.
- **Does not hit:** the redesign of screens around the reader. The body renderer is embedded as a picture the UI shows, so restyling the reader pane does not touch Blitz.

## Surfaces

| Surface | Role |
|---|---|
| message reader, composer preview | render through them |
| CI | runs the verifiers |

## See

- Source: `patches/blitz/README.md`, `patches/vello/README.md`, `patches/fontique/README.md`
