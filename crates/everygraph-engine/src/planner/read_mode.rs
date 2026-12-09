// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Where a run finds its graph's data part, and how it reads it: the page cache beside the
//! run (M of ADR 0031, step 2) and the read mode.

use everygraph_core::{FileBytes, NoDirect, ReadMode, SystemMemory};
use everygraph_kernels::operation::Regime;

use super::GraphFacts;

/// Where an in-memory plan finds its graph's data part in memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Resident {
    /// In the budget beside the holders, or in memory already: the raw copy, a graph that
    /// was never written. Also where the system reports no memory figure, for which the
    /// budget stands for that memory, and the value of the other regimes.
    Budget,
    /// The page cache holds it, and can keep it beside the run.
    Cached,
    /// The page cache can keep it: it could use this many bytes beside the run (M).
    Kept(u64),
}

/// Why a plan reads its edges in its read mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReadWhy {
    /// Not a stream of a graph file: through its memory map.
    Map,
    /// Not a stream of a graph file: from memory.
    Memory,
    /// The caller forced it.
    Forced,
    /// The page cache holds this many bytes of the edges, and can keep the rest only with
    /// them.
    Cached(u64),
    /// The page cache can keep the edges: it could use this many bytes beside the run.
    Fits(u64),
    /// It cannot: it could use this many bytes beside the run, what it holds of the
    /// edges included.
    TooSmall(u64),
    /// The memory free is not known.
    Unknown,
    /// Direct reads were chosen, and cannot be.
    NoDirect(NoDirect),
}

/// The read mode of a plan in `regime` on `graph`, when the page cache could use `free`
/// bytes beside the run ([`page_cache`]), and why (module documentation). Data the page
/// cache holds, or can keep beside what it holds, is never read direct; a few pages it
/// holds (the read-ahead of opening the file's index) do not decide.
pub(super) fn read_mode(
    regime: Regime,
    graph: &GraphFacts,
    free: Option<u64>,
    forced: Option<ReadMode>,
) -> (ReadMode, ReadWhy) {
    let stored = match graph.stored {
        Some(s) if regime == Regime::Streamed => s,
        Some(_) => return (ReadMode::Mapped, ReadWhy::Map),
        None => return (ReadMode::Mapped, ReadWhy::Memory),
    };
    let data = graph.data_bytes;
    let cached = stored.cached.unwrap_or(0).min(data);
    let chosen = match (forced, free) {
        (Some(mode), _) => (mode, ReadWhy::Forced),
        _ if cached >= data => (ReadMode::Buffered, ReadWhy::Cached(cached)),
        (None, None) => (ReadMode::Buffered, ReadWhy::Unknown),
        (None, Some(free)) if free < data => (ReadMode::Direct, ReadWhy::TooSmall(free)),
        (None, Some(free)) if cached > 0 && free - cached < data => {
            (ReadMode::Buffered, ReadWhy::Cached(cached))
        }
        (None, Some(free)) => (ReadMode::Buffered, ReadWhy::Fits(free)),
    };
    match (chosen, stored.direct) {
        ((ReadMode::Direct, _), Err(no)) => (ReadMode::Buffered, ReadWhy::NoDirect(no)),
        _ => chosen,
    }
}

/// The bytes of `graph`'s file that a plan holds through the system, as the reserve counts
/// them (P-21). A plan reads the file through its map; a stream (`streamed`) reads the
/// data part by positional reads and maps the rest alone, unless it is forced to read
/// the map or the graph was never written. A stream's data part counts as read through
/// the page cache in either read mode: the mode follows the memory free now, and the
/// smallest budget of a plan does not.
pub(super) fn files(graph: &GraphFacts, streamed: bool, forced: Option<ReadMode>) -> FileBytes {
    let apart = streamed && graph.stored.is_some() && forced != Some(ReadMode::Mapped);
    FileBytes {
        mapped: graph
            .bytes
            .saturating_sub(if apart { graph.data_bytes } else { 0 }),
        cached: graph.bytes,
    }
}

/// M of ADR 0031, step 2: the memory the operating system could give the page cache
/// beside a run whose plan's peak is `peak`, while the process's ledger holds `elsewhere`
/// for other calls; `None` when the system reports no memory figure. It is the memory
/// available now ([`SystemMemory::available`]): the smaller of the machine's (Linux
/// `MemAvailable`, Windows' available physical memory) and what a limit leaves. Each
/// counts the page cache that the system can reclaim, the bytes of the data part it holds
/// among them, exactly once: `MemAvailable` counts it, a control group's figure leaves its
/// file pages out of the usage (`everygraph_io::SystemMemoryProbe`), and a job object's
/// commit charge holds none. Pages charged to another control group are not counted,
/// which can only choose a stream where the map would have fitted. Under a limit equal to
/// the budget, M is what the budget leaves beside the plan.
pub(super) fn page_cache(memory: Option<SystemMemory>, elsewhere: u64, peak: u64) -> Option<u64> {
    Some(
        memory?
            .available()
            .saturating_sub(elsewhere.saturating_add(peak)),
    )
}
