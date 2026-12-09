---
type: object
cluster: engine
universe: live
status: stub
entity: src/renderer.rs
description: Email body renderer (Blitz/Vello, no WebView): not the Slint renderer
---

# email-renderer

The email-body renderer: HTML/CSS laid out and painted by patched Blitz/Vello with no WebView. Not Slint's UI renderer.

- Owns: `src/renderer.rs:138` (`PreparedEmail`), `src/renderer/`; Blitz imports at `src/renderer.rs:17`
- Redesign: the reader pane shows its output; restyling around it is UI work, changing how bodies render is not. Patches: [render-patches](../vendored/render-patches.md).
