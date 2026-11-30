"""A two-term shape: seconds per model pass = a * entries + b * nodes (least squares in
log space via factor, simple non-negative LS on relative error), leave one out over the
ten graphs (E3's three + seven new). Usage: python3 -I fit2.py summary.txt E3_FIT.txt"""
import math, sys, statistics
NODES = {'orkut': 3072441, 'twitter-sym': 41652230, 'friendster': 65608366}
ENTRIES = {'orkut': 234370166, 'twitter-sym': 2405026092, 'friendster': 3612134270}
MP = {'pr64': 22, 'cc': 2, 'kcore': 1, 'bfs-parents': 1}
pts = {}
for line in open(sys.argv[1]):
    f = line.rstrip('\n').split('\t')
    if len(f) == 7 and f[0].count('-') >= 2 and f[1].replace('.', '').isdigit():
        case = f[0]
        for k in MP:
            if f'-{k}-' in case:
                g = case.split(f'-{k}-')[0]; src = case.rsplit('-', 1)[1]
                m = float(f[2 + 0]) if False else float(f[2])
                pts.setdefault((k, src), {})[g] = (float(f[2]), float(f[5]))  # measured s, per-entry ns
for line in open(sys.argv[2]):
    f = line.rstrip('\n').split('\t')
    if len(f) == 8 and f[1] == 'InMemory':
        g = 'twitter-sym' if f[0].startswith('twitter-sym') else f[0].split('-')[0]
        rest = f[0][len(g) + 1:]
        k, src = rest.rsplit('-', 1)
        pts.setdefault((k, src), {})[g] = (float(f[3]), float(f[6]))
def ent(g, per, m, k):
    return m / (per * 1e-9 * MP[k])
def solve(rows):
    # minimise sum ((a x + b y)/t - 1)^2 over a, b >= 0
    A = [[x / t, y / t] for x, y, t in rows]
    s11 = sum(r[0] ** 2 for r in A); s12 = sum(r[0] * r[1] for r in A); s22 = sum(r[1] ** 2 for r in A)
    b1 = sum(r[0] for r in A); b2 = sum(r[1] for r in A)
    det = s11 * s22 - s12 ** 2
    a = (b1 * s22 - b2 * s12) / det; b = (s11 * b2 - s12 * b1) / det
    if a < 0: a, b = 0, b2 / s22
    if b < 0: a, b = b1 / s11, 0
    return a, b
print('kernel\tsource\tgraphs\tLOO factor per graph (a*entries + b*nodes)\tworst\tmedian')
for (k, src), d in sorted(pts.items()):
    rows = {}
    for g, (m, per) in d.items():
        e = ENTRIES.get(g) or ent(g, per, m, k)
        n = NODES.get(g)
        rows[g] = (e, n, m)
    if any(r[1] is None for r in rows.values()):
        # nodes of new graphs
        N = {'web-google': 875713, 'roadnet-ca': 1965206, 'graph500-22': 2396657, 'europe-osm': 50912018,
             'forest26': 67108864, 'kron25': 33554432, 'sk-sym': 50636154}
        rows = {g: (e, n or N[g], m) for g, (e, n, m) in rows.items()}
    out = {}
    for g in rows:
        a, b = solve([r for h, r in rows.items() if h != g])
        e, n, m = rows[g]
        p = max(a * e + b * n, 1e-12)
        out[g] = math.exp(abs(math.log(m / p)))
    v = list(out.values())
    print(f'{k}\t{src}\t{len(v)}\t' + ', '.join(f'{g} {x:.2f}' for g, x in sorted(out.items())) + f'\t{max(v):.2f}\t{statistics.median(v):.2f}')
