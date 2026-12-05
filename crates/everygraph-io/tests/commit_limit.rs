// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Windows commits memory when it is allocated, not when it is touched (ADR 0002). An
//! array larger than the commit charge left to the process is refused by the ledger
//! before it is allocated, never by the operating system during a run: the probe reads
//! the limit of the process's job object, and a budget within it refuses the array. The
//! default budget (`docs/ux-contract.md` P-11) stays within what the job leaves.
//!
//! The test puts its own process in a job object with a memory limit, which needs
//! `unsafe` calls of the Windows API (CONTRIBUTING.md, "`unsafe`"). Each test file is a
//! process of its own, and this one holds one test.

#![cfg(windows)]

use std::sync::Arc;

use everygraph_core::{Budget, Memory, MemoryError, MemoryProbe, NodeArray, reserve};
use everygraph_io::{PAGES, SystemMemoryProbe};

mod job {
    //! A job object that limits the commit charge of this process. Safe code cannot
    //! make one, hence the module's `unsafe`.
    #![allow(unsafe_code)]

    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    /// Puts this process in a new job whose processes may commit at most `bytes`. The
    /// job's handle is left open: the limit holds until the process ends.
    pub(super) fn limit_this_process(bytes: usize) {
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        info.ProcessMemoryLimit = bytes;
        let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()).unwrap();
        // SAFETY: no security attributes and no name, both null.
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        assert!(!job.is_null(), "{}", std::io::Error::last_os_error());
        // SAFETY: `job` is the live handle made above; `info` is a live structure of the
        // size passed.
        let set = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast(),
                size,
            )
        };
        assert_ne!(set, 0, "{}", std::io::Error::last_os_error());
        // SAFETY: no argument; the pseudo handle needs no closing.
        let process = unsafe { GetCurrentProcess() };
        // SAFETY: both handles are live.
        let assigned = unsafe { AssignProcessToJobObject(job, process) };
        assert_ne!(assigned, 0, "{}", std::io::Error::last_os_error());
    }
}

#[test]
fn an_array_beyond_the_commit_limit_is_refused_by_the_ledger() {
    const LIMIT: usize = 512 << 20;
    job::limit_this_process(LIMIT);

    let machine = SystemMemoryProbe::new().probe().unwrap();
    assert_eq!(machine.limit, Some(LIMIT as u64));
    let free = machine.available();
    assert!(
        free < LIMIT as u64 && free > LIMIT as u64 / 2,
        "{machine:?}"
    );

    // The default budget is the share of the job's limit, or what the job leaves less
    // the reserve when that is smaller: never the machine's memory.
    let default = machine.default_budget(4);
    assert_eq!(
        default,
        (LIMIT as u64 / 5 * 4).min(free - reserve(4, 0, 0)),
        "{machine:?}"
    );

    // The limit is real: the system refuses a block of its size.
    let mut block: Vec<u8> = Vec::new();
    assert!(block.try_reserve_exact(LIMIT).is_err());

    // A budget of what the probe says is free: an array larger than the commit charge
    // left is refused by the ledger, before anything is allocated.
    let budget = Arc::new(Budget::new(free).with_pages(PAGES));
    let memory = Memory::from(Arc::clone(&budget));
    let len = usize::try_from(free / 8).unwrap() + 1;
    let refused = NodeArray::try_from_fn(&memory, "ranks", len, |_| 0_u64);
    assert!(
        matches!(refused, Err(MemoryError::Budget(_))),
        "{refused:?}"
    );
    assert_eq!(budget.peak(), 0);

    // An array the budget allows is committed by the system, and runs.
    let len = usize::try_from(free / 2 / 8).unwrap();
    let ranks = NodeArray::try_from_fn(&memory, "ranks", len, |i| i as u64).unwrap();
    assert_eq!(
        ranks.iter().sum::<u64>(),
        (len as u64) * (len as u64 - 1) / 2
    );
}
