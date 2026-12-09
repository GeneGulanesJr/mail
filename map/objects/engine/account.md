---
type: object
cluster: engine
universe: live
status: stub
entity: crates/flectar-mail-core/src/models.rs
description: An account: provider, auth kind, protocol, settings
---

# account

An account: provider, auth kind, protocol and per-account settings, plus its credentials and OAuth sign-in.

- Owns: `crates/flectar-mail-core/src/models.rs:985` (`Account`), `crates/flectar-mail-core/src/models.rs:545` (`AccountSettings`), `crates/flectar-mail-core/src/accounts/`, `crates/flectar-mail-core/src/oauth/`
- Redesign: account setup and settings screens; through [controllers](../bridge/controllers.md) (`src/account_controller.rs`). Sign-in IDs are a fork concern: [app-identifiers](../fork-identity/app-identifiers.md).
