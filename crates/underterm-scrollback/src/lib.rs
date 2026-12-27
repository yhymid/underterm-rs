//! Bounded, platform-independent terminal scrollback storage.
//!
//! Rows are stored oldest-to-newest. Compression and reflow are intentionally
//! separate future layers so the storage contract remains easy to test.

use std::collections::VecDeque;

use underterm_core::Cell;

/// A completed row in scrollback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    cells: Vec<Cell>,
    soft_wrapped: bool,
}

impl HistoryRow {
    #[must_use]
    pub fn new(cells: Vec<Cell>, soft_wrapped: bool) -> Self {
        Self {
            cells,
            soft_wrapped,
        }
    }

    #[must_use]
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    #[must_use]
    pub const fn is_soft_wrapped(&self) -> bool {
        self.soft_wrapped
    }
}

/// A bounded FIFO history of terminal rows.
#[derive(Debug, Clone)]
pub struct Scrollback {
    rows: VecDeque<HistoryRow>,
    limit: usize,
    dropped_rows: u64,
}

impl Scrollback {
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self {
            rows: VecDeque::with_capacity(limit.min(4096)),
            limit,
            dropped_rows: 0,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    #[must_use]
    pub const fn limit(&self) -> usize {
        self.limit
    }

    #[must_use]
    pub const fn dropped_rows(&self) -> u64 {
        self.dropped_rows
    }

    /// Append a row, evicting the oldest row when the configured bound is hit.
    pub fn push(&mut self, row: HistoryRow) {
        if self.limit == 0 {
            self.dropped_rows = self.dropped_rows.saturating_add(1);
            return;
        }

        if self.rows.len() == self.limit {
            self.rows.pop_front();
            self.dropped_rows = self.dropped_rows.saturating_add(1);
        }

        self.rows.push_back(row);
    }

    /// Return a row by zero-based index, where zero is the oldest retained row.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&HistoryRow> {
        self.rows.get(index)
    }

    /// Change the bound, dropping oldest rows if the new limit is smaller.
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit;
        while self.rows.len() > limit {
            self.rows.pop_front();
            self.dropped_rows = self.dropped_rows.saturating_add(1);
        }
    }

    pub fn clear(&mut self) {
        self.rows.clear();
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &HistoryRow> {
        self.rows.iter()
    }
}

impl Default for Scrollback {
    fn default() -> Self {
        Self::new(100_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use underterm_core::Cell;

    fn row(character: char) -> HistoryRow {
        HistoryRow::new(
            vec![Cell {
                character,
                ..Cell::default()
            }],
            false,
        )
    }

    #[test]
    fn evicts_oldest_row_at_capacity() {
        let mut history = Scrollback::new(2);
        history.push(row('A'));
        history.push(row('B'));
        history.push(row('C'));

        assert_eq!(history.len(), 2);
        assert_eq!(history.get(0).unwrap().cells()[0].character, 'B');
        assert_eq!(history.get(1).unwrap().cells()[0].character, 'C');
        assert_eq!(history.dropped_rows(), 1);
    }

    #[test]
    fn zero_limit_retains_nothing() {
        let mut history = Scrollback::new(0);
        history.push(row('A'));
        assert!(history.is_empty());
        assert_eq!(history.dropped_rows(), 1);
    }

    #[test]
    fn shrinking_limit_evicts_oldest_rows() {
        let mut history = Scrollback::new(4);
        for character in ['A', 'B', 'C', 'D'] {
            history.push(row(character));
        }
        history.set_limit(2);

        assert_eq!(history.get(0).unwrap().cells()[0].character, 'C');
        assert_eq!(history.get(1).unwrap().cells()[0].character, 'D');
        assert_eq!(history.dropped_rows(), 2);
    }

    #[test]
    fn preserves_soft_wrap_metadata() {
        let history_row = HistoryRow::new(vec![Cell::default()], true);
        assert!(history_row.is_soft_wrapped());
    }
}
