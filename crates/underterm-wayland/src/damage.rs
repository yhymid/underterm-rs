//! Bounded damage-region accumulation for Wayland buffer updates.
//!
//! The tracker clips incoming rectangles to the surface, merges overlapping or
//! edge-adjacent rectangles, and falls back to full-surface damage when its
//! rectangle budget is exceeded.

/// A non-empty rectangle in surface-local pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageRect {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl DamageRect {
    /// Create a non-empty rectangle.
    pub fn new(x: u32, y: u32, width: u32, height: u32) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        x.checked_add(width)?;
        y.checked_add(height)?;
        Some(Self {
            x,
            y,
            width,
            height,
        })
    }

    #[must_use]
    pub const fn x(self) -> u32 {
        self.x
    }

    #[must_use]
    pub const fn y(self) -> u32 {
        self.y
    }

    #[must_use]
    pub const fn width(self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(self) -> u32 {
        self.height
    }

    fn right(self) -> u32 {
        self.x + self.width
    }

    fn bottom(self) -> u32 {
        self.y + self.height
    }

    fn touches(self, other: Self) -> bool {
        self.x <= other.right()
            && other.x <= self.right()
            && self.y <= other.bottom()
            && other.y <= self.bottom()
    }

    fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = self.right().max(other.right());
        let bottom = self.bottom().max(other.bottom());
        Self {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }
}

/// Errors returned when creating a damage tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageTrackerError {
    ZeroDimensions,
    ZeroRectangleBudget,
}

impl std::fmt::Display for DamageTrackerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroDimensions => {
                write!(formatter, "damage surface dimensions must be non-zero")
            }
            Self::ZeroRectangleBudget => {
                write!(formatter, "damage rectangle budget must be non-zero")
            }
        }
    }
}

impl std::error::Error for DamageTrackerError {}

/// Accumulates clipped, coalesced damage for one surface size.
///
/// When the number of disjoint rectangles exceeds the configured budget, the
/// tracker records one full-surface rectangle instead. This bounds bookkeeping
/// cost and gives a protocol adapter a predictable maximum request count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamageTracker {
    width: u32,
    height: u32,
    rectangle_budget: usize,
    rectangles: Vec<DamageRect>,
}

impl DamageTracker {
    pub fn new(
        width: u32,
        height: u32,
        rectangle_budget: usize,
    ) -> Result<Self, DamageTrackerError> {
        if width == 0 || height == 0 {
            return Err(DamageTrackerError::ZeroDimensions);
        }
        if rectangle_budget == 0 {
            return Err(DamageTrackerError::ZeroRectangleBudget);
        }
        Ok(Self {
            width,
            height,
            rectangle_budget,
            rectangles: Vec::new(),
        })
    }

    #[must_use]
    pub fn rectangles(&self) -> &[DamageRect] {
        &self.rectangles
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rectangles.is_empty()
    }

    /// Add a rectangle, clipping it to the surface and merging touching areas.
    /// Returns false when the rectangle is empty or entirely outside the surface.
    pub fn add(&mut self, x: u32, y: u32, width: u32, height: u32) -> bool {
        if width == 0 || height == 0 || x >= self.width || y >= self.height {
            return false;
        }
        let Some(right) = x.checked_add(width) else {
            return false;
        };
        let Some(bottom) = y.checked_add(height) else {
            return false;
        };
        let clipped_right = right.min(self.width);
        let clipped_bottom = bottom.min(self.height);
        let Some(mut incoming) =
            DamageRect::new(x, y, clipped_right - x, clipped_bottom - y)
        else {
            return false;
        };

        let mut index = 0;
        while index < self.rectangles.len() {
            if incoming.touches(self.rectangles[index]) {
                incoming = incoming.union(self.rectangles.remove(index));
                index = 0;
            } else {
                index += 1;
            }
        }
        self.rectangles.push(incoming);

        if self.rectangles.len() > self.rectangle_budget {
            self.mark_all();
        }
        true
    }

    /// Mark the entire surface as damaged.
    pub fn mark_all(&mut self) {
        self.rectangles.clear();
        self.rectangles.push(DamageRect {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
        });
    }

    /// Remove and return all accumulated damage.
    pub fn take(&mut self) -> Vec<DamageRect> {
        std::mem::take(&mut self.rectangles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_tracker_configuration() {
        assert_eq!(
            DamageTracker::new(0, 10, 4).unwrap_err(),
            DamageTrackerError::ZeroDimensions
        );
        assert_eq!(
            DamageTracker::new(10, 10, 0).unwrap_err(),
            DamageTrackerError::ZeroRectangleBudget
        );
        assert_eq!(DamageRect::new(0, 0, 0, 1), None);
        assert_eq!(DamageRect::new(u32::MAX, 0, 1, 1), None);
    }

    #[test]
    fn clips_damage_to_surface_bounds() {
        let mut tracker = DamageTracker::new(10, 8, 4).unwrap();
        assert!(tracker.add(8, 6, 8, 8));
        assert_eq!(
            tracker.rectangles(),
            &[DamageRect::new(8, 6, 2, 2).unwrap()]
        );
        assert!(!tracker.add(10, 0, 1, 1));
    }

    #[test]
    fn merges_overlapping_and_edge_adjacent_rectangles() {
        let mut tracker = DamageTracker::new(20, 20, 8).unwrap();
        tracker.add(1, 1, 4, 4);
        tracker.add(5, 1, 3, 4);
        tracker.add(2, 2, 2, 2);
        assert_eq!(
            tracker.rectangles(),
            &[DamageRect::new(1, 1, 7, 4).unwrap()]
        );
    }

    #[test]
    fn repeatedly_merges_rectangles_that_become_connected() {
        let mut tracker = DamageTracker::new(20, 20, 8).unwrap();
        tracker.add(0, 0, 2, 2);
        tracker.add(4, 0, 2, 2);
        tracker.add(2, 0, 2, 2);
        assert_eq!(
            tracker.rectangles(),
            &[DamageRect::new(0, 0, 6, 2).unwrap()]
        );
    }

    #[test]
    fn exceeding_budget_collapses_to_full_surface() {
        let mut tracker = DamageTracker::new(20, 20, 2).unwrap();
        tracker.add(0, 0, 2, 2);
        tracker.add(5, 5, 2, 2);
        tracker.add(10, 10, 2, 2);
        assert_eq!(
            tracker.rectangles(),
            &[DamageRect::new(0, 0, 20, 20).unwrap()]
        );
    }

    #[test]
    fn mark_all_and_take_reset_the_tracker() {
        let mut tracker = DamageTracker::new(12, 9, 4).unwrap();
        tracker.add(1, 1, 2, 2);
        tracker.mark_all();
        assert_eq!(
            tracker.take(),
            vec![DamageRect::new(0, 0, 12, 9).unwrap()]
        );
        assert!(tracker.is_empty());
    }
}
