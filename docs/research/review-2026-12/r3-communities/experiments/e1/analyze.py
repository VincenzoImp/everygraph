"""r3 E1: quality, time and phase profile per arm. Usage: python3 -I analyze.py RAWDIR"""
import json, pathlib, statistics, sys

raw = pathlib.Path(sys.argv[1])
runs = {}
for js in sorted(raw.glob('r*-*.json')):
    if js.stat().st_size == 0:
        print('failed:', js.stem, file=sys.stderr)
        continue
    r, rest = js.stem.split('-', 1)
    g, arm, it, t, s = rest.rsplit('-', 4)
    j = json.loads(js.read_text())
    runs[(g, arm, int(it[1:]), int(t[1:]), int(s[1:]))] = j
med = statistics.median
ARMS = ['today', 'swap', 'a10', 'a12', 'a14', 'a14swap', 'fast']
GRAPHS = ['web-google', 'roadnet-ca', 'lj', 'orkut', 'twitter-sym']

print('## quality (modularity), median [min, max] over seeds; time ratio arm / today paired by seed;')
print('## sweeps: level 0 sweeps; capped: levels at 20 sweeps (all iterations); refined: level-0 refined communities;')
print('## rounds: level-0 parallel + serial sub-rounds')
print('graph\titer\tarm\tn\tQ\tin today\'s spread?\ttime/today\tsweeps0\tcapped\trefined0\trounds0\tcommunities')
for g in GRAPHS:
    for it in (1, 3):
        base = {s: runs[(g, 'today', it, 16, s)] for s in range(1, 8) if (g, 'today', it, 16, s) in runs}
        if not base:
            continue
        qb = [x['modularity'] for x in base.values()]
        for arm in ARMS:
            xs = {s: runs[(g, arm, it, 16, s)] for s in range(1, 8) if (g, arm, it, 16, s) in runs}
            if not xs:
                continue
            q = [x['modularity'] for x in xs.values()]
            within = 'yes' if min(qb) <= med(q) <= max(qb) else ('above' if med(q) > max(qb) else 'BELOW')
            tr = [xs[s]['seconds_best'] / base[s]['seconds_best'] for s in xs if s in base]
            st0 = [[l for l in x['stats'] if l['level'] == 0 and l['iteration'] == 0][0] for x in xs.values()]
            capped = [sum(1 for l in x['stats'] if l['sweeps'] >= 20) for x in xs.values()]
            print(f'{g}\t{it}\t{arm}\t{len(xs)}\t{med(q):.5f} [{min(q):.5f}, {max(q):.5f}]\t{within}\t'
                  f'{med(tr):.3f} [{min(tr):.3f}, {max(tr):.3f}]\t{med([l["sweeps"] for l in st0])}\t'
                  f'{med(capped)}\t{med([l["communities"] for l in st0])}\t'
                  f'{med([l["parallel_rounds"] + l["serial_rounds"] for l in st0])}\t'
                  f'{med([x["communities"] for x in xs.values()])}')

print('\n## phase profile, 16 threads, one iteration, median over seeds, seconds (and share of the run)')
keys = ['lm_take_s', 'lm_decide_s', 'lm_commit_s', 'rf_take_s', 'rf_decide_s', 'rf_commit_s',
        'fast_take_s', 'fast_drive_s', 'blocks_s']
print('graph\tarm\ttotal_s\t' + '\t'.join(keys) + '\tlm_rounds\trf_rounds\tswap_cancelled')
for g in GRAPHS:
    for arm in ARMS:
        xs = [runs[(g, arm, 1, 16, s)] for s in range(1, 8) if (g, arm, 1, 16, s) in runs]
        if not xs:
            continue
        tot = med([x['seconds_best'] for x in xs])
        cells = []
        for k in keys:
            v = med([x['e1'][k] for x in xs])
            cells.append(f'{v:.3f} ({v / tot:.0%})' if v else '0')
        print(f'{g}\t{arm}\t{tot:.3f}\t' + '\t'.join(cells) + f'\t{med([x["e1"]["lm_rounds"] for x in xs])}'
              f'\t{med([x["e1"]["rf_rounds"] for x in xs])}\t{med([x["e1"]["swap_cancelled"] for x in xs])}')

print('\n## determinism: hash_levels at 1, 4 and 16 threads (seed 1, one iteration)')
for g in ('web-google', 'lj'):
    for arm in ARMS[:-1]:
        h = {t: runs[(g, arm, 1, t, 1)]['hash_levels'] for t in (1, 4, 16) if (g, arm, 1, t, 1) in runs}
        same = len(set(h.values())) == 1 and len(h) == 3
        print(f'{g}\t{arm}\t{h}\t{"same" if same else "DIFFERENT or missing"}')
print('\n## time at 1 and 4 threads relative to 16 (seed 1, one iteration): speedup 1T/16T')
for g in ('web-google', 'lj'):
    for arm in ARMS[:-1]:
        x = {t: runs[(g, arm, 1, t, 1)]['seconds_best'] for t in (1, 4, 16) if (g, arm, 1, t, 1) in runs}
        if len(x) == 3:
            print(f'{g}\t{arm}\t1T {x[1]:.3f}\t4T {x[4]:.3f}\t16T {x[16]:.3f}\tspeedup {x[1] / x[16]:.2f}')

print('\n## phase profile at 1, 4 and 16 threads (seed 1, one iteration), seconds; other = total - timed phases')
for g in ('web-google', 'lj'):
    for arm in ARMS[:-1]:
        for t in (1, 4, 16):
            x = runs.get((g, arm, 1, t, 1))
            if not x:
                continue
            e = x['e1']
            timed = sum(e[k] for k in keys)
            print(f'{g}\t{arm}\tT{t}\ttotal {x["seconds_best"]:.3f}\tlm take/decide/commit '
                  f'{e["lm_take_s"]:.3f}/{e["lm_decide_s"]:.3f}/{e["lm_commit_s"]:.3f}\trf '
                  f'{e["rf_take_s"]:.3f}/{e["rf_decide_s"]:.3f}/{e["rf_commit_s"]:.3f}\tother {x["seconds_best"] - timed:.3f}')
