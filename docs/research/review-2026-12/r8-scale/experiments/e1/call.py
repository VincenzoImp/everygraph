"""One product call through Python, printed as one JSON line: the regime the plan chose,
the time, the engine's peak, a hash of the result, or the error.

    python call.py FILE.eg OPERATION [key=value ...] BUDGET

OPERATION: pagerank or components; key=value pairs go to the call (true/false/int/str).
"""
import hashlib
import json
import os
import resource
import sys
import time

import everygraph as eg


def value(text):
    return {'true': True, 'false': False}.get(text, int(text) if text.isdigit() else text)


def main():
    path, op, *rest = sys.argv[1:]
    budget = next(item for item in rest if '=' not in item)
    kw = dict(item.split('=', 1) for item in rest if '=' in item)
    kw = {k: value(v) for k, v in kw.items()}
    out = {'file': path, 'operation': op, 'memory': budget, 'kwargs': kw}
    if os.environ.get('EVICT') == '1':
        # Drop the file's pages from the page cache, so that every run starts cold.
        fd = os.open(path, os.O_RDONLY)
        os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        os.close(fd)
        out['evicted'] = True
    g = eg.open(path, memory=budget)
    out['nodes'], out['edges'] = g.num_nodes, g.num_edges
    try:
        plan = getattr(g, op)(dry_run=True, progress=False, **kw)
        out['plan'] = plan.to_dict()
    except eg.EverygraphError as e:
        out['plan_error'] = f'{type(e).__name__}: {e}'
    began = time.perf_counter()
    try:
        t = getattr(g, op)(progress=False, **kw)
        out['seconds'] = time.perf_counter() - began
        meta = dict(t.meta)
        out['took_seconds'] = meta.get('took_seconds')
        out['peak_memory_bytes'] = meta.get('peak_memory_bytes')
        out['iterations'] = meta.get('iterations')
        out['regime'] = (meta.get('plan') or {}).get('regime') if isinstance(meta.get('plan'), dict) else None
        out['meta_plan'] = meta.get('plan')
        try:
            import pyarrow as pa  # noqa: F401
            table = t.to_arrow()
            h = hashlib.sha256()
            for name in table.column_names:
                for chunk in table.column(name).chunks:
                    w = chunk.type.bit_width // 8
                    data = chunk.buffers()[1]
                    h.update(memoryview(data)[chunk.offset * w:(chunk.offset + len(chunk)) * w])
            out['hash'] = h.hexdigest()[:16]
        except Exception as e:  # noqa: BLE001 - a lab script
            out['hash_error'] = repr(e)
    except Exception as e:  # noqa: BLE001
        out['seconds'] = time.perf_counter() - began
        out['error'] = f'{type(e).__name__}: {e}'
    try:
        io = dict(line.split(': ') for line in open('/proc/self/io').read().splitlines())
        out['read_bytes'] = int(io['read_bytes'])
    except OSError:
        pass
    out['ru_maxrss_bytes'] = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss * 1024
    print(json.dumps(out))


main()
