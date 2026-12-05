#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Durations of recent CI runs, for the sweep (CLAUDE.md § 6) and for issue #572.

For the last N completed, not cancelled runs of ci.yml on pull requests and on pushes
to main, it prints: the wall time of each run (first job queued to last job done), its
median, 90th percentile and maximum, how many runs took over 15 minutes, the median
duration of each job, the longest wait in the queue of a required job, and the runner
minutes of the advisory jobs of the same commits (fuzz campaign, mutants, gate).
Needs `gh`, logged in. Times are of free GitHub runners: exploratory numbers.

Usage: python3 tools/ci_durations.py [--runs N] [--repo OWNER/NAME]
"""

import argparse
import json
import statistics
import subprocess
from datetime import datetime

ADVISORY = ("fuzz ", "Mutants", "build base", "build head", "paired rounds", "wait for")


def api(path):
    out = subprocess.check_output(["gh", "api", "--paginate", "--slurp", path], text=True)
    return json.loads(out)


def t(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def minutes(a, b):
    return (t(b) - t(a)).total_seconds() / 60


def jobs(repo, run_id):
    pages = api(f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100&filter=latest")
    return [j for p in pages for j in p["jobs"]]


def runs(repo, workflow, event, n, branch=None):
    q = f"repos/{repo}/actions/workflows/{workflow}/runs?event={event}&status=completed&per_page=100"
    if branch:
        q += f"&branch={branch}"
    out = subprocess.check_output(["gh", "api", q], text=True)
    found = [r for r in json.loads(out)["workflow_runs"] if r["conclusion"] != "cancelled"]
    return found[:n]


def quantile(xs, q):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(q * len(xs)))]


def report(repo, title, rs):
    walls, per_job, waits, over = [], {}, [], 0
    for r in rs:
        js = [j for j in jobs(repo, r["id"]) if j["started_at"] and j["conclusion"] != "skipped"]
        if not js:
            continue
        start = min(j["created_at"] for j in js)
        end = max(j["completed_at"] for j in js if j["completed_at"])
        wall = minutes(start, end)
        walls.append((wall, r["id"], r["head_branch"], r["conclusion"]))
        over += wall > 15
        for j in js:
            if not j["completed_at"]:
                continue
            per_job.setdefault(j["name"], []).append(minutes(j["started_at"], j["completed_at"]))
            if not any(j["name"].startswith(a) for a in ADVISORY):
                waits.append((minutes(j["created_at"], j["started_at"]), j["name"], r["id"]))
    if not walls:
        print(f"## {title}: no runs")
        return
    w = [x[0] for x in walls]
    print(f"## {title}: {len(w)} runs")
    print(f"median {statistics.median(w):.1f} min, p90 {quantile(w, 0.9):.1f}, max {max(w):.1f}; "
          f"{over} of {len(w)} over 15 min")
    worst = max(walls)
    print(f"slowest: run {worst[1]} ({worst[2]}, {worst[3]}) {worst[0]:.1f} min")
    q = max(waits)
    print(f"longest queue wait of a required job: {q[0]:.1f} min ({q[1]}, run {q[2]})")
    print("| job | runs | median min | max min |\n|---|---|---|---|")
    for name, ds in sorted(per_job.items(), key=lambda kv: -statistics.median(kv[1])):
        print(f"| {name} | {len(ds)} | {statistics.median(ds):.1f} | {max(ds):.1f} |")
    print("| run | branch | conclusion | wall min |\n|---|---|---|---|")
    for wall, rid, branch, concl in walls:
        print(f"| {rid} | {branch} | {concl} | {wall:.1f} |")


def advisory_minutes(repo, rs):
    totals = []
    for r in rs:
        sha = r["head_sha"]
        other = subprocess.check_output(
            ["gh", "api", f"repos/{repo}/actions/runs?head_sha={sha}&per_page=50"], text=True)
        m = 0.0
        for o in json.loads(other)["workflow_runs"]:
            for j in jobs(repo, o["id"]):
                if j["started_at"] and j["completed_at"] and any(j["name"].startswith(a) for a in ADVISORY):
                    m += minutes(j["started_at"], j["completed_at"])
        totals.append(m)
    if totals:
        print(f"advisory runner minutes per pull-request commit: median {statistics.median(totals):.0f}, "
              f"max {max(totals):.0f} ({len(totals)} commits)")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--runs", type=int, default=20)
    ap.add_argument("--repo", default="VincenzoImp/everygraph")
    a = ap.parse_args()
    pr = runs(a.repo, "ci.yml", "pull_request", a.runs)
    report(a.repo, "ci.yml on pull requests", pr)
    advisory_minutes(a.repo, pr)
    report(a.repo, "ci.yml on pushes to main", runs(a.repo, "ci.yml", "push", a.runs, "main"))


if __name__ == "__main__":
    main()
