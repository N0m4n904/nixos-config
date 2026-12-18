// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]

mod bar_opening;
mod client;
mod error;
mod event;
mod frame_mode;
mod instance;
mod integer_option;
mod lua_string;
mod monitor;
mod special_workspace;
mod window_address;
mod workspace;

pub use bar_opening::BarOpening;
pub use client::{Client, Fullscreen};
pub use error::{
    BarOpeningRefusal, EventRefusal, FrameModeRefusal, InstanceError, RequestError,
    SpecialWorkspaceRefusal, WindowAddressRefusal,
};
pub use event::WindowEvent;
pub use frame_mode::{FrameMode, WindowFrameMode};
pub use instance::{Events, EventsStopper, Instance};
pub use monitor::Monitor;
pub use special_workspace::SpecialWorkspace;
pub use window_address::WindowAddress;
pub use workspace::{NormalWorkspace, Workspace};
