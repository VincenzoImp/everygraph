"""E5: the regression gate re-evaluated offline on A/A result files.

Usage: python3 -I e5.py REPO BENCH_BIN OUTDIR
Builds four pseudo-runs of one glab binary (R1, R2, R3a, R3b), runs the gate as built
(`everygraph-bench report --compare --write-deltas` / `--deltas`) on every calibrate/test
split with disjoint data, then applies the paired-round rule to the same pseudo-runs.
"""
import json, math, os, subprocess, sys, itertools, collections

repo, bench, out = sys.argv[1], sys.argv[2], sys.argv[3]
H = os.path.join(repo, "bench/results/headline")
R1 = "20261125T101402Z-79634d76b95b.jsonl"
R2 = "20261125T104322Z-79634d76b95b.jsonl"
R3 = "20261126T223356Z-fd29f95d486e.jsonl"
os.makedirs(out, exist_ok=True)

def rows(f):
    return [json.loads(l) for l in open(os.path.join(H, f))]

r1, r2, r3 = rows(R1), rows(R2), rows(R3)
sha = r1[0]["spec_sha256"]
pseudo = {"R1": r1, "R2": r2,
          "R3a": [r for r in r3 if r["repetition"] <= 3],
          "R3b": [r for r in r3 if r["repetition"] > 3]}
paths = {}
for name, rs in pseudo.items():
    p = os.path.join(out, f"pseudo-{name}.jsonl")
    with open(p, "w") as fh:
        for r in rs:
            r = dict(r)
            # One spec version, so the gate compares them: R3's spec differs from R1's
            # only in the repetitions and the work paths (see the write-up).
            r["run_id"] = f"{r['run_id']}-{name}"
            r["spec_sha256"] = sha
            r["repetition"] = (r["repetition"] - 1) % 3 + 1
            r["repetitions"] = 3
            fh.write(json.dumps(r) + "\n")
    paths[name] = p

def gate(base, other, deltas=None, write=None):
    cmd = [bench, "report", "--compare", paths[base], paths[other]]
    if deltas: cmd += ["--deltas", deltas]
    if write: cmd += ["--write-deltas", write]
    res = subprocess.run(cmd, capture_output=True, text=True)
    outside = [l.split("|")[1].strip().strip("`") for l in res.stdout.splitlines() if "OUTSIDE" in l]
    tag = f"{base}-vs-{other}" + ("-tested" if deltas else "-calib")
    open(os.path.join(out, f"gate-{tag}.md"), "w").write(res.stdout + res.stderr)
    return outside, res.stdout

names = list(pseudo)
pairs = [(a, b) for a, b in itertools.combinations(names, 2)]
print("## Gate as built: calibrate delta on one A/A pair, test on the disjoint pair\n")
print("| calibrate | test | cases | alarms (OUTSIDE) | rate |")
print("|---|---|---|---|---|")
tot_a = tot_n = 0
alarm_cases = collections.Counter()
for (a, b) in pairs:
    c, d = [n for n in names if n not in (a, b)]
    dfile = os.path.join(out, f"deltas-{a}-{b}.json")
    gate(a, b, write=dfile)
    outside, text = gate(c, d, deltas=dfile)
    n = sum(1 for l in text.splitlines() if l.startswith("| `"))
    tot_a += len(outside); tot_n += n
    alarm_cases.update(outside)
    print(f"| {a} vs {b} | {c} vs {d} | {n} | {len(outside)} | {len(outside)/n:.0%} |")
print(f"| all six | | {tot_n} | {tot_a} | {tot_a/tot_n:.0%} |\n")

print("Each of the six rows tests one direction of one of the three partitions, so a case")
print("alarms in exactly one direction of each partition unless the two extents tie.\n")

# The workflow as documented: calibrate once on R1 vs R2, then test later runs against
# the baseline run (the test pair shares one pseudo-run with the calibration pair).
dfile = os.path.join(out, "deltas-R1-R2.json")
ds = sorted(json.load(open(dfile)).values())
print(f"Calibrated delta on R1 vs R2: median {ds[len(ds)//2]:.1%}, min {ds[0]:.1%}, max {ds[-1]:.1%} over {len(ds)} cases.\n")
print("| calibrate | test (shares a run) | alarms | rate |")
print("|---|---|---|---|")
for (c, d) in [("R1", "R3a"), ("R1", "R3b"), ("R2", "R3a"), ("R2", "R3b")]:
    outside, text = gate(c, d, deltas=dfile)
    n = sum(1 for l in text.splitlines() if l.startswith("| `"))
    print(f"| R1 vs R2 | {c} vs {d} | {len(outside)} of {n} | {len(outside)/n:.0%} |")
print()

# Same comparisons at a fixed delta (the --max-diff default 5% and 2%), no calibration.
for md in (0.02, 0.05):
    al = n_all = 0
    for (a, b) in pairs:
        cmd = [bench, "report", "--compare", paths[a], paths[b], "--max-diff", str(md)]
        t = subprocess.run(cmd, capture_output=True, text=True).stdout
        al += sum(1 for l in t.splitlines() if "OUTSIDE" in l)
        n_all += sum(1 for l in t.splitlines() if l.startswith("| `"))
    print(f"Gate as built, fixed delta {md:.0%}, all six A/A pairs: {al} of {n_all} OUTSIDE ({al/n_all:.0%}).")
print()

# Paired-round rule: pseudo-rounds pair repetition i of one pseudo-run with repetition i
# of the other; t interval on log ratios (n = 3, df = 2), 95% two-sided.
T975 = {2: 4.302652729911275}
def primary(rs):
    d = collections.defaultdict(dict)
    for r in rs:
        if r["status"] == "ok" and not r["disturbance"]["disturbed"]:
            d[r["case"]][(r["repetition"] - 1) % 3] = r["metrics"][r["primary"]]
    return d
P = {n: primary(rs) for n, rs in pseudo.items()}
print("## Paired-round rule on the same pseudo-runs (all six A/A pairs)\n")
print("| delta | cases x pairs | regression | improvement | within | inconclusive | false-alarm rate | Holm, suite-wide alarms (pairs with >= 1) |")
print("|---|---|---|---|---|---|---|---|")
for delta in (0.01, 0.02, 0.05):
    cnt = collections.Counter(); holm_pairs = 0; total = 0
    for (a, b) in pairs:
        pvals = []
        for case in P[a]:
            if case not in P[b]: continue
            ks = sorted(set(P[a][case]) & set(P[b][case]))
            if len(ks) < 3: cnt["skipped"] += 1; continue
            lr = [math.log(P[b][case][k] / P[a][case][k]) for k in ks]
            n = len(lr); m = sum(lr) / n
            s = math.sqrt(sum((x - m) ** 2 for x in lr) / (n - 1))
            h = T975[n - 1] * s / math.sqrt(n)
            lo, hi = math.exp(m - h), math.exp(m + h)
            total += 1
            if lo > 1 + delta: cnt["regression"] += 1
            elif hi < 1 - delta: cnt["improvement"] += 1
            elif lo >= 1 - delta and hi <= 1 + delta: cnt["within"] += 1
            else: cnt["inconclusive"] += 1
            # one-sided p of "ratio > 1 + delta", for Holm across the suite
            if s > 0:
                tstat = (m - math.log(1 + delta)) / (s / math.sqrt(n))
                # df = 2 Student t survival function, closed form
                p = 0.5 * (1 - tstat / math.sqrt(2 + tstat * tstat))
            else:
                p = 0.0 if m > math.log(1 + delta) else 1.0
            pvals.append(p)
        ps = sorted(pvals); k = len(ps)
        if any(p <= 0.025 / (k - i) for i, p in enumerate(ps[:1])):
            holm_pairs += 1
    fa = cnt["regression"] + cnt["improvement"]
    print(f"| {delta:.0%} | {total} | {cnt['regression']} | {cnt['improvement']} | {cnt['within']} | {cnt['inconclusive']} | {fa/total:.1%} | {holm_pairs} of 6 |")
print()
print("Cases that alarmed under the calibrated gate (count over the six tests):")
for c, n in alarm_cases.most_common():
    print(f"- `{c}`: {n}")
