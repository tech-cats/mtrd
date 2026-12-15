use std::{cmp::Ordering, ops::Range};

#[derive(Debug, PartialEq)]
pub enum StationState {
    Past,
    Next,
    Future,
}

#[derive(Debug, PartialEq)]
pub enum IntervalState {
    Past,
    Current,
    Future,
}

pub struct Window {
    pub indices: Range<usize>,
    pub next: usize,
}

impl Window {
    pub fn new(total: usize, visible: usize, next: usize) -> Self {
        let count = visible.min(total);
        let start = next.saturating_sub(count / 2).min(total - count);
        Self {
            indices: start..start + count,
            next,
        }
    }

    // Indices always refer to the full route, even after the window slides.
    pub fn station(&self, index: usize) -> StationState {
        match index.cmp(&self.next) {
            Ordering::Less => StationState::Past,
            Ordering::Equal => StationState::Next,
            Ordering::Greater => StationState::Future,
        }
    }

    pub fn interval(&self, from: usize) -> IntervalState {
        match self.station(from + 1) {
            StationState::Past => IntervalState::Past,
            StationState::Next => IntervalState::Current,
            StationState::Future => IntervalState::Future,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progression() {
        use IntervalState::{Current as C, Future as F, Past as P};
        for (next, (start, expected)) in [
            (0, [F, F, F, F]),
            (0, [C, F, F, F]),
            (0, [P, C, F, F]),
            (1, [P, C, F, F]),
            (2, [P, C, F, F]),
            (2, [P, P, C, F]),
            (2, [P, P, P, C]),
        ]
        .into_iter()
        .enumerate()
        {
            let w = Window::new(7, 5, next);
            assert_eq!(w.indices, start..start + 5);
            assert_eq!(expected, std::array::from_fn(|i| w.interval(start + i)));
            assert_eq!(w.station(next), StationState::Next);
        }
    }
}
