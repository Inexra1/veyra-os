# Veyra desktop design direction

## Visual identity

Veyra should feel polished, calm and cohesive, with a few familiar macOS-inspired visual cues. It must remain recognizably Veyra and must not imitate Apple's branding, icons, wallpapers or proprietary interface assets.

The goal is a lightweight desktop that feels carefully designed rather than a pixel-for-pixel macOS clone.

## Desktop layout

- **Top panel:** a slim panel for the Veyra menu, active application/workspace information, clock and system indicators.
- **Bottom dock:** a centred dock for pinned and running applications, with clear running indicators. Hover magnification is optional and must be disabled when reduced-motion or low-performance settings are active.
- **Windows:** consistent spacing, restrained rounded corners and subtle borders. Avoid expensive blur and large shadow effects.
- **Launcher:** searchable application grid/list with clear icons and names; keyboard navigation should work without a mouse.
- **Notifications:** compact, readable notifications that match the panel and theme.

## Theme and accessibility

- Provide light and dark themes, with a system preference.
- Use a restrained Veyra accent colour and readable contrast.
- Prefer symbolic or freely licensed icon themes; do not bundle Apple icons or other proprietary assets.
- Respect font scaling, keyboard navigation and high-contrast preferences.
- Provide a reduced-motion option. Animations should be brief and non-essential.
- Transparency, blur and dock magnification must be optional enhancements, never requirements for basic usability.

## Performance rules

- Keep the default panel and dock simple.
- Avoid always-running animation loops and heavy compositing effects.
- Do not add a separate background daemon solely for cosmetic effects unless measurements justify it.
- Measure idle RAM, CPU use and responsiveness on the target low-end laptop before enabling visual effects by default.
- The desktop must remain usable if optional effects are disabled.

## Implementation sequence

1. Finalize the panel, dock and launcher interaction design.
2. Build the basic application launcher and panel without blur or continuous animation.
3. Add theme support and consistent window styling.
4. Add optional dock hover effects and other small transitions.
5. Test keyboard access, reduced motion and performance on real hardware.

## Current status

This document records the intended visual direction only. It does not mean that a panel, dock, launcher or theme has already been implemented. The initial compositor remains labwc, and the initial terminal/file-manager/notification choices remain Foot, PCManFM and Mako until replaced or configured in later milestones.
