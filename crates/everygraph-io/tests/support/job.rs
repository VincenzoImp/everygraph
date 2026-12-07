// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A Windows job object with a memory limit, for this process and the processes it
//! starts. Shared by `tests/all/commit_limit.rs` and `tests/all/job_memory_limit.rs` (included
//! with `#[path]`): they check that the ledger refuses an array beyond the commit
//! charge before Windows would, and that the probe counts the job's other processes.
//!
//! Why safe code is not enough: safe code cannot make a job object. The `unsafe` blocks
//! are `CreateJobObjectW`, `SetInformationJobObject` and `AssignProcessToJobObject`,
//! with a local structure of the size it states, and `GetCurrentProcess`.
//!
//! Miri test: none possible. Miri cannot run foreign calls; the Windows runner of
//! `ci.yml`'s platforms job runs the tests.

#![allow(unsafe_code)]

use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// Puts this process in a new job with the memory limits `flags`
/// (`JOB_OBJECT_LIMIT_PROCESS_MEMORY`: the commit of each process of the job;
/// `JOB_OBJECT_LIMIT_JOB_MEMORY`: of all of them together), each of `bytes`. The
/// processes it starts afterwards join the job too. The job's handle is left open: the
/// limits hold until the process ends.
pub fn limit_this_process(flags: JOB_OBJECT_LIMIT, bytes: usize) {
    let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    info.BasicLimitInformation.LimitFlags = flags;
    info.ProcessMemoryLimit = bytes;
    info.JobMemoryLimit = bytes;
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
