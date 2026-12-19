// SPDX-License-Identifier: GPL-3.0-only
use super::connection::CaptureState;
use rustix::fs::{MemfdFlags, memfd_create};
use std::fs::File;
use std::io;
use std::num::TryFromIntError;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;
use wayland_client::QueueHandle;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::ExtImageCopyCaptureFrameV1;

const BYTES_PER_PIXEL: u64 = 4;
const FILE_NAME: &str = "hyprland-shell-window-picture";

pub(super) struct ShmBuffer {
    file: File,
    pool: WlShmPool,
    buffer: WlBuffer,
    length: usize,
    extent: (i32, i32),
}

#[derive(Debug, thiserror::Error)]
pub enum ShmBufferError {
    #[error("a {width}x{height} picture does not fit in a shared memory buffer")]
    TooLarge {
        width: u32,
        height: u32,
        #[source]
        source: TryFromIntError,
    },
    #[error("the shared memory file could not be created")]
    Create(#[source] io::Error),
    #[error("the shared memory file could not be sized")]
    Resize(#[source] io::Error),
    #[error("the captured picture could not be read from shared memory")]
    Read(#[source] io::Error),
}

impl ShmBuffer {
    pub(super) fn new(
        shm: &WlShm,
        width: u32,
        height: u32,
        format: Format,
        queue: &QueueHandle<CaptureState>,
    ) -> Result<Self, ShmBufferError> {
        let too_large = |source| ShmBufferError::TooLarge {
            width,
            height,
            source,
        };
        let stride = u64::from(width) * BYTES_PER_PIXEL;
        let length = stride * u64::from(height);
        let pool_length = i32::try_from(length).map_err(too_large)?;
        let file = File::from(
            memfd_create(FILE_NAME, MemfdFlags::CLOEXEC)
                .map_err(|errno| ShmBufferError::Create(errno.into()))?,
        );
        file.set_len(length).map_err(ShmBufferError::Resize)?;
        let pool = shm.create_pool(file.as_fd(), pool_length, queue, ());
        let extent = (
            i32::try_from(width).map_err(too_large)?,
            i32::try_from(height).map_err(too_large)?,
        );
        let stride = i32::try_from(stride).map_err(too_large)?;
        let buffer = pool.create_buffer(0, extent.0, extent.1, stride, format, queue, ());
        Ok(Self {
            file,
            pool,
            buffer,
            length: usize::try_from(length).map_err(too_large)?,
            extent,
        })
    }

    pub(super) fn attach_whole(&self, frame: &ExtImageCopyCaptureFrameV1) {
        frame.attach_buffer(&self.buffer);
        frame.damage_buffer(0, 0, self.extent.0, self.extent.1);
    }

    pub(super) fn read(&self) -> Result<Vec<u8>, ShmBufferError> {
        let mut bytes = vec![0; self.length];
        self.file
            .read_exact_at(&mut bytes, 0)
            .map_err(ShmBufferError::Read)?;
        Ok(bytes)
    }
}

impl Drop for ShmBuffer {
    fn drop(&mut self) {
        self.buffer.destroy();
        self.pool.destroy();
    }
}
