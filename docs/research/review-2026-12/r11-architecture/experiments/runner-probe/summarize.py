"""Summarizes raw/<runner>/probe.jsonl into the tables of runner-probe.md (Markdown).

    python -I summarize.py RAW_DIR
"""
import json
import os
import statistics as st
import sys


def load(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def med(xs):
    return st.median(xs) if xs else float('nan')


def main():
    raw = sys.argv[1]
    runners = sorted(d for d in os.listdir(raw) if os.path.exists(os.path.join(raw, d, 'probe.jsonl')))
    rows = {r: load(os.path.join(raw, r, 'probe.jsonl')) for r in runners}
    print('## Machine\n')
    print('| Runner | CPU | logical / physical | memory GB | page | storage (planner) |')
    print('|---|---|---|---|---|---|')
    for r, recs in rows.items():
        m = next(x for x in recs if x['kind'] == 'machine')
        call = next((x for x in recs if x['kind'] == 'call' and 'plan' in x), None)
        storage = call['plan']['machine']['storage'] if call else None
        page = m['page_size'] if m['platform'] != 'darwin' else m.get('hw_pagesize')
        print(f"| {r} | {m.get('cpu_model')} | {m['logical_cpus']} / {m['physical_cores']} | "
              f"{m['memory_total'] / 1e9:.1f} | {page} | {storage} |")
    modes = ['buffered_cold', 'buffered_warm', 'direct_after_warm', 'direct_cold', 'direct_cold_4t', 'buffered_cold_4t']
    print('\n## Drive and memory (medians over rounds; GB/s; one 1 GiB file, 8 MiB reads)\n')
    print('| Runner | ' + ' | '.join(modes) + ' | direct_cold / buffered_cold | evict | copy GB/s |')
    print('|---' * (len(modes) + 4) + '|')
    for r, recs in rows.items():
        d = [x for x in recs if x['kind'] == 'drive' and 'gb_per_s' in x]
        for x in d:
            if x['mode'] == 'direct':  # the first run's name of direct_after_warm
                x['mode'] = 'direct_after_warm'
        errs = {x['mode']: x['error'] for x in recs if x['kind'] == 'drive' and 'error' in x}
        g = {m: med([x['gb_per_s'] for x in d if x['mode'] == m]) for m in modes}
        ev = next((x['evict'] for x in d if x['mode'] == 'buffered_cold'), None)
        bw = next((x['gb_per_s'] for x in recs if x['kind'] == 'bandwidth'), float('nan'))
        print(f"| {r} | " + ' | '.join(f'{g[m]:.2f}' for m in modes) +
              f" | {g['direct_cold'] / g['buffered_cold']:.2f} | {ev} | {bw:.1f} |" + (f" errors: {errs}" if errs else ''))
    print('\n## Calls (medians of the rounds at default threads; threads=1 one call)\n')
    print('| Runner | graph | op | budget | regime | est. s | s (median) | s / est. | t1 s | read MB | engine peak MB | est. peak MB | hash |')
    print('|---|---|---|---|---|---|---|---|---|---|---|---|---|')
    hashes = {}
    for r, recs in rows.items():
        calls = [x for x in recs if x['kind'] == 'call']
        for err in (x for x in recs if x['kind'] == 'error'):
            print(f"| {r} | error | {err} |")
        keys = []
        for c in calls:
            k = (c['graph'], c['operation'], c['budget'])
            if k not in keys:
                keys.append(k)
        for k in keys:
            cs = [c for c in calls if (c['graph'], c['operation'], c['budget']) == k and c['round'] != 'threads1']
            t1 = [c for c in calls if (c['graph'], c['operation'], c['budget']) == k and c['round'] == 'threads1']
            ok = [c for c in cs if 'error' not in c]
            if not ok:
                print(f"| {r} | {k[0]} | {k[1]} | {k[2]} | {cs[0].get('regime') if cs else '?'} | error: {cs[0].get('error') if cs else '?'} |")
                continue
            s = med([c['seconds'] for c in ok])
            est = ok[0].get('estimate_seconds')
            io = ok[0]['io']
            read = med([c['io'].get('read_bytes', c['io'].get('ru_inblock', 0) * 512) for c in ok]) / 1e6
            hs = sorted({c['hash'] for c in ok + [c for c in t1 if 'hash' in c]})
            for h in hs:
                hashes.setdefault((k[0], k[1]), set()).add(h)
            t1s = t1[0]['seconds'] if t1 and 'error' not in t1[0] else float('nan')
            regimes = '/'.join(sorted({c['regime'] for c in ok} | ({t1[0]['regime']} if t1 else set())))
            print(f"| {r} | {k[0]} | {k[1]} | {k[2]} | {regimes} | {est:.4f} | {s:.4f} | {s / est:.1f} | {t1s:.3f} | "
                  f"{read:.1f}{'*' if 'ru_inblock' in io else ''} | {med([c['peak_memory_bytes'] for c in ok]) / 1e6:.1f} | "
                  f"{ok[0]['estimate_peak'] / 1e6:.1f} | {','.join(hs)} |")
    print('\n## Ratios within one job (measured / estimated)\n')
    print('small / large budget: time at the small budget over time at 2GiB (medians of rounds); '
          'threads: time at 1 thread over time at the default threads (one call each budget, large budget).\n')
    print('| Runner | graph | op | small/large measured | small/large estimated | 1t/default measured | 1t/default estimated |')
    print('|---|---|---|---|---|---|---|')
    for r, recs in rows.items():
        calls = [x for x in recs if x['kind'] == 'call' and 'error' not in x]
        for g_ in ('web-google', 'roadnet-ca'):
            for op in ('pagerank', 'components'):
                cs = [c for c in calls if c['graph'] == g_ and c['operation'] == op]
                if not cs:
                    continue
                big = [c for c in cs if c['budget'] == '2GiB']
                small = [c for c in cs if c['budget'] != '2GiB']
                sm = lambda xs: med([c['seconds'] for c in xs if c['round'] != 'threads1'])
                t1 = [c for c in big if c['round'] == 'threads1']
                dflt = [c for c in big if c['round'] != 'threads1']
                print(f"| {r} | {g_} | {op} | {sm(small) / sm(big):.2f} | "
                      f"{small[0]['estimate_seconds'] / big[0]['estimate_seconds']:.2f} | "
                      f"{t1[0]['seconds'] / sm(dflt):.2f} | {t1[0]['estimate_seconds'] / dflt[0]['estimate_seconds']:.2f} |")
    print('\n## Hashes across runners\n')
    for k, hs in sorted(hashes.items()):
        print(f"- {k[0]} {k[1]}: {len(hs)} distinct: {', '.join(sorted(hs))}")
    print('\n## Ingest\n')
    for r, recs in rows.items():
        for x in recs:
            if x['kind'] == 'ingest':
                print(f"- {r} {x['graph']}: {x['nodes']} nodes, {x['edges']} edges, {x['bytes']} B, sha256 {x['sha256']}, {x['seconds']:.2f} s")


main()
