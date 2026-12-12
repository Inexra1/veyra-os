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

### Performance explanations in Settings

Every optional visual effect must have a short, plain-language **What this does** description and a **Performance impact** explanation shown beside it (for example, an info button or expandable details row). Users should understand the trade-off before enabling an effect.

Use qualitative impact labels—**Very low, Low, Moderate, or High**—rather than promising exact RAM, CPU or battery changes. Actual cost depends on the graphics hardware, display resolution, compositor, drivers, number of windows and implementation. Where possible, Veyra should later measure its own effects on supported hardware and update the descriptions with real results.

The descriptions below are initial estimates for the intended lightweight implementation, not measured benchmarks:

| Setting | Default | What it does | Expected performance impact |
|---|---|---|---|
| Window open/close animation | Off | Briefly fades a window when it appears or disappears. | **Low** — short-lived compositing work; may be more noticeable on weak graphics hardware. |
| Minimize/restore animation | Off | Adds a short transition when minimizing or restoring a window. | **Low** — temporary work during the action only. |
| Workspace transition | Off | Visually transitions between virtual desktops. | **Low–Moderate** — may redraw more content during the transition; instant switching is cheapest. |
| Dock icon magnification | Off | Enlarges dock icons as the pointer moves across them. | **Low–Moderate** — repeated pointer-driven scaling/redrawing; cost rises with many icons or slower graphics. |
| Button/hover feedback | Subtle | Gives buttons a small colour or opacity change when interacted with. | **Very low** — simple state feedback; avoid continuous effects. |
| Transparency | Off | Makes selected panels or surfaces partly see-through. | **Low–Moderate** — may require blending and extra redraws, depending on compositor and surfaces. |
| Background blur | Off | Blurs content behind translucent panels or menus. | **High** — can require repeated GPU work and extra rendering; avoid on older hardware. |
| Window shadows | Subtle | Draws a soft outline/shadow around windows. | **Low** — usually modest, but large/soft shadows can add compositing cost. |
| Corner radius | Small | Rounds window and panel corners. | **Very low–Low** — generally inexpensive; depends on clipping and compositor implementation. |
| Animated wallpaper | Not offered by default | Moves or changes the desktop background over time. | **High** — can use CPU/GPU continuously and affect battery life; static wallpaper is preferred. |

Other appearance controls:

| Setting | Default | What it does | Expected performance impact |
|---|---|---|---|
| Motion profile | Subtle | Presets: Subtle, Balanced, Expressive, Custom. | No direct cost; changes which effects are enabled. |
| Reduce motion | Off | Disables decorative motion and dock magnification. | **Can reduce** graphics work; improves comfort for motion-sensitive users. |
| Theme | System | Light, Dark, AMOLED and System themes. | **Very low** — static theme changes; AMOLED may save power on suitable OLED displays, not LCDs. |
| Accent colour | Veyra default | Applies a selected colour to highlights and controls. | **Very low** — colour styling only. |
| Wallpaper | User choice | Selects a static desktop background. | **Low** — depends mostly on image size, format and display scaling; no continuous animation. |
| Font scale | 100% | Changes interface text size. | **Very low** — may change layout/redraw when adjusted, not a continuous cost. |

Presets must only set the individual controls; users can switch to Custom and change each option. A global reduced-motion preference must take precedence over decorative animation settings. Respect the desktop's accessibility/reduced-motion preference where available. The Settings page should explain that enabling multiple effects can add up, and offer a one-click **Restore performance defaults** action.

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
- Measure idle RAM, CPU use, input responsiveness, frame pacing and battery impact on the target low-end laptop before enabling visual effects by default.
- The desktop must remain usable if optional effects are disabled.
- Settings changes should be lightweight and persist per user; do not add a continuously running service just to store cosmetic preferences.
- Do not display fabricated percentage or megabyte savings. If future per-device measurements are available, clearly label the hardware and test conditions.

## Implementation sequence

1. Finalize the panel, dock and launcher interaction design.
2. Build the basic application launcher and panel without blur or continuous animation.
3. Add theme support and consistent window styling.
4. Build the Settings Appearance & Motion page, performance explanations and persisted preferences.
5. Add optional effects individually, ensuring each can be disabled.
6. Test keyboard access, reduced motion and performance on real hardware.

## Current status

The launcher now has an initial GTK4 application window, and the Settings application has an initial Appearance & Motion page with per-user preference persistence. The panel and dock are still state models only; actual layer-shell surfaces, compositor integration, theme application and live effect controls remain unimplemented. The initial compositor remains labwc, with Foot, PCManFM and Mako as the initial terminal/file-manager/notification choices.
