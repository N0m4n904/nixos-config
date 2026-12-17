// SPDX-License-Identifier: GPL-3.0-only
use std::io;
use std::num::ParseIntError;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum WindowAddressRefusal {
    #[error("the window address {0:?} does not start with 0x")]
    NoHexPrefix(String),
    #[error("the window address {text:?} is not a hexadecimal number")]
    NotHex {
        text: String,
        #[source]
        source: ParseIntError,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum EventRefusal {
    #[error("the event line {0:?} has no >> between its name and its data")]
    NoSeparator(String),
    #[error("the {event} event {data:?} lacks the field {field}")]
    MissingField {
        event: &'static str,
        field: &'static str,
        data: String,
    },
    #[error("the {event} event names a window address that is not valid")]
    Address {
        event: &'static str,
        #[source]
        source: WindowAddressRefusal,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum InstanceError {
    #[error("{0} is not set, so the Hyprland instance cannot be found")]
    Unset(&'static str),
}

#[derive(Debug, thiserror::Error)]
pub enum RequestError {
    #[error("the Hyprland socket {path} could not be reached")]
    Connect {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the request could not be sent to Hyprland")]
    Send(#[source] io::Error),
    #[error("the answer of Hyprland could not be read")]
    Receive(#[source] io::Error),
    #[error("Hyprland refused the request: {0}")]
    Refused(String),
    #[error("the window list of Hyprland could not be read")]
    Clients(#[source] serde_json::Error),
    #[error("the event stream of Hyprland could not be read")]
    Events(#[source] io::Error),
    #[error("the event stream of Hyprland could not be stopped")]
    StopEvents(#[source] io::Error),
}
