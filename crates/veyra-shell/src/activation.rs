//! Activate an existing application window through labwc's standard
//! foreign-toplevel management protocol.
use std::collections::HashMap;

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};

#[derive(Default)]
struct ActivationState {
    handles: HashMap<wayland_client::backend::ObjectId, ZwlrForeignToplevelHandleV1>,
    app_ids: HashMap<wayland_client::backend::ObjectId, String>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for ActivationState {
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

impl Dispatch<wl_seat::WlSeat, ()> for ActivationState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_seat::WlSeat,
        _event: wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for ActivationState {
    fn event(
        state: &mut Self,
        _proxy: &ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } = event {
            drop(state.handles.insert(toplevel.id(), toplevel));
        }
    }
}

impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for ActivationState {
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
                drop(state.app_ids.insert(id, app_id));
            }
            zwlr_foreign_toplevel_handle_v1::Event::Closed => {
                drop(state.app_ids.remove(&id));
                drop(state.handles.remove(&id));
                proxy.destroy();
            }
            _ => {}
        }
    }
}

/// Ask the compositor to activate an existing window for this application ID.
/// Returns false if the protocol, seat, or matching window is unavailable.
pub fn activate_application(app_id: &str) -> bool {
    let Ok(connection) = Connection::connect_to_env() else {
        return false;
    };
    let Ok((globals, mut queue)) = registry_queue_init::<ActivationState>(&connection) else {
        return false;
    };
    let handle = queue.handle();

    let Ok(_manager) = globals.bind::<ZwlrForeignToplevelManagerV1, _, _>(&handle, 1..=3, ())
    else {
        return false;
    };
    let Ok(seat) = globals.bind::<wl_seat::WlSeat, _, _>(&handle, 1..=1, ()) else {
        return false;
    };

    let mut state = ActivationState::default();
    if queue.roundtrip(&mut state).is_err() {
        return false;
    }

    let target = state.app_ids.iter().find_map(|(id, found_app_id)| {
        (found_app_id == app_id)
            .then(|| state.handles.get(id))
            .flatten()
    });
    let Some(target) = target else {
        return false;
    };

    target.activate(&seat);
    connection.flush().is_ok()
}
