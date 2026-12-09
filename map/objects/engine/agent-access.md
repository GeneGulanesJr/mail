---
type: object
cluster: engine
universe: live
status: stub
entity: src/agents/
description: Agent access: the bridge that lets outside AI agents act on mail
---

# agent-access

Agent access: `flectar-mail mcp` is an MCP bridge that forwards outside agents' tool calls to the running app over a local endpoint, only while enabled in Settings.

- Owns: `src/agents/mod.rs:1` (module doc), `src/agents/server.rs`, `crates/flectar-mail-core/src/agents.rs:18`
- Redesign: its settings page (`ui/agent-access.slint`, `ui/components/agent-access-page.slint`) through [controllers](../bridge/controllers.md). Endpoint names are in [app-identifiers](../fork-identity/app-identifiers.md).
