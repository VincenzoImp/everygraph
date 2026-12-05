#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Check that tools/gate.sh runs every Linux check of CI's `ci-ok` (standard library only).

Each job that `ci-ok` needs is either run by a step of `tools/gate.sh full` that names it,
or in EXCLUDED with the reason. An excluded job behind a flag of the gate (`--miri`,
`--oracle`) has its steps there. Each command of a covered job (a one-line `run:`, or a
plain command line of a `run: |` block) is the command of a gate step of that job, after
`env VAR=...` prefixes and `-q` are dropped; `${{ ... }}` in a command matches any
arguments.

Usage: python3 tools/check_gate_coverage.py
Exit status 0 when every check passes, 1 otherwise.
"""

import pathlib
import re
import shlex
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Job of ci.yml -> the gate tier that runs it, or None and the reason it runs on GitHub only.
EXCLUDED = {
    "sanitizers": ("miri", "behind --miri"),
    "miri-core": ("miri", "behind --miri"),
    "oracle": ("oracle", "behind --oracle"),
    "platforms": (None, "macOS, Windows and Linux aarch64 runners"),
    "read-modes": (None, "macOS, Windows and Linux aarch64 runners"),
    "no-oom": (None, "the no-OOM nightly sizes, nightly and by hand on GitHub"),
}
# Job tags of gate steps that are not jobs of ci.yml.
OTHER_TAGS = {"docs", "gate"}
# Commands of ci.yml that only steer GitHub: the gate runs every job.
CI_ONLY = {"python3 .github/scripts/ci_changes.py"}

COMMAND = re.compile(r"^(cargo|python3|tools/|oracle/|uv run|node) ?")
JOB = re.compile(r"^  ([a-z0-9-]+):\s*$")
RUN = re.compile(r"^(\s+)(?:- )?run: ?(.*)$")
TEMPLATE = re.compile(r"\$\{\{.*?\}\}")


def ci_jobs(text, nightly):
    """Each job of ci.yml as {name: (runs_on, needs, [command tokens])}."""
    jobs, name, lines = {}, None, text.split("\n")
    i = 0
    in_jobs = False
    while i < len(lines):
        line = lines[i]
        if line == "jobs:":
            in_jobs = True
        elif in_jobs and (m := JOB.match(line)):
            name = m.group(1)
            jobs[name] = ["", [], []]
        elif name and (m := re.match(r"^    runs-on: (.*)$", line)):
            jobs[name][0] = m.group(1).strip()
        elif name and (m := re.match(r"^    needs: \[(.*)\]$", line)):
            jobs[name][1] = [n.strip() for n in m.group(1).split(",")]
        elif name and (m := RUN.match(line)):
            indent, body = len(m.group(1)), m.group(2).strip()
            block = [body] if body not in ("|", "") else []
            while not block and i + 1 < len(lines):
                nxt = lines[i + 1]
                if nxt.strip() and len(nxt) - len(nxt.lstrip()) <= indent:
                    break
                i += 1
                if nxt.strip():
                    block.append(nxt.strip())
            for cmd in block:
                cmd = cmd.replace('"+$NIGHTLY"', "+" + nightly)
                if not COMMAND.match(cmd) or "$" in cmd.replace("${{", "") or cmd in CI_ONLY:
                    continue
                jobs[name][2].append(tokens(TEMPLATE.sub("@ANY@", cmd)))
        i += 1
    return jobs


def tokens(cmd):
    words = shlex.split(cmd)
    if words and words[0] == "env":
        words = words[1:]
        while words and re.match(r"^[A-Z_][A-Z0-9_]*=", words[0]):
            words = words[1:]
    return [w for w in words if w != "-q"]


def matches(ci, gate):
    if "@ANY@" in ci:
        head = ci[: ci.index("@ANY@")]
        return gate[: len(head)] == head and len(gate) > len(head)
    return ci == gate


def check(root=ROOT):
    nightly = (root / "tools" / "nightly-toolchain").read_text().strip()
    jobs = ci_jobs((root / ".github" / "workflows" / "ci.yml").read_text(), nightly)
    listing = subprocess.run([str(root / "tools" / "gate.sh"), "list"], check=True,
                             capture_output=True, text=True).stdout
    steps = []  # (tier, job tags, command tokens)
    for line in listing.splitlines():
        tier, tags, _name, cmd = line.split(" ", 3)
        steps.append((tier, set(tags.split(",")), tokens(cmd)))
    errors = []
    needs = jobs.get("ci-ok", ["", [], []])[1]
    if not needs:
        errors.append("ci.yml has no job ci-ok with a needs list")
    for tags in (t for _, t, _ in steps):
        for tag in tags - set(jobs) - OTHER_TAGS:
            errors.append(f"a gate step names job {tag}, which ci.yml does not have")
    for job in sorted(set(EXCLUDED) - set(needs)):
        errors.append(f"EXCLUDED names {job}, which ci-ok does not need")
    for job in needs:
        runs_on, _, commands = jobs.get(job, ["", [], []])
        tier, reason = EXCLUDED.get(job, ("full", ""))
        if job not in jobs:
            errors.append(f"ci-ok needs {job}, which ci.yml does not define")
            continue
        if tier is None:
            continue
        if runs_on != "ubuntu-24.04":
            errors.append(f"job {job} runs on {runs_on}: the gate covers ubuntu-24.04 jobs")
        tiers = {"fast", "full"} if tier == "full" else {tier}
        own = [cmd for t, tags, cmd in steps if t in tiers and job in tags]
        if not own:
            where = "tools/gate.sh full" if tier == "full" else f"--{tier}"
            errors.append(f"job {job} of ci-ok has no step in {where}")
        for cmd in commands:
            if not any(matches(cmd, g) for g in own):
                errors.append(f"job {job} runs `{shlex.join(cmd)}`, which no gate step "
                              f"of job {job} runs")
    return errors


def main():
    errors = check()
    for e in errors:
        print(f"check_gate_coverage: {e}")
    print(f"check_gate_coverage: {len(errors)} problem(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
