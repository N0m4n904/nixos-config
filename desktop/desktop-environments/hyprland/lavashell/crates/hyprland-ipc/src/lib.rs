// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]

mod client;
mod error;
mod event;
mod instance;
mod integer_option;
mod special_workspace;
mod window_address;

pub use client::Client;
pub use error::{
    EventRefusal, InstanceError, RequestError, SpecialWorkspaceRefusal, WindowAddressRefusal,
};
pub use event::WindowEvent;
pub use instance::{Events, EventsStopper, Instance};
pub use special_workspace::SpecialWorkspace;
pub use window_address::WindowAddress;
