# map: the Flectar Mail fork as an edit graph

The map of this fork for redesigning the app on top of the existing engine. Cards cite source; the source wins when they disagree.

## Where things live

| Folder | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | how to walk the map, the universes, name collisions, the redesign boundary |
| [objects/](objects/CONTEXT.md) | one card per noun, in five clusters |
| [processes/](processes/_index.md) | movements that run: UI action → Core, Core update → UI, theme apply |
| [effects/](effects/CONTEXT.md) | "I am changing X: open these cards" |
| `_meta/schema.md` | the closed card types and fields |
| `_templates/` | `object.md`, `process.md`: new cards are copies |
| `_tools/` | `index.py` rebuilds each cluster's `_index.md`; `links.py` checks links |

## Route by task

| If you are | Open |
|---|---|
| about to change anything | [effects](effects/CONTEXT.md) |
| redesigning a screen or control | [ui index](objects/ui/_index.md), then [bridge index](objects/bridge/_index.md) |
| changing what data a screen gets | [bridge index](objects/bridge/_index.md) |
| touching mail, sync, accounts, calendar | [engine index](objects/engine/_index.md): you should rarely need to |
| renaming or rebranding the fork | [fork-identity index](objects/fork-identity/_index.md) |
| a Slint or rendering bug that looks upstream | [vendored index](objects/vendored/_index.md) |

## The one rule

Read a cluster's `_index.md`, then only the cards you need. Never load all of `objects/`.
