//! Deterministic coalescing of watcher activity into bounded hints.
//!
//! The coalescer is pure and fake-clock injectable: all timestamps are
//! caller-supplied monotonic values in one unit scheme (tests use scripted
//! fake clocks; the future durable consumer owns a real monotonic source).
//! A burst collapses into at most one [`HintKind::ReconciliationRequested`]
//! hint per root per fixed, non-extending window. Coverage loss is sticky and
//! delivered immediately because missed events must never imply absence.

use std::collections::BTreeMap;
use std::mem;

use crate::{HintKind, RootId, WatchHint};

/// Fixed upper bound for tracked roots, matching the deployment bound of at
/// most 100 configured roots.
const MAX_TRACKED_ROOTS: usize = 100;

/// Coalescer configuration. `window` uses the same unit scheme as the
/// timestamps supplied to [`Coalescer::record_activity`] and
/// [`Coalescer::poll`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoalescerConfig {
    pub window: u64,
    pub max_tracked_roots: usize,
}

impl Default for CoalescerConfig {
    fn default() -> Self {
        // One second in nanoseconds; the standalone budget matches the
        // deployment bound of at most 100 configured roots. The platform
        // watcher supplies its own smaller per-watch budget.
        Self {
            window: 1_000_000_000,
            max_tracked_roots: MAX_TRACKED_ROOTS,
        }
    }
}

/// The configuration was invalid (zero window, zero root budget, or a root
/// budget above the fixed tracking bound).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidCoalescerConfig;

#[derive(Clone, Copy, Debug)]
struct WindowState {
    generation: u64,
    closes_at: u128,
}

/// Collapses raw watcher activity into bounded, deterministic hints.
///
/// State is bounded: at most `max_tracked_roots` distinct roots are tracked
/// across open windows and pending coverage-loss marks (drained on the next
/// poll). Signals for roots beyond the bound are rejected and counted; they
/// are never queued, so memory cannot grow with event volume.
/// Older generations are rejected while their root has pending state; no
/// generation history is retained after polling drains it. Callers must
/// still filter stale generations against their durable root state.
pub struct Coalescer {
    window: u64,
    max_tracked_roots: usize,
    windows: BTreeMap<RootId, WindowState>,
    lost: BTreeMap<RootId, u64>,
    rejected: u64,
    stale: u64,
}

impl Coalescer {
    pub fn new(config: CoalescerConfig) -> Result<Self, InvalidCoalescerConfig> {
        if config.window == 0
            || config.max_tracked_roots == 0
            || config.max_tracked_roots > MAX_TRACKED_ROOTS
        {
            return Err(InvalidCoalescerConfig);
        }
        Ok(Self {
            window: config.window,
            max_tracked_roots: config.max_tracked_roots,
            windows: BTreeMap::new(),
            lost: BTreeMap::new(),
            rejected: 0,
            stale: 0,
        })
    }

    /// Records raw activity on `root` for `generation` at time `now`.
    ///
    /// The first activity opens a fixed window closing at `now + window`;
    /// activity inside an open window never extends it, so bursts collapse
    /// into at most one hint per window. Activity stamped with a newer
    /// generation than the pending state replaces it: a restart must never
    /// inherit the previous watch's pending state. Callers must supply a
    /// fresh generation per restart that is strictly greater than the
    /// previous generation for the same root; downstream consumers key hints
    /// by `(root, generation)` and discard stale-generation signals.
    pub fn record_activity(&mut self, root: RootId, generation: u64, now: u64) {
        if self.reject_stale(root, generation) {
            return;
        }
        if let Some(state) = self.windows.get_mut(&root) {
            if state.generation != generation {
                *state = WindowState {
                    generation,
                    closes_at: u128::from(now) + u128::from(self.window),
                };
                self.lost.remove(&root);
            }
            return;
        }
        if let Some(&lost_generation) = self.lost.get(&root)
            && lost_generation != generation
        {
            // Coverage loss from a dead generation is moot once a fresh
            // generation observes activity. Fresh means greater: restarts
            // must never reuse a generation.
            self.lost.remove(&root);
        }
        if !self.windows.contains_key(&root)
            && !self.lost.contains_key(&root)
            && self.tracked_root_count() >= self.max_tracked_roots
        {
            self.rejected = self.rejected.saturating_add(1);
            return;
        }
        self.windows.insert(
            root,
            WindowState {
                generation,
                closes_at: u128::from(now) + u128::from(self.window),
            },
        );
    }

    /// Marks that events were missed for `root` (OS notification overflow,
    /// queue drop, truncated batch, or the watch ended). Sticky until the
    /// next poll, and delivered immediately — never windowed. A stale-
    /// generation loss for a currently tracked root is rejected and counted.
    /// A newer generation replaces the previous watch's pending state.
    pub fn record_coverage_lost(&mut self, root: RootId, generation: u64) {
        if self.reject_stale(root, generation) {
            return;
        }
        if self
            .windows
            .get(&root)
            .is_some_and(|state| generation > state.generation)
        {
            self.windows.remove(&root);
        }
        if self.lost.get(&root) == Some(&generation) {
            return; // already sticky for this generation
        }
        let tracked = self.windows.contains_key(&root) || self.lost.contains_key(&root);
        if !tracked && self.tracked_root_count() >= self.max_tracked_roots {
            self.rejected = self.rejected.saturating_add(1);
            return;
        }
        self.lost.insert(root, generation);
    }

    /// Emits all currently due hints in deterministic order: coverage-loss
    /// hints first, then coalesced window hints, each ascending by root id.
    /// At most one hint per root per poll; a coverage-loss hint subsumes any
    /// pending window for the same root.
    pub fn poll(&mut self, now: u64) -> Vec<WatchHint> {
        let mut hints = Vec::new();
        for (root, generation) in mem::take(&mut self.lost) {
            self.windows.remove(&root);
            hints.push(WatchHint {
                root,
                generation,
                kind: HintKind::CoverageLost,
            });
        }
        let due: Vec<RootId> = self
            .windows
            .iter()
            .filter(|(_, state)| u128::from(now) >= state.closes_at)
            .map(|(root, _)| *root)
            .collect();
        for root in due {
            let state = self.windows.remove(&root).expect("window tracked above");
            hints.push(WatchHint {
                root,
                generation: state.generation,
                kind: HintKind::ReconciliationRequested,
            });
        }
        hints
    }

    /// Number of currently open coalescing windows (bound assertion hook).
    pub fn open_windows(&self) -> usize {
        self.windows.len()
    }

    /// Number of coverage-loss marks waiting for the next poll.
    pub fn pending_coverage_losses(&self) -> usize {
        self.lost.len()
    }

    /// Count of signals rejected by the tracking bound.
    pub fn rejected_signals(&self) -> u64 {
        self.rejected
    }

    /// Count of older-generation signals rejected while a root is tracked.
    pub fn stale_generation_signals(&self) -> u64 {
        self.stale
    }

    fn tracked_root_count(&self) -> usize {
        let shared = self
            .windows
            .keys()
            .filter(|root| self.lost.contains_key(root))
            .count();
        self.windows.len() + self.lost.len() - shared
    }

    fn reject_stale(&mut self, root: RootId, generation: u64) -> bool {
        let window_generation = self.windows.get(&root).map(|state| state.generation);
        let lost_generation = self.lost.get(&root).copied();
        if window_generation
            .max(lost_generation)
            .is_some_and(|tracked| generation < tracked)
        {
            self.stale = self.stale.saturating_add(1);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coalescer_with(window: u64, max_tracked_roots: usize) -> Coalescer {
        Coalescer::new(CoalescerConfig {
            window,
            max_tracked_roots,
        })
        .unwrap()
    }

    #[test]
    fn config_rejects_unbounded_tracking_root_budgets() {
        assert!(
            Coalescer::new(CoalescerConfig {
                window: 1,
                max_tracked_roots: MAX_TRACKED_ROOTS,
            })
            .is_ok()
        );
        assert!(
            Coalescer::new(CoalescerConfig {
                window: 1,
                max_tracked_roots: MAX_TRACKED_ROOTS + 1,
            })
            .is_err()
        );
    }

    #[test]
    fn tracking_budget_counts_distinct_roots_across_window_and_loss_state() {
        let mut coalescer = coalescer_with(1_000, 2);
        coalescer.record_activity(RootId(1), 1, 0);
        coalescer.record_coverage_lost(RootId(1), 1);
        // Root 1 holds both a window and a pending loss but is one tracked root.
        coalescer.record_activity(RootId(2), 1, 0);
        coalescer.record_coverage_lost(RootId(2), 1);
        assert_eq!(coalescer.rejected_signals(), 0);
        assert_eq!(coalescer.open_windows(), 2);
        assert_eq!(coalescer.pending_coverage_losses(), 2);

        // The distinct-root bound still rejects a third root and its loss.
        coalescer.record_activity(RootId(3), 1, 0);
        coalescer.record_coverage_lost(RootId(3), 1);
        assert_eq!(coalescer.rejected_signals(), 2);
        let hints = coalescer.poll(1_000);
        assert_eq!(
            hints,
            [
                WatchHint {
                    root: RootId(1),
                    generation: 1,
                    kind: HintKind::CoverageLost,
                },
                WatchHint {
                    root: RootId(2),
                    generation: 1,
                    kind: HintKind::CoverageLost,
                },
            ]
        );
        assert_eq!(coalescer.open_windows(), 0);
        assert_eq!(coalescer.pending_coverage_losses(), 0);

        // Draining the retained state frees slots for fresh roots.
        coalescer.record_activity(RootId(3), 1, 1_000);
        assert_eq!(coalescer.open_windows(), 1);
        assert_eq!(coalescer.rejected_signals(), 2);
    }

    #[test]
    fn distinct_root_budget_still_rejects_beyond_limit_for_shared_root_state() {
        let mut coalescer = coalescer_with(1_000, 1);
        coalescer.record_activity(RootId(1), 1, 0);
        coalescer.record_coverage_lost(RootId(1), 1);
        coalescer.record_activity(RootId(2), 1, 0);
        coalescer.record_coverage_lost(RootId(2), 1);
        assert_eq!(coalescer.rejected_signals(), 2);
        assert_eq!(coalescer.open_windows(), 1);
        assert_eq!(coalescer.pending_coverage_losses(), 1);
        assert_eq!(
            coalescer.poll(1_000),
            [WatchHint {
                root: RootId(1),
                generation: 1,
                kind: HintKind::CoverageLost,
            }]
        );
        assert_eq!(coalescer.open_windows(), 0);
        assert_eq!(coalescer.pending_coverage_losses(), 0);
    }

    #[test]
    fn window_deadline_does_not_saturate_at_clock_ceiling() {
        let mut coalescer = coalescer_with(100, 1);
        coalescer.record_activity(RootId(1), 1, u64::MAX);
        assert!(
            coalescer.poll(u64::MAX).is_empty(),
            "a window opened at the clock ceiling cannot close at the same tick"
        );

        let mut exact = coalescer_with(100, 1);
        exact.record_activity(RootId(1), 1, u64::MAX - 100);
        assert!(exact.poll(u64::MAX - 101).is_empty());
        assert_eq!(
            exact.poll(u64::MAX),
            [WatchHint {
                root: RootId(1),
                generation: 1,
                kind: HintKind::ReconciliationRequested,
            }]
        );
    }
}
