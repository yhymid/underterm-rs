//! Safe shared-memory frame preparation for the Wayland frontend.
//!
//! This crate deliberately does not own a Wayland connection or protocol
//! objects yet. It converts the renderer's tightly packed RGBA frame into the
//! native-endian pixel layout required by `wl_shm` ARGB8888/XRGB8888 buffers.

//! Buffer submission lifecycle is modelled separately in [`buffer_pool`], so a
//! future protocol adapter can enforce compositor ownership without coupling
//! the renderer to Wayland objects.

pub mod buffer_pool;
pub mod damage;
pub mod window;

pub use buffer_pool::{BufferPool, BufferPoolError, BufferSlotState};
pub use damage::{DamageRect, DamageTracker, DamageTrackerError};
pub use window::{ConfigureResult, LogicalSize, PixelSize, WindowState, WindowStateError};

use underterm_renderer::Frame;

/// Pixel formats supported by the initial Wayland shared-memory path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShmFormat {
    /// Premultiplied-alpha ARGB8888 as defined by `wl_shm`.
    Argb8888,
    /// Opaque XRGB8888 as defined by `wl_shm`.
    Xrgb8888,
}

/// Errors while sizing or updating a shared-memory frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShmBufferError {
    ZeroDimensions,
    DimensionsTooLarge,
    AllocationFailed,
    FrameSizeMismatch,
    RegionOutOfBounds,
}

impl std::fmt::Display for ShmBufferError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroDimensions => write!(formatter, "shared-memory dimensions must be non-zero"),
            Self::DimensionsTooLarge => {
                write!(formatter, "shared-memory dimensions exceed Wayland limits")
            }
            Self::AllocationFailed => write!(formatter, "could not allocate shared-memory frame"),
            Self::FrameSizeMismatch => {
                write!(formatter, "renderer frame dimensions do not match buffer")
            }
            Self::RegionOutOfBounds => write!(formatter, "updated region exceeds frame bounds"),
        }
    }
}

impl std::error::Error for ShmBufferError {}

/// Owned pixel storage ready to be copied into a mapped `wl_shm` pool.
///
/// The storage is tightly packed, four bytes per pixel, with a stride that is
/// always a multiple of four. A future protocol layer can copy these bytes to
/// an mmap-backed pool without involving the renderer or terminal core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShmBuffer {
    width: u32,
    height: u32,
    stride: i32,
    pool_size: i32,
    format: ShmFormat,
    bytes: Vec<u8>,
}

impl ShmBuffer {
    pub fn new(width: u32, height: u32, format: ShmFormat) -> Result<Self, ShmBufferError> {
        if width == 0 || height == 0 {
            return Err(ShmBufferError::ZeroDimensions);
        }

        let stride = width
            .checked_mul(4)
            .filter(|value| *value <= i32::MAX as u32)
            .ok_or(ShmBufferError::DimensionsTooLarge)?;
        let length = usize::try_from(stride)
            .ok()
            .and_then(|row| row.checked_mul(height as usize))
            .filter(|value| *value <= i32::MAX as usize)
            .ok_or(ShmBufferError::DimensionsTooLarge)?;

        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(length)
            .map_err(|_| ShmBufferError::AllocationFailed)?;
        bytes.resize(length, 0);

        Ok(Self {
            width,
            height,
            stride: stride as i32,
            pool_size: length as i32,
            format,
            bytes,
        })
    }

    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Byte distance between the starts of adjacent rows.
    #[must_use]
    pub const fn stride(&self) -> i32 {
        self.stride
    }

    /// Total byte size accepted by the `wl_shm.create_pool` protocol request.
    #[must_use]
    pub const fn pool_size(&self) -> i32 {
        self.pool_size
    }

    #[must_use]
    pub const fn format(&self) -> ShmFormat {
        self.format
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Convert a complete renderer RGBA frame into this buffer's Wayland pixel format.
    pub fn update_from_frame(&mut self, frame: &Frame) -> Result<(), ShmBufferError> {
        self.update_region_from_frame(frame, 0, 0, self.width, self.height)
    }

    /// Convert only a rectangular region, leaving all other pixels untouched.
    ///
    /// The frame must have the same dimensions as this buffer. This permits a
    /// renderer with damage tracking to avoid rewriting unchanged pixels.
    pub fn update_region_from_frame(
        &mut self,
        frame: &Frame,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Result<(), ShmBufferError> {
        if frame.width() != self.width as usize || frame.height() != self.height as usize {
            return Err(ShmBufferError::FrameSizeMismatch);
        }

        let right = x
            .checked_add(width)
            .ok_or(ShmBufferError::RegionOutOfBounds)?;
        let bottom = y
            .checked_add(height)
            .ok_or(ShmBufferError::RegionOutOfBounds)?;
        if right > self.width || bottom > self.height {
            return Err(ShmBufferError::RegionOutOfBounds);
        }

        let frame_width = frame.width();
        for row in y as usize..bottom as usize {
            let source_start = (row * frame_width + x as usize) * 4;
            let destination_start = (row * self.width as usize + x as usize) * 4;
            let byte_count = width as usize * 4;
            let source_row = &frame.pixels()[source_start..source_start + byte_count];
            let destination_row =
                &mut self.bytes[destination_start..destination_start + byte_count];

            for (source, destination) in source_row
                .chunks_exact(4)
                .zip(destination_row.chunks_exact_mut(4))
            {
                let alpha = if self.format == ShmFormat::Argb8888 {
                    source[3]
                } else {
                    255
                };
                // wl_shm ARGB8888 requires premultiplied colour channels.
                let red = (u16::from(source[0]) * u16::from(alpha) + 127) / 255;
                let green = (u16::from(source[1]) * u16::from(alpha) + 127) / 255;
                let blue = (u16::from(source[2]) * u16::from(alpha) + 127) / 255;
                let pixel = (u32::from(alpha) << 24)
                    | (u32::from(red) << 16)
                    | (u32::from(green) << 8)
                    | u32::from(blue);
                destination.copy_from_slice(&pixel.to_ne_bytes());
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_frame() -> Frame {
        let mut frame = Frame::new(1, 1).unwrap();
        // Populate a single RGBA pixel for deterministic conversion tests.
        frame
            .pixels_mut()
            .copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
        frame
    }

    #[test]
    fn computes_wayland_stride_and_allocation() {
        let buffer = ShmBuffer::new(8, 3, ShmFormat::Argb8888).unwrap();
        assert_eq!(buffer.stride(), 32);
        assert_eq!(buffer.pool_size(), 96);
        assert_eq!(buffer.bytes().len(), 96);
    }

    #[test]
    fn rejects_invalid_dimensions_and_overflow() {
        assert_eq!(
            ShmBuffer::new(0, 1, ShmFormat::Argb8888).unwrap_err(),
            ShmBufferError::ZeroDimensions
        );
        assert_eq!(
            ShmBuffer::new(u32::MAX, 1, ShmFormat::Argb8888).unwrap_err(),
            ShmBufferError::DimensionsTooLarge
        );
        assert_eq!(
            ShmBuffer::new(1, i32::MAX as u32, ShmFormat::Argb8888).unwrap_err(),
            ShmBufferError::DimensionsTooLarge
        );
    }

    #[test]
    fn converts_rgba_to_native_argb_word() {
        let mut buffer = ShmBuffer::new(1, 1, ShmFormat::Argb8888).unwrap();
        buffer.update_from_frame(&sample_frame()).unwrap();
        assert_eq!(buffer.bytes(), &0x7808_1828_u32.to_ne_bytes());
    }

    #[test]
    fn xrgb_forces_opaque_alpha() {
        let mut buffer = ShmBuffer::new(1, 1, ShmFormat::Xrgb8888).unwrap();
        buffer.update_from_frame(&sample_frame()).unwrap();
        assert_eq!(buffer.bytes(), &0xff12_3456_u32.to_ne_bytes());
    }

    #[test]
    fn updates_only_the_requested_region() {
        let mut frame = Frame::new(2, 1).unwrap();
        frame
            .pixels_mut()
            .copy_from_slice(&[255, 0, 0, 255, 0, 255, 0, 255]);
        let mut buffer = ShmBuffer::new(2, 1, ShmFormat::Xrgb8888).unwrap();

        buffer.update_region_from_frame(&frame, 1, 0, 1, 1).unwrap();

        assert_eq!(&buffer.bytes()[0..4], &[0, 0, 0, 0]);
        assert_eq!(&buffer.bytes()[4..8], &0xff00_ff00_u32.to_ne_bytes());
    }

    #[test]
    fn rejects_regions_outside_the_buffer() {
        let frame = Frame::new(1, 1).unwrap();
        let mut buffer = ShmBuffer::new(1, 1, ShmFormat::Argb8888).unwrap();

        assert_eq!(
            buffer
                .update_region_from_frame(&frame, 1, 0, 1, 1)
                .unwrap_err(),
            ShmBufferError::RegionOutOfBounds
        );
    }

    #[test]
    fn rejects_mismatched_frame_dimensions() {
        let mut buffer = ShmBuffer::new(2, 1, ShmFormat::Argb8888).unwrap();
        assert_eq!(
            buffer.update_from_frame(&sample_frame()).unwrap_err(),
            ShmBufferError::FrameSizeMismatch
        );
    }
}
