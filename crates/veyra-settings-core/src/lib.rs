//! Core settings model for the Veyra desktop.
//!
//! This crate intentionally has no GUI or system-service dependencies. The
//! desktop settings application can use it without pulling in GTK just to
//! validate preferences or calculate the effective motion configuration.

use serde::{Deserialize, Serialize};

/// User-selected motion profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MotionProfile {
    Subtle,
    Balanced,
    Expressive,
    Custom,
}

/// Intensity for an optional visual effect.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EffectLevel {
    Off,
    Subtle,
    Full,
}

/// Window corner treatment.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CornerRadius {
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

/// Complete motion and appearance preferences for one user.
///
/// These are preferences only: this crate does not apply compositor settings
/// or persist data to disk.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MotionSettings {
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

impl MotionSettings {
    /// Return the low-motion default profile.
    pub const fn subtle() -> Self {
        Self {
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

    /// Return the preset associated with a profile.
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

    /// Mark the profile as Custom after an individual control is changed.
    pub fn mark_custom(&mut self) {
        self.profile = MotionProfile::Custom;
    }
}

impl Default for MotionSettings {
    fn default() -> Self {
        Self::subtle()
    }
}

/// Descriptions shown beside the corresponding controls in Settings.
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
        CornerRadius, EffectLevel, MotionProfile, MotionSettings, PerformanceCost, EFFECT_INFO,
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
    fn reduce_motion_overrides_motion_without_changing_saved_preferences() {
        let mut settings = MotionSettings::for_profile(MotionProfile::Expressive);
        settings.reduce_motion = true;

        let effective = settings.effective();

        assert_eq!(settings.window_open_close, EffectLevel::Full);
        assert_eq!(effective.window_open_close, EffectLevel::Off);
        assert_eq!(effective.minimize_restore, EffectLevel::Off);
        assert_eq!(effective.workspace_transition, EffectLevel::Off);
        assert_eq!(effective.dock_magnification, EffectLevel::Off);
        assert!(!effective.animated_wallpaper);
        assert_eq!(effective.button_feedback, EffectLevel::Full);
    }

    #[test]
    fn balanced_profile_avoids_high_cost_blur_and_animated_wallpaper() {
        let settings = MotionSettings::for_profile(MotionProfile::Balanced);
        assert_eq!(settings.background_blur, EffectLevel::Off);
        assert!(!settings.animated_wallpaper);
        assert_eq!(settings.corner_radius, CornerRadius::Small);
    }

    #[test]
    fn expressive_profile_is_still_explicitly_opt_in() {
        let settings = MotionSettings::for_profile(MotionProfile::Expressive);
        assert_eq!(settings.profile, MotionProfile::Expressive);
        assert_eq!(settings.window_open_close, EffectLevel::Full);
        assert_eq!(settings.corner_radius, CornerRadius::Medium);
        assert!(!MotionSettings::default().reduce_motion);
    }

    #[test]
    fn settings_round_trip_through_toml() {
        let mut settings = MotionSettings::for_profile(MotionProfile::Balanced);
        settings.reduce_motion = true;
        let encoded = toml::to_string(&settings).expect("settings should serialize");
        let decoded: MotionSettings =
            toml::from_str(&encoded).expect("settings should deserialize");
        assert_eq!(decoded, settings);
    }

    #[test]
    fn missing_toml_fields_use_safe_defaults() {
        let decoded: MotionSettings =
            toml::from_str("profile = \"Subtle\"").expect("partial settings should load");
        assert_eq!(decoded, MotionSettings::default());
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
