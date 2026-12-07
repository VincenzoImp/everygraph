// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The probe of the machine besides memory: cores, the storage of a directory, and the
//! wall time.

#![forbid(unsafe_code)]

use everygraph_io::{now_ns, physical_cores};

/// The wall time a file records is the system's, in nanoseconds since 1970.
#[test]
fn now_is_the_system_time_in_nanoseconds() {
    let system = || {
        let since = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        i64::try_from(since.as_nanos()).unwrap()
    };
    let before = system();
    let now = now_ns().unwrap();
    assert!((before..=system()).contains(&now), "{before} {now}");
}

#[test]
fn physical_cores_are_at_most_the_threads_the_process_may_use() {
    let threads = std::thread::available_parallelism().unwrap();
    assert!(physical_cores() <= threads);
}

/// A thread whose affinity mask holds one CPU sees one core, as under `taskset -c 0`
/// or a cpuset of one CPU.
#[test]
#[cfg(target_os = "linux")]
fn physical_cores_follow_the_affinity_mask() {
    use rustix::thread::{CpuSet, sched_getaffinity, sched_setaffinity};
    std::thread::spawn(|| {
        let mine = sched_getaffinity(None).unwrap();
        let first = (0..CpuSet::MAX_CPU).find(|&c| mine.is_set(c)).unwrap();
        let mut one = CpuSet::new();
        one.set(first);
        sched_setaffinity(None, &one).unwrap();
        assert_eq!(physical_cores().get(), 1);
    })
    .join()
    .unwrap();
}

#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn the_storage_of_a_directory_says_whether_it_is_memory_and_its_free_bytes() {
    use everygraph_io::{memory_backed, storage};
    let dir = std::env::temp_dir();
    let s = storage(&dir).expect("statvfs of the temporary directory");
    // Memory-backed exactly when `memory_backed` says so, as the plan's scratch needs.
    assert_eq!(s.memory_backed, memory_backed(&dir), "{s:?}");
    assert!(s.free_bytes > 0, "{s:?}");
    assert!(storage(std::path::Path::new("/no/such/directory")).is_none());
}
