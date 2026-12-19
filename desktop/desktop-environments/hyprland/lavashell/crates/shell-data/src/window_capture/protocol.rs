// SPDX-License-Identifier: GPL-3.0-only
pub(super) use wayland_client;
use wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1;
use wayland_protocols_wlr::foreign_toplevel::v1::client::zwlr_foreign_toplevel_handle_v1;

pub mod __interfaces {
    use wayland_client::backend as wayland_backend;
    use wayland_protocols::ext::foreign_toplevel_list::v1::client::__interfaces::{
        EXT_FOREIGN_TOPLEVEL_HANDLE_V1_INTERFACE, ext_foreign_toplevel_handle_v1_interface,
    };
    use wayland_protocols_wlr::foreign_toplevel::v1::client::__interfaces::{
        ZWLR_FOREIGN_TOPLEVEL_HANDLE_V1_INTERFACE, zwlr_foreign_toplevel_handle_v1_interface,
    };

    include!(concat!(env!("OUT_DIR"), "/toplevel_mapping_interfaces.rs"));
}

use self::__interfaces::{
    HYPRLAND_TOPLEVEL_MAPPING_MANAGER_V1_INTERFACE,
    HYPRLAND_TOPLEVEL_WINDOW_MAPPING_HANDLE_V1_INTERFACE,
};

include!(concat!(env!("OUT_DIR"), "/toplevel_mapping_client.rs"));
