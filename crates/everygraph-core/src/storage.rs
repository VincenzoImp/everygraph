// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Storage`]: what holds a file, as the planner needs to know it (`docs/ux-contract.md`
//! P-2). The core defines it and never probes it: `everygraph_io::storage` reads it on
//! Linux.

/// The storage of a directory: whether it is memory, and the bytes free there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Storage {
    /// Whether the file system is held in memory (`tmpfs`, `ramfs`): its files are
    /// memory (P-18).
    pub memory_backed: bool,
    /// Bytes a process can still write there.
    pub free_bytes: u64,
}
