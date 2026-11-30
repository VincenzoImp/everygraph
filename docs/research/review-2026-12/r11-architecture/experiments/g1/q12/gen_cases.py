"""Cases of G1 questions 1 and 2 for one graph: one line per case, as run.sh reads them.
Usage: gen_cases.py GRAPH CSR STORE TIGHT_PR TIGHT_CC CACHE_LIMIT > cases.txt"""
import sys
g, csr, store, tight_pr, tight_cc, cache = sys.argv[1:]
B = '/home/tux/graphlab/scratch/g1/bin/edge_map_bench'
data = f'{store}/adjacency.data'
kern = {'pr': '--kernel pr32 --iters 2 --reps 1', 'cc': '--kernel cc --reps 2'}
tight = {'pr': tight_pr, 'cc': tight_cc}
speeds = {'nvme': '', 'r500': '--rate 500', 'r150': '--rate 150'}
out = []
def case(tag, limit, src, k, t, extra=''):
    out.append(f'{tag} {limit} 0 {data} timeout 1200 {B} run --graph {csr} --store {store} '
               f'--threads {t} {kern[k]} --source {src} {extra}'.rstrip())
for t, fs, sp in [(16, [0, 0.25, 0.5, 0.75, 1], ['nvme', 'r500', 'r150']),
                  (4, [0, 0.5, 1], ['nvme', 'r500'])]:
    for k in ['pr', 'cc']:
        case(f'{k}-ram-t{t}', '12G', 'compressed', k, t)
        for s in sp:
            for f in fs:
                case(f'{k}-dir-f{f}-{s}-t{t}', cache, 'streamed --direct 1', k, t,
                     f'--resident {f} {speeds[s]}')
            case(f'{k}-buftight-{s}-t{t}', tight[k], 'streamed', k, t, speeds[s])
            case(f'{k}-bufcache-{s}-t{t}', cache, 'streamed', k, t, speeds[s])
print('\n'.join(out))
