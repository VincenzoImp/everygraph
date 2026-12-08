// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The reserve: the memory a process holds that no ledger counts (`docs/ux-contract.md`,
//! P-21). A budget is the process's; its ledger gets the budget less the reserve. The
//! measurements are in `docs/FINDINGS.md`, "Memory and native I/O".

/// The process before any work: the runtime's data, the main thread's stack, the
/// allocator's first arena, and what the kernel holds for the process. A process holds
/// it once, whatever number of calls it makes at a time.
pub const PROCESS_RESERVE: u64 = 16 << 20;

/// The purpose under which a process's ledger holds [`PROCESS_RESERVE`]. That part is
/// room for what no ledger counts, not memory the ledger tracks: the count of heap
/// beyond the ledger ([`untracked`](crate::untracked)) leaves it out, so heap that a
/// process holds outside its ledger shows in that count below the reserve too.
pub const PROCESS_ITSELF: &str = "the process itself";

/// Each thread of a call: the touched pages of its stack, its kernel stack (16 KiB on
/// Linux), one write of at most 256 KiB not yet on the drive beyond the room the ledger
/// leaves (`everygraph_io::WRITE_PIECE`), and the heap it holds beyond the ledger. The
/// heap part is a count
/// ([`untracked`](crate::untracked)), which the no-OOM suite checks against
/// `reserve(threads, 0, 0)`. The validation matrix checks the whole: no kill and no
/// anonymous peak above the budget (`docs/FINDINGS.md`, "Memory and native I/O").
const PER_THREAD: u64 = 2 << 20;

/// Bytes of memory per byte of page table: an 8-byte entry for each 4 KiB page, of a
/// mapped file or of anonymous memory, and for each table of 512 entries an entry in
/// the level above, up to the top: `1/512 + 1/512² + …` is `1/511`. Larger pages need
/// fewer, so the term is a bound. A table is a whole page: the part of a page that the
/// last table of each upper level leaves is in the process's part.
const PAGE_TABLE_SHARE: u64 = 511;

/// Bytes of a mapped file per byte of the index that the page cache keeps of its pages,
/// at the most. On Linux the index is a tree of nodes: one for each 64 pages of 4 KiB
/// that were read, and one above each 64 nodes. A control group is charged 592 bytes for
/// a node, so the share is `4096 × 63 / 592`, rounded down. The charge goes to the group
/// that reads a page first through the page cache, as kernel memory. It stays when the
/// page is dropped: the node then holds the page's shadow entry, and the kernel frees
/// such nodes only once they are many against the group's memory. So a run that reads a
/// cold file through its map under a hard limit can hold the whole index beside its
/// ledger. The term is a bound: a direct read, and a file that another group read first,
/// charge nothing (`docs/FINDINGS.md`, "Memory and native I/O").
const PAGE_INDEX_SHARE: u64 = 435;

/// The reserve of a call on `threads` threads that maps `mapped` bytes of files and
/// holds `ledger` bytes in its ledger: the process, the threads, the page tables of
/// both, and the page cache's index of the files.
///
/// ```
/// use everygraph_core::{PROCESS_RESERVE, reserve};
///
/// assert!(reserve(1, 0, 0) < reserve(16, 0, 0));
/// // A GiB holds 2 MiB of page tables, and a page of the level above them.
/// assert!(reserve(1, 0, 1 << 30) - reserve(1, 0, 0) >= (2 << 20) + 4096);
/// // A mapped byte holds more than a byte of the ledger: its part of the index.
/// assert!(reserve(1, 1 << 30, 0) > reserve(1, 0, 1 << 30));
/// assert_eq!(reserve(0, 0, 0), PROCESS_RESERVE);
/// ```
#[must_use]
pub fn reserve(threads: usize, mapped: u64, ledger: u64) -> u64 {
    PROCESS_RESERVE
        .saturating_add(crate::widen(threads).saturating_mul(PER_THREAD))
        .saturating_add(mapped.saturating_add(ledger).div_ceil(PAGE_TABLE_SHARE))
        .saturating_add(mapped.div_ceil(PAGE_INDEX_SHARE))
}

/// The most a ledger can hold within `budget`, beside the reserve of a call on `threads`
/// threads that maps `mapped` bytes: the largest `ledger` with
/// `ledger + reserve(threads, mapped, ledger) <= budget`, or 0.
///
/// ```
/// use everygraph_core::{ledger_within, reserve};
///
/// let budget = 1 << 30;
/// let ledger = ledger_within(budget, 4, 1 << 28);
/// assert!(ledger + reserve(4, 1 << 28, ledger) <= budget);
/// assert!(ledger + 1 + reserve(4, 1 << 28, ledger + 1) > budget);
/// assert_eq!(ledger_within(1 << 20, 4, 0), 0);
/// ```
#[must_use]
pub fn ledger_within(budget: u64, threads: usize, mapped: u64) -> u64 {
    let fits = |ledger: u64| ledger.saturating_add(reserve(threads, mapped, ledger)) <= budget;
    if !fits(0) {
        return 0;
    }
    // The ledger and its page tables take about `ledger × (1 + 1 / PAGE_TABLE_SHARE)`:
    // start just above the answer and step down; the rounding of `div_ceil` moves it by
    // a few bytes.
    let room = budget - reserve(threads, mapped, 0);
    let (share, whole) = (
        u128::from(PAGE_TABLE_SHARE),
        u128::from(PAGE_TABLE_SHARE + 1),
    );
    let mut ledger = u64::try_from(u128::from(room) * share / whole).unwrap_or(u64::MAX) + 2;
    while ledger > 0 && !fits(ledger) {
        ledger -= 1;
    }
    ledger
}
