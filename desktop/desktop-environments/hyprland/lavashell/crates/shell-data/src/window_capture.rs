// SPDX-License-Identifier: GPL-3.0-only
mod connection;
mod picture;
mod protocol;
mod shm;

pub use connection::WindowPictureError;
pub use picture::{PictureBounds, WindowPicture};
pub use shm::ShmBufferError;

use connection::{CaptureState, Globals};
use hyprland_ipc::WindowAddress;
use wayland_client::globals::{BindError, GlobalError, GlobalList, registry_queue_init};
use wayland_client::{ConnectError, Connection, Dispatch, DispatchError, EventQueue, Proxy};

pub struct WindowCapture {
    queue: EventQueue<CaptureState>,
    state: CaptureState,
}

#[derive(Debug, thiserror::Error)]
pub enum CaptureSetupError {
    #[error("the Wayland display cannot be reached")]
    Connect(#[source] ConnectError),
    #[error("the Wayland globals cannot be listed")]
    Globals(#[source] GlobalError),
    #[error("the compositor offers no {interface}")]
    Bind {
        interface: &'static str,
        #[source]
        source: BindError,
    },
    #[error("the open windows cannot be listed")]
    ListWindows(#[source] DispatchError),
}

#[derive(Debug, thiserror::Error)]
#[error("the Wayland connection broke while windows were captured")]
pub struct CaptureRunError(#[source] DispatchError);

impl WindowCapture {
    pub fn connect() -> Result<Self, CaptureSetupError> {
        let connection = Connection::connect_to_env().map_err(CaptureSetupError::Connect)?;
        let (globals, mut queue) =
            registry_queue_init::<CaptureState>(&connection).map_err(CaptureSetupError::Globals)?;
        let mut state = CaptureState::new(Globals {
            shm: bind(&globals, &queue)?,
            toplevel_list: bind(&globals, &queue)?,
            sources: bind(&globals, &queue)?,
            copies: bind(&globals, &queue)?,
            mappings: bind(&globals, &queue)?,
        });
        queue
            .roundtrip(&mut state)
            .map(drop)
            .map_err(CaptureSetupError::ListWindows)?;
        Ok(Self { queue, state })
    }

    pub fn capture_windows(
        &mut self,
        bounds: PictureBounds,
        mut deliver: impl FnMut(WindowAddress, Result<WindowPicture, WindowPictureError>),
    ) -> Result<(), CaptureRunError> {
        self.roundtrip()?;
        self.roundtrip()?;
        self.state.start_captures(bounds, &self.queue.handle());
        while !self.state.all_delivered() {
            self.queue
                .blocking_dispatch(&mut self.state)
                .map(drop)
                .map_err(CaptureRunError)?;
            self.state.deliver_finished(&mut deliver);
        }
        self.state.end_captures();
        Ok(())
    }

    fn roundtrip(&mut self) -> Result<(), CaptureRunError> {
        self.queue
            .roundtrip(&mut self.state)
            .map(drop)
            .map_err(CaptureRunError)
    }
}

fn bind<I>(globals: &GlobalList, queue: &EventQueue<CaptureState>) -> Result<I, CaptureSetupError>
where
    I: Proxy + 'static,
    CaptureState: Dispatch<I, ()>,
{
    globals
        .bind(&queue.handle(), 1..=1, ())
        .map_err(|source| CaptureSetupError::Bind {
            interface: I::interface().name,
            source,
        })
}
