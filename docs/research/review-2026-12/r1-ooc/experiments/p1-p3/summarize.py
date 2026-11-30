"""Summarize the raw outputs of run.sh: one row per run, then per case the median and the
range of each column and of the ratio to the in-RAM run of the same round.
Usage: python3 -I summarize.py RAWDIR > summary.txt"""
import json, pathlib, re, statistics, sys

raw = pathlib.Path(sys.argv[1])
DATA = 10_320_908_773
STAT = ["pgscan_direct", "pgsteal_direct", "pgscan_kswapd", "pgsteal_kswapd",
        "workingset_refault_file", "pgmajfault", "file", "anon"]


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
            kind = line.split()[0]
            out[f"psi_{kind}_us"] = int(re.search(r"total=(\d+)", line).group(1))
        elif sec in ("host", "host diskstats"):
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
    if not (raw / f"{tag}.after.txt").exists():
        continue
    r, p, case = tag.split("-", 2)
    b, a = snap(raw / f"{tag}.before.txt"), snap(raw / f"{tag}.after.txt")
    j = json.loads(js.read_text())
    d = lambda k: a[k] - b[k]
    row = {
        "round": int(r[1:]), "pos": int(p[1:]), "case": case,
        "kernel_s": j["seconds_best"],
        "wall_s": float(a["time"]) - float(b["time"]),
        "user_s": d("cpu.stat:user_usec") / 1e6,
        "sys_s": d("cpu.stat:system_usec") / 1e6,
        "read_GB": d("proc_self_io:read_bytes") / 1e9,
        "kread_parts": j["read_bytes_all"][0] / DATA,
        "rss_GiB": j["rss_peak_bytes"] / 2**30,
        "cg_peak_GiB": a["peak"] / 2**30,
        "psi_some_s": d("psi_some_us") / 1e6,
        "psi_full_s": d("psi_full_us") / 1e6,
        "hash": j["hash"],
        "load_b": b["loadavg"].split()[0], "load_a": a["loadavg"].split()[0],
    }
    for k in STAT:
        key = f"memory.stat:{k}"
        row[k] = d(key) if k not in ("file", "anon") else a[key]
    row["cores"] = (row["user_s"] + row["sys_s"]) / row["wall_s"]
    rows.append(row)

cols = ["round", "pos", "case", "kernel_s", "wall_s", "user_s", "sys_s", "cores", "read_GB",
        "kread_parts", "rss_GiB", "cg_peak_GiB", "psi_some_s", "psi_full_s", "pgscan_direct",
        "pgsteal_direct", "pgscan_kswapd", "workingset_refault_file", "pgmajfault", "hash",
        "load_b", "load_a"]
fmt = lambda v: f"{v:.3f}" if isinstance(v, float) else str(v)
print("## runs")
print("\t".join(cols))
for row in sorted(rows, key=lambda x: (x["round"], x["pos"])):
    print("\t".join(fmt(row[c]) for c in cols))

ram = {x["round"]: x for x in rows if x["case"] == "ram"}
for x in rows:
    x["ratio"] = x["kernel_s"] / ram[x["round"]]["kernel_s"] if x["round"] in ram else None
print("\n## per case: median [min, max]; ratio = kernel_s / in-RAM kernel_s of the same round")
num = ["kernel_s", "ratio", "wall_s", "user_s", "sys_s", "cores", "read_GB", "kread_parts",
       "rss_GiB", "cg_peak_GiB", "psi_some_s", "psi_full_s", "pgscan_direct", "pgsteal_direct",
       "workingset_refault_file"]
for case in ["ram", "buf2g", "dir2g", "dir4g", "dir8g", "warm20g"]:
    xs = [x for x in rows if x["case"] == case]
    if not xs:
        continue
    print(f"{case} (n={len(xs)}, hashes {sorted(set(x['hash'] for x in xs))})")
    for c in num:
        v = [x[c] for x in xs if x[c] is not None]
        print(f"  {c}: {fmt(float(statistics.median(v)))} [{fmt(float(min(v)))}, {fmt(float(max(v)))}]")
