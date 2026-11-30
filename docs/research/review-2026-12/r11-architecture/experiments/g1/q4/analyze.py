"""G1 question 4 (C17 on new graphs): sampled against one-pass components.
Usage: python3 -I analyze.py RAWDIR > summary.txt"""
import json, pathlib, statistics, sys

raw = pathlib.Path(sys.argv[1])
data = {}
for line in open('/home/tux/graphlab/scratch/g1/encode.log'):
    name, _, js = line.partition(' ')
    data[name] = json.loads(js)['data_bytes']
by, hashes, results = {}, {}, {}
for js in sorted(raw.glob('r*-p*-*.json')):
    if js.stat().st_size == 0:
        print('failed:', js.stem, file=sys.stderr)
        continue
    r, p, case = js.stem.split('-', 2)
    j = json.loads(js.read_text())
    by[(int(r[1:]), case)] = j
    g = next(x for x in data if case.startswith(x + '-'))
    hashes.setdefault(g, set()).add(j['hash'])
    results.setdefault(g, set()).add(json.dumps(j['result']))
rounds = sorted({r for r, _ in by})
cases = sorted({c for _, c in by})
print('## hashes and results per graph:', {g: sorted(h) for g, h in hashes.items()}, results)
print('\ncase\tkernel s per round (best of reps)\tparts read per run (first rep)')
for c in cases:
    g = next(x for x in data if c.startswith(x + '-'))
    t = [by[(r, c)]['seconds_best'] for r in rounds if (r, c) in by]
    p = [by[(r, c)]['read_bytes_all'][0] / data[g] for r in rounds if (r, c) in by]
    print(f'{c}\t' + ', '.join(f'{x:.3f}' for x in t) + '\t' + ', '.join(f'{x:.3f}' for x in p))
print('\n## one-pass / sampled, paired by round: median [min, max]')
for c in cases:
    if c.endswith('-onepass'):
        s = c[:-len('onepass')] + 'sampled'
        v = sorted(by[(r, c)]['seconds_best'] / by[(r, s)]['seconds_best'] for r in rounds if (r, c) in by and (r, s) in by)
        if v:
            print(f'{c[:-8]}\t{statistics.median(v):.3f} [{v[0]:.3f}, {v[-1]:.3f}]')
print('\n## streamed / in RAM, same kernel, paired by round')
for c in cases:
    for arm in ('-dir-', '-buf-', '-dir150-'):
        if arm in c:
            base = c.replace(arm, '-ram-')
            v = sorted(by[(r, c)]['seconds_best'] / by[(r, base)]['seconds_best'] for r in rounds if (r, c) in by and (r, base) in by)
            if v:
                print(f'{c}\t{statistics.median(v):.3f} [{v[0]:.3f}, {v[-1]:.3f}]')
