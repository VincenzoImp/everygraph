"""E3: the planner's time estimate against measured kernel time, and per-graph constants.
Usage: python3 -I e3fit.py PREDICTIONS.jsonl SUMMARY.txt"""
import json, math, statistics, sys

pred = {}
for line in open(sys.argv[1]):
    j = json.loads(line)
    p = j["plan"]
    kernel = [x for x in p["phases"] if x["name"] != "decoding"][0]
    pred[j["case"]] = (kernel["seconds"], p)
meas = {}
for line in open(sys.argv[2]):
    f = line.rstrip("\n").split("\t")
    if f and f[0].isdigit():
        meas.setdefault(f[2], []).append(float(f[3]))

# Passes the model charges (cost.rs `seconds`) and the passes the code runs (bench:
# strength pass + 20 iterations; sampled components: sample + finish, which reads about
# one pass on a symmetric graph).
MODEL_PASSES = {"pr64": 22, "cc": 2, "kcore": 1, "bfs-parents": 1}
# Bytes per node the planner's cost counts for each operation (cost.rs `Cost::of`).
PER_NODE = {"pr64": 32, "cc": 24, "kcore": 44, "bfs-parents": 32}
L3 = 64 << 20
print("## predicted vs measured (16 threads; measured = median over rounds of the best rep)")
print("case\tregime\tpredicted_s\tmeasured_s\tmeasured/predicted\tn_rounds\tper_entry_pass_ns\tstate/L3")
fits = {}
for case in sorted(meas):
    if case not in pred:
        continue
    m = statistics.median(meas[case])
    s, p = pred[case]
    g, rest = case.split("-", 1) if not case.startswith("twitter-sym") else ("twitter-sym", case[len("twitter-sym-"):])
    k, src = rest.rsplit("-", 1)
    per = m / (p["entries"] * MODEL_PASSES[k]) * 1e9
    state = p["nodes"] * (PER_NODE[k] + (8 if k == "kcore" and g != "orkut" else 0)) / L3
    print(f"{case}\t{p['regime']}\t{s:.3f}\t{m:.3f}\t{m/s:.2f}\t{len(meas[case])}\t{per:.4f}\t{state:.2f}")
    if p["regime"] == "InMemory":
        fits.setdefault((k, src), {})[g] = (per, state, p["entries"], m, s)

print("\n## per kernel and source: constant per entry and pass (ns) per graph, and the model's")
MODEL_NS = {("pr64", "rawcopy"): 0.126, ("pr64", "mmap"): 0.126, ("cc", "rawcopy"): 0.089,
            ("cc", "mmap"): 0.089, ("kcore", "rawcopy"): 3.52, ("kcore", "mmap"): 3.52,
            ("bfs-parents", "rawcopy"): 0.45, ("bfs-parents", "mmap"): 0.577}
print("kernel\tsource\tmodel_ns\torkut\ttwitter-sym\tfriendster")
for key in sorted(fits):
    f = fits[key]
    print(f"{key[0]}\t{key[1]}\t{MODEL_NS[key]}\t" + "\t".join(f"{f[g][0]:.4f}" if g in f else "-" for g in ["orkut", "twitter-sym", "friendster"]))

print("\n## error of the time estimate: |ln(measured / predicted)| as a factor")
def factor(m, s):
    return math.exp(abs(math.log(m / s)))
print("model\tkernel\tsource\torkut\ttwitter-sym\tfriendster\tworst")
for key in sorted(fits):
    f = fits[key]
    gs = [g for g in ["orkut", "twitter-sym", "friendster"] if g in f]
    before = {g: factor(f[g][3], f[g][4]) for g in gs}
    # After 1: the current constants with the passes the code runs (pr 21, cc 1).
    run_passes = {"pr64": 21, "cc": 1, "kcore": 1, "bfs-parents": 1}[key[0]]
    corr = {g: factor(f[g][3], f[g][4] * run_passes / MODEL_PASSES[key[0]]) for g in gs}
    # After 2: GAIL's shape, per entry = a + b * miss, where miss = max(0, 1 - L3 / state)
    # is the share of random state reads that miss the L3; least squares on the graphs
    # other than the one predicted (leave one out).
    loo = {}
    for g in gs:
        others = [h for h in gs if h != g]
        xs = [max(0.0, 1 - 1 / f[h][1]) for h in others]
        ys = [f[h][0] for h in others]
        if len(set(xs)) < 2:
            b = 0.0; a = statistics.mean(ys)
        else:
            mx, my = statistics.mean(xs), statistics.mean(ys)
            b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((x - mx) ** 2 for x in xs)
            a = my - b * mx
        c = a + b * max(0.0, 1 - 1 / f[g][1])
        loo[g] = factor(f[g][3], max(c, 1e-6) * f[g][2] * MODEL_PASSES[key[0]] * 1e-9)
    xs = [max(0.0, 1 - 1 / f[h][1]) for h in gs]
    ys = [f[h][0] for h in gs]
    if len(gs) > 1:
        mx, my = statistics.mean(xs), statistics.mean(ys)
        b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((x - mx) ** 2 for x in xs)
        a = my - b * mx
    else:
        a, b = ys[0], 0.0
    fit = {g: factor(f[g][3], (a + b * x) * f[g][2] * MODEL_PASSES[key[0]] * 1e-9) for g, x in zip(gs, xs)}
    print(f"fit-miss\t{key[0]}\t{key[1]}\ta={a:.4f} ns, b={b:.4f} ns (per entry and model pass)")
    lx = [math.log(max(1.0, f[h][1])) for h in gs]
    mx, my = statistics.mean(lx), statistics.mean(ys)
    b2 = sum((x - mx) * (y - my) for x, y in zip(lx, ys)) / sum((x - mx) ** 2 for x in lx)
    a2 = my - b2 * mx
    fit_ln = {g: factor(f[g][3], (a2 + b2 * x) * f[g][2] * MODEL_PASSES[key[0]] * 1e-9) for g, x in zip(gs, lx)}
    print(f"fit-ln\t{key[0]}\t{key[1]}\ta={a2:.4f} ns, b={b2:.4f} ns (per entry and model pass)")
    for name, d in [("before", before), ("passes", corr), ("loo-miss", loo), ("in-miss", fit), ("in-ln", fit_ln)]:
        print(f"{name}\t{key[0]}\t{key[1]}\t" + "\t".join(f"{d[g]:.2f}" if g in d else "-" for g in ["orkut", "twitter-sym", "friendster"]) + f"\t{max(d.values()):.2f}")
