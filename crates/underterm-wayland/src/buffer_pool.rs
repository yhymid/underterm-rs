//! Protocol-independent ownership tracking for Wayland frame buffers.
//!
//! A slot may be written only while it is in the rendering state. Once
//! submitted, it remains in flight until the compositor sends wl_buffer.release.

/// Ownership state of one shared-memory buffer slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferSlotState {
    /// The compositor is not using this slot; it may be acquired for rendering.
    Available,
    /// The application owns the slot and may write pixels into it.
    Rendering,
    /// The slot has been submitted and must not be modified until released.
    InFlight,
}

/// Errors returned by the buffer ownership state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferPoolError {
    /// A pool must contain at least one slot.
    EmptyPool,
    /// Every slot is currently being rendered or used by the compositor.
    NoAvailableBuffers,
    /// The requested slot does not exist in this pool.
    InvalidIndex,
    /// The requested transition is not valid for the slot's current state.
    InvalidTransition,
}

impl std::fmt::Display for BufferPoolError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPool => write!(formatter, "buffer pool must contain at least one slot"),
            Self::NoAvailableBuffers => write!(formatter, "no available buffer slots"),
            Self::InvalidIndex => write!(formatter, "buffer slot index is out of range"),
            Self::InvalidTransition => write!(formatter, "invalid buffer ownership transition"),
        }
    }
}

impl std::error::Error for BufferPoolError {}

/// Tracks which frame buffers are safe for the application to modify.
///
/// This type deliberately does not allocate pixel storage or send Wayland
/// requests. The protocol adapter calls submit after attaching and committing
/// a buffer, then calls release on wl_buffer.release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferPool {
    slots: Vec<BufferSlotState>,
}

impl BufferPool {
    /// Create a pool with slot_count initially available slots.
    pub fn new(slot_count: usize) -> Result<Self, BufferPoolError> {
        if slot_count == 0 {
            return Err(BufferPoolError::EmptyPool);
        }

        Ok(Self {
            slots: vec![BufferSlotState::Available; slot_count],
        })
    }

    /// Number of slots in this pool.
    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// Whether this pool contains no slots.
    ///
    /// A successfully constructed pool is never empty.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        false
    }

    /// Current ownership state for a slot, or None for an invalid index.
    #[must_use]
    pub fn state(&self, index: usize) -> Option<BufferSlotState> {
        self.slots.get(index).copied()
    }

    /// Acquire the first available slot for rendering.
    pub fn acquire(&mut self) -> Result<usize, BufferPoolError> {
        let index = self
            .slots
            .iter()
            .position(|state| *state == BufferSlotState::Available)
            .ok_or(BufferPoolError::NoAvailableBuffers)?;
        self.slots[index] = BufferSlotState::Rendering;
        Ok(index)
    }

    /// Mark a rendered slot as submitted to the compositor.
    pub fn submit(&mut self, index: usize) -> Result<(), BufferPoolError> {
        self.transition(index, BufferSlotState::Rendering, BufferSlotState::InFlight)
    }

    /// Mark a compositor-released slot as available for reuse.
    pub fn release(&mut self, index: usize) -> Result<(), BufferPoolError> {
        self.transition(index, BufferSlotState::InFlight, BufferSlotState::Available)
    }

    /// Abandon a rendering slot without submitting it.
    pub fn cancel(&mut self, index: usize) -> Result<(), BufferPoolError> {
        self.transition(
            index,
            BufferSlotState::Rendering,
            BufferSlotState::Available,
        )
    }

    fn transition(
        &mut self,
        index: usize,
        expected: BufferSlotState,
        next: BufferSlotState,
    ) -> Result<(), BufferPoolError> {
        let state = self
            .slots
            .get_mut(index)
            .ok_or(BufferPoolError::InvalidIndex)?;
        if *state != expected {
            return Err(BufferPoolError::InvalidTransition);
        }
        *state = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_pool() {
        assert_eq!(BufferPool::new(0).unwrap_err(), BufferPoolError::EmptyPool);
    }

    #[test]
    fn acquires_slots_in_order_and_reports_exhaustion() {
        let mut pool = BufferPool::new(2).unwrap();

        assert_eq!(pool.acquire(), Ok(0));
        assert_eq!(pool.acquire(), Ok(1));
        assert_eq!(pool.acquire(), Err(BufferPoolError::NoAvailableBuffers));
    }

    #[test]
    fn submitted_slot_is_not_reused_before_release() {
        let mut pool = BufferPool::new(1).unwrap();
        let slot = pool.acquire().unwrap();
        pool.submit(slot).unwrap();

        assert_eq!(pool.state(slot), Some(BufferSlotState::InFlight));
        assert_eq!(pool.acquire(), Err(BufferPoolError::NoAvailableBuffers));

        pool.release(slot).unwrap();
        assert_eq!(pool.acquire(), Ok(slot));
    }

    #[test]
    fn cancel_returns_unsubmitted_slot_to_pool() {
        let mut pool = BufferPool::new(1).unwrap();
        let slot = pool.acquire().unwrap();

        pool.cancel(slot).unwrap();

        assert_eq!(pool.state(slot), Some(BufferSlotState::Available));
        assert_eq!(pool.acquire(), Ok(slot));
    }

    #[test]
    fn rejects_invalid_indices() {
        let mut pool = BufferPool::new(1).unwrap();

        assert_eq!(pool.submit(1), Err(BufferPoolError::InvalidIndex));
        assert_eq!(pool.release(1), Err(BufferPoolError::InvalidIndex));
        assert_eq!(pool.cancel(1), Err(BufferPoolError::InvalidIndex));
        assert_eq!(pool.state(1), None);
    }

    #[test]
    fn rejects_out_of_order_transitions() {
        let mut pool = BufferPool::new(1).unwrap();

        assert_eq!(pool.submit(0), Err(BufferPoolError::InvalidTransition));
        assert_eq!(pool.release(0), Err(BufferPoolError::InvalidTransition));

        pool.acquire().unwrap();
        assert_eq!(pool.release(0), Err(BufferPoolError::InvalidTransition));

        pool.submit(0).unwrap();
        assert_eq!(pool.submit(0), Err(BufferPoolError::InvalidTransition));
        assert_eq!(pool.cancel(0), Err(BufferPoolError::InvalidTransition));
    }
}
