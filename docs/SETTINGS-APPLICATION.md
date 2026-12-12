# Veyra Settings application

## Current implementation

The GTK4 application provides an Appearance & Motion page with:

- Subtle, Balanced, Expressive and Custom motion profile selection.
- A global Reduce Motion preference.
- Individual controls for window transitions, minimize/restore, workspace transitions, dock magnification, button feedback, transparency, background blur, shadows and animated wallpaper.
- Plain-language descriptions and qualitative performance labels beside each effect.
- A Restore performance defaults action.
- Per-user TOML persistence at `$XDG_CONFIG_HOME/veyra/settings.toml`, falling back to `~/.config/veyra/settings.toml`.

The settings model is serializable and has unit tests for its defaults and Reduce Motion override.

## Important integration boundary

The application currently edits and saves preferences. It does **not** yet apply them to labwc, a future panel/dock, or the wallpaper renderer. Reduce Motion's effective configuration is calculated by the core model, but compositor integration is still a separate milestone. The UI says this explicitly so saved preferences are not mistaken for live desktop behaviour.

The current GTK controls expose effects as on/off choices; richer intensity and corner-radius controls can be added after the desktop integration API is defined.
\nPreferences are written only when a control changes or the performance defaults are restored; no background settings daemon is used.\n