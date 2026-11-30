"""Cases of G1 question 3 (E3's grid on the new graphs) and the planner's estimates.
Usage: gen_cases.py cases|predict > out"""
import sys
B = '/home/tux/graphlab/scratch/g1/bin/edge_map_bench'
P = '/home/tux/graphlab/scratch/g1/bin/planner_predict'
S = '/home/tux/graphlab/scratch/g1/stores'
D = '/home/tux/graphlab/data'
# graph: (csr, raw-copy limit, mmap limit, big)
G = {
    'web-google': (f'{D}/csr/web-google', '8G', '8G', False),
    'roadnet-ca': (f'{D}/csr/roadnet-ca', '8G', '8G', False),
    'graph500-22': (f'{D}/graph500-22/csr', '8G', '8G', False),
    'europe-osm': (f'{D}/europe-osm/csr', '8G', '8G', False),
    'forest26': (f'{D}/forest26/csr', '8G', '8G', False),
    'kron25': (f'{D}/kron25/csr', '12G', '8G', True),
    'sk-sym': (f'{D}/sk-2005/csr/sk-sym', '24G', '12G', True),
}
K = ['pr64', 'cc', 'kcore', 'bfs-parents']
mode = sys.argv[1]
for g, (csr, lraw, lmap, big) in G.items():
    store = f'{S}/{g}'
    for k in K:
        reps = 1 if big and k in ('pr64', 'kcore') else (3 if big or k in ('cc', 'bfs-parents') else 5)
        it = ' --iters 20' if k == 'pr64' else ''
        for src, lim, warm in [('rawcopy', lraw, 1), ('mmap', lmap, 1), ('streamed --direct 1', '8G', 0)]:
            tag = f'{g}-{k}-' + src.split()[0].replace('streamed', 'dir')
            if mode == 'cases':
                r = 1 if src.startswith('streamed') else reps
                print(f'{tag} {lim} {warm} {store}/adjacency.data timeout 900 {B} run --threads 16 '
                      f'--graph {csr} --store {store} --kernel {k}{it} --reps {r} --source {src}')
            elif not src.startswith('streamed'):
                lim_b = int(lim[:-1]) << 30
                tier = 'raw' if src == 'rawcopy' else 'compressed'
                print(f'{tag}\t{P} --store {store} --kernel {k} --threads 16 --budget {lim_b} '
                      f'--tier {tier} --regime in-memory --iters 20')
