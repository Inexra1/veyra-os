//! Core settings model for the Veyra desktop.
//!
//! This crate intentionally has no GUI or system-service dependencies. GTK
//! applications share these validated per-user appearance and motion values.

use serde::{Deserialize, Serialize};

/// Theme preference for Veyra GTK applications.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    /// Follow the GTK theme preference captured when the Veyra app starts.
    #[default]
    System,
    Light,
    Dark,
}

/// Original Veyra accent colours. These are deliberately independent of
/// third-party application branding.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccentColor {
    #[default]
    VeyraBlue,
    Teal,
    Violet,
    Amber,
}

impl AccentColor {
    /// Return the fixed CSS colour token for this Veyra accent.
    pub const fn css_hex(self) -> &'static str {
        match self {
            Self::VeyraBlue => "#4c8fe8",
            Self::Teal => "#168b83",
            Self::Violet => "#8062cc",
            Self::Amber => "#b76b12",
        }
    }
}

/// Size preset for the Veyra dock.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DockDensity {
    Compact,
    #[default]
    Comfortable,
}

/// Clock format shown in the panel. `Local` follows the user's locale format.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClockFormat {
    #[default]
    Local,
    TwentyFourHour,
    TwelveHour,
}

/// User-selected motion profile, retained for backwards-compatible settings
/// files and future compositor capabilities.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum MotionProfile {
    #[default]
    Subtle,
    Balanced,
    Expressive,
    Custom,
}

/// Intensity for a visual effect that may be supported by a future compositor.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum EffectLevel {
    #[default]
    Off,
    Subtle,
    Full,
}

/// Window corner treatment for a future labwc decoration preference.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum CornerRadius {
    #[default]
    Square,
    Small,
    Medium,
}

/// Qualitative performance guidance, not a benchmark.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PerformanceCost {
    VeryLow,
    Low,
    Moderate,
    High,
}

/// A setting together with plain-language guidance for the future UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EffectInfo {
    pub name: &'static str,
    pub description: &'static str,
    pub performance: PerformanceCost,
}

/// Complete appearance, shell and motion preferences for one user.
///
/// The original motion fields remain at the same TOML top level so existing
/// `~/.config/veyra/settings.toml` files continue to load. New shell settings
/// use safe defaults when they are absent from older files.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopSettings {
    pub theme_mode: ThemeMode,
    pub accent_color: AccentColor,
    pub dock_density: DockDensity,
    pub clock_format: ClockFormat,
    pub show_resource_summary: bool,
    pub profile: MotionProfile,
    pub reduce_motion: bool,
    pub window_open_close: EffectLevel,
    pub minimize_restore: EffectLevel,
    pub workspace_transition: EffectLevel,
    pub dock_magnification: EffectLevel,
    pub button_feedback: EffectLevel,
    pub transparency: EffectLevel,
    pub background_blur: EffectLevel,
    pub window_shadows: EffectLevel,
    pub corner_radius: CornerRadius,
    pub animated_wallpaper: bool,
}

/// Compatibility name for clients that used the original motion-only model.
pub type MotionSettings = DesktopSettings;

impl DesktopSettings {
    /// Return the low-motion, conservative appearance defaults.
    pub const fn subtle() -> Self {
        Self {
            theme_mode: ThemeMode::System,
            accent_color: AccentColor::VeyraBlue,
            dock_density: DockDensity::Comfortable,
            clock_format: ClockFormat::Local,
            show_resource_summary: true,
            profile: MotionProfile::Subtle,
            reduce_motion: false,
            window_open_close: EffectLevel::Off,
            minimize_restore: EffectLevel::Off,
            workspace_transition: EffectLevel::Off,
            dock_magnification: EffectLevel::Off,
            button_feedback: EffectLevel::Subtle,
            transparency: EffectLevel::Off,
            background_blur: EffectLevel::Off,
            window_shadows: EffectLevel::Subtle,
            corner_radius: CornerRadius::Small,
            animated_wallpaper: false,
        }
    }

    /// Return the stored preference defaults associated with a motion profile.
    /// The current GTK/labwc session does not expose all of these effects; the
    /// Settings UI therefore only offers controls whose behavior is applied.
    pub const fn for_profile(profile: MotionProfile) -> Self {
        match profile {
            MotionProfile::Subtle | MotionProfile::Custom => Self::subtle(),
            MotionProfile::Balanced => Self {
                profile: MotionProfile::Balanced,
                window_open_close: EffectLevel::Subtle,
                minimize_restore: EffectLevel::Subtle,
                workspace_transition: EffectLevel::Off,
                dock_magnification: EffectLevel::Off,
                button_feedback: EffectLevel::Subtle,
                transparency: EffectLevel::Subtle,
                window_shadows: EffectLevel::Subtle,
                ..Self::subtle()
            },
            MotionProfile::Expressive => Self {
                profile: MotionProfile::Expressive,
                window_open_close: EffectLevel::Full,
                minimize_restore: EffectLevel::Subtle,
                workspace_transition: EffectLevel::Subtle,
                dock_magnification: EffectLevel::Subtle,
                button_feedback: EffectLevel::Full,
                transparency: EffectLevel::Subtle,
                window_shadows: EffectLevel::Full,
                corner_radius: CornerRadius::Medium,
                ..Self::subtle()
            },
        }
    }

    /// Return settings safe to apply when Reduce Motion is enabled.
    ///
    /// The stored preferences remain unchanged. Brief non-motion feedback,
    /// such as a button highlight, is retained for interaction clarity.
    pub const fn effective(self) -> Self {
        if !self.reduce_motion {
            return self;
        }

        Self {
            window_open_close: EffectLevel::Off,
            minimize_restore: EffectLevel::Off,
            workspace_transition: EffectLevel::Off,
            dock_magnification: EffectLevel::Off,
            animated_wallpaper: false,
            ..self
        }
    }

    /// Whether the shared GTK shell theme may use a short hover transition.
    pub const fn hover_transition_enabled(self) -> bool {
        !self.reduce_motion && !matches!(self.button_feedback, EffectLevel::Off)
    }

    /// Mark the profile as Custom after an individual preference is changed.
    pub fn mark_custom(&mut self) {
        self.profile = MotionProfile::Custom;
    }
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self::subtle()
    }
}

/// Descriptions for effects reserved for future compositor support.
pub const EFFECT_INFO: &[EffectInfo] = &[
    EffectInfo {
        name: "Window open and close",
        description: "Adds a short visual transition when a window appears or disappears.",
        performance: PerformanceCost::Low,
    },
    EffectInfo {
        name: "Minimize and restore",
        description: "Animates a window when it is minimized or brought back.",
        performance: PerformanceCost::Low,
    },
    EffectInfo {
        name: "Workspace transition",
        description: "Adds a visual transition when switching workspaces.",
        performance: PerformanceCost::Moderate,
    },
    EffectInfo {
        name: "Dock magnification",
        description: "Gently enlarges dock icons near the pointer.",
        performance: PerformanceCost::Moderate,
    },
    EffectInfo {
        name: "Button feedback",
        description: "Provides a brief highlight when a control is used.",
        performance: PerformanceCost::VeryLow,
    },
    EffectInfo {
        name: "Transparency",
        description: "Lets parts of a panel or window show content behind them.",
        performance: PerformanceCost::Moderate,
    },
    EffectInfo {
        name: "Background blur",
        description: "Softens content behind translucent surfaces.",
        performance: PerformanceCost::High,
    },
    EffectInfo {
        name: "Window shadows",
        description: "Adds depth around windows; larger, softer shadows cost more to draw.",
        performance: PerformanceCost::Low,
    },
    EffectInfo {
        name: "Corner radius",
        description: "Rounds window corners for a softer desktop appearance.",
        performance: PerformanceCost::VeryLow,
    },
    EffectInfo {
        name: "Animated wallpaper",
        description: "Continuously changes the desktop background.",
        performance: PerformanceCost::High,
    },
];

#[cfg(test)]
mod tests {
    use super::{
        AccentColor, ClockFormat, CornerRadius, DesktopSettings, DockDensity, EffectLevel,
        MotionProfile, MotionSettings, PerformanceCost, ThemeMode, EFFECT_INFO,
    };

    #[test]
    fn subtle_is_the_default_and_disables_decorative_motion() {
        let settings = MotionSettings::default();
        assert_eq!(settings.profile, MotionProfile::Subtle);
        assert_eq!(settings.window_open_close, EffectLevel::Off);
        assert_eq!(settings.workspace_transition, EffectLevel::Off);
        assert_eq!(settings.dock_magnification, EffectLevel::Off);
        assert_eq!(settings.background_blur, EffectLevel::Off);
        assert!(!settings.animated_wallpaper);
    }

    #[test]
    fn new_shell_preferences_have_conservative_safe_defaults() {
        let settings = DesktopSettings::default();
        assert_eq!(settings.theme_mode, ThemeMode::System);
        assert_eq!(settings.accent_color, AccentColor::VeyraBlue);
        assert_eq!(settings.dock_density, DockDensity::Comfortable);
        assert_eq!(settings.clock_format, ClockFormat::Local);
        assert!(settings.show_resource_summary);
        assert!(settings.hover_transition_enabled());
    }

    #[test]
    fn reduce_motion_disables_optional_transition_without_erasing_preferences() {
        let settings = DesktopSettings {
            button_feedback: EffectLevel::Full,
            ..DesktopSettings::default()
        };
        assert!(settings.hover_transition_enabled());
        let reduced_motion_settings = DesktopSettings {
            reduce_motion: true,
            ..settings.clone()
        };

        let effective = reduced_motion_settings.effective();
        assert_eq!(settings.button_feedback, EffectLevel::Full);
        assert_eq!(reduced_motion_settings.button_feedback, EffectLevel::Full);
        assert_eq!(effective.window_open_close, EffectLevel::Off);
        assert_eq!(effective.minimize_restore, EffectLevel::Off);
        assert_eq!(effective.workspace_transition, EffectLevel::Off);
        assert_eq!(effective.dock_magnification, EffectLevel::Off);
        assert!(!effective.animated_wallpaper);
        assert_eq!(effective.button_feedback, EffectLevel::Full);
        assert!(!reduced_motion_settings.hover_transition_enabled());
    }

    #[test]
    fn balanced_profile_avoids_high_cost_blur_and_animated_wallpaper() {
        let settings = DesktopSettings::for_profile(MotionProfile::Balanced);
        assert_eq!(settings.background_blur, EffectLevel::Off);
        assert!(!settings.animated_wallpaper);
        assert_eq!(settings.corner_radius, CornerRadius::Small);
    }

    #[test]
    fn expressive_profile_is_still_explicitly_opt_in() {
        let settings = DesktopSettings::for_profile(MotionProfile::Expressive);
        assert_eq!(settings.profile, MotionProfile::Expressive);
        assert_eq!(settings.window_open_close, EffectLevel::Full);
        assert_eq!(settings.corner_radius, CornerRadius::Medium);
        assert!(!DesktopSettings::default().reduce_motion);
    }

    #[test]
    fn settings_round_trip_through_toml() {
        let mut settings = DesktopSettings::for_profile(MotionProfile::Balanced);
        settings.theme_mode = ThemeMode::Dark;
        settings.accent_color = AccentColor::Teal;
        settings.dock_density = DockDensity::Compact;
        settings.clock_format = ClockFormat::TwelveHour;
        settings.show_resource_summary = false;
        settings.reduce_motion = true;
        let encoded = toml::to_string(&settings).expect("settings should serialize");
        let decoded: DesktopSettings =
            toml::from_str(&encoded).expect("settings should deserialize");
        assert_eq!(decoded, settings);
    }

    #[test]
    fn existing_motion_only_files_load_with_new_shell_defaults() {
        let decoded: DesktopSettings = toml::from_str(
            "profile = \"Balanced\"\nreduce_motion = true\nwindow_open_close = \"Subtle\"",
        )
        .expect("legacy settings should load");
        assert_eq!(decoded.profile, MotionProfile::Balanced);
        assert!(decoded.reduce_motion);
        assert_eq!(decoded.window_open_close, EffectLevel::Subtle);
        assert_eq!(decoded.theme_mode, ThemeMode::System);
        assert_eq!(decoded.accent_color, AccentColor::VeyraBlue);
    }

    #[test]
    fn missing_toml_fields_use_safe_defaults() {
        let decoded: DesktopSettings =
            toml::from_str("profile = \"Subtle\"").expect("partial settings should load");
        assert_eq!(decoded, DesktopSettings::default());
    }

    #[test]
    fn effect_guidance_covers_high_cost_blur_and_wallpaper() {
        assert!(EFFECT_INFO.iter().any(|item| {
            item.name == "Background blur" && item.performance == PerformanceCost::High
        }));
        assert!(EFFECT_INFO.iter().any(|item| {
            item.name == "Animated wallpaper" && item.performance == PerformanceCost::High
        }));
    }
}
