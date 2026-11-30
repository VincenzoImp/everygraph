"""The plan of r3 E1: per seed (a round), every arm of every graph, order rotated."""
B = '/home/tux/graphlab/scratch/g1/bin/leiden_bench'
D = '/home/tux/graphlab/data/csr'
ARMS = [('today', ''), ('swap', 'EG_E1_SWAP=1'), ('a10', 'EG_E1_BLOCK=10'), ('a12', 'EG_E1_BLOCK=12'),
        ('a14', 'EG_E1_BLOCK=14'), ('a14swap', 'EG_E1_BLOCK=14 EG_E1_SWAP=1'), ('fast', 'MODE=fast')]
G = [('web-google', '8G', 7, (1, 3)), ('roadnet-ca', '8G', 7, (1, 3)), ('lj', '8G', 7, (1, 3)),
     ('orkut', '8G', 7, (1, 3)), ('twitter-sym', '28G', 3, (1,))]
lines = []
def cmd(g, lim, arm, env, seed, it, t):
    mode = 'fast' if env == 'MODE=fast' else 'det'
    e = '' if env in ('', 'MODE=fast') else env
    return (f'{lim} {D}/{g}/targets.u32 env {e} {B} run --graph {D}/{g} --source raw --threads {t} '
            f'--reps 1 --mode {mode} --iterations {it} --seed {seed}').replace('env  ', 'env ')
for seed in range(1, 8):
    cases = []
    for g, lim, seeds, its in G:
        if seed > seeds:
            continue
        for it in its:
            for arm, env in ARMS:
                cases.append((f'{g}-{arm}-i{it}-t16-s{seed}', cmd(g, lim, arm, env, seed, it, 16)))
    k = (seed * 5) % len(cases)
    for tag, c in cases[k:] + cases[:k]:
        lines.append(f'{seed} {tag} {c}')
# Determinism: hash at 1, 4 and 16 threads, seed 1, one iteration.
for g in ('web-google', 'lj'):
    for arm, env in ARMS[:-1]:
        for t in (1, 4):
            lines.append(f'9 {g}-{arm}-i1-t{t}-s1 {cmd(g, "8G", arm, env, 1, 1, t)}')
print('\n'.join(lines))
