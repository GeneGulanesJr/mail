# objects: one card per noun

Clusters, by how a redesigner asks:

| Cluster | Holds |
|---|---|
| [ui](ui/_index.md) | the Slint side: window, design system, components, models, screens, theme |
| [bridge](bridge/_index.md) | `src/` glue between the UI and the engine |
| [engine](engine/_index.md) | `crates/flectar-mail-core` and the email renderer: keep |
| [fork-identity](fork-identity/_index.md) | what a renamed fork must replace |
| [vendored](vendored/_index.md) | patched third-party crates under `crates/` + `patches/` |

New card: copy `../_templates/object.md`, fill every section, then run `python3 -I map/_tools/index.py map/objects/<cluster>` from the repo root. Status rules: `../_meta/schema.md`.
