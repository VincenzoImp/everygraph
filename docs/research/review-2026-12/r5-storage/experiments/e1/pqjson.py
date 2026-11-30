"""Reads pq_bench lines (Rust Debug `Some(..)` / `None` inside) as JSON."""
import json
import re
import sys


def load(line):
    line = re.sub(r'"Some\(([^()]*)\)"', r'"\1"', line)
    line = re.sub(r'Some\(([^()]*)\)', r'"\1"', line).replace(': None', ': null')
    return json.loads(line)


if __name__ == '__main__':
    for path in sys.argv[1:] or ['/dev/stdin']:
        for l in open(path):
            if not l.startswith('{'):
                continue
            d = load(l)
            if 'source' in d:
                print(d['round'], d['source'], d['neighbors']['p50_us'], d['neighbors']['p99_us'],
                      d['neighbors_per_s'], d['khop3_per_s'])
            else:
                print({k: v for k, v in d.items() if k != 'graph'})
