"""Ratios of kernel_s paired by round: python3 -I paired.py SUMMARY A/B ..."""
import sys
rows = {}
for line in open(sys.argv[1]):
    f = line.rstrip("\n").split("\t")
    if f and f[0].isdigit():
        rows[(int(f[0]), f[2])] = float(f[3])
for pair in sys.argv[2:]:
    a, b = pair.split("/")
    v = [rows[(r, a)] / rows[(r, b)] for r in sorted({r for r, _ in rows}) if (r, a) in rows and (r, b) in rows]
    s = sorted(v)
    print(f"{a}/{b}: " + ", ".join(f"{x:.3f}" for x in v) + f"  median {s[len(s)//2]:.3f} [{s[0]:.3f}, {s[-1]:.3f}]")
