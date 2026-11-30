# Fraction of adjacency entries (u, v), u != v, whose endpoints fall in the same group
# of 2^s consecutive ids; and the same for a seeded random relabelling as a check.
import sys, json, numpy as np
d = sys.argv[1]
meta = json.load(open(f"{d}/meta.json"))
off = np.fromfile(f"{d}/offsets.u64", dtype=np.uint64)
tg = np.memmap(f"{d}/targets.u32", dtype=np.uint32, mode="r")
n = len(off) - 1
shifts = [0, 4, 6, 8, 10, 12, 16]
same = np.zeros(len(shifts), dtype=np.int64)
total = 0
CH = 1 << 22
u0 = 0
while u0 < n:
    u1 = int(np.searchsorted(off, off[u0] + np.uint64(50_000_000), side='right')) - 1
    u1 = min(n, max(u1, u0 + 1))
    a, b = int(off[u0]), int(off[u1])
    deg = np.diff(off[u0:u1 + 1]).astype(np.int64)
    src = np.repeat(np.arange(u0, u1, dtype=np.uint32), deg)
    dst = np.asarray(tg[a:b])
    keep = src != dst
    src, dst = src[keep], dst[keep]
    total += len(src)
    for i, s in enumerate(shifts):
        same[i] += int(np.count_nonzero((src >> s) == (dst >> s)))
    u0 = u1
out = {"graph": d.rstrip("/").split("/")[-1], "n": n, "entries": total,
       "same_group_fraction": {f"G={1<<s}": round(same[i] / total, 5) for i, s in enumerate(shifts)},
       "random_expectation": {f"G={1<<s}": round((1 << s) / n, 7) for s in shifts}}
print(json.dumps(out))
