// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A Windows job object whose limit bounds the commit of all its processes together (a
//! process-isolated container, `docker run -m`): what the limit leaves counts what the
//! other processes of the job hold, so the default budget (`docs/ux-contract.md` P-11)
//! stays within it. The test puts its own process in such a job
//! (`tests/support/job.rs`) and starts a second process in it, this test binary run
//! again, that holds a block. Each test file is a process of its own, and this one holds
//! one test.

#![cfg(windows)]
#![allow(
    clippy::disallowed_methods,
    reason = "test code sizes its buffers directly"
)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use everygraph_core::MemoryProbe;
use everygraph_io::SystemMemoryProbe;
use windows_sys::Win32::System::JobObjects::JOB_OBJECT_LIMIT_JOB_MEMORY;

#[path = "support/job.rs"]
mod job;

const LIMIT: usize = 512 << 20;
/// What the second process holds.
const HELD: usize = 128 << 20;
/// Set in the second process.
const HOLDER: &str = "EVERYGRAPH_TEST_JOB_HOLDER";
const TEST: &str = "what_a_job_wide_limit_leaves_counts_the_other_processes_of_the_job";

#[test]
fn what_a_job_wide_limit_leaves_counts_the_other_processes_of_the_job() {
    if std::env::var_os(HOLDER).is_some() {
        // The second process: commit and write a block, say so, and hold it until the
        // first process closes the pipe.
        let block = vec![1_u8; HELD];
        let mut stdout = std::io::stdout();
        stdout.write_all(b"holding\n").unwrap();
        stdout.flush().unwrap();
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).unwrap();
        assert_eq!(block.iter().map(|&b| usize::from(b)).sum::<usize>(), HELD);
        return;
    }

    job::limit_this_process(JOB_OBJECT_LIMIT_JOB_MEMORY, LIMIT);
    let mut holder = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST, "--nocapture"])
        .env(HOLDER, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(holder.stdout.take().unwrap());
    let mut line = String::new();
    while !line.trim_end().ends_with("holding") {
        line.clear();
        assert_ne!(
            out.read_line(&mut line).unwrap(),
            0,
            "the second process ended"
        );
    }

    let machine = SystemMemoryProbe::new().probe().unwrap();
    assert_eq!(machine.limit, Some(LIMIT as u64), "{machine:?}");
    let left = machine.limit_available.unwrap();
    assert!(left <= (LIMIT - HELD) as u64, "{machine:?}");
    assert!(machine.default_budget(4) <= left, "{machine:?}");

    // The limit is real: with the second process's block held, the system refuses what
    // the job has no room for.
    let mut block: Vec<u8> = Vec::new();
    assert!(block.try_reserve_exact(LIMIT - HELD).is_err());

    drop(holder.stdin.take());
    assert!(holder.wait().unwrap().success());
}
