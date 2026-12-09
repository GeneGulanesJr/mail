---
type: object
cluster: engine
universe: live
status: stub
entity: crates/flectar-mail-core/src/db/
description: The local SQLite store, its repos and migrations
---

# mail-database

The local SQLite store: three databases (mail, calendar, files), their repos and migrations.

- Owns: `crates/flectar-mail-core/src/db/mod.rs:86` (`Db`), `crates/flectar-mail-core/src/db/repo/`, `crates/flectar-mail-core/src/db/migrations.rs`
- Redesign: no direct UI access; reads go through [core-facade](core-facade.md). The bridge does reach `core.db` directly in three places (see the core-facade card).
