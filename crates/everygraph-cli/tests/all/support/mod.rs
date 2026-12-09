// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the tests of the command share: running it, a directory per test, and the
//! closed checks of its JSON documents.

#![allow(dead_code, reason = "each test file uses part of it")]

pub mod schema;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// Runs the command in `dir` with standard input closed (S-4), and no budget from the
/// environment.
pub fn run(dir: &Path, args: &[&str]) -> Output {
    run_with(dir, args, &[])
}

/// The same, with the variables `env` set.
pub fn run_with(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_everygraph"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::null())
        .env_remove("NO_COLOR")
        .env_remove("EVERYGRAPH_MEMORY")
        .env("LANG", "C.UTF-8")
        .envs(env.iter().copied())
        .output()
        .unwrap()
}

/// A fresh directory for one test.
pub fn dir(group: &str, name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(group)
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Standard output as one JSON document, and nothing else (S-2).
pub fn document(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}{}", stdout(out), stderr(out)))
}

/// The run facts `facts` name where the run ran (ADR 0035, decision 8): on Linux the
/// kernel's release as `/proc` gives it and the file system of the data, and where the
/// process is in a group of cgroup v2, what the kernel held for it at the run's start.
pub fn ran_on(facts: &serde_json::Value) {
    let system = &facts["system"];
    assert!(system["page_bytes"].as_u64().unwrap() > 0, "{facts}");
    if cfg!(target_os = "linux") {
        let release = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap();
        assert_eq!(system["kernel"], release.trim(), "{facts}");
        assert!(system["data_fs"].is_string(), "{facts}");
    }
    let start = &facts["kernel_start"];
    if system["cgroup"] == 2 {
        assert!(start["pagetables"].is_u64(), "{facts}");
    } else {
        assert!(start.is_null(), "{facts}");
    }
}
