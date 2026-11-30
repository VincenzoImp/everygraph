"""Summarizes r8 E1 (raw/*.jsonl): the lab A/B and the product calls."""
import glob
import json
import os
import statistics
import sys

RAW = sys.argv[1] if len(sys.argv) > 1 else 'raw'


def lines(path):
    out = []
    for line in open(path):
        if line.startswith('{'):
            out.append(json.loads(line))
    return out


def fmt(xs):
    xs = sorted(xs)
    return f'{statistics.median(xs):.3f} [{xs[0]:.3f}, {xs[-1]:.3f}]'


print('## Lab A/B: seconds per run (PageRank: 5 pull iterations; WCC: the whole union-find)\n')
print('| Graph | Kernel | Process order | one: s | seg: s | seg / one, paired | segments | hashes equal | scope peak GiB |')
print('|---|---|---|---|---|---|---|---|---|')
for g in ('uniform', 'path'):
    for order in ('one,seg', 'seg,one'):
        p = f'{RAW}/lab-{g}-{order}.jsonl'
        if not os.path.exists(p):
            continue
        rows = lines(p)
        peak = next((r['scope_memory_peak'] for r in rows if 'scope_memory_peak' in r), 0)
        for r in rows:
            if 'kernel' not in r:
                continue
            one, seg = r['one'], r['seg']
            ratios = [s / o for s, o in zip(seg['seconds'], one['seconds'])]
            print(f"| {g} (n={r['nodes']:,}, {r['entries']:,} entries) | {r['kernel']} | {order} | "
                  f"{fmt(one['seconds'])} | {fmt(seg['seconds'])} | **{fmt(ratios)}** | "
                  f"{one['segments']} / {seg['segments']} | {one['hash'] == seg['hash']} ({one['hash']}) | "
                  f"{peak / 2**30:.2f} |")
print('\n## Lab, one layout per process (peaks)\n')
for lay in ('one', 'seg'):
    p = f'{RAW}/lab-peak-{lay}.jsonl'
    if os.path.exists(p):
        rows = lines(p)
        peak = next((r['scope_memory_peak'] for r in rows if 'scope_memory_peak' in r), 0)
        st = [r['status'] for r in rows if 'status' in r]
        print(f'- {lay}: scope memory.peak {peak:,} B ({peak / 2**30:.2f} GiB); {st[-1] if st else ""}')
print('\n## Product calls\n')
print('| Build | Graph | Call | Round | Exit | Seconds (call) | Engine peak GiB | Scope peak GiB | Regime | Est. s | Est. peak GiB | Iterations | Hash | Error |')
print('|---|---|---|---|---|---|---|---|---|---|---|---|---|---|')
for p in sorted(glob.glob(f'{RAW}/prod-*.jsonl')):
    rows = lines(p)
    call = next((r for r in rows if 'operation' in r), None)
    scope = next((r for r in rows if 'scope_memory_peak' in r), {})
    name = os.path.basename(p)[5:-6]
    build, graph, *rest = name.split('-')
    rnd = rest[-1]
    tag = '-'.join(rest[:-1])
    if call is None:
        print(f'| {build} | {graph} | {tag} | {rnd} | {scope.get("exit")} | | | '
              f'{scope.get("scope_memory_peak", 0) / 2**30:.2f} | | | | | | no output (killed?) |')
        continue
    plan = call.get('plan') or {}
    est = plan.get('estimate') or {}
    regime = (plan.get('regime') or {}).get('name')
    err = (call.get('error') or call.get('plan_error') or '').replace('\n', ' ')[:140]
    peak = call.get('peak_memory_bytes')
    print(f"| {build} | {graph} | {tag} | {rnd} | {scope.get('exit')} | {call.get('seconds', 0):.2f} | "
          f"{(peak or 0) / 2**30:.2f} | {scope.get('scope_memory_peak', 0) / 2**30:.2f} | {regime} | "
          f"{(est.get('seconds') or {}).get('value', 0):.1f} | "
          f"{(est.get('peak_memory_bytes') or {}).get('value', 0) / 2**30:.2f} | {call.get('iterations')} | "
          f"{call.get('hash')} | {err} |")
