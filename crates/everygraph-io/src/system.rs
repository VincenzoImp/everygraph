// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a run ran on and what the kernel holds for it (ADR 0035, decision 8): the facts
//! of the system that the table of `docs/ux-contract.md` P-21 names, and the kernel's
//! memory of the process's control group. A fact the system does not give is `None`.

use std::path::{Path, PathBuf};

use crate::own_group;

/// The system a run ran on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    /// The kernel's release (`/proc/sys/kernel/osrelease`).
    pub kernel: Option<String>,
    /// The type of the file system of the data (`ext4`, `tmpfs`, `fuse.sshfs`).
    pub data_fs: Option<String>,
    /// The type of the file system of the scratch.
    pub scratch_fs: Option<String>,
    /// 2 where the control groups are unified, 1 where the memory controller is in a
    /// hierarchy of its own.
    pub cgroup: Option<u8>,
    /// The smallest `memory.max` of the process's group and the groups above it.
    pub limit_bytes: Option<u64>,
    /// Whether the process is the only one in its group.
    pub alone: Option<bool>,
}

impl System {
    /// The system of a run that reads `data` and writes its scratch in `scratch`. Off
    /// Linux every fact is `None`; in a group of cgroup v1, the limit and the company.
    #[must_use]
    pub fn probe(data: &Path, scratch: Option<&Path>) -> Self {
        let cgroup = cgroup_version();
        let group = own_group().filter(|_| cgroup == Some(2));
        Self {
            kernel: read("/proc/sys/kernel/osrelease").map(|r| r.trim().to_owned()),
            data_fs: file_system(data),
            scratch_fs: scratch.and_then(file_system),
            cgroup,
            limit_bytes: group.as_deref().and_then(limit),
            alone: group.as_deref().and_then(alone),
        }
    }
}

/// What the kernel holds for the process's own control group, from its `memory.stat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KernelHeld {
    /// `pagetables`: the page tables of its maps.
    pub pagetables: Option<u64>,
    /// `slab_reclaimable`: among others, the page cache's index of the files it read.
    pub slab_reclaimable: Option<u64>,
    /// `kernel`: all the kernel's memory charged to the group.
    pub kernel: Option<u64>,
}

impl KernelHeld {
    /// What the kernel holds for the process's group now; `None` outside cgroup v2.
    #[must_use]
    pub fn now() -> Option<Self> {
        let group = own_group().filter(|_| cgroup_version() == Some(2))?;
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
        Some(Self {
            pagetables: figure("pagetables"),
            slab_reclaimable: figure("slab_reclaimable"),
            kernel: figure("kernel"),
        })
    }
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// 2 where the control groups are unified (cgroup v2), 1 where the memory controller is
/// in a hierarchy of its own, `None` where the process is in none.
fn cgroup_version() -> Option<u8> {
    if !cfg!(any(target_os = "linux", target_os = "android")) {
        None
    } else if Path::new("/sys/fs/cgroup/cgroup.controllers").exists() {
        Some(2)
    } else if read("/proc/self/cgroup").is_some_and(|c| !c.is_empty()) {
        Some(1)
    } else {
        None
    }
}

/// The smallest `memory.max` of `group` and the groups above it: the hard limit on what
/// the group holds; `None` when none sets one.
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

/// The type of the file system that holds `path`, as `/proc/self/mountinfo` names it:
/// of the mount whose point is the longest prefix of the path, the last such mount where
/// several stack.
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
    use std::path::PathBuf;

    use super::unescape;

    #[test]
    fn a_mount_point_reads_back_with_its_spaces() {
        assert_eq!(unescape("/mnt/a\\040b\\134c"), PathBuf::from("/mnt/a b\\c"));
        assert_eq!(unescape("/"), PathBuf::from("/"));
    }
}
