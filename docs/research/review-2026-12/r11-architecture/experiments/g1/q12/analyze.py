"""G1 questions 1 and 2: per-run table, then the paired ratios and the f* check.
Usage: python3 -I analyze.py RAWDIR DATA_BYTES > summary.txt"""
import json, pathlib, re, statistics, sys

raw = pathlib.Path(sys.argv[1])
S = int(sys.argv[2])
PASSES = {'pr': 3, 'cc': 1}          # pr32 --iters 2: strengths + 2 iterations; cc: one pass
B = {'nvme': 7.07e9, 'r500': 0.5e9, 'r150': 0.15e9}   # nvme: r1's device probe


def snap(p):
    out, sec = {}, None
    for line in p.read_text().splitlines():
        if line.startswith('## '):
            sec = line[3:].split()[0]
            continue
        if sec is None:
            k, _, v = line.partition(' ')
            out[k] = v
        elif sec in ('cpu.stat', 'memory.stat'):
            k, _, v = line.partition(' ')
            out[f'{sec}:{k}'] = int(v)
        elif sec == 'proc_self_io':
            k, _, v = line.partition(':')
            out[f'io:{k}'] = int(v)
    return out


rows = []
for js in sorted(raw.glob('r*-p*-*.json')):
    tag = js.stem
    if js.stat().st_size == 0 or not (raw / f'{tag}.after.txt').exists():
        print('missing or failed:', tag, file=sys.stderr)
        continue
    r, p, case = tag.split('-', 2)
    j = json.loads(js.read_text())
    b, a = snap(raw / f'{tag}.before.txt'), snap(raw / f'{tag}.after.txt')
    rows.append(dict(
        round=int(r[1:]), pos=int(p[1:]), case=case, secs=j['seconds_all'],
        best=j['seconds_best'], first=j['seconds_all'][0], last=j['seconds_all'][-1],
        reads=j['read_bytes_all'], load_s=j['load_seconds'],
        user=(a['cpu.stat:user_usec'] - b['cpu.stat:user_usec']) / 1e6,
        sys=(a['cpu.stat:system_usec'] - b['cpu.stat:system_usec']) / 1e6,
        dev_gb=(a['io:read_bytes'] - b['io:read_bytes']) / 1e9,
        peak=int(a['memory.current'].split()[2]) / 2**30 if 'memory.current' in a else None,
        rss=j['rss_peak_bytes'] / 2**30, hash=j['hash'],
        load_b=float(b['loadavg'].split()[0]), load_a=float(a['loadavg'].split()[0])))

f3 = lambda v: f'{v:.3f}'
print('## runs (kernel s per repetition; parts = kernel bytes read per repetition / data part)')
print('round\tpos\tcase\tkernel_s\tparts\tload_s\tuser_s\tsys_s\tdevice_GB\trss_GiB\tcg_peak_GiB\thash\tload_before\tload_after')
for x in sorted(rows, key=lambda x: (x['round'], x['pos'])):
    print('\t'.join([str(x['round']), str(x['pos']), x['case'], ','.join(f3(s) for s in x['secs']),
                     ','.join(f'{v / S:.3f}' for v in x['reads']), f3(x['load_s']), f'{x["user"]:.1f}',
                     f'{x["sys"]:.1f}', f'{x["dev_gb"]:.2f}', f'{x["rss"]:.2f}',
                     f'{x["peak"]:.2f}' if x['peak'] else '-', x['hash'], f'{x["load_b"]:.2f}',
                     f'{x["load_a"]:.2f}']))

by = {(x['round'], x['case']): x for x in rows}
rounds = sorted({x['round'] for x in rows})


def med(v):
    s = sorted(v)
    return s[len(s) // 2] if len(s) % 2 else (s[len(s) // 2 - 1] + s[len(s) // 2]) / 2


def paired(a, b, fa='best', fb='best'):
    v = [by[(r, a)][fa] / by[(r, b)][fb] for r in rounds if (r, a) in by and (r, b) in by]
    return v


def show(v):
    return f'{med(v):.3f} [{min(v):.3f}, {max(v):.3f}]' if v else '-'


def col(case, field):
    v = [by[(r, case)][field] for r in rounds if (r, case) in by]
    return v


print('\n## hashes per kernel')
for k in PASSES:
    print(k, sorted({x['hash'] for x in rows if x['case'].startswith(k + '-')}))

print('\n## Q2: resident fraction F, direct reads; ratio = kernel s / in-RAM kernel s of the same round')
print('kernel\tthreads\tdrive\tF\tkernel_s\tratio_to_ram\tparts_per_rep\tmodel_s\tmeasured/model')
fstar = []
for k in PASSES:
    for t in (16, 4):
        ram = f'{k}-ram-t{t}'
        if not col(ram, 'best'):
            continue
        C = med(col(ram, 'best')) / PASSES[k]
        for d in ('nvme', 'r500', 'r150'):
            fs = sorted({float(x['case'].split('-f')[1].split('-')[0]) for x in rows
                         if x['case'].startswith(f'{k}-dir-f') and x['case'].endswith(f'-{d}-t{t}')})
            if not fs:
                continue
            T = {}
            for f in fs:
                c = f'{k}-dir-f{f:g}-{d}-t{t}'
                ks = col(c, 'best')
                T[f] = med(ks)
                parts = med([x[0] / S for x in col(c, 'reads')])
                model = PASSES[k] * max(C, (1 - f) * S / B[d])
                print(f'{k}\t{t}\t{d}\t{f:g}\t{show(ks)}\t{show(paired(c, ram))}\t{parts:.3f}\t{model:.3f}\t{T[f] / model:.2f}')
            pred = max(0.0, 1 - C * B[d] / S)
            meas = max(0.0, 1 - T[1.0] / T[0.0]) if 0.0 in T and 1.0 in T else None
            # Measured drive rate at F = 0: kernel bytes / kernel s.
            beff = med([x[0] for x in col(f'{k}-dir-f0-{d}-t{t}', 'reads')]) / T[0.0] / 1e9
            fstar.append((k, t, d, C, pred, meas, beff, T[0.0], T[1.0]))
print('\n## Q2: f* predicted = max(0, 1 - C*B/S) with C = in-RAM s per pass, B the drive rate; '
      'measured = 1 - T(F=1)/T(F=0) (the knee of a curve that is flat at T(1))')
print('kernel\tthreads\tdrive\tC_s_per_pass\tf*_model\tf*_measured\tB_eff_GB/s at F=0\tT(0)\tT(1)')
for k, t, d, C, pred, meas, beff, t0, t1 in fstar:
    print(f'{k}\t{t}\t{d}\t{C:.3f}\t{pred:.2f}\t{meas:.2f}\t{beff:.2f}\t{t0:.3f}\t{t1:.3f}')

print('\n## Q1: buffered against direct (F = 0); "tight": the page cache cannot hold the data part; '
      '"cache": it can. cc runs 2 repetitions in one process: first (cold) and last (warm for buffered).')
print('kernel\tthreads\tdrive\tarm\tkernel_s(first)\tkernel_s(last)\tlast/dir\tfirst/dir\tsys_s\tdevice_GB\tparts first,last')
for k in PASSES:
    for t in (16, 4):
        for d in ('nvme', 'r500', 'r150'):
            dirc = f'{k}-dir-f0-{d}-t{t}'
            if not col(dirc, 'best'):
                continue
            for arm, c in [('dir', dirc), ('buf-tight', f'{k}-buftight-{d}-t{t}'),
                           ('buf-cache', f'{k}-bufcache-{d}-t{t}')]:
                if not col(c, 'best'):
                    continue
                parts = [x for x in col(c, 'reads')]
                pf = med([x[0] / S for x in parts])
                pl = med([x[-1] / S for x in parts])
                print(f'{k}\t{t}\t{d}\t{arm}\t{show(col(c, "first"))}\t{show(col(c, "last"))}\t'
                      f'{show(paired(c, dirc, "last", "last"))}\t{show(paired(c, dirc, "first", "first"))}\t'
                      f'{med(col(c, "sys")):.1f}\t{med(col(c, "dev_gb")):.2f}\t{pf:.3f},{pl:.3f}')

print('\n## loads: before the first run, max during, after the last run')
srt = sorted(rows, key=lambda x: (x['round'], x['pos']))
print(f'{srt[0]["load_b"]:.2f}  max {max(x["load_a"] for x in rows):.2f}  {srt[-1]["load_a"]:.2f}')
