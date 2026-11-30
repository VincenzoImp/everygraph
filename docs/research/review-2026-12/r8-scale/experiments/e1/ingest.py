import sys, time, everygraph as eg
src, out, mem = sys.argv[1:]
t = time.perf_counter()
g = eg.read(src, out=out, directed=False, memory=mem, progress=False)
print(out, g.num_nodes, g.num_edges, f"{time.perf_counter() - t:.1f} s")
