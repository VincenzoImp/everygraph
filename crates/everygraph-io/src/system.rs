// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a run ran on and what the kernel holds for it (ADR 0035, decision 8): the facts
//! of the system that the table of `docs/ux-contract.md` P-21 names, and the kernel's
//! memory of the process's control group. A fact the system does not give is `None`.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use everygraph_core::MemoryProbe;

use crate::SystemMemoryProbe;
use crate::monitor::group_in;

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
    /// The tightest limit on the process's memory, as its default budget reads it
    /// (`SystemMemoryProbe`): on Linux, of its group and the groups above it up to the
    /// root of its hierarchy, `memory.max` or `memory.high`, or v1's
    /// `memory.limit_in_bytes`.
    pub limit_bytes: Option<u64>,
    /// Whether the process is the only one in its group.
    pub alone: Option<bool>,
}

impl System {
    /// The system of a run that reads `data` and writes its scratch in `scratch`. Off
    /// Linux every fact but the limit is `None`; in a group of cgroup v1, the company.
    #[must_use]
    pub fn probe(data: &Path, scratch: Option<&Path>) -> Self {
        Roots::real().facts(data, scratch)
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
        let roots = Roots::real();
        let group = roots.group().filter(|_| roots.version() == Some(2))?;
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

/// Where the system's facts are read: `proc` for `/proc`, `cgroup` for `/sys/fs/cgroup`.
struct Roots {
    proc: PathBuf,
    cgroup: PathBuf,
}

impl Roots {
    fn real() -> Self {
        Self {
            proc: PathBuf::from("/proc"),
            cgroup: PathBuf::from("/sys/fs/cgroup"),
        }
    }

    fn facts(&self, data: &Path, scratch: Option<&Path>) -> System {
        let cgroup = self.version();
        let group = self.group().filter(|_| cgroup == Some(2));
        System {
            kernel: read(self.proc.join("sys/kernel/osrelease")).map(|r| r.trim().to_owned()),
            data_fs: self.file_system(data),
            scratch_fs: scratch.and_then(|s| self.file_system(s)),
            cgroup,
            limit_bytes: self.limit(),
            alone: group.as_deref().and_then(alone),
        }
    }

    fn group(&self) -> Option<PathBuf> {
        group_in(&self.proc, &self.cgroup)
    }

    /// 2 where the control groups are unified (cgroup v2), 1 where the memory controller
    /// is in a hierarchy of its own, `None` where the process is in none.
    fn version(&self) -> Option<u8> {
        if !cfg!(any(target_os = "linux", target_os = "android")) {
            None
        } else if self.cgroup.join("cgroup.controllers").exists() {
            Some(2)
        } else if read(self.proc.join("self/cgroup")).is_some_and(|c| !c.is_empty()) {
            Some(1)
        } else {
            None
        }
    }

    /// The limit the memory probe reads, in the one walk of the groups it makes.
    fn limit(&self) -> Option<u64> {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let probe = SystemMemoryProbe::with_roots(&self.proc, &self.cgroup);
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let probe = SystemMemoryProbe::new();
        probe.probe().ok()?.limit
    }

    /// The type of the file system that holds `path`, as `mountinfo` names it (`ext4`,
    /// `tmpfs`, `fuse.sshfs`): of the mount whose point is the longest prefix of the
    /// path, the last such mount where several stack.
    fn file_system(&self, path: &Path) -> Option<String> {
        let path = path.canonicalize().ok()?;
        let mounts = BufReader::new(File::open(self.proc.join("self/mountinfo")).ok()?);
        let mut best: Option<(usize, String)> = None;
        for line in mounts.lines() {
            let line = line.ok()?;
            let Some((mount, rest)) = line.split_once(" - ") else {
                continue;
            };
            let (Some(point), Some(fs)) = (mount.split(' ').nth(4), rest.split(' ').next()) else {
                continue;
            };
            let point = unescape(point);
            let depth = point.components().count();
            if path.starts_with(&point) && best.as_ref().is_none_or(|(d, _)| depth >= *d) {
                best = Some((depth, fs.to_owned()));
            }
        }
        best.map(|(_, fs)| fs)
    }
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Whether this process is the only one in `group`.
fn alone(group: &Path) -> Option<bool> {
    let procs = read(group.join("cgroup.procs"))?;
    let me = std::process::id().to_string();
    Some(procs.lines().all(|p| p.trim() == me))
}

/// A mount point of `mountinfo`, whose space, tab, newline and backslash are written as
/// three octal digits after a backslash.
fn unescape(field: &str) -> PathBuf {
    let mut out = String::new();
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

    /// The facts of a run read from a fake `/proc` and `/sys/fs/cgroup`: the limit is the
    /// tightest of the group and every group above it up to the root of the hierarchy,
    /// a level at `max` skipped, also where the process's group is that root (a private
    /// cgroup namespace: `0::/`) and under cgroup v1; the file system of a path is that
    /// of the deepest mount over it.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_system_is_read_from_its_roots() {
        use super::{Roots, System};
        use crate::test_dir::TestDir;

        let me = std::process::id().to_string();
        let gib = |n: u64| format!("{}\n", n << 30);
        let cases = [
            (
                "namespace",
                vec![
                    ("proc/self/cgroup", "0::/\n".into()),
                    ("cgroup/cgroup.controllers", "memory\n".into()),
                    ("cgroup/memory.max", gib(3)),
                    ("cgroup/cgroup.procs", format!("{me}\n")),
                ],
                (Some(2), Some(3 << 30), Some(true)),
            ),
            (
                "nested",
                vec![
                    ("proc/self/cgroup", "0::/a/b\n".into()),
                    ("cgroup/cgroup.controllers", "memory\n".into()),
                    ("cgroup/memory.max", gib(3)),
                    ("cgroup/a/memory.max", gib(2)),
                    ("cgroup/a/b/memory.max", "max\n".into()),
                    ("cgroup/a/b/cgroup.procs", format!("{me}\n1\n")),
                ],
                (Some(2), Some(2 << 30), Some(false)),
            ),
            (
                "v1",
                vec![
                    ("proc/self/cgroup", "4:memory:/job\n".into()),
                    ("cgroup/memory/job/memory.limit_in_bytes", gib(1)),
                ],
                (Some(1), Some(1 << 30), None),
            ),
        ];
        for (name, files, (cgroup, limit, alone)) in cases {
            let root = TestDir::new(&format!("system-{name}"));
            let data = root.join("data");
            std::fs::create_dir_all(&data).unwrap();
            let point = data.canonicalize().unwrap();
            let mounts = format!(
                "1 0 8:1 / / rw - ext4 /dev/sda1 rw\n2 1 0:9 / {} rw - tmpfs tmpfs rw\n",
                point.display()
            );
            let meminfo = "MemTotal: 65536000 kB\nMemAvailable: 40960000 kB\n".to_owned();
            let common = [
                ("proc/meminfo", meminfo),
                ("proc/sys/kernel/osrelease", "6.1.0-test\n".into()),
                ("proc/self/mountinfo", mounts),
            ];
            for (path, text) in common.into_iter().chain(files) {
                let path = root.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            }
            let roots = Roots {
                proc: root.join("proc"),
                cgroup: root.join("cgroup"),
            };
            let facts = roots.facts(&data, Some(&root));
            let expected = System {
                kernel: Some("6.1.0-test".into()),
                data_fs: Some("tmpfs".into()),
                scratch_fs: Some("ext4".into()),
                cgroup,
                limit_bytes: limit,
                alone,
            };
            assert_eq!(facts, expected, "{name}");
        }
    }
}
