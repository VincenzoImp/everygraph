"""Runner probe (r11, review 2026-12; exploratory). Prints JSON lines to standard output:
the machine's facts, the drive's sequential read rate buffered and direct, a copy
bandwidth, then PageRank and WCC on two graphs at two budgets each, with the planner's plan.

    python -I probe.py WORKDIR ROUNDS WEB-GOOGLE.txt.gz ROADNET-CA.txt.gz

Linux, macOS and Windows. Direct reads: O_DIRECT (Linux), F_NOCACHE (macOS),
FILE_FLAG_NO_BUFFERING (Windows). A cold read drops the file from the page
cache first: posix_fadvise (Linux), `sudo purge` (macOS); on Windows the file is written
through an unbuffered handle, so the first buffered read is cold and later ones may not be.
"""
import hashlib
import json
import mmap
import os
import platform
import stat
import subprocess
import sys
import time
import warnings

import everygraph as eg
import numpy as np
import psutil

MiB = 1 << 20
CHUNK = 8 * MiB
FILE_BYTES = 1024 * MiB
WIN = sys.platform == 'win32'
MAC = sys.platform == 'darwin'
LINUX = sys.platform.startswith('linux')


def emit(kind, **fields):
    print(json.dumps({'kind': kind, **fields}), flush=True)


# ---- Machine -------------------------------------------------------------------------

def machine():
    out = {
        'platform': sys.platform, 'machine': platform.machine(), 'release': platform.release(),
        'python': platform.python_version(), 'everygraph': eg.__version__ if hasattr(eg, '__version__') else None,
        'logical_cpus': os.cpu_count(), 'physical_cores': psutil.cpu_count(logical=False),
        'memory_total': psutil.virtual_memory().total, 'memory_available': psutil.virtual_memory().available,
        'page_size': mmap.PAGESIZE, 'allocation_granularity': mmap.ALLOCATIONGRANULARITY,
    }
    if LINUX:
        out['cpu_model'] = next((l.split(':', 1)[1].strip() for l in open('/proc/cpuinfo')
                                 if l.startswith('model name')), None)
        out['thp'] = open('/sys/kernel/mm/transparent_hugepage/enabled').read().strip()
        out['df'] = subprocess.run(['df', '-T', '.'], capture_output=True, text=True).stdout
        out['lsblk'] = subprocess.run(['lsblk', '-o', 'NAME,ROTA,SIZE,MODEL,TYPE'], capture_output=True, text=True).stdout
    elif MAC:
        sysctl = lambda k: subprocess.run(['sysctl', '-n', k], capture_output=True, text=True).stdout.strip()
        out['cpu_model'] = sysctl('machdep.cpu.brand_string')
        out['hw_pagesize'] = sysctl('hw.pagesize')
        out['df'] = subprocess.run(['df', '-h', '.'], capture_output=True, text=True).stdout
    else:
        out['cpu_model'] = platform.processor()
        try:
            out['disk'] = subprocess.run(['powershell', '-NoProfile', '-Command',
                                          'Get-PhysicalDisk | Select FriendlyName,MediaType,BusType,Size | ConvertTo-Json'],
                                         capture_output=True, text=True, timeout=60).stdout
        except Exception as e:  # noqa: BLE001
            out['disk'] = repr(e)
    return out


# ---- Drive ---------------------------------------------------------------------------

if WIN:
    import ctypes
    from ctypes import wintypes
    k32 = ctypes.WinDLL('kernel32', use_last_error=True)
    k32.CreateFileW.restype = wintypes.HANDLE
    k32.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p,
                                wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
    k32.ReadFile.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD,
                             ctypes.POINTER(wintypes.DWORD), ctypes.c_void_p]
    k32.WriteFile.argtypes = k32.ReadFile.argtypes
    k32.CloseHandle.argtypes = [wintypes.HANDLE]
    k32.SetFilePointerEx.argtypes = [wintypes.HANDLE, ctypes.c_longlong, ctypes.c_void_p, wintypes.DWORD]
    GENERIC_READ, GENERIC_WRITE = 0x80000000, 0x40000000
    NO_BUFFERING, WRITE_THROUGH, SEQUENTIAL = 0x20000000, 0x80000000, 0x08000000
    INVALID = wintypes.HANDLE(-1).value

    def win_open(path, write, flags):
        h = k32.CreateFileW(path, GENERIC_WRITE if write else GENERIC_READ, 1, None,
                            2 if write else 3, flags, None)
        if h == INVALID or h is None:
            raise OSError(ctypes.get_last_error(), 'CreateFileW')
        return h

    def win_loop(h, buf, total, write):
        n = wintypes.DWORD()
        done = 0
        addr = ctypes.addressof(ctypes.c_char.from_buffer(buf))
        fn = k32.WriteFile if write else k32.ReadFile
        while done < total:
            if not fn(h, addr, CHUNK, ctypes.byref(n), None):
                raise OSError(ctypes.get_last_error(), 'WriteFile' if write else 'ReadFile')
            if n.value == 0:
                break
            done += n.value
        return done


def aligned_buffer():
    return mmap.mmap(-1, CHUNK)  # page aligned


def write_test_file(path):
    buf = aligned_buffer()
    buf.write(np.random.default_rng(1).integers(0, 255, CHUNK, dtype=np.uint8).tobytes())
    if WIN:
        h = win_open(path, True, NO_BUFFERING | WRITE_THROUGH)
        try:
            win_loop(h, buf, FILE_BYTES, True)
        finally:
            k32.CloseHandle(h)
        return
    with open(path, 'wb', buffering=0) as f:
        for _ in range(FILE_BYTES // CHUNK):
            f.write(buf)
        f.flush()
        os.fsync(f.fileno())


def evict(path):
    """Drops `path` from the page cache where the platform lets us; returns how."""
    if LINUX:
        fd = os.open(path, os.O_RDONLY)
        os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        os.close(fd)
        return 'fadvise'
    if MAC:
        r = subprocess.run(['sudo', '-n', 'purge'], capture_output=True)
        return 'purge' if r.returncode == 0 else f'purge failed {r.returncode}'
    return 'none'


def read_range(path, direct, start, length):
    """Reads `length` bytes from `start` in CHUNK reads; returns the bytes read."""
    buf = aligned_buffer()
    if WIN:
        h = win_open(path, False, (NO_BUFFERING if direct else 0) | SEQUENTIAL)
        try:
            if not k32.SetFilePointerEx(h, ctypes.c_longlong(start), None, 0):
                raise OSError(ctypes.get_last_error(), 'SetFilePointerEx')
            return win_loop(h, buf, length, False)
        finally:
            k32.CloseHandle(h)
    flags = os.O_RDONLY | (os.O_DIRECT if direct and LINUX else 0)
    fd = os.open(path, flags)
    try:
        if direct and MAC:
            import fcntl
            fcntl.fcntl(fd, 48, 1)  # F_NOCACHE
        os.lseek(fd, start, os.SEEK_SET)
        done = 0
        while done < length:
            n = os.readv(fd, [buf])
            if n == 0:
                break
            done += n
        return done
    finally:
        os.close(fd)


def read_file(path, direct, threads=1):
    """Reads the whole file, split into `threads` equal ranges read at once."""
    import concurrent.futures as cf
    part = FILE_BYTES // threads
    began = time.perf_counter()
    with cf.ThreadPoolExecutor(threads) as pool:
        done = sum(pool.map(lambda i: read_range(path, direct, i * part, part), range(threads)))
    return done, time.perf_counter() - began


def drive(work, rounds):
    path = os.path.join(work, 'probe.bin')
    write_test_file(path)
    for r in range(rounds):
        # direct_after_warm follows a buffered read, so the file's pages may be cached;
        # direct_cold and direct_cold_4t are read right after an eviction.
        for mode in ('buffered_cold', 'buffered_warm', 'direct_after_warm', 'direct_cold', 'direct_cold_4t',
                     'buffered_cold_4t'):
            how = evict(path) if 'cold' in mode else None
            try:
                done, s = read_file(path, mode.startswith('direct'), 4 if mode.endswith('_4t') else 1)
                emit('drive', round=r, mode=mode, evict=how, bytes=done, seconds=s, gb_per_s=done / s / 1e9)
            except OSError as e:
                emit('drive', round=r, mode=mode, error=repr(e))
    os.remove(path)


def bandwidth(rounds):
    n = 256 * MiB // 8
    a = np.ones(n)
    b = np.empty(n)
    best = None
    for _ in range(rounds + 2):
        began = time.perf_counter()
        np.copyto(b, a)
        s = time.perf_counter() - began
        best = s if best is None else min(best, s)
    emit('bandwidth', what='numpy copyto, 1 thread, 256 MiB', seconds=best, gb_per_s=2 * n * 8 / best / 1e9)


# ---- Graph ---------------------------------------------------------------------------

def table_hash(t):
    table = t.to_arrow()
    h = hashlib.sha256()
    for name in table.column_names:
        for chunk in table.column(name).chunks:
            w = chunk.type.bit_width // 8
            data = chunk.buffers()[1]
            h.update(memoryview(data)[chunk.offset * w:(chunk.offset + len(chunk)) * w])
    return h.hexdigest()[:16]


def io_read_bytes():
    if MAC:
        import resource
        return {'ru_inblock': resource.getrusage(resource.RUSAGE_SELF).ru_inblock}
    c = psutil.Process().io_counters()
    return {'read_bytes': c.read_bytes} if LINUX else {'read_bytes': c.read_bytes, 'other_bytes': c.other_bytes}


def peak_rss():
    if WIN:
        return psutil.Process().memory_info().peak_wset
    import resource
    r = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    return r if MAC else r * 1024


def call(name, path, op, budget, threads, kw, r):
    out = {'graph': name, 'operation': op, 'budget': budget, 'threads': threads, 'round': r}
    out['evict'] = evict(path)
    g = eg.open(path, memory=budget, threads=threads)
    try:
        plan = getattr(g, op)(dry_run=True, progress=False, **kw).to_dict()
        out['regime'] = (plan.get('regime') or {}).get('name')
        out['fits'] = plan.get('fits')
        out['estimate_seconds'] = plan['estimate']['seconds']['value']
        out['estimate_peak'] = plan['estimate']['peak_memory_bytes']['value']
        out['plan'] = plan
    except Exception as e:  # noqa: BLE001
        out['plan_error'] = repr(e)
    before = io_read_bytes()
    began = time.perf_counter()
    try:
        t = getattr(g, op)(progress=False, **kw)
        out['seconds'] = time.perf_counter() - began
        meta = dict(t.meta)
        out['took_seconds'] = meta.get('took_seconds')
        out['peak_memory_bytes'] = meta.get('peak_memory_bytes')
        out['cached'] = meta.get('cached')
        out['iterations'] = meta.get('iterations')
        out['hash'] = table_hash(t)
    except Exception as e:  # noqa: BLE001
        out['seconds'] = time.perf_counter() - began
        out['error'] = repr(e)
    after = io_read_bytes()
    out['io'] = {k: after[k] - before[k] for k in after}
    out['peak_rss'] = peak_rss()
    emit('call', **out)


# Name, directed, the small budget per operation (the planner leaves memory at it:
# mapped or streamed on the owner's host), the large budget (in memory).
GRAPHS = {
    'web-google': (True, {'pagerank': '32MiB', 'components': '32MiB'}),
    'roadnet-ca': (False, {'pagerank': '112MiB', 'components': '56MiB'}),
}
LARGE = '2GiB'
PR = {'precision': 'full', 'max_iter': 20, 'tol': 0.0}


def graph(name, edges, work, rounds):
    directed, small = GRAPHS[name]
    path = os.path.join(work, f'{name}.eg')
    began = time.perf_counter()
    g = eg.read(edges, directed=directed, out=path, overwrite=True, progress=False)
    s = time.perf_counter() - began
    data = open(path, 'rb').read()
    emit('ingest', graph=name, seconds=s, nodes=g.num_nodes, edges=g.num_edges, bytes=len(data),
         sha256=hashlib.sha256(data).hexdigest()[:16])
    del g, data
    os.chmod(path, stat.S_IREAD)  # read-only: no result is kept, every call computes
    for r in range(rounds):
        for budget in (('small', 'large') if r % 2 == 0 else ('large', 'small')):
            for op, kw in (('pagerank', PR), ('components', {})):
                call(name, path, op, small[op] if budget == 'small' else LARGE, None, kw, r)
    for op, kw in (('pagerank', PR), ('components', {})):
        for b in (small[op], LARGE):
            call(name, path, op, b, 1, kw, 'threads1')


def main():
    warnings.simplefilter('ignore', RuntimeWarning)  # 'could not be kept': the file is read-only on purpose
    work, rounds = sys.argv[1], int(sys.argv[2])
    inputs = dict(zip(GRAPHS, sys.argv[3:]))
    os.makedirs(work, exist_ok=True)
    emit('machine', **machine())
    for step in (lambda: drive(work, rounds), lambda: bandwidth(rounds), *[(lambda n=n, e=e: graph(n, e, work, rounds)) for n, e in inputs.items()]):
        try:
            step()
        except Exception as e:  # noqa: BLE001 - a probe: record and go on
            emit('error', step=getattr(step, '__name__', '?'), error=repr(e))


main()
