# Veyra panel and dock

## Visual structure

Veyra uses a slim top panel and a centered bottom dock. The visual language
uses Veyra's own geometric brand mark and original icon family. Do not copy
application logos or artwork from registered third-party applications.

The top panel is planned to contain:
- Veyra brand/menu entry on the left.
- Workspace indicator and active application context.
- Clock and compact network, audio and battery indicators on the right.

The bottom dock is planned to contain:
- User-pinned applications in a stable order.
- Running applications not already pinned.
- A small running indicator where enabled.
- No magnification by default; optional magnification belongs in Appearance
  & Motion settings and must respect Reduce Motion.

## Implemented foundation

The `veyra-shell-core` crate defines panel sections, dock preferences and
pure logic for merging pinned and running applications without duplicates.
It has no GUI dependency, so the model can be tested independently.

## Not implemented yet

The actual panel and dock windows, Wayland layer-shell placement, status
indicator backends, workspace integration, pin persistence, drag-and-drop,
and visual testing are not implemented. They must be added as graphical
components and tested in a real labwc session before being called functional.

## Performance rules

The panel and dock should not poll system status continuously. Use event-driven
updates where available and low-frequency refresh only where necessary.
Avoid continuous animation loops, large blur effects and default magnification.
