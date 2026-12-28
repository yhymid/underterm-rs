//! Protocol-independent xdg-surface lifecycle and frame scheduling.
//!
//! The Wayland adapter feeds xdg_toplevel dimensions and xdg_surface configure
//! serials into this state machine. Keeping the transition logic independent
//! of protocol objects makes resize and frame-throttling behaviour testable.

/// A non-zero logical window size, measured in surface-local coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogicalSize {
    width: u32,
    height: u32,
}

impl LogicalSize {
    #[must_use]
    pub const fn width(self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(self) -> u32 {
        self.height
    }
}

/// A non-zero physical buffer size after applying the integer scale factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelSize {
    width: u32,
    height: u32,
}

impl PixelSize {
    #[must_use]
    pub const fn width(self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(self) -> u32 {
        self.height
    }
}

/// Result of applying an xdg_surface.configure event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigureResult {
    /// Serial that the protocol adapter must acknowledge before committing.
    pub serial: u32,
    pub logical_size: LogicalSize,
    pub pixel_size: PixelSize,
    pub size_changed: bool,
}

/// Errors returned by the window lifecycle state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowStateError {
    ZeroDimensions,
    NegativeConfigureDimension,
    ZeroScaleFactor,
    DimensionsTooLarge,
    Closed,
}

impl std::fmt::Display for WindowStateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroDimensions => write!(formatter, "window dimensions must be non-zero"),
            Self::NegativeConfigureDimension => {
                write!(
                    formatter,
                    "xdg_toplevel configure dimensions cannot be negative"
                )
            }
            Self::ZeroScaleFactor => write!(formatter, "buffer scale factor must be non-zero"),
            Self::DimensionsTooLarge => {
                write!(
                    formatter,
                    "scaled window dimensions exceed supported limits"
                )
            }
            Self::Closed => write!(formatter, "window has already been closed"),
        }
    }
}

impl std::error::Error for WindowStateError {}

/// Tracks xdg-surface configure state, HiDPI dimensions and frame pacing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowState {
    logical_size: LogicalSize,
    scale_factor: u32,
    staged_size: Option<LogicalSize>,
    last_configure_serial: Option<u32>,
    redraw_pending: bool,
    frame_callback_pending: bool,
    closed: bool,
}

impl WindowState {
    /// Create a window state with an initial logical size and scale factor.
    pub fn new(width: u32, height: u32, scale_factor: u32) -> Result<Self, WindowStateError> {
        if width == 0 || height == 0 {
            return Err(WindowStateError::ZeroDimensions);
        }
        if scale_factor == 0 {
            return Err(WindowStateError::ZeroScaleFactor);
        }

        let state = Self {
            logical_size: LogicalSize { width, height },
            scale_factor,
            staged_size: None,
            last_configure_serial: None,
            redraw_pending: true,
            frame_callback_pending: false,
            closed: false,
        };
        state.pixel_size()?;
        Ok(state)
    }

    #[must_use]
    pub const fn logical_size(&self) -> LogicalSize {
        self.logical_size
    }

    #[must_use]
    pub const fn scale_factor(&self) -> u32 {
        self.scale_factor
    }

    /// Return the current physical buffer dimensions.
    pub fn pixel_size(&self) -> Result<PixelSize, WindowStateError> {
        let width = Self::scaled_dimension(self.logical_size.width, self.scale_factor)?;
        let height = Self::scaled_dimension(self.logical_size.height, self.scale_factor)?;
        Ok(PixelSize { width, height })
    }

    #[must_use]
    pub const fn last_configure_serial(&self) -> Option<u32> {
        self.last_configure_serial
    }

    #[must_use]
    pub const fn is_closed(&self) -> bool {
        self.closed
    }

    /// Stage dimensions from xdg_toplevel.configure.
    ///
    /// A zero dimension means that the compositor leaves that axis
    /// unspecified; the current dimension is retained. The staged size is not
    /// applied until the matching xdg_surface.configure serial arrives.
    pub fn stage_toplevel_configure(
        &mut self,
        width: i32,
        height: i32,
    ) -> Result<(), WindowStateError> {
        self.ensure_open()?;
        if width < 0 || height < 0 {
            return Err(WindowStateError::NegativeConfigureDimension);
        }

        let width = if width == 0 {
            self.logical_size.width
        } else {
            u32::try_from(width).map_err(|_| WindowStateError::NegativeConfigureDimension)?
        };
        let height = if height == 0 {
            self.logical_size.height
        } else {
            u32::try_from(height).map_err(|_| WindowStateError::NegativeConfigureDimension)?
        };

        Self::scaled_dimension(width, self.scale_factor)?;
        Self::scaled_dimension(height, self.scale_factor)?;
        self.staged_size = Some(LogicalSize { width, height });
        Ok(())
    }

    /// Apply a staged toplevel size when xdg_surface.configure is received.
    ///
    /// The caller must acknowledge the returned serial with
    /// xdg_surface.ack_configure before attaching and committing a new buffer.
    pub fn surface_configure(&mut self, serial: u32) -> Result<ConfigureResult, WindowStateError> {
        self.ensure_open()?;
        let previous = self.logical_size;
        if let Some(staged) = self.staged_size.take() {
            self.logical_size = staged;
        }
        self.last_configure_serial = Some(serial);
        self.redraw_pending = true;

        Ok(ConfigureResult {
            serial,
            logical_size: self.logical_size,
            pixel_size: self.pixel_size()?,
            size_changed: previous != self.logical_size,
        })
    }

    /// Apply a compositor-preferred integer buffer scale.
    pub fn set_scale_factor(&mut self, scale_factor: u32) -> Result<bool, WindowStateError> {
        self.ensure_open()?;
        if scale_factor == 0 {
            return Err(WindowStateError::ZeroScaleFactor);
        }
        let changed = self.scale_factor != scale_factor;
        if changed {
            Self::scaled_dimension(self.logical_size.width, scale_factor)?;
            Self::scaled_dimension(self.logical_size.height, scale_factor)?;
            self.scale_factor = scale_factor;
            self.redraw_pending = true;
        }
        Ok(changed)
    }

    /// Request a redraw. Repeated requests coalesce into one pending frame.
    pub fn request_redraw(&mut self) -> Result<(), WindowStateError> {
        self.ensure_open()?;
        self.redraw_pending = true;
        Ok(())
    }

    /// Consume a redraw when no compositor frame callback is outstanding.
    ///
    /// A true result means the caller may render, attach and commit one frame,
    /// then request a new wl_surface.frame callback.
    pub fn take_redraw(&mut self) -> Result<bool, WindowStateError> {
        self.ensure_open()?;
        if !self.redraw_pending || self.frame_callback_pending {
            return Ok(false);
        }
        self.redraw_pending = false;
        self.frame_callback_pending = true;
        Ok(true)
    }

    /// Cancel a frame that could not be committed after taking its redraw.
    ///
    /// This clears the callback reservation and restores the pending redraw so
    /// a transient allocation or buffer-submission failure cannot stall output.
    pub fn cancel_frame(&mut self) -> Result<(), WindowStateError> {
        self.ensure_open()?;
        self.frame_callback_pending = false;
        self.redraw_pending = true;
        Ok(())
    }

    /// Handle wl_callback.done and report whether another redraw is waiting.
    pub fn frame_done(&mut self) -> Result<bool, WindowStateError> {
        self.ensure_open()?;
        self.frame_callback_pending = false;
        Ok(self.redraw_pending)
    }

    /// Mark the toplevel as closed and discard pending frame work.
    pub fn close(&mut self) {
        self.closed = true;
        self.staged_size = None;
        self.redraw_pending = false;
        self.frame_callback_pending = false;
    }

    fn scaled_dimension(value: u32, scale_factor: u32) -> Result<u32, WindowStateError> {
        value
            .checked_mul(scale_factor)
            .filter(|scaled| *scaled <= i32::MAX as u32)
            .ok_or(WindowStateError::DimensionsTooLarge)
    }

    fn ensure_open(&self) -> Result<(), WindowStateError> {
        if self.closed {
            Err(WindowStateError::Closed)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_dimensions_and_scale() {
        assert_eq!(
            WindowState::new(0, 600, 1).unwrap_err(),
            WindowStateError::ZeroDimensions
        );
        assert_eq!(
            WindowState::new(800, 600, 0).unwrap_err(),
            WindowStateError::ZeroScaleFactor
        );
    }

    #[test]
    fn scales_logical_size_into_physical_buffer_dimensions() {
        let mut state = WindowState::new(800, 600, 1).unwrap();
        assert_eq!(
            state.pixel_size().unwrap(),
            PixelSize {
                width: 800,
                height: 600
            }
        );
        assert!(state.set_scale_factor(2).unwrap());
        assert_eq!(
            state.pixel_size().unwrap(),
            PixelSize {
                width: 1600,
                height: 1200
            }
        );
        assert!(!state.set_scale_factor(2).unwrap());
    }

    #[test]
    fn stages_toplevel_size_until_surface_configure() {
        let mut state = WindowState::new(800, 600, 1).unwrap();
        state.stage_toplevel_configure(1024, 768).unwrap();
        assert_eq!(
            state.logical_size(),
            LogicalSize {
                width: 800,
                height: 600
            }
        );

        let configured = state.surface_configure(42).unwrap();
        assert_eq!(configured.serial, 42);
        assert!(configured.size_changed);
        assert_eq!(
            configured.logical_size,
            LogicalSize {
                width: 1024,
                height: 768
            }
        );
        assert_eq!(state.last_configure_serial(), Some(42));
    }

    #[test]
    fn zero_configure_axis_keeps_current_dimension() {
        let mut state = WindowState::new(800, 600, 1).unwrap();
        state.stage_toplevel_configure(1024, 0).unwrap();
        let configured = state.surface_configure(7).unwrap();
        assert_eq!(
            configured.logical_size,
            LogicalSize {
                width: 1024,
                height: 600
            }
        );
    }

    #[test]
    fn rejects_negative_and_overflowing_configure_dimensions() {
        let mut state = WindowState::new(800, 600, 2).unwrap();
        assert_eq!(
            state.stage_toplevel_configure(-1, 600).unwrap_err(),
            WindowStateError::NegativeConfigureDimension
        );
        assert_eq!(
            state.stage_toplevel_configure(i32::MAX, 600).unwrap_err(),
            WindowStateError::DimensionsTooLarge
        );
    }

    #[test]
    fn redraw_requests_coalesce_while_frame_callback_is_pending() {
        let mut state = WindowState::new(800, 600, 1).unwrap();
        assert!(state.take_redraw().unwrap());
        assert!(!state.take_redraw().unwrap());

        state.request_redraw().unwrap();
        state.request_redraw().unwrap();
        assert!(!state.take_redraw().unwrap());
        assert!(state.frame_done().unwrap());
        assert!(state.take_redraw().unwrap());
        assert!(!state.frame_done().unwrap());
    }

    #[test]
    fn cancelled_frame_restores_redraw_after_submission_failure() {
        let mut state = WindowState::new(800, 600, 1).unwrap();
        assert!(state.take_redraw().unwrap());
        state.cancel_frame().unwrap();
        assert!(state.take_redraw().unwrap());
    }

    #[test]
    fn close_discards_work_and_rejects_future_operations() {
        let mut state = WindowState::new(800, 600, 1).unwrap();
        state.close();
        assert!(state.is_closed());
        assert_eq!(state.take_redraw().unwrap_err(), WindowStateError::Closed);
        assert_eq!(
            state.surface_configure(9).unwrap_err(),
            WindowStateError::Closed
        );
    }
}
