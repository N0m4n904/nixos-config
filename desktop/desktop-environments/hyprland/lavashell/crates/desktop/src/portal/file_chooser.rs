// SPDX-License-Identifier: GPL-3.0-only
use futures_lite::StreamExt;
use std::path::PathBuf;
use url::Url;
use zbus::names::UniqueName;
use zbus::zvariant::{DeserializeDict, ObjectPath, OwnedObjectPath, SerializeDict, Type};
use zbus::{Connection, proxy};

const TITLE: &str = "Choose a Wallpaper";
const ACCEPT: &str = "Select";
const PICTURES: &str = "Pictures";
const HANDLE_TOKEN: &str = "hyprland_desktop_wallpaper";
const NO_PARENT_WINDOW: &str = "";
const MIME_TYPES: [&str; 6] = [
    "image/png",
    "image/jpeg",
    "image/webp",
    "image/gif",
    "image/bmp",
    "image/tiff",
];

// https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html
// (checked 2026-12-26): in a filter, 1 marks a MIME type and 0 a file name pattern.
const MIME_TYPE: u32 = 1;

// https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Request.html
// (checked 2026-12-26)
const PICKED: u32 = 0;
const CANCELLED: u32 = 1;

type Filter = (&'static str, Vec<(u32, &'static str)>);

#[derive(SerializeDict, Type)]
#[zvariant(signature = "dict", crate = "zbus::zvariant")]
struct DialogOptions {
    handle_token: &'static str,
    accept_label: &'static str,
    filters: Vec<Filter>,
}

#[derive(Debug, Default, DeserializeDict, Type)]
#[zvariant(signature = "dict", crate = "zbus::zvariant")]
struct DialogResults {
    uris: Option<Vec<String>>,
}

#[proxy(
    interface = "org.freedesktop.portal.FileChooser",
    default_service = "org.freedesktop.portal.Desktop",
    default_path = "/org/freedesktop/portal/desktop"
)]
trait FileChooser {
    fn open_file(
        &self,
        parent_window: &str,
        title: &str,
        options: DialogOptions,
    ) -> zbus::Result<OwnedObjectPath>;
}

#[proxy(
    interface = "org.freedesktop.portal.Request",
    default_service = "org.freedesktop.portal.Desktop"
)]
trait Request {
    #[zbus(signal)]
    fn response(&self, response: u32, results: DialogResults) -> zbus::Result<()>;
}

#[derive(Debug, thiserror::Error)]
pub enum DialogFailure {
    #[error("the file dialog was cancelled")]
    Cancelled,
    #[error("the file dialog ended with the response {0}")]
    Ended(u32),
    #[error("the file dialog went away without a response")]
    NoResponse,
    #[error("the file dialog named no local file")]
    NoLocalFile,
    #[error("the file dialog cannot be reached")]
    Bus(#[from] zbus::Error),
}

pub async fn pick_picture(session: &Connection) -> Result<PathBuf, DialogFailure> {
    let sender = session.unique_name().ok_or(DialogFailure::NoResponse)?;
    let request = RequestProxy::new(session, request_path(sender)?).await?;
    let mut responses = request.receive_response().await?;
    let options = DialogOptions {
        handle_token: HANDLE_TOKEN,
        accept_label: ACCEPT,
        filters: vec![(
            PICTURES,
            MIME_TYPES.map(|mime_type| (MIME_TYPE, mime_type)).to_vec(),
        )],
    };
    let handle = FileChooserProxy::new(session)
        .await?
        .open_file(NO_PARENT_WINDOW, TITLE, options)
        .await?;
    log::debug!("the file dialog answers at {handle}");
    let response = responses.next().await.ok_or(DialogFailure::NoResponse)?;
    let response = response.args()?;
    match response.response {
        PICKED => {
            let uri = response.results.uris.iter().flatten().next();
            uri.and_then(|uri| local_file(uri))
                .ok_or(DialogFailure::NoLocalFile)
        }
        CANCELLED => Err(DialogFailure::Cancelled),
        other => Err(DialogFailure::Ended(other)),
    }
}

pub fn local_file(uri: &str) -> Option<PathBuf> {
    Url::parse(uri).ok()?.to_file_path().ok()
}

// The portal answers at a path made of the caller's bus name and token, which has to be listened
// to before the dialog opens.
fn request_path(sender: &UniqueName<'_>) -> zbus::Result<ObjectPath<'static>> {
    let sender = sender.trim_start_matches(':').replace('.', "_");
    let path = format!("/org/freedesktop/portal/desktop/request/{sender}/{HANDLE_TOKEN}");
    Ok(ObjectPath::try_from(path)?)
}
