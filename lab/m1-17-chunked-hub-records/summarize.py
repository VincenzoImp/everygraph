# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Tables of lab/m1-17-chunked-hub-records/README.md from results/runs.jsonl.gz and
results/ab.jsonl.

Run with `python3 -I summarize.py results`. Writes results/summary.json and prints the
tables as Markdown.

Span model at P threads, in entries, summed over the steps of a run (an estimate, not a
measurement; it ignores the cost per call, memory bandwidth and contention):
- now: max(D / P, largest task), D the entries decoded in the step;
- lists: max(D / P, longest chain): tasks cut by entries, every list still decoded whole
  by one task (a change of the driver, not of the format);
- chunked(C): max(D / P, longest chain cut at C): tasks cut by entries and every chain
  beyond C decoded by other tasks (what restart points in the record allow);
- tight: max(X / P, largest task), X the entries examined: what is left once decode
  stops exactly at the last entry a body needs.
"""

import gzip
import json
import statistics
import sys
from pathlib import Path

CS = [256, 1024, 4096]
P = 16


def steps(r):
    """Per step: decoded, handed, examined, and the wrapper's counts."""
    out, prev = [], {"decoded": 0, "handed": 0, "examined": 0}
    for m in r["marks"]:
        s = {k: m[k] - prev[k] for k in ("decoded", "handed", "examined")}
        s.update({k: m[k] for k in ("tag", "key", "max_task", "max_chain", "max_task_chunked", "long", "entries")})
        out.append(s)
        prev = m
    return out


def span(ss, p):
    now = sum(max(s["decoded"] / p, s["max_task"]) for s in ss)
    lists = sum(max(s["decoded"] / p, s["max_chain"]) for s in ss)
    chunked = [sum(max(s["decoded"] / p, min(s["max_chain"], c)) for s in ss) for c in CS]
    tight = sum(max(s["examined"] / p, s["max_task"]) for s in ss)
    return now, lists, chunked, tight


def kcore_span(r, p):
    """k-core: the first scan, then the frontier calls with the chains of each.

    A sub-round (`push_with`) copies a list above 1,024 entries out of one task, then
    runs its parts in parallel; an exact count (`frontier`) decodes each hub in one task,
    and the body splits the count. So the serial part of a call is its longest chain.
    Returns now, lists and chunked(C), as `span`.
    """
    b = r["before_calls"]
    now = max(b["entries"] / p, b["max_task"])
    lists = max(b["entries"] / p, b["max_chain"])
    chunked = [max(b["entries"] / p, min(b["max_chain"], c)) for c in CS]
    for tag, key, nodes, runs, e, max_run, max_list, side, got, chain, task in r["calls"]:
        assert got == e, (r["graph"], tag, key)
        run = max_run if tag == "kcore.subround" else 0
        now += max(e / p, run, chain)
        lists += max(e / p, run, chain)
        for i, c in enumerate(CS):
            chunked[i] += max(e / p, run, min(chain, c))
    return now, lists, chunked


def main():
    res = Path(sys.argv[1])
    with gzip.open(res / "runs.jsonl.gz", "rt") as f:
        runs = [json.loads(line) for line in f if line.strip()]
    summary = []
    print("| graph | kernel | decoded | handed | examined | decoded / examined | decoded / handed | "
          "handed / examined | decoded in chains > 1,024 | longest chain | span now (M) | tight | lists | chunked 256 / 1,024 / 4,096 | now / tight | lists / chunked 1,024 |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for r in runs:
        if "failed" in r:
            print(f"| {r['graph']} | {r['kernel']} | failed (exit {r['failed']}) |")
            summary.append(r)
            continue
        a = r["all"]
        row = {"graph": r["graph"], "kernel": r["kernel"], "entries": r["entries"],
               "max_degree": r["max_degree"], "decoded_wrapper": a["entries"],
               "long_share": [x / a["entries"] if a["entries"] else 0 for x in a["long"]],
               "max_chain": a["max_chain"]}
        if r["marks"]:
            ss = steps(r)
            last = r["marks"][-1]
            d, h, x = last["decoded"], last["handed"], last["examined"]
            assert h == a["entries"] - r["unassigned"]["entries"], (r["graph"], r["kernel"])
            now, lists, chunked, tight = span(ss, P)
            row.update(decoded=d, handed=h, examined=x, span_now=now, span_lists=lists, span_chunked=chunked,
                       span_tight=tight, steps=len(ss))
            print(f"| {r['graph']} | {r['kernel']} | {d:,} | {h:,} | {x:,} | {d / x:.2f} | {d / h:.2f} | "
                  f"{h / x:.2f} | {row['long_share'][1]:.1%} | {a['max_chain']:,} | {now / 1e6:.2f} | "
                  f"{tight / 1e6:.2f} | {lists / 1e6:.2f} | {' / '.join(f'{c / 1e6:.2f}' for c in chunked)} | "
                  f"{now / tight:.2f} | {lists / chunked[1]:.2f} |")
        elif r["kernel"] == "kcore":
            now, lists, chunked = kcore_span(r, P)
            row.update(span_now=now, span_lists=lists, span_chunked=chunked)
            print(f"| {r['graph']} | {r['kernel']} | {a['entries']:,} | | | | | | {row['long_share'][1]:.1%} | "
                  f"{a['max_chain']:,} | {now / 1e6:.2f} | | {lists / 1e6:.2f} | "
                  f"{' / '.join(f'{c / 1e6:.2f}' for c in chunked)} | | {lists / chunked[1]:.2f} |")
        else:
            # PageRank: six scans (strength, five iterations) of the same lists.
            per = {"decoded": a["entries"] / 6, "examined": a["entries"] / 6, "max_task": a["max_task"],
                   "max_chain": a["max_chain"]}
            now, lists, chunked, _ = span([per] * 6, P)
            row.update(span_now=now, span_lists=lists, span_chunked=chunked)
            print(f"| {r['graph']} | {r['kernel']} | {a['entries']:,} | | | | | | {row['long_share'][1]:.1%} | "
                  f"{a['max_chain']:,} | {now / 1e6:.2f} | | {lists / 1e6:.2f} | "
                  f"{' / '.join(f'{c / 1e6:.2f}' for c in chunked)} | | {lists / chunked[1]:.2f} |")
        summary.append(row)
    print()
    print("| graph | nodes | entries | largest degree | entries in lists > 256 / 1,024 / 4,096 / 65,536 | "
          "chunk offsets, bits per entry (32 bits per extra chunk), C = 256 / 1,024 / 4,096 | bits per entry now |")
    print("|---|---|---|---|---|---|---|")
    seen = set()
    for r in runs:
        if "failed" in r or r["graph"] in seen:
            continue
        seen.add(r["graph"])
        m = r["entries"]
        gt = r["entries_in_lists_gt"]
        bits = [32 * r["extra_chunks"][str(c)] / m for c in CS]
        now = 8 * (r["data_bytes"] + r["index_bytes"]) / m
        print(f"| {r['graph']} | {r['nodes']:,} | {m:,} | {r['max_degree']:,} | "
              f"{' / '.join(f'{gt[k] / m:.1%}' for k in ('256', '1024', '4096', '65536'))} | "
              f"{' / '.join(f'{b:.3f}' for b in bits)} | {now:.2f} |")
    ab = res / "ab.jsonl"
    if ab.exists():
        summary.append({"ab": ab_table([json.loads(x) for x in ab.read_text().splitlines() if x.strip()])})
    (res / "summary.json").write_text(json.dumps(summary, indent=1) + "\n")


def ab_table(rows):
    """Time of each arm over the time of base in the same process and round (paired):
    the median over rounds, and the smallest and largest; base's own median time for
    scale. Builds and sizes first."""
    builds = [r for r in rows if "kernel" not in r]
    print()
    print("| graph | arm | hubs | hub entries | hub records (MB) | arm's extra bytes (MB) | chunk heads (MB) |")
    print("|---|---|---|---|---|---|---|")
    seen = set()
    for b in builds:
        if b["arm"] == "base" or (b["graph"], b["arm"]) in seen:
            continue
        seen.add((b["graph"], b["arm"]))
        print(f"| {b['graph']} | {b['arm']} | {b['hubs']:,} | {b['hub_entries']:,} | {b['hub_record_bytes'] / 1e6:,.1f} | "
              f"{b['extra_bytes'] / 1e6:,.1f} | {b['head_bytes'] / 1e6:,.2f} |")
    # Each process prints its builds first, base first: a base build starts a group.
    groups = []
    for r in rows:
        if "kernel" not in r:
            if r["arm"] == "base":
                groups.append([])
            continue
        groups[-1].append(r)
    out = {}
    for g in groups:
        base = {(r["kernel"], r["round"]): r["seconds"] for r in g if r["arm"] == "base"}
        hashes = {}
        for r in g:
            hashes.setdefault(r["kernel"], set()).add(r["hash"])
            if r["arm"] == "base" or (r["kernel"], r["round"]) not in base:
                continue
            o = out.setdefault((r["graph"], r["threads"], r["kernel"]), {"base": [], "hash_ok": True})
            o.setdefault(r["arm"], []).append(r["seconds"] / base[(r["kernel"], r["round"])])
        for r in g:
            if r["arm"] == "base":
                o = out.setdefault((r["graph"], r["threads"], r["kernel"]), {"base": [], "hash_ok": True})
                o["base"].append(r["seconds"])
                o["hash_ok"] &= len(hashes[r["kernel"]]) == 1
    arms = sorted({a for o in out.values() for a in o if a not in ("base", "hash_ok")},
                  key=lambda a: (a.split("-")[0], int(a.split("-")[1])))
    med = statistics.median
    print()
    print("| graph | threads | kernel | base (s, median) | " + " | ".join(arms) + " | hashes |")
    print("|---|---|---|---|" + "---|" * len(arms) + "---|")
    table = []
    for (graph, threads, kernel), o in out.items():
        cells = [f"{med(o[a]):.3f} ({min(o[a]):.3f}–{max(o[a]):.3f})" if a in o else "" for a in arms]
        print(f"| {graph} | {threads} | {kernel} | {med(o['base']):.3f} | " + " | ".join(cells) +
              f" | {'equal' if o['hash_ok'] else 'DIFFER'} |")
        table.append({"graph": graph, "threads": threads, "kernel": kernel,
                      **{a: o[a] for a in o if a != "hash_ok"}, "hash_ok": o["hash_ok"]})
    return table


if __name__ == "__main__":
    main()
