#!/usr/bin/env python3
"""Quality table: median [min, max] of Q over seeds per (graph, iterations, arm); the
median placed against today's range; time ratio to today paired by seed; refined
community count at level 0; levels at the sweep cap; final communities."""
import json, statistics as stx, sys, collections
rows = collections.defaultdict(dict)
for l in open(sys.argv[1]):
    r = json.loads(l)
    if r["exit"] != 0 or "out" not in r:
        print("FAILED", r["tag"], r.get("stderr", "")[-200:]); continue
    _, g, it, s, arm = r["tag"].split("-", 1)[0], *r["tag"].split("-", 1)[1].rsplit("-", 3)
    o = r["out"]
    rows[(g, it)][(arm, s)] = o
arms = ["today", "b", "d", "dbest"]
print("| Graph | Iter. | Arm | Q | vs today's spread | Time / today | Refined at level 0 | Capped | Communities | Disconnected |")
print("|---|---|---|---|---|---|---|---|---|---|")
for (g, it), d in rows.items():
    seeds = sorted({s for (_, s) in d})
    tq = [d[("today", s)]["modularity"] for s in seeds if ("today", s) in d]
    for arm in arms:
        ss = [s for s in seeds if (arm, s) in d]
        if not ss: continue
        q = [d[(arm, s)]["modularity"] for s in ss]
        med = stx.median(q)
        place = "–" if arm == "today" else ("in" if min(tq) <= med <= max(tq) else ("above" if med > max(tq) else "**below**"))
        ratios = [d[(arm, s)]["seconds_all"][0] / d[("today", s)]["seconds_all"][0] for s in ss if ("today", s) in d]
        rt = "1" if arm == "today" else f"{stx.median(ratios):.2f} [{min(ratios):.2f}, {max(ratios):.2f}]"
        ref = stx.median([d[(arm, s)]["stats"][0]["communities"] for s in ss])
        cap = stx.median([sum(1 for x in d[(arm, s)]["stats"] if x["sweeps"] >= 20) for s in ss])
        com = stx.median([d[(arm, s)]["communities"] for s in ss])
        dis = max(d[(arm, s)].get("disconnected", -1) for s in ss)
        print(f"| {g} | {it[1:]} | {arm} | {med:.5f} [{min(q):.5f}, {max(q):.5f}] | {place} | {rt} | {ref:,.0f} | {cap:g} | {com:,.0f} | {dis} |")
