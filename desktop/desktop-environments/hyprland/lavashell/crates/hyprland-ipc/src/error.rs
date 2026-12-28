// SPDX-License-Identifier: GPL-3.0-only
use shlex::QuoteError;
use std::io;
use std::num::{ParseIntError, TryFromIntError};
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
#[error("{0:?} names no frame mode, only lens, grip or none")]
pub struct FrameModeRefusal(pub String);

#[derive(Debug, thiserror::Error)]
#[error("{0:?} names no direction a title bar opens in, only up or down")]
pub struct BarOpeningRefusal(pub String);

#[derive(Debug, thiserror::Error)]
#[error("{0:?} names no window placement, only free, maximized, left or right")]
pub struct PlacementRefusal(pub String);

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
    #[error("the {event} event names a frame mode that is not valid")]
    FrameMode {
        event: &'static str,
        #[source]
        source: FrameModeRefusal,
    },
    #[error("the {event} event names a direction a title bar opens in that is not valid")]
    BarOpening {
        event: &'static str,
        #[source]
        source: BarOpeningRefusal,
    },
    #[error("the {event} event names a window placement that is not valid")]
    Placement {
        event: &'static str,
        #[source]
        source: PlacementRefusal,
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
    #[error("the path {} is no UTF-8", .0.display())]
    PathNotText(PathBuf),
    #[error("the path {} cannot be part of a command line", path.display())]
    PathUnquotable {
        path: PathBuf,
        #[source]
        source: QuoteError,
    },
    #[error("the window list of Hyprland could not be read")]
    Clients(#[source] serde_json::Error),
    #[error("the monitor list of Hyprland could not be read")]
    Monitors(#[source] serde_json::Error),
    #[error("the frame modes of hyprland-frame could not be read")]
    FrameModes(#[source] serde_json::Error),
    #[error("the window placements of hyprland-frame could not be read")]
    Placements(#[source] serde_json::Error),
    #[error("the option {option} of Hyprland could not be read")]
    Option {
        option: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("the window rounding of Hyprland is {rounding}, which no window can have")]
    WindowRounding {
        rounding: i64,
        #[source]
        source: TryFromIntError,
    },
    #[error("the event stream of Hyprland could not be read")]
    Events(#[source] io::Error),
    #[error("the event stream of Hyprland could not be stopped")]
    StopEvents(#[source] io::Error),
}
