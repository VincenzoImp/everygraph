"""G1 question 3: the planner's estimate against measured time on the new graphs, the
E3 shapes out of sample, and the passes each kernel reads.
Usage: python3 -I analyze.py RAWDIR PREDICTIONS.jsonl E3_FIT.txt > summary.txt"""
import json, math, pathlib, statistics, sys

raw, predf, e3fit = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
GRAPHS = ['web-google', 'roadnet-ca', 'graph500-22', 'europe-osm', 'forest26', 'kron25', 'sk-sym']
KERNELS = ['pr64', 'cc', 'kcore', 'bfs-parents']
MODEL_PASSES = {'pr64': 22, 'cc': 2, 'kcore': 1, 'bfs-parents': 1}     # cost.rs at origin/main
CODE_PASSES = {'pr64': 21, 'cc': 1}          # strengths + 20 iterations; sampled cc, giant
PER_NODE = {'pr64': 32, 'cc': 24, 'kcore': 44, 'bfs-parents': 32}       # as E3
L3 = 64 << 20
med = statistics.median

pred = {}
for line in open(predf):
    j = json.loads(line)
    p = j['plan']
    kern = [x for x in p['phases'] if x['name'] != 'decoding'][0]
    pred[j['case']] = (kern['seconds'], p)

meas, reads, hashes, loads = {}, {}, {}, []
for js in sorted(raw.glob('r*-p*-*.json')):
    if js.stat().st_size == 0:
        print('failed:', js.stem, file=sys.stderr)
        continue
    r, p, case = js.stem.split('-', 2)
    j = json.loads(js.read_text())
    meas.setdefault(case, []).append(j['seconds_best'])
    reads.setdefault(case, []).append(j['read_bytes_all'][0])
    g = next(x for x in GRAPHS if case.startswith(x + '-'))
    k = case[len(g) + 1:].rsplit('-', 1)[0]
    hashes.setdefault((g, k), set()).add(j['hash'])
    b = (raw / f'{js.stem}.before.txt').read_text().split('\n')[1].split()[1]
    loads.append(float(b))

data = {}
for line in open('/home/tux/graphlab/scratch/g1/encode.log'):
    name, _, js = line.partition(' ')
    data[name] = json.loads(js)['data_bytes']


def factor(m, s):
    return math.exp(abs(math.log(m / s)))


print('## hashes (one per graph and kernel over rawcopy, mmap and streamed, all rounds)')
for key in sorted(hashes):
    print(key, sorted(hashes[key]))

print('\n## passes read by the streamed kernel (direct reads: exact); kernel bytes / data part')
print('graph\tkernel\tparts read (rounds)\tmodel charges\tcode runs (expected)')
for g in GRAPHS:
    for k in KERNELS:
        c = f'{g}-{k}-dir'
        if c in reads:
            v = [x / data[g] for x in reads[c]]
            print(f'{g}\t{k}\t' + ', '.join(f'{x:.3f}' for x in v) + f'\t{MODEL_PASSES[k]}\t{CODE_PASSES.get(k, "-")}')

print('\n## predicted against measured, 16 threads, in memory; measured = median over rounds of the best rep')
print('case\tpredicted_s\tmeasured_s\tmeasured/predicted\tn\tns per entry and model pass\tstate/L3')
rows = {}
for case in sorted(pred):
    if case not in meas:
        continue
    s, p = pred[case]
    m = med(meas[case])
    g = next(x for x in GRAPHS if case.startswith(x + '-'))
    k, src = case[len(g) + 1:].rsplit('-', 1)
    per = m / (p['entries'] * MODEL_PASSES[k]) * 1e9
    state = p['nodes'] * (PER_NODE[k] + (8 if k == 'kcore' else 0)) / L3
    rows[(g, k, src)] = dict(m=m, s=s, per=per, state=state, entries=p['entries'], nodes=p['nodes'])
    print(f'{case}\t{s:.4f}\t{m:.4f}\t{m / s:.2f}\t{len(meas[case])}\t{per:.4f}\t{state:.2f}')

# E3's three graphs, from its fit.txt (per entry and pass, state/L3).
e3 = {}
for line in open(e3fit):
    f = line.rstrip('\n').split('\t')
    if len(f) == 8 and f[1] == 'InMemory':
        case = f[0]
        g = 'twitter-sym' if case.startswith('twitter-sym') else case.split('-')[0]
        k, src = case[len(g) + 1:].rsplit('-', 1)
        e3[(g, k, src)] = dict(per=float(f[6]), state=float(f[7]), m=float(f[3]), s=float(f[2]))

print('\n## error factor max(m/p, p/m) per kernel and source, by model')
print('model\tkernel\tsource\t' + '\t'.join(GRAPHS) + '\tworst\tspread(median)')


def fit(points, shape):
    xs = [shape(st) for st, _ in points]
    ys = [per for _, per in points]
    mx, my = statistics.mean(xs), statistics.mean(ys)
    sxx = sum((x - mx) ** 2 for x in xs)
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx if sxx else 0.0
    return my - b * mx, b


ln = lambda st: math.log(max(1.0, st))
miss = lambda st: max(0.0, 1 - 1 / st)
for k in KERNELS:
    for src in ('rawcopy', 'mmap'):
        new = {g: rows[(g, k, src)] for g in GRAPHS if (g, k, src) in rows}
        old = {g: e3[(g, k, src)] for g in ('orkut', 'twitter-sym', 'friendster') if (g, k, src) in e3}
        out = {}
        out['before'] = {g: factor(r['m'], r['s']) for g, r in new.items()}
        if k in CODE_PASSES:
            out['passes'] = {g: factor(r['m'], r['s'] * CODE_PASSES[k] / MODEL_PASSES[k]) for g, r in new.items()}
        for name, shape in (('e3-ln', ln), ('e3-miss', miss)):
            a, b = fit([(o['state'], o['per']) for o in old.values()], shape)
            out[name] = {g: factor(r['m'], max(a + b * shape(r['state']), 1e-6) * r['entries'] * MODEL_PASSES[k] * 1e-9)
                         for g, r in new.items()}
        # All ten graphs, leave one out.
        allg = {**{g: (o['state'], o['per'], None) for g, o in old.items()},
                **{g: (r['state'], r['per'], r) for g, r in new.items()}}
        for name, shape in (('loo10-ln', ln),):
            d = {}
            for g, r in new.items():
                a, b = fit([(st, per) for h, (st, per, _) in allg.items() if h != g], shape)
                d[g] = factor(r['m'], max(a + b * shape(r['state']), 1e-6) * r['entries'] * MODEL_PASSES[k] * 1e-9)
            out[name] = d
        for name, d in out.items():
            vals = list(d.values())
            print(f'{name}\t{k}\t{src}\t' + '\t'.join(f'{d[g]:.2f}' if g in d else '-' for g in GRAPHS)
                  + f'\t{max(vals):.2f}\t{med(vals):.2f}')

print('\n## ns per entry and model pass, all graphs (E3 three + new), by state/L3')
for k in KERNELS:
    pts = sorted([(o['state'], o['per'], g) for (g, kk, src), o in e3.items() if kk == k and src == 'rawcopy']
                 + [(r['state'], r['per'], g) for (g, kk, src), r in rows.items() if kk == k and src == 'rawcopy'])
    print(k, 'rawcopy: ' + ', '.join(f'{g} {st:.2f}:{per:.3f}' for st, per, g in pts))

print(f'\n## load before runs: min {min(loads):.2f} max {max(loads):.2f}')
