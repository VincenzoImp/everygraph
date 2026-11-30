"""Summarize the raw outputs of run.sh: one row per run, then per case the median and the
range of each column, and of the ratio to a base case of the same round.
Usage: python3 -I summarize.py RAWDIR DATA_BYTES [CASE=BASE ...] > summary.txt"""
import json, pathlib, re, statistics, sys

raw = pathlib.Path(sys.argv[1])
DATA = int(sys.argv[2])
BASE = dict(x.split("=") for x in sys.argv[3:])
STAT = ["pgscan_direct", "pgsteal_direct", "pgscan_kswapd", "workingset_refault_file",
        "pgmajfault", "file", "anon"]


def snap(path):
    sec, out = None, {}
    for line in path.read_text().splitlines():
        if line.startswith("## "):
            sec = line[3:].split()[0]
            continue
        k, _, v = line.partition(" ") if sec in (None, "memory.stat", "cpu.stat", "memory.events") else line.partition(":")
        if sec is None:
            out[k] = v
        elif sec == "memory.pressure":
            out[f"psi_{line.split()[0]}_us"] = int(re.search(r"total=(\d+)", line).group(1))
        elif sec in ("host",):
            pass
        else:
            try:
                out[f"{sec}:{k.strip()}"] = int(v.strip())
            except ValueError:
                pass
    m = re.search(r"memory.peak (\d+)", "memory.current " + out.get("memory.current", ""))
    out["peak"] = int(m.group(1)) if m else None
    return out


rows = []
for js in sorted(raw.glob("r*-p*-*.json")):
    tag = js.stem
    if not (raw / f"{tag}.after.txt").exists() or js.stat().st_size == 0:
        continue
    r, p, case = tag.split("-", 2)
    b, a = snap(raw / f"{tag}.before.txt"), snap(raw / f"{tag}.after.txt")
    j = json.loads(js.read_text())
    d = lambda k: a[k] - b[k]
    row = {
        "round": int(r[1:]), "pos": int(p[1:]), "case": case,
        "kernel_s": j["seconds_best"], "load_s": j["load_seconds"],
        "wall_s": float(a["time"]) - float(b["time"]),
        "user_s": d("cpu.stat:user_usec") / 1e6,
        "sys_s": d("cpu.stat:system_usec") / 1e6,
        "read_GB": d("proc_self_io:read_bytes") / 1e9,
        "kread_parts": j["read_bytes_all"][0] / DATA,
        "rss_GiB": j["rss_peak_bytes"] / 2**30,
        "cg_peak_GiB": a["peak"] / 2**30,
        "file_GiB": a["memory.stat:file"] / 2**30,
        "psi_full_s": d("psi_full_us") / 1e6,
        "hash": j["hash"],
        "load_b": b["loadavg"].split()[0], "load_a": a["loadavg"].split()[0],
    }
    for k in STAT[:5]:
        row[k] = d(f"memory.stat:{k}")
    rows.append(row)

cols = ["round", "pos", "case", "kernel_s", "load_s", "wall_s", "user_s", "sys_s", "read_GB",
        "kread_parts", "rss_GiB", "cg_peak_GiB", "file_GiB", "psi_full_s", "pgscan_direct",
        "workingset_refault_file", "pgmajfault", "hash", "load_b", "load_a"]
fmt = lambda v: f"{v:.3f}" if isinstance(v, float) else str(v)
print("## runs")
print("\t".join(cols))
for row in sorted(rows, key=lambda x: (x["round"], x["pos"])):
    print("\t".join(fmt(row[c]) for c in cols))

by = {(x["round"], x["case"]): x for x in rows}
for x in rows:
    base = BASE.get(x["case"])
    x["ratio"] = x["kernel_s"] / by[(x["round"], base)]["kernel_s"] if (x["round"], base) in by else None
print("\n## per case: median [min, max]; ratio = kernel_s / kernel_s of the base case of the same round")
print("bases:", BASE)
num = ["kernel_s", "ratio", "load_s", "wall_s", "user_s", "sys_s", "read_GB", "kread_parts",
       "rss_GiB", "cg_peak_GiB", "file_GiB", "psi_full_s", "pgscan_direct", "workingset_refault_file"]
seen = []
for x in sorted(rows, key=lambda x: (x["round"], x["pos"])):
    if x["case"] not in seen:
        seen.append(x["case"])
for case in sorted(seen):
    xs = [x for x in rows if x["case"] == case]
    print(f"{case} (n={len(xs)}, hashes {sorted(set(x['hash'] for x in xs))})")
    for c in num:
        v = [x[c] for x in xs if x[c] is not None]
        if v:
            print(f"  {c}: {fmt(float(statistics.median(v)))} [{fmt(float(min(v)))}, {fmt(float(max(v)))}]")
