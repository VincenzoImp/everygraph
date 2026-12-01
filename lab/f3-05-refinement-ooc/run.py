#!/usr/bin/env python3
"""Runs a plan of leiden_bench cases, one JSON line per case (exploratory).

plan line: tag <TAB> memory limit <TAB> EG_REFINE arm <TAB> bench arguments
usage: run.py BINARY PLAN OUT.jsonl
"""
import json, os, subprocess, sys

binary, plan, out = sys.argv[1:4]
for line in open(plan):
    if not line.strip() or line.startswith("#"):
        continue
    tag, limit, arm, args = line.rstrip("\n").split("\t")
    load = os.getloadavg()[0]
    env = dict(os.environ, EG_REFINE=arm)
    cmd = ["systemd-run", "--user", "--scope", "-q", "-p", f"MemoryMax={limit}",
           "-p", "MemorySwapMax=0", binary, "run"] + args.split()
    p = subprocess.run(cmd, env=env, capture_output=True, text=True)
    row = {"tag": tag, "limit": limit, "arm": arm, "load": load, "args": args,
           "exit": p.returncode, "exploratory": True}
    try:
        row["out"] = json.loads(p.stdout.strip().splitlines()[-1])
    except (IndexError, ValueError):
        row["stderr"] = p.stderr[-2000:]
    with open(out, "a") as f:
        f.write(json.dumps(row) + "\n")
print("done", flush=True)
