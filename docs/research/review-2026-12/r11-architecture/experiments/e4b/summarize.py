"""Summarizes the budget sweep (raw/{pr,wcc}-<GiB>-r<round>.jsonl)."""
import glob
import json
import os
import re
import statistics
import sys

RAW = sys.argv[1] if len(sys.argv) > 1 else 'raw'
rows = {}
for p in glob.glob(f'{RAW}/*.jsonl'):
    m = re.match(r'(pr|wcc)-([\d.]+)-r(\d)\.jsonl', os.path.basename(p))
    if not m:
        continue
    k, b, r = m.group(1), float(m.group(2)), int(m.group(3))
    call, scope = None, {}
    for line in open(p):
        if line.startswith('{'):
            d = json.loads(line)
            if 'operation' in d:
                call = d
            elif 'scope_memory_peak' in d:
                scope = d
    rows[(k, b, r)] = (call, scope)

for k in ('pr', 'wcc'):
    print(f'\n## {k}\n')
    print('| Budget GiB | Round | Regime | Est. s | Est. peak GiB | Measured s (call) | Engine peak GiB | Scope peak GiB '
          '| Read GB | Hash | Error |')
    print('|---|---|---|---|---|---|---|---|---|---|---|')
    budgets = sorted({b for (kk, b, _) in rows if kk == k})
    for b in budgets:
        for r in (0, 1):
            if (k, b, r) not in rows:
                continue
            call, scope = rows[(k, b, r)]
            if call is None:
                print(f'| {b:g} | {r} | | | | | | {scope.get("scope_memory_peak", 0) / 2**30:.2f} | | | no output, exit {scope.get("exit")} |')
                continue
            plan = call.get('plan') or {}
            est = plan.get('estimate') or {}
            err = (call.get('error') or '').replace('\n', ' ')[:100]
            print(f"| {b:g} | {r} | {(plan.get('regime') or {}).get('name')} | "
                  f"{(est.get('seconds') or {}).get('value', 0):.2f} | "
                  f"{(est.get('peak_memory_bytes') or {}).get('value', 0) / 2**30:.2f} | "
                  f"{call.get('seconds', 0):.2f} | {(call.get('peak_memory_bytes') or 0) / 2**30:.2f} | "
                  f"{scope.get('scope_memory_peak', 0) / 2**30:.2f} | {call.get('read_bytes', 0) / 1e9:.2f} | "
                  f"{call.get('hash')} | {err} |")
    print(f'\n{k}: step ratios between neighbouring budgets, measured (median of rounds) and estimated\n')
    print('| From → to GiB | Measured s | Measured ratio (lower ÷ higher budget) | Estimated ratio |')
    print('|---|---|---|---|')
    med = {}
    for b in budgets:
        xs = [rows[(k, b, r)][0]['seconds'] for r in (0, 1) if (k, b, r) in rows and rows[(k, b, r)][0]
              and 'error' not in rows[(k, b, r)][0]]
        es = [rows[(k, b, r)][0]['plan']['estimate']['seconds']['value'] for r in (0, 1)
              if (k, b, r) in rows and rows[(k, b, r)][0] and rows[(k, b, r)][0].get('plan')]
        if xs:
            med[b] = (statistics.median(xs), statistics.median(es), xs)
    bs = sorted(med)
    for a, c in zip(bs, bs[1:]):
        print(f'| {a:g} → {c:g} | {med[a][0]:.2f} → {med[c][0]:.2f} | {med[a][0] / med[c][0]:.3f} | '
              f'{med[a][1] / med[c][1]:.3f} |')
    if bs:
        print(f'\n{k}: rounds per budget (s): ' + '; '.join(f'{b:g}: ' + ', '.join(f'{x:.2f}' for x in med[b][2]) for b in bs))
