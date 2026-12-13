//! Application discovery and search for the Veyra launcher.
//!
//! Rust owns the launcher's data model and search behaviour. A small C bridge
//! uses GLib's desktop application API to discover and launch installed apps.

use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr::NonNull;

unsafe extern "C" {
    fn veyra_app_catalog_new() -> *mut c_void;
    fn veyra_app_catalog_free(catalog: *mut c_void);
    fn veyra_app_catalog_refresh(catalog: *mut c_void);
    fn veyra_app_catalog_count(catalog: *const c_void) -> usize;
    fn veyra_app_catalog_id_at(catalog: *const c_void, index: usize) -> *const c_char;
    fn veyra_app_catalog_name_at(catalog: *const c_void, index: usize) -> *const c_char;
    fn veyra_app_catalog_executable_at(catalog: *const c_void, index: usize) -> *const c_char;
    fn veyra_app_catalog_launch(catalog: *const c_void, desktop_id: *const c_char) -> i32;
}

/// A desktop application visible to the launcher.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppEntry {
    pub desktop_id: String,
    pub name: String,
    pub executable: String,
}

/// Owns the native GLib application catalog.
pub struct AppCatalog {
    native: NonNull<c_void>,
}

impl AppCatalog {
    /// Discover applications from the current user's desktop application database.
    pub fn load() -> Option<Self> {
        // SAFETY: the C constructor returns either a valid owned pointer or null.
        let native = unsafe { veyra_app_catalog_new() };
        NonNull::new(native).map(|native| Self { native })
    }

    /// Refresh the catalog after applications are installed or removed.
    pub fn refresh(&mut self) {
        // SAFETY: native is uniquely owned by this catalog and remains valid.
        unsafe { veyra_app_catalog_refresh(self.native.as_ptr()) };
    }

    /// Copy the current catalog into Rust-owned values.
    pub fn entries(&self) -> Vec<AppEntry> {
        // SAFETY: native is owned by self and remains alive for this call.
        let count = unsafe { veyra_app_catalog_count(self.native.as_ptr()) };
        (0..count)
            .filter_map(|index| {
                // SAFETY: each getter returns a borrowed string valid while the
                // native catalog remains alive. We immediately copy each string.
                unsafe {
                    let desktop_id =
                        copy_native_string(veyra_app_catalog_id_at(self.native.as_ptr(), index))?;
                    let name =
                        copy_native_string(veyra_app_catalog_name_at(self.native.as_ptr(), index))?;
                    let executable = copy_native_string(veyra_app_catalog_executable_at(
                        self.native.as_ptr(),
                        index,
                    ))
                    .unwrap_or_default();

                    Some(AppEntry {
                        desktop_id,
                        name,
                        executable,
                    })
                }
            })
            .collect()
    }

    /// Launch an application by its exact desktop-file identifier.
    pub fn launch(&self, desktop_id: &str) -> bool {
        let Ok(desktop_id) = CString::new(desktop_id) else {
            return false;
        };

        // SAFETY: the C function only reads the NUL-terminated ID during the call.
        unsafe { veyra_app_catalog_launch(self.native.as_ptr(), desktop_id.as_ptr()) != 0 }
    }
}

impl Drop for AppCatalog {
    fn drop(&mut self) {
        // SAFETY: this is the unique owner of the native catalog.
        unsafe { veyra_app_catalog_free(self.native.as_ptr()) };
    }
}

unsafe fn copy_native_string(value: *const c_char) -> Option<String> {
    if value.is_null() {
        return None;
    }

    // SAFETY: callers only pass borrowed NUL-terminated strings from GLib.
    Some(
        unsafe { CStr::from_ptr(value) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// Search applications by name, desktop ID or executable.
///
/// All query words must match. Prefix matches rank ahead of ordinary
/// substring matches, making short queries useful without a heavy fuzzy
/// matching dependency.
pub fn search_apps<'a>(apps: &'a [AppEntry], query: &str) -> Vec<&'a AppEntry> {
    let terms: Vec<String> = query
        .split_whitespace()
        .map(|term| term.to_lowercase())
        .collect();

    if terms.is_empty() {
        let mut results: Vec<&AppEntry> = apps.iter().collect();
        results.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.desktop_id.cmp(&right.desktop_id))
        });
        return results;
    }

    let mut ranked: Vec<(u8, &AppEntry)> =
        apps.iter()
            .filter_map(|app| {
                let name = app.name.to_lowercase();
                let id = app.desktop_id.to_lowercase();
                let executable = app.executable.to_lowercase();

                if !terms.iter().all(|term| {
                    name.contains(term) || id.contains(term) || executable.contains(term)
                }) {
                    return None;
                }

                let rank = if name == terms.join(" ") {
                    0
                } else if terms.iter().all(|term| name.starts_with(term)) {
                    1
                } else if terms.iter().all(|term| name.contains(term)) {
                    2
                } else {
                    3
                };

                Some((rank, app))
            })
            .collect();

    ranked.sort_by(|(left_rank, left), (right_rank, right)| {
        left_rank
            .cmp(right_rank)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.desktop_id.cmp(&right.desktop_id))
    });

    ranked.into_iter().map(|(_, app)| app).collect()
}

#[cfg(test)]
mod tests {
    use super::{search_apps, AppEntry};

    fn sample_apps() -> Vec<AppEntry> {
        vec![
            AppEntry {
                desktop_id: "org.example.Terminal.desktop".into(),
                name: "Terminal".into(),
                executable: "foot".into(),
            },
            AppEntry {
                desktop_id: "org.example.Browser.desktop".into(),
                name: "Web Browser".into(),
                executable: "chromium".into(),
            },
            AppEntry {
                desktop_id: "org.example.Settings.desktop".into(),
                name: "Settings".into(),
                executable: "veyra-settings".into(),
            },
        ]
    }

    #[test]
    fn empty_query_returns_alphabetical_results() {
        let apps = sample_apps();
        let results = search_apps(&apps, "  ");
        let names: Vec<&str> = results.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(names, ["Settings", "Terminal", "Web Browser"]);
    }

    #[test]
    fn search_matches_names_case_insensitively() {
        let apps = sample_apps();
        let results = search_apps(&apps, "WEB");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Web Browser");
    }

    #[test]
    fn search_matches_executable_and_desktop_id() {
        let apps = sample_apps();
        assert_eq!(search_apps(&apps, "chromium")[0].name, "Web Browser");
        assert_eq!(
            search_apps(&apps, "org.example.Settings")[0].name,
            "Settings"
        );
    }

    #[test]
    fn multiple_terms_must_all_match() {
        let apps = sample_apps();
        assert!(search_apps(&apps, "web terminal").is_empty());
        assert_eq!(search_apps(&apps, "web chromium").len(), 1);
    }

    #[test]
    fn exact_name_ranks_before_substring_matches() {
        let apps = vec![
            AppEntry {
                desktop_id: "a.desktop".into(),
                name: "Text Editor Advanced".into(),
                executable: "editor-advanced".into(),
            },
            AppEntry {
                desktop_id: "b.desktop".into(),
                name: "Text Editor".into(),
                executable: "editor".into(),
            },
        ];
        let results = search_apps(&apps, "Text Editor");
        assert_eq!(results[0].name, "Text Editor");
    }
}
