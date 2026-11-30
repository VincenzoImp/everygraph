"""E4a: flag non-monotone steps and jumps above 1.2x between neighbouring budgets.
Usage: python3 -I analyse.py sweep.csv"""
import csv, sys, collections
rows = list(csv.DictReader(open(sys.argv[1])))
series = collections.defaultdict(list)
for r in rows:
    series[(r["graph"], r["op"], int(r["cap"]))].append(r)
flags = []
summary = collections.Counter()
for key, s in series.items():
    s.sort(key=lambda r: int(r["budget_mib"]))
    for a, b in zip(s, s[1:]):
        step = f"{int(a['budget_mib'])/1024:.2f}->{int(b['budget_mib'])/1024:.2f} GiB"
        if a["fits"] == "true" and b["fits"] != "true":
            flags.append((key, step, "fits -> refused", "", a["regime"], b["regime"]))
        if a["fits"] != "true" or b["fits"] != "true":
            continue
        ta, tb = float(a["seconds"]), float(b["seconds"])
        if tb > ta * (1 + 1e-12):
            flags.append((key, step, "NON-MONOTONE time", f"{tb/ta:.3f}x", f"{a['regime']}/{a['threads']}t", f"{b['regime']}/{b['threads']}t"))
        r = max(ta, tb) / min(ta, tb) if min(ta, tb) > 0 else float("inf")
        if r > 1.2 and not tb > ta:
            flags.append((key, step, "jump > 1.2x (time falls)", f"{ta/tb:.2f}x", f"{a['regime']}/{a['threads']}t", f"{b['regime']}/{b['threads']}t"))
        if int(b["threads"]) < int(a["threads"]):
            flags.append((key, step, "NON-MONOTONE threads", "", a["threads"], b["threads"]))
        if a["regime"] != b["regime"] or a["tier"] != b["tier"]:
            summary["regime switches"] += 1
    first_fit = next((r for r in s if r["fits"] == "true"), None)
    summary["series"] += 1
print("| graph | kernel | thread cap | budget step | what | ratio | before | after |")
print("|---|---|---|---|---|---|---|---|")
for (g, o, c), step, what, ratio, x, y in flags:
    print(f"| {g} | {o} | {c} | {step} | {what} | {ratio} | {x} | {y} |")
print()
print(f"{summary['series']} series, {len(flags)} flagged steps, {summary['regime switches']} regime or tier switches between neighbouring budgets.")
print()
print("Per series: smallest budget that fits, regime at 1 GiB, regime and time at 64 GiB, time at the smallest fitting budget / time at 64 GiB.")
print()
print("| graph | kernel | cap | smallest fit (GiB) | regimes in order | t(first fit)/t(64 GiB) |")
print("|---|---|---|---|---|---|")
for (g, o, c), s in sorted(series.items()):
    fit = [r for r in s if r["fits"] == "true"]
    if not fit:
        print(f"| {g} | {o} | {c} | none | | |"); continue
    order = []
    for r in fit:
        lab = f"{r['regime']}/{r['threads']}t"
        if not order or order[-1][0] != lab:
            order.append((lab, int(r["budget_mib"]) / 1024))
    txt = ", ".join(f"{l} from {b:.2f}" for l, b in order)
    print(f"| {g} | {o} | {c} | {int(fit[0]['budget_mib'])/1024:.2f} | {txt} | {float(fit[0]['seconds'])/float(fit[-1]['seconds']):.2f} |")
