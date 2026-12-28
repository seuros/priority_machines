/// Plain round robin over however many lanes the caller has right now.
///
/// The lane count is the length of the `ready` slice on each call, so lanes may
/// be added or removed between calls; the cursor wraps. All lanes weigh the
/// same. The caller owns queue storage and execution.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoundRobin {
    cursor: usize,
}

impl RoundRobin {
    /// Construct a scheduler initially visiting lane zero.
    #[must_use]
    pub const fn new() -> Self {
        Self { cursor: 0 }
    }

    /// The next ready lane at or after the cursor; the cursor moves past it.
    ///
    /// A drain: `None` is the honoured answer "no lane is ready", returned
    /// exactly then (an empty slice included), and it changes nothing. O(N)
    /// worst case.
    pub const fn select(&mut self, ready: &[bool]) -> Option<usize> {
        let lanes = ready.len();
        if lanes == 0 {
            return None;
        }
        // Search `start..lanes`, then wrap to `0..start`.
        // Only shrinking the caller's slice can put the cursor out of range.
        let start = if self.cursor < lanes {
            self.cursor
        } else {
            self.cursor % lanes
        };
        let Some((before, after)) = ready.split_at_checked(start) else {
            debug_assert!(false, "start is below lanes");
            return None;
        };
        let lane = if let Some(offset) = first_ready(after) {
            start + offset
        } else if let Some(offset) = first_ready(before) {
            offset
        } else {
            return None;
        };
        self.cursor = crate::next_lane(lane, lanes);
        Some(lane)
    }

    /// Where the next search starts.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }
}

const fn first_ready(ready: &[bool]) -> Option<usize> {
    let mut rest = ready;
    // Probe one lane first, then skip whole empty blocks without a branch
    // per lane. Bitwise OR inspects all eight flags together.
    if let [true, ..] = rest {
        return Some(0);
    }
    while let [a, b, c, d, e, f, g, h, tail @ ..] = rest {
        #[allow(clippy::needless_bitwise_bool)] // Intentionally one branch per block.
        if *a | *b | *c | *d | *e | *f | *g | *h {
            break;
        }
        rest = tail;
    }
    while let [here, tail @ ..] = rest {
        if *here {
            return Some(ready.len() - rest.len());
        }
        rest = tail;
    }
    None
}

#[cfg(test)]
mod tests;
