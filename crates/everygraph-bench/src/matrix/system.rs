// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a cell ran on and what the kernel held for it (ADR 0035, decisions 6 and 8): the
//! facts of the system that the table of `docs/ux-contract.md` P-21 names, the kernel's
//! memory of the cell's control group, and the terms of the reserve that each figure of
//! it is checked against.

use std::path::{Path, PathBuf};

use everygraph_core::{FileBytes, ledger_within, reserve};
use serde_json::{Value, json};

/// The system a run's record names: the kernel's release, the file systems of the data
/// and of the scratch, the page size, the control-group version, the hard limit on the
/// process's group, and whether the process is alone in it. A fact the system does not
/// give is null: all but the page size off Linux, and the limit and the company in a
/// group of cgroup v1.
#[must_use]
pub fn record(data: &Path, scratch: Option<&Path>, page_bytes: u64) -> Value {
    let group = everygraph_io::own_group().filter(|_| cgroup_version() == Some(2));
    json!({
        "kernel": read("/proc/sys/kernel/osrelease").map(|r| r.trim().to_owned()),
        "page_bytes": page_bytes,
        "data_fs": file_system(data),
        "scratch_fs": scratch.and_then(file_system),
        "cgroup": cgroup_version(),
        "limit_bytes": group.as_deref().and_then(limit),
        "alone": group.as_deref().and_then(alone),
    })
}

/// `pagetables`, `slab_reclaimable` and `kernel` of the `memory.stat` of the process's
/// own control group now; null outside cgroup v2.
#[must_use]
pub fn held() -> Value {
    let Some(group) = everygraph_io::own_group().filter(|_| cgroup_version() == Some(2)) else {
        return Value::Null;
    };
    // A read of `cpu.stat` makes the kernel add the counts it keeps per processor.
    let _ = read(group.join("cpu.stat"));
    let stat = read(group.join("memory.stat")).unwrap_or_default();
    let figure = |key: &str| {
        stat.lines().find_map(|l| {
            l.strip_prefix(key)?
                .strip_prefix(' ')?
                .trim()
                .parse::<u64>()
                .ok()
        })
    };
    json!({
        "pagetables": figure("pagetables"),
        "slab_reclaimable": figure("slab_reclaimable"),
        "kernel": figure("kernel"),
    })
}

/// A reserve of `bytes` (`docs/ux-contract.md` P-21) on `threads` threads that hold
/// `files` through the system, and the part of it that each figure of the kernel is
/// checked against: the page tables their term, the page cache's index its term, the
/// kernel's memory the whole. The terms are taken from `everygraph_core::reserve` itself,
/// so that a term taken out of it is a term of 0 here.
#[must_use]
pub fn terms(threads: usize, files: FileBytes, bytes: u64) -> Value {
    let read = FileBytes { mapped: 0, ..files };
    let index = reserve(0, read, 0) - reserve(0, FileBytes::NONE, 0);
    json!({
        "bytes": bytes,
        "page_tables_bytes": bytes.saturating_sub(reserve(threads, FileBytes::NONE, 0) + index),
        "index_bytes": index,
    })
}

/// The reserve that a `budget` leaves beside its ledger on `threads` threads that map
/// `mapped` bytes of files, with its [`terms`].
#[must_use]
pub fn budget_terms(budget: u64, threads: usize, mapped: u64) -> Value {
    let files = FileBytes::mapped(mapped);
    let ledger = ledger_within(budget, threads, files);
    terms(threads, files, reserve(threads, files, ledger))
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// 2 where the control groups are unified (cgroup v2), 1 where the memory controller is
/// in a hierarchy of its own, null where the process is in none.
fn cgroup_version() -> Option<u8> {
    if Path::new("/sys/fs/cgroup/cgroup.controllers").exists() {
        Some(2)
    } else if read("/proc/self/cgroup").is_some_and(|c| !c.is_empty()) {
        Some(1)
    } else {
        None
    }
}

/// The smallest `memory.max` of `group` and the groups above it: the hard limit on what
/// the group holds; null when none sets one.
fn limit(group: &Path) -> Option<u64> {
    group
        .ancestors()
        .take_while(|g| g.starts_with("/sys/fs/cgroup") && *g != Path::new("/sys/fs/cgroup"))
        .filter_map(|g| read(g.join("memory.max"))?.trim().parse::<u64>().ok())
        .min()
}

/// Whether this process is the only one in `group`.
fn alone(group: &Path) -> Option<bool> {
    let procs = read(group.join("cgroup.procs"))?;
    let me = std::process::id().to_string();
    Some(procs.lines().all(|p| p.trim() == me))
}

/// The type of the file system that holds `path`, as `/proc/self/mountinfo` names it
/// (`ext4`, `tmpfs`, `fuse.sshfs`): of the mount whose point is the longest prefix of
/// the path, the last such mount where several stack.
fn file_system(path: &Path) -> Option<String> {
    let path = path.canonicalize().ok()?;
    read("/proc/self/mountinfo")?
        .lines()
        .filter_map(|line| {
            let (mount, rest) = line.split_once(" - ")?;
            let point = unescape(mount.split(' ').nth(4)?);
            let fs = rest.split(' ').next()?;
            path.starts_with(&point)
                .then(|| (point.components().count(), fs.to_owned()))
        })
        .max_by_key(|(depth, _)| *depth)
        .map(|(_, fs)| fs)
}

/// A mount point of `mountinfo`, whose space, tab, newline and backslash are written as
/// three octal digits after a backslash.
fn unescape(field: &str) -> PathBuf {
    let mut out = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        let code = rest
            .get(at + 1..at + 4)
            .and_then(|d| u8::from_str_radix(d, 8).ok());
        match code {
            Some(c) => {
                out.push(char::from(c));
                rest = &rest[at + 4..];
            }
            None => {
                out.push('\\');
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    PathBuf::from(out)
}

#[cfg(test)]
mod tests {
    use super::{FileBytes, reserve, terms, unescape};
    use std::path::PathBuf;

    #[test]
    fn a_mount_point_reads_back_with_its_spaces() {
        assert_eq!(unescape("/mnt/a\\040b\\134c"), PathBuf::from("/mnt/a b\\c"));
        assert_eq!(unescape("/"), PathBuf::from("/"));
    }

    /// The terms add up to the reserve of `everygraph_core::reserve`, each its own part
    /// of P-21's formula: `(m + l) / 511` of page tables for the bytes mapped and
    /// `m / 435` of index for the bytes read through the page cache.
    #[test]
    fn the_terms_are_the_parts_of_the_reserve() {
        let (threads, ledger) = (4, 1 << 28);
        let files = FileBytes {
            mapped: 1 << 29,
            cached: 1 << 30,
        };
        let bytes = reserve(threads, files, ledger);
        let t = terms(threads, files, bytes);
        let index = t["index_bytes"].as_u64().unwrap();
        let tables = t["page_tables_bytes"].as_u64().unwrap();
        assert_eq!(index, (1_u64 << 30).div_ceil(435));
        assert_eq!(tables, ((1_u64 << 29) + (1 << 28)).div_ceil(511));
        assert_eq!(bytes, reserve(threads, FileBytes::NONE, 0) + index + tables);
    }
}
