"""Plan of r3 E1b: option A in local moving only (refinement keeps today's draws), with
today's rule run again in the same rounds for pairing."""
B = '/home/tux/graphlab/scratch/g1/bin/leiden_bench'
D = '/home/tux/graphlab/data/csr'
ARMS = [('today', ''), ('a12lm', 'EG_E1_BLOCK=12 EG_E1_REFINE=0'), ('a14lm', 'EG_E1_BLOCK=14 EG_E1_REFINE=0'),
        ('a14lmswap', 'EG_E1_BLOCK=14 EG_E1_REFINE=0 EG_E1_SWAP=1')]
G = [('web-google', '8G', 7, (1, 3)), ('roadnet-ca', '8G', 7, (1, 3)), ('lj', '8G', 7, (1, 3)),
     ('orkut', '8G', 7, (1, 3)), ('twitter-sym', '28G', 3, (1,))]
lines = []
def cmd(g, lim, env, seed, it, t):
    return (f'{lim} {D}/{g}/targets.u32 env {env} {B} run --graph {D}/{g} --source raw --threads {t} '
            f'--reps 1 --mode det --iterations {it} --seed {seed}').replace('env  ', 'env ')
for seed in range(1, 8):
    cases = []
    for g, lim, seeds, its in G:
        if seed > seeds:
            continue
        for it in its:
            for arm, env in ARMS:
                cases.append((f'{g}-{arm}-i{it}-t16-s{seed}', cmd(g, lim, env, seed, it, 16)))
    k = (seed * 3) % len(cases)
    for tag, c in cases[k:] + cases[:k]:
        lines.append(f'{seed} {tag} {c}')
for g in ('web-google', 'lj'):
    for arm, env in ARMS[1:]:
        for t in (1, 4):
            lines.append(f'9 {g}-{arm}-i1-t{t}-s1 {cmd(g, "8G", env, 1, 1, t)}')
print('\n'.join(lines))
