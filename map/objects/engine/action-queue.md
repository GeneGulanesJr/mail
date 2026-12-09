---
type: object
cluster: engine
universe: live
status: stub
entity: crates/flectar-mail-core/src/queue/mod.rs
description: Outgoing actions and sends, replayed to the server
---

# action-queue

Pending-action executor: local changes happen optimistically at enqueue, and this replays them against the server in order when connected.

- Owns: `crates/flectar-mail-core/src/queue/mod.rs:1` (module doc), `crates/flectar-mail-core/src/queue/mod.rs:68` (`execute_due`)
- Redesign: the UI triggers actions through `Core::perform_action` (called from `src/mail.rs:2743` and others) and sees results as events. No screen talks to the queue itself.
