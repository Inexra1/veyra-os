//! Event-driven running-window discovery through the standard Wayland
//! ext-foreign-toplevel-list protocol supported by labwc.
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::thread;

use wayland_client::backend::ObjectId;
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{
        self, ExtForeignToplevelHandleV1,
    },
    ext_foreign_toplevel_list_v1::{
        self, ExtForeignToplevelListV1,
    },
};

/// A mapped application window reported by the compositor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunningWindow {
    pub app_id: String,
    pub title: String,
}

#[derive(Default)]
struct WindowData {
    app_id: String,
    title: String,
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
            })
            .collect();
        windows.sort_by(|left, right| {
            left.app_id
                .cmp(&right.app_id)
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

impl Dispatch<ExtForeignToplevelListV1, ()> for MonitorState {
    fn event(
        state: &mut Self,
        _proxy: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            state.windows.insert(toplevel.id(), WindowData::default());
        }
    }
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for MonitorState {
    fn event(
        state: &mut Self,
        proxy: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let id = proxy.id();
        match event {
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                if let Some(window) = state.windows.get_mut(&id) {
                    window.app_id = app_id;
                }
            }
            ext_foreign_toplevel_handle_v1::Event::Title { title } => {
                if let Some(window) = state.windows.get_mut(&id) {
                    window.title = title;
                }
            }
            ext_foreign_toplevel_handle_v1::Event::Done => state.publish(),
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                proxy.destroy();
                state.windows.remove(&id);
                state.publish();
            }
            ext_foreign_toplevel_handle_v1::Event::Identifier { .. } => {}
            _ => {}
        }
    }
}

/// Start a lightweight Wayland event thread that sends snapshots when windows
/// appear, change metadata, or close. It exits automatically if the compositor
/// does not advertise the optional protocol or the Wayland connection closes.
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
                globals.bind::<ExtForeignToplevelListV1, _, _>(&handle, 1..=1, ())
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
