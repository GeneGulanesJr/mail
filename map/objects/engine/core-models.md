---
type: object
cluster: engine
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: crates/flectar-mail-core/src/models.rs
description: The shared data types (Account, MessageSummary, Label…)
---

# core-models

`flectar_mail_core::models`: the plain Rust types that every `Core` method takes and returns. These are not the Slint structs the UI sees.

## Why this shape

One module of serde-serializable value types (79 `Serialize, Deserialize` derives) is the vocabulary shared by the engine, the bridge, the agent bridge and device sync. `lib.rs` imports it whole (`crates/flectar-mail-core/src/lib.rs:70`). The UI cannot use these types: Slint needs its own `struct`s, so `ui/models.slint` keeps hand-written mirrors (e.g. `ui/models.slint:343`, `ui/models.slint:644` say "Mirrors flectar_mail_core::models::…"), and the bridge converts one into the other.

## Shape

158 public structs/enums in 4,811 lines. **125 are named in `src/`** (they cross into the bridge). The rest are only named inside the engine, though some still reach `src/` by type inference.

Crossing into the bridge (representative):
- accounts: `Account` `models.rs:985`, `AccountSettings` `models.rs:545`, `Provider` `models.rs:11`, `AuthKind` `models.rs:39`, `MailProtocol` `models.rs:49`, `MailProfile` `models.rs:3082`
- mail: `ThreadSummary` `models.rs:1613`, `MessageSummary` `models.rs:1661`, `MessageDetail` `models.rs:1767`, `Label` `models.rs:1698`, `FolderInfo` `models.rs:2794`, `AttachmentMeta` `models.rs:1757`
- writes: `ActionKind` `models.rs:2445`, `PerformActionArgs` `models.rs:2571`, `SaveDraftArgs` `models.rs:2597`
- other: `Settings` `models.rs:3497`, `AgentAccess` `models.rs:3900`, `CalendarEvent` `models.rs:4206`

Not named in `src/` (engine-side or passed through without being named): pagination wrappers (`ThreadPage` `models.rs:2320`, `MessagePage`, `SearchPage`), `SyncStatus` `models.rs:2828`, and most AI result types (`AiAnswer`, `AiStatus`, `AiUsageStats`, `AskResult`…).

## Connected to

- **owns:** nothing; plain values
- **owned-by:** [core-facade](core-facade.md) (signatures), [mail-database](mail-database.md) (rows map into them)
- **joins:** [slint-models](../ui/slint-models.md) through [view-models](../bridge/view-models.md) and the [controllers](../bridge/controllers.md)
- **looks-like-but-is-not:** `ui/models.slint` structs (`EmailRow`, `MailboxRow`, `SidebarRow`): same ideas, different types, filled by the bridge

## If you change this

- **Hits:** the engine repos that build the type, every `src/` converter that reads it, device-sync `collections` when the type is synced (accounts, preferences, signatures, profiles), and the agent bridge when it is in a tool reply (`src/agents/server.rs` imports `MessageSummary`, `MessageDetail`, `AgentAccess`…).
- **Does not hit:** the Slint UI directly. A field added here shows on screen only once a [view-models](../bridge/view-models.md) converter copies it into a `ui/models.slint` struct.

## Surfaces

| Surface | Role |
|---|---|
| engine | defines, reads, writes |
| `src/` bridge | reads and converts to Slint structs |
| device sync, agent bridge | serialize |

## See

- Source: `crates/flectar-mail-core/src/models.rs`
