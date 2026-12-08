#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Runs a subset of the validation matrix (bench/matrix.toml; ADR 0030) on this machine.

    python3 -I tools/matrix.py run SUBSET [--ingest] [--only GRAPH ...] [--ops OP ...] [--out FILE]
    python3 -I tools/matrix.py laptop          # build, fetch, ingest, run `runner`, report

For each graph and operation of the subset it asks `everygraph-bench matrix sweep`
where the planner's thresholds are, then runs each cell in a process of its own with
`everygraph-bench matrix cell`, and writes one JSON row per process: once per cell at
the thresholds for a `thresholds` subset (the guarantees), on a grid of budgets in
rounds for the others (the timing). The process's
peak is the operating system's: on Linux, where `systemd-run --user` works, the cgroup's
`memory.peak` and its anonymous part under `MemoryMax` = the budget (through
`everygraph-bench measure`, as the harness runs it); elsewhere the peak resident memory
of the child (`wait4`) on macOS and Linux, on macOS with its footprint
(`proc_pid_rusage`), and its peak commit charge on Windows
(`GetProcessMemoryInfo`), where the child runs in a job object whose limit on the commit
of all its processes is the budget. Each cell also writes the peak it read of itself beside its ledger's
peak (`cell.process`). At the end it prints `everygraph-bench matrix report`.

On Linux the cells read a private copy of each graph file, made under --work before the
graph's cells and deleted after them, and every cell that checks a memory bound starts
cold (`matrix cell --cold`): the kernel charges the page cache's index of a file to the
control group that reads it first (ADR 0030).

Standard library only, Python 3.11 or later: it runs on the free GitHub-hosted runners
and on the owner's laptop as it is. Everything it writes goes under --work.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import mmap
import os
import platform
import random
import shutil
import signal
import subprocess
import sys
import time
import tomllib
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
EXE = ".exe" if os.name == "nt" else ""
OPS = {"pagerank", "wcc", "kcore", "degrees"}
REGIMES = ["in_memory", "mapped", "streamed"]
TIMEOUT_PER_GIB = 900  # the slowest cold cells measured: about 850 s a GiB (PR 847)
HELPER_RESERVE = 64 << 20  # the harness's: `measure` runs beside the command (bench/README.md)
UNITS = {"K": 1 << 10, "M": 1 << 20, "G": 1 << 30, "T": 1 << 40}


def size(text: str | int) -> int:
    if isinstance(text, int):
        return text
    t = text.strip().removesuffix("iB").removesuffix("B")
    return int(float(t[:-1]) * UNITS[t[-1].upper()]) if t[-1].upper() in UNITS else int(t)


def say(*parts: object) -> None:
    print(*parts, file=sys.stderr, flush=True)


# --------------------------------------------------------------------- the machine

def memory_bytes() -> int | None:
    if sys.platform.startswith("linux"):
        for line in open("/proc/meminfo"):
            if line.startswith("MemTotal:"):
                return int(line.split()[1]) * 1024
    if sys.platform == "darwin":
        return int(subprocess.run(["sysctl", "-n", "hw.memsize"], capture_output=True, text=True).stdout)
    if os.name == "nt":
        import ctypes

        class Status(ctypes.Structure):
            _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [
                (n, ctypes.c_ulonglong) for n in ("total", "avail", "pagefile", "availpage", "virt", "availvirt", "ext")]
        s = Status()
        s.length = ctypes.sizeof(Status)
        ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(s))
        return s.total
    return None


def cpu_name() -> str:
    if sys.platform.startswith("linux"):
        for line in open("/proc/cpuinfo"):
            if line.startswith(("model name", "Model")):
                return line.split(":", 1)[1].strip()
    if sys.platform == "darwin":
        return subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True).stdout.strip()
    return platform.processor() or "unknown"


def machine(shape: str) -> dict:
    facts = {
        "os": platform.system().lower(),
        "release": platform.release(),
        "arch": platform.machine().lower(),
        "cpu": cpu_name(),
        "threads": os.cpu_count(),
        "memory_bytes": memory_bytes(),
        "page_bytes": os.sysconf("SC_PAGE_SIZE") if hasattr(os, "sysconf") else None,
        "runner": os.environ.get("RUNNER_NAME"),
    }
    seed = json.dumps([platform.node(), facts["cpu"], facts["memory_bytes"]]).encode()
    facts["id"] = f"{facts['os']}-{facts['arch']}-{hashlib.sha256(seed).hexdigest()[:8]}"
    facts["shape"] = shape
    return facts


def scopes_work() -> bool:
    """Whether `systemd-run --user --scope` can put a command under a memory limit."""
    if not sys.platform.startswith("linux") or shutil.which("systemd-run") is None:
        return False
    probe = subprocess.run(["systemd-run", "--user", "--scope", "--quiet", "-p", "MemoryMax=1G", "--", "true"],
                           capture_output=True)
    return probe.returncode == 0


# --------------------------------------------------------------------- one process

def run_direct(argv: list[str], timeout: float, work: Path, limit: int | None = None) -> dict:
    """Runs `argv` as a child and measures its peak as the operating system counts it.
    On Windows, with `limit`, the child runs in a job object that limits the commit
    charge of all its processes to `limit`, as `MemoryMax` limits a scope on Linux."""
    started = time.monotonic()
    with open(work / "out", "w+b") as out, open(work / "err", "w+b") as err:
        windows_limited = os.name == "nt" and limit is not None
        # CREATE_SUSPENDED: the child runs no instruction before it is in its job.
        child = subprocess.Popen(argv, stdout=out, stderr=err, creationflags=0x4 if windows_limited else 0)
        if os.name == "nt":
            job = None
            if windows_limited:
                # Windows rounds a job's limit down to a page; rounding up keeps it at the
                # budget, which the planner refuses to exceed (P-16), as on Linux.
                limit = -(-limit // mmap.PAGESIZE) * mmap.PAGESIZE
                try:
                    job = windows_job(child, limit)
                except BaseException:
                    child.kill()
                    child.wait()
                    raise
            child.wait(timeout=timeout)
            record = {"peak_kind": "peak commit", "peak_bytes": windows_peak_commit(child),
                      "exit_code": child.returncode}
            if job is not None:
                record.update(limit_bytes=limit, limit_kind="job object")
                job.close()
        else:
            footprint = mac_footprint(child.pid) if sys.platform == "darwin" else None
            # wait4 reaps the child and returns its own resource usage, not its siblings'.
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            scale = 1 if sys.platform == "darwin" else 1024  # ru_maxrss: bytes on macOS, KiB on Linux
            record = {"peak_kind": "peak resident", "peak_bytes": usage.ru_maxrss * scale}
            if footprint is not None:
                record.update(footprint)
            if child.returncode < 0:
                record["signal"] = -child.returncode
                record["oom"] = child.returncode == -9
            else:
                record["exit_code"] = child.returncode
        record["wall_seconds"] = time.monotonic() - started
        out.seek(0)
        err.seek(0)
        return finish(record, out.read(), err.read())


def mac_footprint(pid: int) -> dict:
    """The lifetime peak of a macOS child's footprint (`phys_footprint`,
    `ri_lifetime_max_phys_footprint` of `RUSAGE_INFO_V4` in `sys/resource.h`), read with
    `proc_pid_rusage` from outside it. The footprint is what Apple counts as the process's
    memory: anonymous pages, compressed or not, and no file-backed pages. This waits for
    the child to end without reaping it: until wait4 the ended child is a zombie whose
    counts can be read. Null where the wait or the read fails."""
    import ctypes
    import errno
    import select

    queue = select.kqueue()
    try:
        queue.control([select.kevent(pid, select.KQ_FILTER_PROC, select.KQ_EV_ADD, select.KQ_NOTE_EXIT)], 1, None)
    except OSError as e:
        if e.errno != errno.ESRCH:  # ESRCH: it ended before the watch began
            return {"footprint_peak_bytes": None}
    finally:
        queue.close()
    libc = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
    words = (ctypes.c_uint64 * 64)()  # `rusage_info_v4` is 16 + 35 x 8 bytes
    if libc.proc_pid_rusage(pid, 4, ctypes.byref(words)) != 0:
        return {"footprint_peak_bytes": None}
    return {"footprint_peak_bytes": words[2 + 28] or None}  # u64 28 after the 16-byte uuid


class WindowsJob:
    """A job object, closed once its process has ended."""

    def __init__(self, handle: int):
        self.handle = handle

    def close(self) -> None:
        import ctypes
        ctypes.windll.kernel32.CloseHandle(self.handle)


def windows_job(child: subprocess.Popen, limit: int) -> WindowsJob:
    """Puts `child` in a new job object whose limit on the commit charge of all its
    processes together is `limit` (`JOB_OBJECT_LIMIT_JOB_MEMORY`): an allocation beyond
    it fails, as the kernel refuses a page beyond `MemoryMax` of a scope. The processes
    the child starts join the job, so in a default cell the holder's memory counts
    against the cell's, as both count in one scope on Linux. The child was created
    suspended (`CREATE_SUSPENDED`); its one thread resumes once it is in the job, so it
    runs no instruction outside it."""
    import ctypes
    from ctypes import wintypes

    class Basic(ctypes.Structure):  # JOBOBJECT_BASIC_LIMIT_INFORMATION
        _fields_ = [("per_process_user_time", ctypes.c_int64), ("per_job_user_time", ctypes.c_int64),
                    ("flags", wintypes.DWORD), ("min_working_set", ctypes.c_size_t),
                    ("max_working_set", ctypes.c_size_t), ("active_processes", wintypes.DWORD),
                    ("affinity", ctypes.c_size_t), ("priority_class", wintypes.DWORD),
                    ("scheduling_class", wintypes.DWORD)]

    class Extended(ctypes.Structure):  # JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        _fields_ = [("basic", Basic), ("io", ctypes.c_uint64 * 6), ("process_memory_limit", ctypes.c_size_t),
                    ("job_memory_limit", ctypes.c_size_t), ("peak_process_memory", ctypes.c_size_t),
                    ("peak_job_memory", ctypes.c_size_t)]

    job_object_limit_job_memory, job_object_extended_limit_information = 0x200, 9
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.CreateJobObjectW.restype = wintypes.HANDLE
    kernel32.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    kernel32.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
    kernel32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    job = kernel32.CreateJobObjectW(None, None)
    if not job:
        raise ctypes.WinError(ctypes.get_last_error())
    info = Extended()
    info.basic.flags = job_object_limit_job_memory
    info.job_memory_limit = limit
    if not kernel32.SetInformationJobObject(job, job_object_extended_limit_information, ctypes.byref(info),
                                            ctypes.sizeof(info)):
        raise ctypes.WinError(ctypes.get_last_error())
    if not kernel32.AssignProcessToJobObject(job, int(child._handle)):
        error = ctypes.WinError(ctypes.get_last_error())
        kernel32.CloseHandle(job)
        raise error
    try:
        windows_resume(kernel32, child.pid)
    except BaseException:
        kernel32.CloseHandle(job)
        raise
    return WindowsJob(job)


def windows_resume(kernel32, pid: int) -> None:
    """Resumes the threads of the suspended process `pid`. Popen keeps no handle to its
    main thread, so this finds the threads in a snapshot of the system's
    (`CreateToolhelp32Snapshot`); a process just created suspended has one."""
    import ctypes
    from ctypes import wintypes

    class Entry(ctypes.Structure):  # THREADENTRY32
        _fields_ = [("size", wintypes.DWORD), ("usage", wintypes.DWORD), ("thread_id", wintypes.DWORD),
                    ("owner_process_id", wintypes.DWORD), ("base_priority", wintypes.LONG),
                    ("delta_priority", wintypes.LONG), ("flags", wintypes.DWORD)]

    th32cs_snapthread, thread_suspend_resume = 0x4, 0x2
    invalid = wintypes.HANDLE(-1).value
    kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel32.Thread32First.argtypes = [wintypes.HANDLE, ctypes.POINTER(Entry)]
    kernel32.Thread32Next.argtypes = [wintypes.HANDLE, ctypes.POINTER(Entry)]
    kernel32.OpenThread.restype = wintypes.HANDLE
    kernel32.OpenThread.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.ResumeThread.restype = wintypes.DWORD
    kernel32.ResumeThread.argtypes = [wintypes.HANDLE]
    snapshot = kernel32.CreateToolhelp32Snapshot(th32cs_snapthread, 0)
    if snapshot == invalid:
        raise ctypes.WinError(ctypes.get_last_error())
    resumed = 0
    try:
        entry = Entry()
        entry.size = ctypes.sizeof(Entry)
        more = kernel32.Thread32First(snapshot, ctypes.byref(entry))
        while more:
            if entry.owner_process_id == pid:
                thread = kernel32.OpenThread(thread_suspend_resume, False, entry.thread_id)
                if not thread:
                    raise ctypes.WinError(ctypes.get_last_error())
                try:
                    if kernel32.ResumeThread(thread) == 0xFFFFFFFF:
                        raise ctypes.WinError(ctypes.get_last_error())
                finally:
                    kernel32.CloseHandle(thread)
                resumed += 1
            more = kernel32.Thread32Next(snapshot, ctypes.byref(entry))
    finally:
        kernel32.CloseHandle(snapshot)
    if resumed == 0:
        raise RuntimeError(f"no thread of process {pid} to resume")


def windows_peak_commit(child: subprocess.Popen) -> int | None:
    import ctypes
    from ctypes import wintypes

    class Counters(ctypes.Structure):
        _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
            (n, ctypes.c_size_t) for n in ("peak_ws", "ws", "peak_paged", "paged", "peak_nonpaged", "nonpaged",
                                           "pagefile", "peak_pagefile")]
    c = Counters()
    c.cb = ctypes.sizeof(Counters)
    # The process object keeps its counters while a handle to it is open: Popen holds one.
    ok = ctypes.windll.psapi.GetProcessMemoryInfo(wintypes.HANDLE(int(child._handle)), ctypes.byref(c), c.cb)
    return c.peak_pagefile if ok else None


def run_scoped(argv: list[str], limit: int, timeout: float, work: Path, cpu_quota: str | None) -> dict:
    """Runs `argv` under `MemoryMax` = `limit` through `everygraph-bench measure`.
    The measured command's cgroup has the limit; `measure` itself runs beside it."""
    report = work / "measure.json"
    report.unlink(missing_ok=True)
    # The kernel rounds memory.max down to a page; rounding up keeps the limit at the
    # budget, which the planner refuses to exceed (P-16).
    page = os.sysconf("SC_PAGE_SIZE")
    limit = -(-limit // page) * page
    wrapper = ["systemd-run", "--user", "--scope", "--quiet", "--collect", "-p", f"MemoryMax={limit + HELPER_RESERVE}",
               "-p", "MemorySwapMax=0", "-p", "OOMPolicy=continue", "-p", "Delegate=yes"]
    if cpu_quota:
        wrapper += ["-p", f"CPUQuota={cpu_quota}"]
    wrapper += ["--", str(BENCH), "measure", "--memory-max-bytes", str(limit), "--report", str(report),
                "--timeout-ms", str(int(timeout * 1000)), "--"]
    done = subprocess.run(wrapper + argv, capture_output=True)
    try:
        m = json.loads(report.read_text())
    except (OSError, ValueError):
        # The OOM killer can end `measure` too when the limit is below what a process
        # needs to start.
        killed = done.returncode in (-9, 128 + 9)
        return finish({"exit_code": done.returncode, "oom": killed, "error": "no measurement"},
                      done.stdout, done.stderr)
    events = m.get("memory_events", {})
    record = {
        "peak_kind": "cgroup memory.peak",
        "peak_bytes": m["memory_peak_bytes"],
        "anon_peak_bytes": m["anon_peak_bytes"],
        "file_peak_bytes": m["file_peak_bytes"],
        "limit_bytes": m["memory_max_bytes"],
        "oom_kills": events.get("oom_kill", 0),
        "max_events": events.get("max", 0),
        "exit_code": m["exit_code"],
        "signal": m["signal"],
        "timed_out": m["timed_out"],
        "wall_seconds": m["wall_seconds"],
    }
    return finish(record, done.stdout, done.stderr)


def finish(record: dict, out: bytes, err: bytes) -> dict:
    lines = [line for line in out.decode(errors="replace").splitlines() if line.startswith("{")]
    record["output"] = json.loads(lines[-1]) if lines else None
    if record.get("exit_code") not in (0, None) or record["output"] is None:
        record["error"] = err.decode(errors="replace").strip()[-2000:]
    return record


def hold(nbytes: int, argv: list[str]) -> None:
    """Holds `nbytes` of touched memory while `argv` runs: the other process of a default
    budget cell. Prints the child's measurement."""
    held = bytearray(nbytes)
    for i in range(0, nbytes, 4096):
        held[i] = 1
    work = Path.cwd() / f"hold-{os.getpid()}"
    work.mkdir(exist_ok=True)
    print(json.dumps(run_direct(argv, 3600, work)), flush=True)
    shutil.rmtree(work, ignore_errors=True)


# --------------------------------------------------------------------- the subset

class Runner:
    def __init__(self, args: argparse.Namespace):
        self.args = args
        self.config = tomllib.loads((REPO / "bench" / "matrix.toml").read_text())
        registry = tomllib.loads((REPO / "datasets" / "datasets.toml").read_text())
        self.registry = {d["name"]: d for d in registry["dataset"]}
        self.shapes = {s["name"]: s for s in self.config["shape"]}
        self.scoped = scopes_work() and not args.no_scope
        self.work = Path(args.work)
        self.work.mkdir(parents=True, exist_ok=True)
        self.out = open(args.out, "a", encoding="utf-8")
        self.rng = random.Random(args.seed)
        self.total = memory_bytes() or 0
        self.limit = size(args.limit) if args.limit else self.total
        # Where the system can drop a file from its page cache.
        self.cold = sys.platform.startswith("linux") and hasattr(os, "posix_fadvise")
        if self.cold:
            import fcntl

            # One run at a time in --work: the private copies under it are this run's,
            # and a stopped run's are removed.
            self.lock = open(self.work / "lock", "w")
            try:
                fcntl.flock(self.lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                raise SystemExit(f"another run of tools/matrix.py uses {self.work}")
            shutil.rmtree(self.work / "cold", ignore_errors=True)

    def write(self, row: dict) -> None:
        self.out.write(json.dumps(row) + "\n")
        self.out.flush()

    def graph(self, name: str) -> Path | None:
        path = Path(self.args.data) / name / f"{name}.eg"
        if path.exists() or not self.args.ingest:
            return path if path.exists() else None
        if name not in self.registry:
            return None
        bench = [str(BENCH), "--data", self.args.data]
        subprocess.run(bench + ["fetch", name], check=True)
        files = subprocess.run(bench + ["path", name], check=True, capture_output=True, text=True).stdout.split()
        opts = self.config.get("graphs", {}).get(name, {}).get("ingest", [])
        say(f"ingest {name} {' '.join(opts)}")
        subprocess.run([str(CLI), "ingest", files[0], "--out", str(path), "--progress", "plain", *opts], check=True)
        return path

    def private(self, path: Path) -> Path:
        """A copy of `path` under --work that only the matrix's cells read, out of the
        page cache: `posix_fadvise(DONTNEED)` drops no page that another process maps."""
        copy = self.work / "cold" / path.name
        copy.parent.mkdir(exist_ok=True)
        say(f"copying {path} to {copy}")
        shutil.copyfile(path, copy)
        drop(copy)
        return copy

    def run(self, subset: dict) -> None:
        if "unavailable" in subset:
            say(f"subset {subset['name']} cannot run: {subset['unavailable']}")
            return
        for shape_name in self.args.shapes or subset["shapes"]:
            shape = self.shapes[shape_name]
            self.machine = machine(shape_name)
            only = subset.get("shape_graphs", {}).get(shape_name)
            for name in subset["graphs"]:
                if (self.args.only and name not in self.args.only) or (only is not None and name not in only):
                    continue
                path = self.graph(name)
                if path is None:
                    say(f"{name}: no {name}.eg under {self.args.data}; skipped (--ingest makes it)")
                    self.write({"kind": "absent", "matrix": {"subset": subset["name"], "graph": name},
                                "machine": self.machine})
                    continue
                ops = [op for op in subset["ops"] if not self.args.ops or op in self.args.ops]
                if not ops:
                    continue
                copy = path
                try:
                    if self.cold:
                        copy = self.private(path)
                    for op in ops:
                        if subset.get("kind") == "thresholds":
                            self.thresholds(subset, shape, name, copy, op)
                        else:
                            for threads in subset["threads"]:
                                self.grid(subset, shape, name, copy, op, threads)
                except OSError as e:
                    say(f"{name}: {e}; skipped")
                    self.write({"kind": "skipped", "matrix": {"subset": subset["name"], "graph": name},
                                "machine": self.machine, "why": f"no private copy: {e}"})
                finally:
                    if copy != path:
                        copy.unlink(missing_ok=True)

    def base(self, subset: dict, shape: dict, name: str, op: str, threads: str) -> dict:
        return {"subset": subset["name"], "kind": subset.get("kind", "grid"), "shape": shape["name"], "graph": name,
                "family": self.registry.get(name, {}).get("family"), "op": op, "threads": threads,
                "read": "slow" if shape.get("read_rate") else "plan"}

    def sweep(self, base: dict, shape: dict, path: Path, op: str, cap: int | None) -> dict | None:
        """The sweep of one series, written as a row; None when it names no smallest budget.
        Under scopes it plans each budget as the cell's process sees it, limited to it."""
        argv = [str(BENCH), "matrix", "sweep", str(path), "--op", op] + (["--threads", str(cap)] if cap else [])
        if self.cold:
            drop(path)  # it plans as a cold cell's process does: the planner reads what is cached
        if self.scoped:
            argv += ["--limited", str(self.args.slack)]
        sweep = self.execute(argv, self.limit, shape)
        self.write({"kind": "sweep", "matrix": base, "machine": self.machine, "sweep": sweep.get("output"),
                    "process": strip(sweep)})
        s = sweep.get("output") or {}
        if "smallest_bytes" not in s:
            say(f"{base['graph']} {op}: no sweep ({sweep.get('error') or s.get('refusal')})")
            return None
        return s

    def ceiling(self, shape: dict) -> int:
        return min(self.limit, size(shape.get("memory", self.limit)))

    def thresholds(self, subset: dict, shape: dict, name: str, path: Path, op: str) -> None:
        """One run at each threshold of the sweep of the subset's first thread count, one
        byte below each smallest budget (a refusal), and each other thread count once, at
        the largest threshold of the first (bench/README.md, "The validation matrix")."""
        first, *others = subset["threads"]
        cap = thread_cap(shape, first)
        base = self.base(subset, shape, name, op, first)
        s = self.sweep(base, shape, path, op, cap)
        if s is None:
            return
        ceiling = self.ceiling(shape)
        cells = [(t["bytes"] - 1, t, "refused") for t in s["thresholds"] if t["below"]]
        cells += [(t["bytes"], t, "runs") for t in s["thresholds"] if t["at"]]
        say(f"{self.machine['shape']} {name} {op} t={first}: {len(cells)} threshold cells")
        for budget, t, expect in cells:
            check = {"threshold": t["name"], "threshold_bytes": t["bytes"], "expect": expect}
            if expect == "runs":
                check.update(threshold_regime=t["regime"], threshold_threads=t["threads"])
            if budget > ceiling:
                # A run whose limit is below a threshold does not check it: the report
                # counts it, so that such a run does not look complete.
                self.write({"kind": "skipped", "role": t["role"], "machine": self.machine,
                            "matrix": {**base, "budget": str(budget), **check},
                            "why": f"above the run's limit of {ceiling} bytes"})
                continue
            self.cell(base, shape, path, op, cap, budget, t["role"], 1, 1, check, cold=True)
        top = max((b for b, t, e in cells if e == "runs" and t["role"] == "chosen" and b <= ceiling), default=None)
        for threads in others if top else []:
            check = {"threshold": f"the largest of threads {first}", "threshold_bytes": top, "expect": "runs"}
            self.cell(self.base(subset, shape, name, op, threads), shape, path, op, thread_cap(shape, threads),
                      top, "chosen", 1, 1, check, cold=True)
        if subset.get("default"):
            self.default_cell(subset, shape, base, path, op, cap, 1, cold=True)

    def grid(self, subset: dict, shape: dict, name: str, path: Path, op: str, threads: str) -> None:
        """Every measured budget of the sweep, each plan in `rounds` rounds of alternating
        order: the regret and the steps."""
        cap = thread_cap(shape, threads)
        base = self.base(subset, shape, name, op, threads)
        s = self.sweep(base, shape, path, op, cap)
        if s is None:
            return
        ceiling = self.ceiling(shape)
        measured = budgets(s, subset["budgets"], ceiling)
        fixed = [b for b in map(size, subset.get("fixed", [])) if b <= ceiling and b not in measured]
        say(f"{self.machine['shape']} {name} {op} t={threads}: {len(measured)} measured budgets, {len(fixed)} fixed")
        slow = bool(shape.get("read_rate"))
        for b in measured:
            roles = ["chosen"] + ([f"forced:{r}" for r in REGIMES] if subset.get("forced") and b >= s["smallest_bytes"]
                                  else [])
            # At the smallest budget every plan is tightest: those cells check the bound.
            self.rounds(subset, shape, base, path, op, cap, b, roles, slow or b <= s["smallest_bytes"])
        for b in fixed:
            self.rounds(subset, shape, base, path, op, cap, b, ["chosen"], slow)
        if subset.get("default"):
            self.default_cell(subset, shape, base, path, op, cap, subset["repetitions"], cold=slow)

    def cell_argv(self, path: Path, op: str, cap: int | None, budget: int | None, regime: str | None,
                  shape: dict, reps: int, cold: bool) -> list[str]:
        argv = [str(BENCH), "matrix", "cell", str(path), "--op", op, "--repetitions", str(reps)]
        if budget is not None:
            argv += ["--memory", str(budget)]
        if cap:
            argv += ["--threads", str(cap)]
        if regime:
            argv += ["--regime", regime]
        if shape.get("read_rate"):
            argv += ["--read-rate", str(shape["read_rate"])]
        if cold:
            argv.append("--cold")
        return argv

    def cell(self, base, shape, path, op, cap, budget, role, round_, reps, check=None, cold=False) -> dict | None:
        """Runs one cell in a process of its own under its budget, writes its row and
        returns its record. A cold cell starts each run with its file out of the page
        cache, where the system can drop it."""
        regime = role.split(":", 1)[1] if ":" in role else None
        cold = cold and self.cold
        p = self.execute(self.cell_argv(path, op, cap, budget, regime, shape, reps, cold), budget, shape, path)
        cell = p.pop("output")
        self.write({"kind": "cell", "role": role, "round": round_, "machine": self.machine,
                    "matrix": {**base, "budget": str(budget), "budget_bound": True, "cold": cold,
                               "slack_bytes": self.args.slack if self.scoped else None, **(check or {})},
                    "cell": cell, "process": p})
        return cell

    def rounds(self, subset, shape, base, path, op, cap, budget, roles, cold) -> None:
        order = list(roles)
        for r in range(1, subset["rounds"] + 1):
            if r % 2:
                self.rng.shuffle(order)
            else:
                order.reverse()
            for role in order:
                cell = self.cell(base, shape, path, op, cap, budget, role, r, subset["repetitions"], cold=cold)
                if role == "chosen" and (cell or {}).get("status") == "refused":
                    return  # a refusal is the same in every round

    def default_cell(self, subset, shape, base, path, op, cap, reps, cold) -> None:
        held = int(subset["default"] * self.limit)
        cold = cold and self.cold
        argv = self.cell_argv(path, op, cap, None, None, shape, reps, cold)
        holder = [sys.executable, "-I", str(Path(__file__).resolve()), "hold", str(held), "--", *argv]
        p = self.execute(holder, self.limit, shape, path)
        inner = p.get("output") or {}
        cell = inner.get("output")
        process = {**strip(inner),
                   **{k: v for k, v in strip(p).items() if k.startswith(("oom", "limit", "max_", "file_peak", "timed_out"))}}
        if p.get("peak_kind", "").startswith("cgroup"):
            process.update(peak_kind="cgroup memory.peak, both processes", peak_bytes=p.get("peak_bytes"))
        self.write({"kind": "cell", "role": "default", "round": 1, "machine": self.machine,
                    "matrix": {**base, "budget": "default", "budget_bound": False, "held_bytes": held, "cold": cold},
                    "cell": cell, "process": process})

    def execute(self, argv: list[str], limit: int, shape: dict, graph: Path | None = None) -> dict:
        """Runs `argv` under `limit`. A cell of `graph` may run --timeout seconds, or
        --timeout-per-gib for each GiB of the graph's file when that is longer: a cell at
        its smallest budget reads its file again and again. A process stopped at its
        timeout is an outcome of its own in the report, not a broken guarantee."""
        timeout = self.args.timeout
        if graph is not None:
            timeout = max(timeout, self.args.timeout_per_gib * graph.stat().st_size / (1 << 30))
        if self.scoped:
            return run_scoped(argv, limit + self.args.slack, timeout, self.work, shape.get("cpu_quota"))
        return run_direct(argv, timeout, self.work, limit + self.args.slack)


def drop(path: Path) -> None:
    """Drops `path` from the page cache, but for the pages another process maps."""
    fd = os.open(path, os.O_RDONLY)
    try:
        os.fsync(fd)  # a dirty page is not dropped
        os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
    finally:
        os.close(fd)


def stop(signum: int, _frame: object) -> None:
    """A stop by signal unwinds like an error, so that a run removes its private copy."""
    raise SystemExit(128 + signum)


def strip(p: dict) -> dict:
    return {k: v for k, v in p.items() if k != "output"}


def thread_cap(shape: dict, threads: str) -> int | None:
    """The most threads of a cell: the shape's cap, and a thread count below it."""
    cap = shape.get("threads")
    return cap if threads == "default" else min(int(threads), cap or int(threads))


def budgets(sweep: dict, count: int, ceiling: int) -> list[int]:
    """The measured budgets of a grid: one byte below the smallest (a refusal), the
    chosen plan's thresholds (its smallest budget, its changes of regime on the fewest and
    the most threads), the in-memory need and twice it, then points evenly spaced in
    ratio between the smallest and the top until `count` of them run."""
    smallest = sweep["smallest_bytes"]
    need = sweep.get("in_memory_bytes")
    top = min(2 * need if need else ceiling, ceiling)
    picked = {smallest - 1, smallest, top}
    picked |= {t["bytes"] for t in sweep.get("thresholds", []) if t["role"] == "chosen"}
    if need:
        picked.add(need)
    picked = {b for b in picked if 0 < b <= ceiling}
    missing = count - sum(b >= smallest for b in picked)
    if missing > 0 and top > smallest:
        picked |= {round(smallest * (top / smallest) ** (i / (missing + 1))) for i in range(1, missing + 1)}
    return sorted(picked)


# --------------------------------------------------------------------- commands

def binaries(bin_dir: str | None) -> None:
    global BENCH, CLI
    target = Path(os.environ.get("CARGO_TARGET_DIR", REPO / "target"))
    d = Path(bin_dir) if bin_dir else target / "release"
    BENCH, CLI = d / f"everygraph-bench{EXE}", d / f"everygraph{EXE}"


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="command", required=True)
    for name in ("run", "laptop"):
        c = sub.add_parser(name)
        if name == "run":
            c.add_argument("subset")
        c.add_argument("--data", default=os.environ.get("EVERYGRAPH_DATA", str(REPO / "data")))
        c.add_argument("--bin", help="where everygraph-bench and everygraph are (default: target/release)")
        c.add_argument("--work", default=str(REPO / "bench" / "work" / "matrix"))
        c.add_argument("--out", help="the row file (default: bench/exploratory/matrix/<time>-<machine>.jsonl)")
        c.add_argument("--only", nargs="*", help="these graphs of the subset only")
        c.add_argument("--ops", nargs="*", help="these operations of the subset only")
        c.add_argument("--shapes", nargs="*", help="these shapes instead of the subset's")
        c.add_argument("--ingest", action="store_true", help="fetch and ingest a graph whose .eg is missing")
        c.add_argument("--limit", help="the most memory any run may have (default: the machine's)")
        c.add_argument("--timeout", type=float, default=1800, help="seconds per process, at least")
        c.add_argument("--timeout-per-gib", type=float, default=TIMEOUT_PER_GIB,
                       help="seconds per process for each GiB of the graph file, when that is longer")
        c.add_argument("--seed", type=int, default=1, help="the order of the rounds")
        c.add_argument("--no-scope", action="store_true", help="run without systemd-run even where it works")
        c.add_argument("--check", action="store_true", help="exit 1 when the report finds a broken guarantee")
        c.add_argument("--slack", type=size, default=0,
                       help="MemoryMax is the budget plus this (default 0: the guarantee as promised); "
                            "a run with slack still records every peak above the budget")
    h = sub.add_parser("hold")
    h.add_argument("bytes", type=int)
    h.add_argument("argv", nargs=argparse.REMAINDER)
    a = p.parse_args()
    if a.command == "hold":
        hold(a.bytes, a.argv[1:] if a.argv[:1] == ["--"] else a.argv)
        return 0
    binaries(a.bin)
    if a.command == "laptop":
        a.subset, a.ingest = "runner", True
        say("building everygraph and everygraph-bench (release)")
        subprocess.run(["cargo", "build", "--release", "--locked", "-p", "everygraph-cli", "-p", "everygraph-bench"],
                       cwd=REPO, check=True)
    subsets = {s["name"]: s for s in tomllib.loads((REPO / "bench" / "matrix.toml").read_text())["subset"]}
    if a.subset not in subsets:
        say(f"no subset {a.subset!r}; bench/matrix.toml has {', '.join(subsets)}")
        return 2
    if not a.out:
        stamp = time.strftime("%Y%m%dT%H%M%SZ", time.gmtime())
        a.out = str(REPO / "bench" / "exploratory" / "matrix" / f"{stamp}-{machine('host')['id']}.jsonl")
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    for name in ("SIGTERM", "SIGHUP"):
        if hasattr(signal, name):
            signal.signal(getattr(signal, name), stop)
    started = time.monotonic()
    runner = Runner(a)
    say(f"subset {a.subset} -> {a.out} ({'under systemd-run scopes' if runner.scoped else 'direct children'})")
    runner.run(subsets[a.subset])
    runner.out.close()
    say(f"done in {(time.monotonic() - started) / 60:.1f} min; rows in {a.out}")
    report = subprocess.run([str(BENCH), "matrix", "report", a.out,
                             "--known", str(REPO / "bench" / "matrix.toml")]).returncode
    # The report exits 1 for a broken guarantee outside the known list: a finding, which
    # --check makes the exit status; without it the run succeeded once its rows are written.
    return report if a.check or report not in (0, 1) else 0


if __name__ == "__main__":
    sys.exit(main())
