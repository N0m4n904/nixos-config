// SPDX-License-Identifier: GPL-3.0-only
use super::file_chooser::local_file;
use async_channel::{Receiver, Sender};
use std::path::PathBuf;
use zbus::fdo::RequestNameFlags;
use zbus::zvariant::{DeserializeDict, ObjectPath, Type};
use zbus::{Connection, interface};

const NAME: &str = "org.freedesktop.impl.portal.desktop.hyprland_desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";

pub struct BackgroundRequest {
    pub picture: PathBuf,
    pub response: Sender<BackgroundResponse>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackgroundResponse {
    Set,
    Failed,
}

impl BackgroundResponse {
    // https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Request.html
    // (checked 2026-12-26)
    const fn code(self) -> u32 {
        match self {
            Self::Set => 0,
            Self::Failed => 2,
        }
    }
}

pub async fn serve(session: &Connection) -> zbus::Result<Receiver<BackgroundRequest>> {
    let (requests, received) = async_channel::unbounded();
    let placed = session
        .object_server()
        .at(PATH, WallpaperBackend { requests })
        .await?;
    let owned = session
        .request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into())
        .await?;
    log::debug!("the wallpaper portal was placed ({placed}) and its name is owned ({owned:?})");
    Ok(received)
}

struct WallpaperBackend {
    requests: Sender<BackgroundRequest>,
}

#[derive(DeserializeDict, Type)]
#[zvariant(
    signature = "dict",
    rename_all = "kebab-case",
    crate = "zbus::zvariant"
)]
struct BackgroundOptions {
    show_preview: Option<bool>,
    set_on: Option<String>,
}

// https://github.com/flatpak/xdg-desktop-portal/blob/main/data/org.freedesktop.impl.portal.Wallpaper.xml
// (checked 2026-12-26)
#[interface(name = "org.freedesktop.impl.portal.Wallpaper")]
impl WallpaperBackend {
    #[zbus(name = "SetWallpaperURI")]
    async fn set_wallpaper_uri(
        &self,
        handle: ObjectPath<'_>,
        app_id: &str,
        parent_window: &str,
        uri: &str,
        options: BackgroundOptions,
    ) -> u32 {
        log::debug!(
            "{app_id:?} asks for a background at {handle} from window {parent_window:?}, to be set on {:?}, previewed: {:?}",
            options.set_on,
            options.show_preview
        );
        self.set(uri).await.code()
    }
}

impl WallpaperBackend {
    async fn set(&self, uri: &str) -> BackgroundResponse {
        let Some(picture) = local_file(uri) else {
            log::warn!("a background that is no local file was refused");
            return BackgroundResponse::Failed;
        };
        let (response, responded) = async_channel::bounded(1);
        let request = BackgroundRequest { picture, response };
        if let Err(refusal) = self.requests.send(request).await {
            log::warn!("a background was asked for too late: {refusal}");
            return BackgroundResponse::Failed;
        }
        (responded.recv().await).unwrap_or(BackgroundResponse::Failed)
    }
}
