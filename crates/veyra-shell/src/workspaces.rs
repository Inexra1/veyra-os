//! Event-driven workspace discovery through the standard ext-workspace protocol.
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::thread;

use wayland_client::backend::ObjectId;
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::ext::workspace::v1::client::{
    ext_workspace_group_handle_v1::{self, ExtWorkspaceGroupHandleV1},
    ext_workspace_handle_v1::{self, ExtWorkspaceHandleV1, State},
    ext_workspace_manager_v1::{self, ExtWorkspaceManagerV1},
};

/// A compositor-reported workspace and its current active state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceSnapshot {
    pub name: String,
    pub active: bool,
}

struct WorkspaceData {
    _proxy: ExtWorkspaceHandleV1,
    name: String,
    active: bool,
}

struct WorkspaceMonitor {
    workspaces: HashMap<ObjectId, WorkspaceData>,
    groups: HashMap<ObjectId, ExtWorkspaceGroupHandleV1>,
    sender: Sender<Vec<WorkspaceSnapshot>>,
}

impl WorkspaceMonitor {
    fn publish(&self) {
        let mut workspaces: Vec<_> = self
            .workspaces
            .values()
            .filter(|workspace| !workspace.name.is_empty())
            .map(|workspace| WorkspaceSnapshot {
                name: workspace.name.clone(),
                active: workspace.active,
            })
            .collect();
        workspaces.sort_by(|left, right| left.name.cmp(&right.name));
        let _ = self.sender.send(workspaces);
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for WorkspaceMonitor {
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

impl Dispatch<ExtWorkspaceManagerV1, ()> for WorkspaceMonitor {
    fn event(
        state: &mut Self,
        _proxy: &ExtWorkspaceManagerV1,
        event: ext_workspace_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            ext_workspace_manager_v1::Event::Workspace { workspace } => {
                state
                    .workspaces
                    .insert(
                        workspace.id(),
                        WorkspaceData {
                            _proxy: workspace,
                            name: String::new(),
                            active: false,
                        },
                    );
            }
            ext_workspace_manager_v1::Event::WorkspaceGroup { workspace_group } => {
                state.groups.insert(workspace_group.id(), workspace_group);
            }
            ext_workspace_manager_v1::Event::Done => state.publish(),
            ext_workspace_manager_v1::Event::Finished => {}
            _ => {}
        }
    }
}

impl Dispatch<ExtWorkspaceHandleV1, ()> for WorkspaceMonitor {
    fn event(
        state: &mut Self,
        proxy: &ExtWorkspaceHandleV1,
        event: ext_workspace_handle_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let id = proxy.id();
        match event {
            ext_workspace_handle_v1::Event::Name { name } => {
                if let Some(workspace) = state.workspaces.get_mut(&id) {
                    workspace.name = name;
                }
            }
            ext_workspace_handle_v1::Event::State { state: flags } => {
                if let Some(workspace) = state.workspaces.get_mut(&id) {
                    workspace.active = flags.contains(State::Active);
                }
            }
            ext_workspace_handle_v1::Event::Removed => {
                proxy.destroy();
                state.workspaces.remove(&id);
                state.publish();
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtWorkspaceGroupHandleV1, ()> for WorkspaceMonitor {
    fn event(
        state: &mut Self,
        proxy: &ExtWorkspaceGroupHandleV1,
        event: ext_workspace_group_handle_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let ext_workspace_group_handle_v1::Event::Removed = event {
            proxy.destroy();
            state.groups.remove(&proxy.id());
        }
    }
}

/// Start a lightweight Wayland event thread. Snapshots are sent after the
/// compositor's atomic done event; no compositor polling or custom IPC is used.
pub fn spawn_workspace_monitor(
    sender: Sender<Vec<WorkspaceSnapshot>>,
) -> std::io::Result<thread::JoinHandle<()>> {
    thread::Builder::new()
        .name("veyra-workspace-monitor".to_owned())
        .spawn(move || {
            let Ok(connection) = Connection::connect_to_env() else {
                let _ = sender.send(Vec::new());
                return;
            };
            let Ok((globals, mut queue)) = registry_queue_init::<WorkspaceMonitor>(&connection)
            else {
                let _ = sender.send(Vec::new());
                return;
            };
            let handle = queue.handle();
            let Ok(_manager) = globals.bind::<ExtWorkspaceManagerV1, _, _>(&handle, 1..=1, ())
            else {
                let _ = sender.send(Vec::new());
                return;
            };

            let mut state = WorkspaceMonitor {
                workspaces: HashMap::new(),
                groups: HashMap::new(),
                sender,
            };
            if queue.roundtrip(&mut state).is_err() {
                return;
            }
            while queue.blocking_dispatch(&mut state).is_ok() {}
        })
}
