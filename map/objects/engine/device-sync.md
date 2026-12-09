---
type: object
cluster: engine
universe: live
status: stub
entity: crates/flectar-mail-core/src/device_sync/
description: Flectar Mail Sync: E2E-encrypted settings sync across devices
---

# device-sync

Flectar Mail Sync: syncs accounts, preferences, signatures and profiles across devices through an E2E-encrypted Flectar server.

- Owns: `crates/flectar-mail-core/src/device_sync/mod.rs:1` (module doc), `crates/flectar-mail-core/src/device_sync/mod.rs:43` (`DEFAULT_SERVER_URL`), `crates/flectar-mail-core/src/device_sync/mod.rs:328` (`Service`)
- Redesign: the Sync settings screen via `src/sync_controller.rs` ([controllers](../bridge/controllers.md)). The server is Flectar's paid service: see [app-identifiers](../fork-identity/app-identifiers.md).
