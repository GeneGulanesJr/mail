---
type: object
cluster: engine
universe: live
status: stub
entity: crates/flectar-mail-core/src/sync/engine.rs
description: Pulls mail from IMAP/POP3/JMAP/Gmail/Graph into the store
---

# sync-engine

One worker per account pulls mail from IMAP, POP3, JMAP, the Gmail API or Microsoft Graph into the store and emits `CoreEvent`s.

- Owns: `crates/flectar-mail-core/src/sync/engine.rs:453` (`spawn_account`), `crates/flectar-mail-core/src/imap/`, `crates/flectar-mail-core/src/pop3/`, `crates/flectar-mail-core/src/jmap/`, `crates/flectar-mail-core/src/sync/gmail.rs`, `crates/flectar-mail-core/src/graph.rs`
- Redesign: only through sync status and progress events; see [ui-dispatch](../bridge/ui-dispatch.md) and `src/sync_controller.rs` in [controllers](../bridge/controllers.md).
