"""One Icebug (NetworKit fork, PyPI 13.6) kernel on a lab CSR, timed around run() only.
Usage: icebug_run.py CSR_DIR KERNEL THREADS [REPS]; KERNEL: pr64 | wcc | pwcc | kcore | leiden
Prints one JSON line: build seconds, the run seconds of every repetition, a result summary,
the peak resident memory."""
import json, resource, sys, time
import numpy as np, pyarrow as pa
import networkit as nk

d, kernel, threads = sys.argv[1], sys.argv[2], int(sys.argv[3])
reps = int(sys.argv[4]) if len(sys.argv) > 4 else 1
nk.setNumberOfThreads(threads)
t0 = time.perf_counter()
off = np.fromfile(d + '/offsets.u64', dtype='<u8')
tg = np.fromfile(d + '/targets.u32', dtype='<u4')
n = len(off) - 1
G = nk.graph.Graph.fromCSR(n, False, pa.array(tg), pa.array(off))
build = time.perf_counter() - t0
secs, summary = [], {}
for _ in range(reps):
    if kernel == 'pr64':
        a = nk.centrality.PageRank(G, damp=0.85, tol=1e-300)
        a.maxIterations = 20
    elif kernel == 'wcc':
        a = nk.components.ConnectedComponents(G)
    elif kernel == 'pwcc':
        a = nk.components.ParallelConnectedComponents(G)
    elif kernel == 'kcore':
        a = nk.centrality.CoreDecomposition(G)
    elif kernel == 'leiden':
        a = nk.community.ParallelLeidenView(G, randomize=True, iterations=3, gamma=1.0)
    t = time.perf_counter()
    a.run()
    secs.append(time.perf_counter() - t)
if kernel == 'pr64':
    s = np.asarray(a.scores())
    summary = {'iterations': a.numberOfIterations(), 'sum': float(s.sum()), 'max': float(s.max()),
               'argmax': int(s.argmax())}
elif kernel in ('wcc', 'pwcc'):
    summary = {'components': a.numberOfComponents()}
elif kernel == 'kcore':
    s = np.asarray(a.scores())
    summary = {'max_core': int(s.max()), 'coreness_sum': int(s.sum())}
elif kernel == 'leiden':
    p = a.getPartition()
    summary = {'communities': p.numberOfSubsets(), 'modularity': nk.community.Modularity().getQuality(p, G)}
print(json.dumps({'tool': 'icebug 13.6', 'graph': d.rstrip('/').split('/')[-1], 'kernel': kernel,
                  'threads': threads, 'build_seconds': build, 'seconds_all': secs,
                  'seconds_best': min(secs), 'result': summary,
                  'rss_peak_bytes': resource.getrusage(resource.RUSAGE_SELF).ru_maxrss * 1024}))
