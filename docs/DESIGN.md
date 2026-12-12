# Veyra desktop design direction

## Visual identity

Veyra should feel polished, calm and cohesive, with a few familiar macOS-inspired visual cues. It must remain recognizably Veyra and must not imitate Apple's branding, icons, wallpapers or proprietary interface assets.

The goal is a lightweight desktop that feels carefully designed rather than a pixel-for-pixel macOS clone.

## Desktop layout

- **Top panel:** a slim panel for the Veyra menu, active application/workspace information, clock and system indicators.
- **Bottom dock:** a centred dock for pinned and running applications, with clear running indicators. Hover magnification is optional and off by default.
- **Windows:** consistent spacing, restrained rounded corners and subtle borders. Avoid expensive blur and large shadow effects.
- **Launcher:** searchable application grid/list with clear icons and names; keyboard navigation should work without a mouse.
- **Notifications:** compact, readable notifications that match the panel and theme.

## Smoothness and interaction

Smoothness means that the desktop responds promptly and consistently; it does not mean adding lots of animation.

- Prioritize low input latency, predictable focus, quick application launching, stable frame pacing and no unnecessary background work.
- Keep transitions short, subtle and non-essential. Never delay an action just to finish an animation.
- Avoid continuous animation loops, animated backgrounds and effects that consume CPU/GPU while idle.
- The default profile is **Subtle**: no decorative window or workspace animations, no dock magnification, and no blur. Use immediate state changes or brief visual feedback only where it helps users understand an action.
- If performance is constrained, optional effects should be reduced or disabled before core interaction responsiveness is compromised.

## Appearance & Motion settings

The future Veyra Settings application must include a dedicated **Appearance & Motion** page. It should offer a global **Reduce motion** switch and separate controls so users can customise appearance without enabling every effect.

Planned controls:

| Setting | Default | Notes |
|---|---|---|
| Motion profile | Subtle | Presets: Subtle, Balanced, Expressive, Custom |
| Reduce motion | Off | When enabled, disables decorative transitions and dock magnification |
| Window open/close animation | Off | Optional short fade; never blocks input |
| Minimize/restore animation | Off | Optional, brief transition |
| Workspace transition | Off | Prefer instant switching by default |
| Dock icon magnification | Off | Optional hover effect |
| Button/hover feedback | Subtle | Lightweight colour/opacity feedback, not bouncing |
| Transparency | Off | Optional; solid surfaces remain the low-cost default |
| Background blur | Off | Optional only where compositor/hardware support it |
| Window shadows | Subtle | Keep inexpensive and restrained |
| Corner radius | Small | Offer a few restrained sizes |
| Theme | System | Light, Dark, AMOLED and System |
| Accent colour | Veyra default | Offer a small curated palette |
| Wallpaper | User choice | Static wallpaper by default; no animated wallpaper |
| Font scale | 100% | User-adjustable and accessible |

Presets must only set the individual controls; users can switch to Custom and change each option. A global reduced-motion preference must take precedence over decorative animation settings. Respect the desktop's accessibility/reduced-motion preference where available.

## Theme and accessibility

- Provide light and dark themes, with a system preference.
- Use a restrained Veyra accent colour and readable contrast.
- Prefer symbolic or freely licensed icon themes; do not bundle Apple icons or other proprietary assets.
- Respect font scaling, keyboard navigation and high-contrast preferences.
- Make all important actions usable without hover or animation.
- Transparency, blur and dock magnification must be optional enhancements, never requirements for basic usability.

## Performance rules

- Keep the default panel and dock simple.
- Avoid always-running animation loops and heavy compositing effects.
- Do not add a separate background daemon solely for cosmetic effects unless measurements justify it.
- Measure idle RAM, CPU use, input responsiveness and frame pacing on the target low-end laptop before enabling visual effects by default.
- The desktop must remain usable if optional effects are disabled.
- Settings changes should be lightweight and persist per user; do not add a continuously running service just to store cosmetic preferences.

## Implementation sequence

1. Finalize the panel, dock and launcher interaction design.
2. Build the basic application launcher and panel without blur or continuous animation.
3. Add theme support and consistent window styling.
4. Build the Settings Appearance & Motion page and persist its preferences.
5. Add optional effects individually, ensuring each can be disabled.
6. Test keyboard access, reduced motion and performance on real hardware.

## Current status

This document records the intended visual direction and settings specification only. It does not mean that a panel, dock, launcher, Settings page, theme or animation system has already been implemented. The initial compositor remains labwc, and the initial terminal/file-manager/notification choices remain Foot, PCManFM and Mako until replaced or configured in later milestones.
