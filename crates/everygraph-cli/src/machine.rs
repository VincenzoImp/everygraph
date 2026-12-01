// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the machine has (`docs/ux-contract.md` P-2), the memory budget an operation
//! gets from it (P-11, P-16), and the accountant that holds the operation to it.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Arc;

use everygraph_core::{Budget, Memory, MemoryProbe, SystemMemory};
use everygraph_io::ProcMemoryProbe;

use crate::args::Common;
use crate::failure::{self, Failure};
use crate::render::{rough_size, size, typed};

/// `statfs` types of file systems held in memory (Linux `magic.h`).
#[cfg(target_os = "linux")]
const MEMORY_FILE_SYSTEMS: [u64; 2] = [0x0102_1994, 0x8584_58f6];
/// The budget when the machine's free memory is not known.
const UNKNOWN_FREE_BUDGET: u64 = 8_000_000_000;

/// The accountant of an operation under a budget of `bytes` on `threads` threads, with
/// files of `mapped` bytes mapped: the budget less the reserve (`docs/ux-contract.md`
/// P-21), so that the process stays within the budget, not only the ledger.
pub(crate) fn memory(bytes: u64, threads: NonZeroUsize, mapped: u64) -> Memory {
    budgeted(bytes, threads, mapped).1
}

/// The ledger of an operation, as [`memory`] makes it, for its report, and its
/// accountant.
pub(crate) fn budgeted(bytes: u64, threads: NonZeroUsize, mapped: u64) -> (Arc<Budget>, Memory) {
    let ledger = everygraph_core::ledger_within(bytes, threads.get(), mapped);
    let budget = Arc::new(Budget::new(ledger).with_pages(everygraph_io::PAGES));
    let memory = Memory::from(Arc::clone(&budget));
    (budget, memory)
}

/// Bytes of the file at `path`, as a map of it would hold; 0 when it cannot be read.
pub(crate) fn file_bytes(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |m| m.len())
}

/// What the machine has.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Machine {
    pub(crate) cores: usize,
    pub(crate) hardware_threads: usize,
    pub(crate) memory: Option<SystemMemory>,
}

impl Machine {
    pub(crate) fn probe() -> Self {
        let hardware_threads = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
        Self {
            cores: everygraph_io::physical_cores().get(),
            hardware_threads,
            memory: ProcMemoryProbe::new().probe().ok(),
        }
    }

    /// The memory in all, if known.
    pub(crate) fn total(&self) -> Option<u64> {
        self.memory.map(|m| m.total())
    }

    /// The budget of `common`: `--memory`, or half of what is free (P-11).
    ///
    /// # Errors
    ///
    /// A `--memory` above the machine's memory in all is a usage error (P-16).
    pub(crate) fn budget(&self, common: &Common) -> Result<u64, Failure> {
        match (&common.memory, self.memory) {
            (Some((bytes, text)), Some(memory)) if *bytes > memory.total() => {
                Err(too_much(*bytes, text, &memory))
            }
            (Some((bytes, _)), _) => Ok(*bytes),
            (None, memory) => Ok(memory.map_or(UNKNOWN_FREE_BUDGET, |m| m.available() / 2)),
        }
    }

    /// The threads of `common`: `--threads`, or one per physical core (A5 of
    /// `design/preview/choices.md`).
    pub(crate) fn threads(&self, common: &Common) -> NonZeroUsize {
        common
            .threads
            .unwrap_or(NonZeroUsize::new(self.cores).unwrap_or(NonZeroUsize::MIN))
    }
}

/// Free space of the file system that holds a directory, and whether it is held in
/// memory.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Disk {
    pub(crate) free: u64,
    pub(crate) memory_backed: bool,
}

/// The disk of `dir`; `None` where it cannot be known.
pub(crate) fn disk(dir: &Path) -> Option<Disk> {
    #[cfg(unix)]
    {
        let fs = rustix::fs::statvfs(dir).ok()?;
        #[cfg(target_os = "linux")]
        let memory_backed = rustix::fs::statfs(dir)
            .is_ok_and(|s| MEMORY_FILE_SYSTEMS.contains(&u64::try_from(s.f_type).unwrap_or(0)));
        #[cfg(not(target_os = "linux"))]
        let memory_backed = false;
        Some(Disk {
            free: fs.f_bavail.saturating_mul(fs.f_frsize),
            memory_backed,
        })
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        None
    }
}

/// A budget larger than the machine (P-16): a usage error before any plan.
fn too_much(bytes: u64, text: &str, memory: &SystemMemory) -> Failure {
    Failure::new(
        "UsageError",
        "The memory budget is more than this machine has.".into(),
        failure::USAGE,
    )
    .why(vec![format!(
        "--memory {text} asks for {}; this machine has {} of memory in all.",
        size(bytes),
        rough_size(memory.total())
    )])
    .ways(vec![
        (
            format!("--memory {}", typed(memory.available())),
            "what is free now".into(),
        ),
        (
            "leave out --memory".into(),
            format!(
                "the default, half of free RAM: {} now",
                size(memory.available() / 2)
            ),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use super::Machine;
    use crate::args::Common;

    #[test]
    fn the_default_threads_are_the_physical_cores() {
        let machine = Machine {
            cores: 4,
            hardware_threads: 8,
            memory: None,
        };
        assert_eq!(machine.threads(&Common::default()).get(), 4);
        let given = Common {
            threads: NonZeroUsize::new(3),
            ..Common::default()
        };
        assert_eq!(machine.threads(&given).get(), 3);
    }

    #[test]
    fn the_accountant_of_the_command_allocates_from_its_own_pages() {
        let pages = super::memory(1 << 30, NonZeroUsize::MIN, 0).pages();
        assert_eq!(pages.name(), everygraph_io::PAGES.name());
        assert!(std::ptr::addr_eq(
            pages.allocator(),
            everygraph_io::PAGES.allocator()
        ));
    }
}
