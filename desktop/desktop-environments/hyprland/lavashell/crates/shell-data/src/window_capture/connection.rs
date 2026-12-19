// SPDX-License-Identifier: GPL-3.0-only
use super::picture::{self, CapturedPixels, PictureBounds, PixelLayout, WindowPicture};
use super::protocol::hyprland_toplevel_mapping_manager_v1::HyprlandToplevelMappingManagerV1;
use super::protocol::hyprland_toplevel_window_mapping_handle_v1::{
    self as mapping_handle, HyprlandToplevelWindowMappingHandleV1,
};
use super::shm::{ShmBuffer, ShmBufferError};
use hyprland_ipc::WindowAddress;
use std::mem;
use wayland_client::globals::GlobalListContents;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_shm::{self, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1::{
    self as toplevel_handle, ExtForeignToplevelHandleV1,
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_list_v1::{
    self as toplevel_list, ExtForeignToplevelListV1,
};
use wayland_protocols::ext::image_capture_source::v1::client::ext_foreign_toplevel_image_capture_source_manager_v1::ExtForeignToplevelImageCaptureSourceManagerV1;
use wayland_protocols::ext::image_capture_source::v1::client::ext_image_capture_source_v1::ExtImageCaptureSourceV1;
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::{
    self as capture_frame, ExtImageCopyCaptureFrameV1, FailureReason,
};
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_manager_v1::{
    ExtImageCopyCaptureManagerV1, Options,
};
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_session_v1::{
    self as capture_session, ExtImageCopyCaptureSessionV1,
};

pub(super) struct Globals {
    pub shm: WlShm,
    pub toplevel_list: ExtForeignToplevelListV1,
    pub sources: ExtForeignToplevelImageCaptureSourceManagerV1,
    pub copies: ExtImageCopyCaptureManagerV1,
    pub mappings: HyprlandToplevelMappingManagerV1,
}

impl Drop for Globals {
    fn drop(&mut self) {
        self.toplevel_list.destroy();
        self.sources.destroy();
        self.copies.destroy();
        self.mappings.destroy();
    }
}

pub(super) struct CaptureState {
    globals: Globals,
    toplevels: Vec<Toplevel>,
    captures: Vec<Capture>,
    bounds: Option<PictureBounds>,
}

struct Toplevel {
    handle: ExtForeignToplevelHandleV1,
    window: WindowLookup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowLookup {
    Asked,
    Found(WindowAddress),
    Unknown,
}

struct Capture {
    window: WindowAddress,
    source: ExtImageCaptureSourceV1,
    session: ExtImageCopyCaptureSessionV1,
    progress: Progress,
}

#[derive(Default)]
struct Negotiation {
    size: Option<(u32, u32)>,
    formats: Vec<wl_shm::Format>,
}

enum Progress {
    Negotiating(Negotiation),
    Capturing {
        frame: ExtImageCopyCaptureFrameV1,
        buffer: ShmBuffer,
        layout: PixelLayout,
        width: u32,
        height: u32,
    },
    Finished(Result<WindowPicture, WindowPictureError>),
    Delivered,
}

#[derive(Debug, thiserror::Error)]
pub enum WindowPictureError {
    #[error("Hyprland named no size for the picture")]
    NoBufferSize,
    #[error("Hyprland offered no shared memory format the shell can read: {0:?}")]
    NoReadableFormat(Vec<wl_shm::Format>),
    #[error("the picture buffer could not be prepared")]
    Buffer(#[source] ShmBufferError),
    #[error("Hyprland stopped capturing the window, which is likely closed")]
    SessionStopped,
    #[error("Hyprland could not capture the window: {0:?}")]
    FrameFailed(WEnum<FailureReason>),
}

impl CaptureState {
    pub(super) fn new(globals: Globals) -> Self {
        Self {
            globals,
            toplevels: Vec::new(),
            captures: Vec::new(),
            bounds: None,
        }
    }

    pub(super) fn start_captures(&mut self, bounds: PictureBounds, queue: &QueueHandle<Self>) {
        self.bounds = Some(bounds);
        let found = self
            .toplevels
            .iter()
            .filter_map(|toplevel| match toplevel.window {
                WindowLookup::Found(window) => Some((window, &toplevel.handle)),
                WindowLookup::Asked | WindowLookup::Unknown => None,
            });
        self.captures = found
            .enumerate()
            .map(|(index, (window, handle))| {
                let source = self.globals.sources.create_source(handle, queue, ());
                let session =
                    (self.globals.copies).create_session(&source, Options::empty(), queue, index);
                Capture {
                    window,
                    source,
                    session,
                    progress: Progress::Negotiating(Negotiation::default()),
                }
            })
            .collect();
    }

    pub(super) fn deliver_finished(
        &mut self,
        deliver: &mut impl FnMut(WindowAddress, Result<WindowPicture, WindowPictureError>),
    ) {
        for capture in &mut self.captures {
            match mem::replace(&mut capture.progress, Progress::Delivered) {
                Progress::Finished(outcome) => deliver(capture.window, outcome),
                unfinished => capture.progress = unfinished,
            }
        }
    }

    pub(super) fn all_delivered(&self) -> bool {
        (self.captures.iter()).all(|capture| matches!(capture.progress, Progress::Delivered))
    }

    pub(super) fn end_captures(&mut self) {
        for capture in self.captures.drain(..) {
            if let Progress::Capturing { frame, .. } = capture.progress {
                frame.destroy();
            }
            capture.session.destroy();
            capture.source.destroy();
        }
        self.bounds = None;
    }

    fn finish(&mut self, index: usize, outcome: Result<WindowPicture, WindowPictureError>) {
        if let Some(capture) = self.captures.get_mut(index)
            && !matches!(capture.progress, Progress::Delivered)
        {
            if let Progress::Capturing { frame, .. } = &capture.progress {
                frame.destroy();
            }
            capture.progress = Progress::Finished(outcome);
        }
    }

    fn negotiation(&mut self, index: usize) -> Option<&mut Negotiation> {
        match &mut self.captures.get_mut(index)?.progress {
            Progress::Negotiating(negotiation) => Some(negotiation),
            Progress::Capturing { .. } | Progress::Finished(_) | Progress::Delivered => None,
        }
    }

    fn capture_frame(&mut self, index: usize, queue: &QueueHandle<Self>) {
        let Some(capture) = self.captures.get_mut(index) else {
            return;
        };
        let Progress::Negotiating(negotiation) = &capture.progress else {
            return;
        };
        let started = start_frame(
            &self.globals.shm,
            &capture.session,
            negotiation,
            index,
            queue,
        );
        match started {
            Ok(capturing) => capture.progress = capturing,
            Err(failure) => self.finish(index, Err(failure)),
        }
    }

    fn read_frame(&mut self, index: usize) {
        let (Some(capture), Some(bounds)) = (self.captures.get(index), self.bounds) else {
            return;
        };
        let Progress::Capturing {
            buffer,
            layout,
            width,
            height,
            ..
        } = &capture.progress
        else {
            return;
        };
        let outcome = buffer
            .read()
            .map_err(WindowPictureError::Buffer)
            .map(|bytes| {
                let captured = CapturedPixels {
                    layout: *layout,
                    width: *width,
                    height: *height,
                    bytes,
                };
                picture::window_picture(captured, bounds)
            });
        self.finish(index, outcome);
    }
}

fn start_frame(
    shm: &WlShm,
    session: &ExtImageCopyCaptureSessionV1,
    negotiation: &Negotiation,
    index: usize,
    queue: &QueueHandle<CaptureState>,
) -> Result<Progress, WindowPictureError> {
    let Negotiation { size, formats } = negotiation;
    let (width, height) = size.ok_or(WindowPictureError::NoBufferSize)?;
    let (format, layout) = picture::preferred_format(formats)
        .ok_or_else(|| WindowPictureError::NoReadableFormat(formats.clone()))?;
    let buffer =
        ShmBuffer::new(shm, width, height, format, queue).map_err(WindowPictureError::Buffer)?;
    let frame = session.create_frame(queue, index);
    buffer.attach_whole(&frame);
    frame.capture();
    Ok(Progress::Capturing {
        frame,
        buffer,
        layout,
        width,
        height,
    })
}

impl Dispatch<ExtForeignToplevelListV1, ()> for CaptureState {
    fn event(
        state: &mut Self,
        _list: &ExtForeignToplevelListV1,
        event: toplevel_list::Event,
        (): &(),
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let toplevel_list::Event::Toplevel { toplevel: handle } = event {
            drop(
                state
                    .globals
                    .mappings
                    .get_window_for_toplevel(&handle, queue, handle.clone()),
            );
            state.toplevels.push(Toplevel {
                handle,
                window: WindowLookup::Asked,
            });
        }
    }

    event_created_child!(CaptureState, ExtForeignToplevelListV1, [
        toplevel_list::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for CaptureState {
    fn event(
        state: &mut Self,
        handle: &ExtForeignToplevelHandleV1,
        event: toplevel_handle::Event,
        (): &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let toplevel_handle::Event::Closed = event {
            state
                .toplevels
                .retain(|toplevel| toplevel.handle != *handle);
            handle.destroy();
        }
    }
}

impl Dispatch<HyprlandToplevelWindowMappingHandleV1, ExtForeignToplevelHandleV1> for CaptureState {
    fn event(
        state: &mut Self,
        mapping: &HyprlandToplevelWindowMappingHandleV1,
        event: mapping_handle::Event,
        handle: &ExtForeignToplevelHandleV1,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let window = match event {
            mapping_handle::Event::WindowAddress {
                address_hi,
                address,
            } => WindowLookup::Found(WindowAddress::from(
                u64::from(address_hi) << u32::BITS | u64::from(address),
            )),
            mapping_handle::Event::Failed => WindowLookup::Unknown,
        };
        mapping.destroy();
        if let Some(toplevel) =
            (state.toplevels.iter_mut()).find(|toplevel| toplevel.handle == *handle)
        {
            toplevel.window = window;
        }
    }
}

impl Dispatch<ExtImageCopyCaptureSessionV1, usize> for CaptureState {
    fn event(
        state: &mut Self,
        _session: &ExtImageCopyCaptureSessionV1,
        event: capture_session::Event,
        index: &usize,
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        match event {
            capture_session::Event::BufferSize { width, height } => {
                if let Some(negotiation) = state.negotiation(*index) {
                    negotiation.size = Some((width, height));
                }
            }
            capture_session::Event::ShmFormat {
                format: WEnum::Value(format),
            } => {
                if let Some(negotiation) = state.negotiation(*index) {
                    negotiation.formats.push(format);
                }
            }
            capture_session::Event::Done => state.capture_frame(*index, queue),
            capture_session::Event::Stopped => {
                state.finish(*index, Err(WindowPictureError::SessionStopped));
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, usize> for CaptureState {
    fn event(
        state: &mut Self,
        _frame: &ExtImageCopyCaptureFrameV1,
        event: capture_frame::Event,
        index: &usize,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            capture_frame::Event::Ready => state.read_frame(*index),
            capture_frame::Event::Failed { reason } => {
                state.finish(*index, Err(WindowPictureError::FrameFailed(reason)));
            }
            _ => {}
        }
    }
}

macro_rules! ignore_events {
    ($($interface:ty => $data:ty),* $(,)?) => {$(
        impl Dispatch<$interface, $data> for CaptureState {
            fn event(
                _state: &mut Self,
                _proxy: &$interface,
                _event: <$interface as Proxy>::Event,
                _data: &$data,
                _connection: &Connection,
                _queue: &QueueHandle<Self>,
            ) {
            }
        }
    )*};
}

ignore_events!(
    WlRegistry => GlobalListContents,
    WlShm => (),
    WlShmPool => (),
    WlBuffer => (),
    ExtImageCaptureSourceV1 => (),
    ExtForeignToplevelImageCaptureSourceManagerV1 => (),
    ExtImageCopyCaptureManagerV1 => (),
    HyprlandToplevelMappingManagerV1 => (),
);
