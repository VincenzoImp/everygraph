"""r6 E-r6-1: Icebug 13.6 against ours. Usage: python3 -I analyze.py RAWDIR"""
import json, pathlib, statistics, sys

raw = pathlib.Path(sys.argv[1])
runs, failed = {}, []
for js in sorted(raw.glob('r*-*.json')):
    r, tag = js.stem.split('-', 1)
    txt = js.read_text().strip().splitlines()
    if not txt:
        failed.append(js.stem)
        continue
    j = json.loads(txt[-1])
    runs.setdefault(tag, {})[int(r[1:])] = j
med = statistics.median


def sec(j):
    return j['seconds_best']


def res(j):
    if 'result' in j:
        return j['result']
    return {'modularity': round(j['modularity'], 5), 'communities': j['communities']}


print('## failed or timed out (900 s):', failed)
print('\n## per case: in-process kernel s (best of reps) per round; result; peak RSS GiB')
for tag in sorted(runs):
    x = runs[tag]
    rss = max(j.get('rss_peak_bytes', j.get('rss_peak', 0)) for j in x.values()) / 2**30
    print(f'{tag}\t' + ', '.join(f'{sec(x[r]):.3f}' for r in sorted(x)) + f'\t{json.dumps(res(next(iter(x.values()))))}\t{rss:.2f}')

print('\n## Icebug / ours, paired by round: median [min, max]')
pairs = []
for tag in sorted(runs):
    if tag.endswith('-icebug') or tag.endswith('-icebug-par'):
        base = tag.rsplit('-icebug', 1)[0]
        for o in ('-ours', '-ours-det', '-ours-fast'):
            if base + o in runs:
                a, b = runs[tag], runs[base + o]
                v = sorted(sec(a[r]) / sec(b[r]) for r in a if r in b)
                print(f'{tag} / {base + o}\t{med(v):.2f} [{v[0]:.2f}, {v[-1]:.2f}]\t(n={len(v)})')
