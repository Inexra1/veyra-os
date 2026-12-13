//! Event-driven active-window and running-application discovery through the
//! wlroots foreign-toplevel protocol already used by Veyra's activation path.
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::thread;

use wayland_client::backend::ObjectId;
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};

/// A mapped application window reported by the compositor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunningWindow {
    pub app_id: String,
    pub title: String,
    pub active: bool,
}

struct WindowData {
    _handle: ZwlrForeignToplevelHandleV1,
    app_id: String,
    title: String,
    active: bool,
}

struct MonitorState {
    windows: HashMap<ObjectId, WindowData>,
    sender: Sender<Vec<RunningWindow>>,
}

impl MonitorState {
    fn publish(&self) {
        let mut windows: Vec<_> = self
            .windows
            .values()
            .filter(|window| !window.app_id.is_empty())
            .map(|window| RunningWindow {
                app_id: window.app_id.clone(),
                title: window.title.clone(),
                active: window.active,
            })
            .collect();
        windows.sort_by(|left, right| {
            right
                .active
                .cmp(&left.active)
                .then_with(|| left.app_id.cmp(&right.app_id))
                .then_with(|| left.title.cmp(&right.title))
        });
        let _ = self.sender.send(windows);
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for MonitorState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_registry::WlRegistry,
        _event: wl_registry::Event,
        _data: &GlobalListContents,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for MonitorState {
    fn event(
        state: &mut Self,
        _proxy: &ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } = event {
            drop(state.windows.insert(
                toplevel.id(),
                WindowData {
                    _handle: toplevel,
                    app_id: String::new(),
                    title: String::new(),
                    active: false,
                },
            ));
        }
    }
}

impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for MonitorState {
    fn event(
        state: &mut Self,
        proxy: &ZwlrForeignToplevelHandleV1,
        event: zwlr_foreign_toplevel_handle_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let id = proxy.id();
        match event {
            zwlr_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                if let Some(window) = state.windows.get_mut(&id) {
                    window.app_id = app_id;
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::Title { title } => {
                if let Some(window) = state.windows.get_mut(&id) {
                    window.title = title;
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::State { state: states } => {
                if let Some(window) = state.windows.get_mut(&id) {
                    window.active = state_contains_active(&states);
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::Done => state.publish(),
            zwlr_foreign_toplevel_handle_v1::Event::Closed => {
                proxy.destroy();
                drop(state.windows.remove(&id));
                state.publish();
            }
            _ => {}
        }
    }
}

fn state_contains_active(bytes: &[u8]) -> bool {
    bytes
        .chunks_exact(4)
        .any(|value| u32::from_le_bytes([value[0], value[1], value[2], value[3]]) == 2)
}

/// Start a lightweight Wayland event thread. Snapshots are sent after the
/// compositor's atomic `done` event; no compositor polling or custom IPC is
/// used. If the optional wlroots protocol is unavailable, an empty snapshot is
/// sent and the rest of the desktop continues to work.
pub fn spawn_toplevel_monitor(
    sender: Sender<Vec<RunningWindow>>,
) -> std::io::Result<thread::JoinHandle<()>> {
    thread::Builder::new()
        .name("veyra-toplevel-monitor".to_owned())
        .spawn(move || {
            let Ok(connection) = Connection::connect_to_env() else {
                return;
            };
            let Ok((globals, mut queue)) = registry_queue_init::<MonitorState>(&connection) else {
                return;
            };
            let handle = queue.handle();
            let Ok(_manager) =
                globals.bind::<ZwlrForeignToplevelManagerV1, _, _>(&handle, 1..=3, ())
            else {
                let _ = sender.send(Vec::new());
                return;
            };

            let mut state = MonitorState {
                windows: HashMap::new(),
                sender,
            };
            if queue.roundtrip(&mut state).is_err() {
                return;
            }
            while queue.blocking_dispatch(&mut state).is_ok() {}
        })
}

#[cfg(test)]
mod tests {
    use super::state_contains_active;

    fn encoded_states(states: &[u32]) -> Vec<u8> {
        states
            .iter()
            .flat_map(|state| state.to_le_bytes())
            .collect()
    }

    #[test]
    fn active_state_is_detected_from_wayland_state_array() {
        assert!(state_contains_active(&encoded_states(&[0, 2])));
        assert!(!state_contains_active(&encoded_states(&[0, 1, 3])));
        assert!(!state_contains_active(&[2, 0, 0]));
    }
}
