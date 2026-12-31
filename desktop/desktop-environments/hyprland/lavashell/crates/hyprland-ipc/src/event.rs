// SPDX-License-Identifier: GPL-3.0-only
use crate::{BarOpening, EventRefusal, FrameMode, Placement, VolumeKey, WindowAddress};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowEvent {
    Opened(WindowAddress),
    Closed(WindowAddress),
    Retitled {
        address: WindowAddress,
        title: String,
    },
    Reframed {
        address: WindowAddress,
        mode: FrameMode,
    },
    BarOpening {
        address: WindowAddress,
        opening: BarOpening,
    },
    Placed {
        address: WindowAddress,
        placement: Placement,
    },
    Moved(WindowAddress),
    Focused,
    MonitorFocused(String),
    MonitorsChanged,
    FullscreenChanged,
    WorkspaceShown,
    OverviewToggled,
    VolumeKeyPressed(VolumeKey),
    WallpaperChanged,
    DesktopVisibilityChanged,
}

const OPENED: &str = "openwindow";
const CLOSED: &str = "closewindow";
const RETITLED: &str = "windowtitlev2";
const REFRAMED: &str = "framemode";
const BAR_OPENING: &str = "framebaropening";
const PLACED: &str = "frameplacement";
const MOVED: &str = "movewindowv2";
const FOCUSED: &str = "activewindowv2";
const MONITOR_FOCUSED: &str = "focusedmonv2";
const MONITOR_ADDED: &str = "monitoraddedv2";
const MONITOR_REMOVED: &str = "monitorremovedv2";
const FULLSCREEN_CHANGED: &str = "fullscreen";
const WORKSPACE_SHOWN: &str = "workspacev2";
const CUSTOM: &str = "custom";
const OVERVIEW_TOGGLED: &str = env!("HYPRLAND_OVERVIEW_EVENT");
const MONITOR_LAYOUT_CHANGED: &str = env!("HYPRLAND_MONITOR_LAYOUT_EVENT");
pub(crate) const WALLPAPER_CHANGED: &str = "wallpaper-changed";
pub(crate) const DESKTOP_VISIBILITY_CHANGED: &str = "desktop-visibility-changed";

impl WindowEvent {
    pub(crate) fn parse(line: &str) -> Result<Option<Self>, EventRefusal> {
        let (name, data) = line
            .split_once(">>")
            .ok_or_else(|| EventRefusal::NoSeparator(line.to_owned()))?;
        let event = match name {
            OPENED => Self::Opened(split_address(OPENED, data)?.0),
            CLOSED => Self::Closed(address(CLOSED, data)?),
            RETITLED => {
                let (address, title) = split_address(RETITLED, data)?;
                Self::Retitled {
                    address,
                    title: title.to_owned(),
                }
            }
            REFRAMED => {
                let (address, mode) = split_address(REFRAMED, data)?;
                Self::Reframed {
                    address,
                    mode: mode.parse().map_err(|source| EventRefusal::FrameMode {
                        event: REFRAMED,
                        source,
                    })?,
                }
            }
            BAR_OPENING => {
                let (address, opening) = split_address(BAR_OPENING, data)?;
                Self::BarOpening {
                    address,
                    opening: opening.parse().map_err(|source| EventRefusal::BarOpening {
                        event: BAR_OPENING,
                        source,
                    })?,
                }
            }
            PLACED => {
                let (address, placement) = split_address(PLACED, data)?;
                Self::Placed {
                    address,
                    placement: placement
                        .parse()
                        .map_err(|source| EventRefusal::Placement {
                            event: PLACED,
                            source,
                        })?,
                }
            }
            MOVED => Self::Moved(split_address(MOVED, data)?.0),
            FOCUSED => Self::Focused,
            MONITOR_FOCUSED => Self::MonitorFocused(
                split_field(MONITOR_FOCUSED, data, "after the monitor name")?
                    .0
                    .to_owned(),
            ),
            MONITOR_ADDED | MONITOR_REMOVED => Self::MonitorsChanged,
            FULLSCREEN_CHANGED => Self::FullscreenChanged,
            WORKSPACE_SHOWN => Self::WorkspaceShown,
            CUSTOM if data == OVERVIEW_TOGGLED => Self::OverviewToggled,
            CUSTOM if data == MONITOR_LAYOUT_CHANGED => Self::MonitorsChanged,
            CUSTOM if data == WALLPAPER_CHANGED => Self::WallpaperChanged,
            CUSTOM if data == DESKTOP_VISIBILITY_CHANGED => Self::DesktopVisibilityChanged,
            CUSTOM => return Ok(VolumeKey::of_event(data).map(Self::VolumeKeyPressed)),
            _ => return Ok(None),
        };
        Ok(Some(event))
    }
}

fn split_address<'a>(
    event: &'static str,
    data: &'a str,
) -> Result<(WindowAddress, &'a str), EventRefusal> {
    let (digits, rest) = split_field(event, data, "after the address")?;
    Ok((address(event, digits)?, rest))
}

fn split_field<'a>(
    event: &'static str,
    data: &'a str,
    field: &'static str,
) -> Result<(&'a str, &'a str), EventRefusal> {
    data.split_once(',')
        .ok_or_else(|| EventRefusal::MissingField {
            event,
            field,
            data: data.to_owned(),
        })
}

fn address(event: &'static str, digits: &str) -> Result<WindowAddress, EventRefusal> {
    WindowAddress::from_event_field(digits)
        .map_err(|source| EventRefusal::Address { event, source })
}

#[cfg(test)]
mod tests;
