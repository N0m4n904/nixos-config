// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]

mod client;
mod error;
mod event;
mod instance;
mod window_address;

pub use client::Client;
pub use error::{EventRefusal, InstanceError, RequestError, WindowAddressRefusal};
pub use event::WindowEvent;
pub use instance::{Events, EventsStopper, Instance};
pub use window_address::WindowAddress;
