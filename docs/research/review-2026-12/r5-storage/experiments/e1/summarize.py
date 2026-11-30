"""Summarizes r5 E1 (pq_bench, three arms) from raw/*.jsonl into a text table."""
import csv
import glob
import os
import statistics
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pqjson import load  # noqa: E402

RAW = sys.argv[1] if len(sys.argv) > 1 else 'raw'
ARMS = ['raw', 'ef', 'flat']


def rows(path):
    """The header and one dict of arms per in-process round."""
    head, out = None, {}
    for line in open(path):
        if not line.startswith('{'):
            continue
        d = load(line)
        if 'source' in d:
            out.setdefault(d['round'], {})[d['source']] = d
        else:
            head = d
    return head, [out[r] for r in sorted(out)]


def metrics(d):
    m = {}
    for op in ('locate', 'list'):
        m[f'{op}_ns_1t'] = d[op]['ns_1t']
        m[f'{op}_mps_16t'] = d[op]['mps_16t']
    for q in ('neighbors', 'khop3', 'common'):
        m[f'{q}_p50'] = d[q]['p50_us']
        m[f'{q}_p99'] = d[q]['p99_us']
    for q in ('neighbors_par', 'khop3_par'):
        m[f'{q}_p50'] = d[q]['p50_us']
        m[f'{q}_p99'] = d[q]['p99_us']
    m['nbr_qps_1t'] = d['neighbors_per_s_1t']
    m['nbr_qps_16t'] = d['neighbors_per_s']
    m['khop_qps_1t'] = d['khop3_per_s_1t']
    m['khop_qps_16t'] = d['khop3_per_s']
    return m


# For a time, ratio = arm / raw; for a rate, raw / arm: above 1 means slower than raw.
RATE = {'locate_mps_16t', 'list_mps_16t', 'nbr_qps_1t', 'nbr_qps_16t', 'khop_qps_1t', 'khop_qps_16t'}


def fmt(xs):
    xs = sorted(xs)
    return f'{statistics.median(xs):.3f} [{xs[0]:.3f}, {xs[-1]:.3f}]'


for g in ('orkut', 'twitter-sym'):
    files = sorted(glob.glob(f'{RAW}/{g}-r*.jsonl'))
    if not files:
        continue
    per = []
    for f in files:
        head, outs = rows(f)
        per.extend({a: metrics(out[a]) for a in ARMS} for out in outs)
        out = outs[0]
        print(f'{g} {os.path.basename(f)}: hashes raw={head["hash_raw"]} ef={head["hash_ef"]} '
              f'flat={head["hash_flat"]}; data {head["data_bytes"]} B, EF index {head["ef_index_bytes"]} B, '
              f'flat adds {head["flat_added_bytes"]} B, flatten {head["flatten_s"]} s; '
              f'sums ' + ' '.join(f'{a}:{out[a]["locate"]["sum"]}/{out[a]["list"]["sum"]}' for a in ARMS))
    keys = list(per[0]['raw'].keys())
    print(f'\n## {g}: values, median of {len(per)} rounds [min, max]\n')
    print('| metric | raw | ef | flat |')
    print('|---|---|---|---|')
    for k in keys:
        print(f'| {k} | ' + ' | '.join(fmt([p[a][k] for p in per]) for a in ARMS) + ' |')
    print(f'\n## {g}: ratios paired by round (above 1 = slower than raw / than flat)\n')
    print('| metric | ef / raw | flat / raw | ef / flat |')
    print('|---|---|---|---|')
    for k in keys:
        def r(a, b):
            return [(p[b][k] / p[a][k]) if k in RATE else (p[a][k] / p[b][k]) for p in per]
        print(f'| {k} | {fmt(r("ef", "raw"))} | {fmt(r("flat", "raw"))} | {fmt(r("ef", "flat"))} |')
    # Control: the unpatched binary of main, raw and EF (`compressed`).
    mains = sorted(glob.glob(f'{RAW}/{g}-main-r*.jsonl'))
    if mains:
        print(f'\n## {g}: control, binary of main (no flat tier), compressed / raw paired by round\n')
        for k, src in (('nbr_qps_16t', 'neighbors_per_s'), ('nbr_qps_1t', None), ('neighbors_p50', 'neighbors'),
                       ('khop_qps_16t', 'khop3_per_s')):
            if src is None:
                continue
            vals = []
            for f in mains:
                _, outs = rows(f)
                out = outs[0]
                a, b = out['raw'], out['compressed']
                if isinstance(a[src], dict):
                    vals.append(b[src]['p50_us'] / a[src]['p50_us'])
                else:
                    vals.append(a[src] / b[src])
            print(f'- {k}: {fmt(vals)}')
    print(f'\n## {g}: perf counters of the source-level `list` op, 1 thread, 2,000,000 calls\n')
    print('| arm | ns/call | cycles/call | instructions/call | cache-refs/call | cache-misses/call | L1d misses/call |')
    print('|---|---|---|---|---|---|---|')
    for a in ARMS:
        p = f'{RAW}/{g}-perf-{a}.csv'
        if not os.path.exists(p):
            continue
        j = load(open(f'{RAW}/{g}-perf-{a}.jsonl').readline())
        c = {}
        for rec in csv.reader(l for l in open(p) if l.strip() and not l.startswith('#')):
            c[rec[2].split(':')[0]] = float(rec[0])
        n = j['calls']
        print(f'| {a} | {j["ns"]:.1f} | {c["cycles"]/n:.0f} | {c["instructions"]/n:.0f} | '
              f'{c["cache-references"]/n:.2f} | {c["cache-misses"]/n:.2f} | {c["L1-dcache-load-misses"]/n:.2f} |')
    print()
