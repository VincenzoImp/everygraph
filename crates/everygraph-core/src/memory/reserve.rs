// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The reserve: the memory a process holds that no ledger counts (`docs/ux-contract.md`,
//! P-21). A budget is the process's; its ledger gets the budget less the reserve.

/// The process before any work: the runtime's data, the main thread's stack, the
/// allocator's first arena, and what the kernel holds for the process. The validation
/// matrix measured up to 10.7 MiB above the ledger's peak with one thread on Linux, the
/// cgroup's `memory.peak` against the ledger (PR #522 and this rule's pull request,
/// `bench/results/matrix/exploratory/`).
const BASE: u64 = 16 << 20;

/// Each thread of a call: the touched pages of its stack, its kernel stack (16 KiB on
/// Linux) and the blocks below the page backend's size that the allocator keeps for it.
/// The matrix measured up to 1.8 MiB per thread above the one-thread figure, at 16 threads.
const PER_THREAD: u64 = 2 << 20;

/// Bytes of page table per byte mapped: an 8-byte entry for each 4 KiB page. Larger
/// pages need fewer.
const PAGE_TABLE_SHARE: u64 = 512;

/// The reserve of a call on `threads` threads that maps `mapped` bytes of files.
///
/// ```
/// use everygraph_core::reserve;
///
/// assert!(reserve(1, 0) < reserve(16, 0));
/// assert_eq!(reserve(1, 1 << 30) - reserve(1, 0), 2 << 20);
/// ```
#[must_use]
pub fn reserve(threads: usize, mapped: u64) -> u64 {
    BASE.saturating_add(crate::widen(threads).saturating_mul(PER_THREAD))
        .saturating_add(mapped.div_ceil(PAGE_TABLE_SHARE))
}
