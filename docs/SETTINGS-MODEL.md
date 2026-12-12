# Veyra Settings model

## Purpose

`veyra-settings-core` is the dependency-light Rust foundation for the future Veyra Settings application. It keeps preference rules separate from the graphical interface so they can be unit-tested without launching a desktop.

## Included

- Four motion profiles: Subtle, Balanced, Expressive and Custom.
- Individual levels for window transitions, minimize/restore, workspace transitions, dock magnification, button feedback, transparency and shadows.
- Separate controls for background blur, corner radius and animated wallpaper.
- A global Reduce Motion override.
- Plain-language effect descriptions with qualitative performance guidance.

## Behaviour

- Subtle is the default. Decorative motion, dock magnification, transparency, blur and animated wallpaper are off.
- Balanced and Expressive are opt-in presets.
- Background blur and animated wallpaper remain off in every built-in profile because they can create unnecessary continuous graphics work.
- Reduce Motion calculates an effective configuration without overwriting the user's saved choices. It disables decorative transitions, dock magnification and animated wallpaper while preserving brief button feedback.
- Changing an individual setting should mark the profile as Custom; the graphical application will call `mark_custom()` when wiring its controls.

## Performance labels

The labels Very low, Low, Moderate and High are qualitative guidance, not measured RAM, CPU or battery figures. Actual cost depends on the graphics hardware, display resolution, compositor, drivers, number of windows and implementation.

## Not implemented yet

This crate does not display a Settings window, write compositor configuration, apply effects, persist preferences, or measure performance. Those are separate tasks. Per-user persistence and live application of settings must be implemented and tested before these preferences are presented as active desktop controls.
