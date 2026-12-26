// SPDX-License-Identifier: GPL-3.0-only
mod connection;
mod picture;
mod protocol;
mod shm;

pub use connection::WindowPictureError;
pub use picture::{PictureBounds, WindowPicture};
pub use shm::ShmBufferError;

use async_io::Async;
use connection::{CaptureState, Globals};
use hyprland_ipc::WindowAddress;
use std::io;
use wayland_client::backend::WaylandError;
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
#[error("the Wayland connection broke while a window was captured")]
pub struct CaptureRunError(#[from] CaptureRunCause);

#[derive(Debug, thiserror::Error)]
enum CaptureRunCause {
    #[error("the answers cannot be handled")]
    Dispatch(#[from] DispatchError),
    #[error("the connection cannot be written or read")]
    Transfer(#[from] WaylandError),
    #[error("the connection cannot be waited for")]
    Wait(#[from] io::Error),
}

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

    pub async fn capture_window(
        &mut self,
        window: WindowAddress,
        bounds: PictureBounds,
    ) -> Result<Result<WindowPicture, WindowPictureError>, CaptureRunError> {
        self.learn_open_windows()?;
        if let Err(refusal) = (self.state).start_capture(window, bounds, &self.queue.handle()) {
            return Ok(Err(refusal));
        }
        loop {
            self.dispatch_arriving().await?;
            if let Some(outcome) = self.state.take_finished() {
                return Ok(outcome);
            }
        }
    }

    async fn dispatch_arriving(&mut self) -> Result<(), CaptureRunCause> {
        self.queue.flush()?;
        if let Some(reading) = self.queue.prepare_read() {
            Async::new(reading.connection_fd())?.readable().await?;
            match reading.read() {
                Err(WaylandError::Io(refusal)) if refusal.kind() == io::ErrorKind::WouldBlock => {}
                read => drop(read?),
            }
        }
        self.queue.dispatch_pending(&mut self.state).map(drop)?;
        Ok(())
    }

    fn learn_open_windows(&mut self) -> Result<(), CaptureRunCause> {
        self.roundtrip()?;
        self.roundtrip()
    }

    fn roundtrip(&mut self) -> Result<(), CaptureRunCause> {
        self.queue.roundtrip(&mut self.state).map(drop)?;
        Ok(())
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
