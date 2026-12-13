//! Lightweight state models for the Veyra panel and dock.
//!
//! This crate deliberately has no GUI dependency. The graphical shell can
//! render these models without coupling desktop policy to a widget toolkit.

use std::collections::HashSet;

/// Which standard information groups the top panel should display.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PanelSection {
    Workspaces,
    Clock,
    Network,
    Audio,
    Battery,
}

/// User-visible placement of the desktop dock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DockPosition {
    Bottom,
    Left,
    Right,
}

/// A stable application identity and user-facing label for a dock entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockItem {
    pub desktop_id: String,
    pub label: String,
    pub pinned: bool,
    pub running: bool,
}

/// Basic Veyra panel preferences.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PanelConfig {
    pub show_brand_mark: bool,
    pub sections: Vec<PanelSection>,
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self {
            show_brand_mark: true,
            sections: vec![
                PanelSection::Workspaces,
                PanelSection::Clock,
                PanelSection::Network,
                PanelSection::Audio,
                PanelSection::Battery,
            ],
        }
    }
}

/// Dock preferences. Magnification is intentionally disabled by default.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockConfig {
    pub position: DockPosition,
    pub magnification: bool,
    pub show_running_indicators: bool,
    pub auto_hide: bool,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            position: DockPosition::Bottom,
            magnification: false,
            show_running_indicators: true,
            auto_hide: false,
        }
    }
}

/// Parse the user's dock pin list.
///
/// Each non-comment line contains a safe desktop file ID and display label
/// separated by a vertical bar. Malformed, path-like and duplicate IDs are
/// ignored so one bad entry cannot prevent the desktop from starting.
pub fn parse_dock_pins(contents: &str) -> Vec<DockItem> {
    let mut seen = HashSet::new();
    contents
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (desktop_id, label) = line.split_once('|')?;
            let desktop_id = desktop_id.trim();
            let label = label.trim();
            if label.is_empty() || !valid_desktop_id(desktop_id) || !seen.insert(desktop_id) {
                return None;
            }
            Some(DockItem {
                desktop_id: desktop_id.to_owned(),
                label: label.to_owned(),
                pinned: true,
                running: false,
            })
        })
        .collect()
}

fn valid_desktop_id(desktop_id: &str) -> bool {
    desktop_id.len() <= 255
        && desktop_id.ends_with(".desktop")
        && desktop_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

/// Map a desktop file ID to its application ID when the mapping is known.
/// Most third-party desktop entries use the desktop ID without its `.desktop`
/// suffix as the Wayland app ID, so that safe, data-driven fallback is also
/// returned for applications such as WordCraft, BlueJ and Brave.
pub fn wayland_app_id_for_dock_entry(desktop_id: &str) -> Option<&str> {
    match desktop_id {
        "veyra-launcher.desktop" => Some("org.veyra.Launcher"),
        "pcmanfm.desktop" => Some("pcmanfm"),
        "foot.desktop" => Some("foot"),
        "org.veyra.Settings.desktop" => Some("org.veyra.Settings"),
        _ => desktop_id.strip_suffix(".desktop"),
    }
}

/// Build the subset of pinned dock entries that currently have a mapped
/// Wayland window. The caller supplies application IDs from compositor events.
pub fn running_dock_entries(pinned: &[DockItem], running_app_ids: &[String]) -> Vec<DockItem> {
    pinned
        .iter()
        .filter(|item| {
            wayland_app_id_for_dock_entry(&item.desktop_id).is_some_and(|app_id| {
                running_app_ids
                    .iter()
                    .any(|running_id| running_id == app_id)
            })
        })
        .cloned()
        .map(|mut item| {
            item.pinned = false;
            item.running = true;
            item
        })
        .collect()
}

/// Merge pinned and running applications without showing duplicates.
///
/// Pinned applications retain their configured order. Running-only
/// applications are appended in the order supplied by the window tracker.
pub fn visible_dock_items(pinned: &[DockItem], running: &[DockItem]) -> Vec<DockItem> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();

    for item in pinned.iter().chain(running.iter()) {
        if seen.insert(item.desktop_id.clone()) {
            let mut visible = item.clone();
            visible.pinned = pinned
                .iter()
                .any(|entry| entry.desktop_id == item.desktop_id);
            visible.running = running
                .iter()
                .any(|entry| entry.desktop_id == item.desktop_id);
            result.push(visible);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::{
        parse_dock_pins, running_dock_entries, visible_dock_items, wayland_app_id_for_dock_entry,
        DockConfig, DockItem, DockPosition, PanelConfig, PanelSection,
    };

    fn item(id: &str, pinned: bool, running: bool) -> DockItem {
        DockItem {
            desktop_id: format!("{id}.desktop"),
            label: id.to_owned(),
            pinned,
            running,
        }
    }

    #[test]
    fn panel_defaults_to_expected_sections() {
        let panel = PanelConfig::default();
        assert!(panel.show_brand_mark);
        assert!(panel.sections.contains(&PanelSection::Clock));
        assert!(panel.sections.contains(&PanelSection::Workspaces));
    }

    #[test]
    fn dock_defaults_to_bottom_without_magnification() {
        let dock = DockConfig::default();
        assert_eq!(dock.position, DockPosition::Bottom);
        assert!(!dock.magnification);
        assert!(dock.show_running_indicators);
    }

    #[test]
    fn dock_keeps_pinned_order_and_adds_running_apps_once() {
        let pinned = vec![item("Files", true, false), item("Browser", true, true)];
        let running = vec![item("Browser", false, true), item("Terminal", false, true)];
        let visible = visible_dock_items(&pinned, &running);

        let ids: Vec<&str> = visible.iter().map(|entry| entry.label.as_str()).collect();
        assert_eq!(ids, ["Files", "Browser", "Terminal"]);
        assert!(visible[1].pinned && visible[1].running);
        assert!(!visible[2].pinned && visible[2].running);
    }

    #[test]
    fn dock_pin_file_parses_valid_entries_and_ignores_invalid_lines() {
        let pins = parse_dock_pins(
            "# Veyra dock pins

foot.desktop|Terminal
pcmanfm.desktop|Files
invalid
../bad.desktop|Bad
missing-label.desktop|
foot.desktop|Duplicate",
        );
        assert_eq!(pins.len(), 2);
        assert_eq!(pins[0].desktop_id, "foot.desktop");
        assert_eq!(pins[0].label, "Terminal");
        assert!(pins.iter().all(|entry| entry.pinned && !entry.running));
    }

    #[test]
    fn dock_entries_map_to_their_wayland_application_ids() {
        assert_eq!(
            wayland_app_id_for_dock_entry("veyra-launcher.desktop"),
            Some("org.veyra.Launcher")
        );
        assert_eq!(
            wayland_app_id_for_dock_entry("pcmanfm.desktop"),
            Some("pcmanfm")
        );
        assert_eq!(
            wayland_app_id_for_dock_entry("ai.storyteller.wordcraft.desktop"),
            Some("ai.storyteller.wordcraft")
        );
        assert_eq!(
            wayland_app_id_for_dock_entry("bluej.desktop"),
            Some("bluej")
        );
        assert_eq!(wayland_app_id_for_dock_entry("unknown"), None);
    }

    #[test]
    fn running_dock_entries_only_marks_matching_pinned_apps() {
        let pinned = parse_dock_pins(
            "veyra-launcher.desktop|Apps
foot.desktop|Terminal
pcmanfm.desktop|Files",
        );
        let running =
            running_dock_entries(&pinned, &["foot".to_owned(), "unrelated.app".to_owned()]);
        assert_eq!(running.len(), 1);
        assert_eq!(running[0].desktop_id, "foot.desktop");
        assert!(!running[0].pinned);
        assert!(running[0].running);
    }

    #[test]
    fn installed_desktop_app_ids_can_be_pinned_and_marked_running() {
        let pinned = parse_dock_pins(
            "ai.storyteller.wordcraft.desktop|WordCraft\nbluej.desktop|BlueJ\nbrave-browser.desktop|Brave",
        );
        let running = running_dock_entries(
            &pinned,
            &[
                "ai.storyteller.wordcraft".to_owned(),
                "brave-browser".to_owned(),
            ],
        );
        assert_eq!(running.len(), 2);
        assert_eq!(running[0].desktop_id, "ai.storyteller.wordcraft.desktop");
        assert_eq!(running[1].desktop_id, "brave-browser.desktop");
    }

    #[test]
    fn empty_dock_has_no_items() {
        assert!(visible_dock_items(&[], &[]).is_empty());
    }
}
