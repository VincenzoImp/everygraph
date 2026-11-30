"""Plan of r6 E-r6-1: Icebug 13.6 against ours, same kernels, threads, in-process kernel time.
Lines: ROUND TAG LIMIT DATA COMMAND (run.sh of r3 E1)."""
BIN = '/home/tux/graphlab/scratch/g1/bin'
PY = '/home/tux/graphlab/scratch/g1/venv-icebug/bin/python -I /home/tux/graphlab/scratch/g1/p3/icebug_run.py'
G = [('orkut', '/home/tux/graphlab/data/csr/orkut', '12G', (1, 16)),
     ('sk-sym', '/home/tux/graphlab/data/sk-2005/csr/sk-sym', '28G', (16,))]
lines = []
for rnd in (1, 2, 3):
    cases = []
    for g, d, lim, ths in G:
        data = f'{d}/targets.u32'
        for t in (1, 16):
            if t not in ths and t == 1:
                # sk-sym at 1 thread: PageRank and components only (time)
                pass
            ks = ['pr64', 'wcc', 'kcore', 'leiden'] if t in ths else ['pr64', 'wcc']
            for k in ks:
                reps = 1 if (k in ('kcore', 'leiden') or t == 1) else 3
                if k == 'leiden':
                    ours = [('ours-det', f'{BIN}/leiden_bench run --graph {d} --source raw --threads {t} --reps 1 --mode det --iterations 3 --seed 1'),
                            ('ours-fast', f'{BIN}/leiden_bench run --graph {d} --source raw --threads {t} --reps 1 --mode fast --iterations 3 --seed 1')]
                    ice = [('icebug', f'{PY} {d} leiden {t} 1')]
                else:
                    kk = {'pr64': 'pr64 --iters 20', 'wcc': 'cc', 'kcore': 'kcore'}[k]
                    ours = [('ours', f'{BIN}/edge_map_bench run --graph {d} --source raw --threads {t} --kernel {kk} --reps {reps}')]
                    ice = [('icebug', f'{PY} {d} {k} {t} {reps}')]
                    if k == 'wcc':
                        ice.append(('icebug-par', f'{PY} {d} pwcc {t} {reps}'))
                for name, c in ours + ice:
                    cases.append((f'{g}-{k}-t{t}-{name}', f'{lim} {data} {c}'))
    k = (rnd * 3) % len(cases)
    for tag, c in cases[k:] + cases[:k]:
        lines.append(f'{rnd} {tag} {c}')
print('\n'.join(lines))
