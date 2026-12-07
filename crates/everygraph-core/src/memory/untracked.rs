// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Memory the process allocated beyond its ledger, as a count (`docs/ux-contract.md`
//! P-21).
//!
//! A counting allocator (`everygraph_io::Heap`) tells [`allocated`] how many bytes the
//! process holds; every [`Budget`](super::Budget) adds and removes the anonymous bytes
//! reserved in it. A call's claim on the process's root is not counted: the call's own
//! reservations are. Nor is the process's part of the reserve
//! ([`PROCESS_ITSELF`](crate::PROCESS_ITSELF)): it is room for this heap, and counted as
//! held it would hide up to 16 MiB of it. The most the first exceeded the second, during
//! a run, is a fact of the run ([`Measure`]), and the no-OOM suite checks it against the
//! reserve.
//!
//! The figure is net: bytes reserved and not allocated, anywhere in the process, offset
//! heap allocated beyond its reservation elsewhere. It is what the process holds beyond
//! what its ledger allows, the quantity the guarantee needs, not all the heap outside
//! the ledger. Where reservations stay larger than what they hold (graphs and results
//! kept between Python calls, upper bounds), it is often 0.
//!
//! Without a counting allocator (wasm32, a Rust program with an allocator of its own)
//! nothing calls [`allocated`] and a [`Measure`] gives no figure.

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering};

/// Anonymous bytes reserved in every budget of the process, claims left out.
static LEDGER: AtomicU64 = AtomicU64::new(0);

/// Whether an allocator counts for this process.
static COUNTED: AtomicBool = AtomicBool::new(false);

/// The most bytes allocated beyond the ledger since the oldest [`Measure`] still alive
/// began.
static PEAK: AtomicI64 = AtomicI64::new(i64::MIN);

/// The [`Measure`]s alive.
static MEASURES: AtomicUsize = AtomicUsize::new(0);

/// Adds `bytes` reserved to the ledger of the process.
pub(super) fn held(bytes: u64) {
    LEDGER.fetch_add(bytes, Ordering::Relaxed);
}

/// Removes `bytes` released from the ledger of the process.
pub(super) fn given_back(bytes: u64) {
    LEDGER.fetch_sub(bytes, Ordering::Relaxed);
}

/// Called by the process's counting allocator with the bytes it holds now: the blocks
/// in use, and the freed blocks it keeps. Allocates nothing.
pub fn allocated(bytes: u64) {
    if !COUNTED.load(Ordering::Relaxed) {
        COUNTED.store(true, Ordering::Relaxed);
    }
    let signed = |b: u64| i64::try_from(b).unwrap_or(i64::MAX);
    let beyond = signed(bytes).saturating_sub(signed(LEDGER.load(Ordering::Relaxed)));
    PEAK.fetch_max(beyond, Ordering::Relaxed);
}

/// A measurement of the bytes allocated beyond the ledger, from its start to
/// [`peak`](Self::peak). Measurements that overlap share one window, from the start of
/// the oldest: each gets a figure at least as large as its own.
#[derive(Debug)]
pub struct Measure(());

impl Measure {
    /// Starts a measurement.
    #[must_use]
    pub fn start() -> Self {
        if MEASURES.fetch_add(1, Ordering::AcqRel) == 0 {
            PEAK.store(i64::MIN, Ordering::Relaxed);
        }
        Self(())
    }

    /// The most bytes the process allocated beyond its ledger at an allocation or a free
    /// since the start, 0 when it never did; `None` when no allocator counts.
    #[must_use]
    pub fn peak(&self) -> Option<u64> {
        let peak = PEAK.load(Ordering::Relaxed);
        COUNTED
            .load(Ordering::Relaxed)
            .then(|| u64::try_from(peak).unwrap_or(0))
    }
}

impl Drop for Measure {
    fn drop(&mut self) {
        MEASURES.fetch_sub(1, Ordering::AcqRel);
    }
}
