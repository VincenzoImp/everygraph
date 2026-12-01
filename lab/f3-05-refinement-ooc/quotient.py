#!/usr/bin/env python3
"""Entries of the level-1 quotient, median over seeds, one iteration, per arm."""
import json, statistics as stx, sys, collections
q = collections.defaultdict(list)
for l in open(sys.argv[1]):
    r = json.loads(l)
    if "out" not in r or "-i1-" not in r["tag"]: continue
    g, it, s, arm = r["tag"].split("-", 1)[1].rsplit("-", 3)
    st = r["out"]["stats"]
    if len(st) > 1: q[(g, arm)].append(st[1]["entries"])
for (g, arm), v in sorted(q.items()):
    print(g, arm, f"{stx.median(v):,.0f}", f"{stx.median(v)/stx.median(q[(g,'today')]):.2f}")
