# Accessibility

VEYRA aims for WCAG 2.2 AA where it applies to a desktop design tool.

## How it works

- **Screen readers:** the desktop app publishes its controls through the system's accessibility
  interface (AccessKit): tools, layer rows, fields, menus, tabs and board objects have names, roles
  and states. The browser build has no accessibility tree yet.
- **Keyboard:** F6 moves between the toolbar, layers, canvas and properties; Tab moves within them;
  Escape returns to the canvas.
- **Sight:** panel text meets AA contrast in both themes, the interface size and accent colour are
  preferences, and the system's reduce-motion setting is honoured.
- **Without the GUI:** `veyra-cli` covers every scripted workflow.

## Known limitations and workarounds

Shared framework improvements are tracked in [storytold/craft-libs#437](https://github.com/storytold/craft-libs/issues/437). Current suite-wide gaps include:

- **Web (WebAssembly):** The shared egui/eframe web runner does not currently forward AccessKit updates to the browser accessibility tree. Do not assume screen-reader support in web builds unless the application documents a verified alternative. Where available, try a desktop build or the command-line interface instead.

- **Custom drawn surfaces (canvases, pages, grids, timelines, node graphs, and layer lists):** Some custom-painted views do not yet publish complete `AccessKit` nodes, caret bounds for magnifiers, or editable states (for example, `AccessKit`'s Windows adapter reporting `Document` nodes as read-only, which can prevent typing echo in screen readers). *Workaround:* Use structured inspector panels where available, or run headless commands through `<app>-cli` when a task does not need direct canvas interaction.
- **Focus in menus, toolbars, and dialogs:** Some popups, menus, or keyboard access-key overlays may leave focus in the underlying document or not yet restore focus cleanly when dismissed. *Workaround:* Press `Escape` to close open popups where supported. If your application supports keyboard access keys, use `Alt` or `F10` for menu or toolbar navigation; where supported, use `F6` to move between major regions.
- **Unannounced state changes:** Shortcuts or background tasks that change state away from focus do not yet consistently announce updates through a live region.
- **Pointer-heavy interactions:** Certain timeline, node-wiring, or object-placement gestures do not yet have non-dragging keyboard alternatives.

## Reporting a barrier

[Open an issue](https://github.com/krishnashahane/veyra/issues/new). You never need to disclose a
disability. Say what you tried, what happened, your VEYRA version and system, and the assistive
technology if you use one. Barriers that block a core workflow are treated as high-priority bugs.
