#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Turn a registered dataset whose format `everygraph ingest` cannot read into a
tab-separated edge list on standard output.

    to_edge_list.py dimacs-gr FILE.gr.gz   # 9th DIMACS challenge: 'a u v w' -> u, v, w
    to_edge_list.py metis FILE.graph.bz2   # METIS adjacency -> u, v with u < v
    to_edge_list.py dblp FILE.xml.gz       # dblp XML -> author, paper (a bipartite graph)

Each output starts with a header line naming the columns. The input may be plain,
gzip or bzip2 (by suffix). Run it with `python3 -I`: the inputs are untrusted data.
"""

import bz2
import gzip
import re
import sys


def open_text(path):
    if path.endswith(".gz"):
        return gzip.open(path, "rt", encoding="utf-8", newline="\n")
    if path.endswith(".bz2"):
        return bz2.open(path, "rt", encoding="utf-8", newline="\n")
    return open(path, encoding="utf-8", newline="\n")


def dimacs_gr(lines, out):
    """'p sp n m' gives the counts, 'a u v w' one arc; ids are 1-based."""
    out.write("from\tto\tweight\n")
    declared = arcs = 0
    for line in lines:
        if line.startswith("a "):
            _, u, v, w = line.split()
            out.write(f"{u}\t{v}\t{w}\n")
            arcs += 1
        elif line.startswith("p "):
            declared = int(line.split()[3])
    if arcs != declared:
        sys.exit(f"the file declares {declared} arcs and holds {arcs}")


def metis(lines, out):
    """After '%' comments, a line 'n m [fmt]', then line i lists the neighbours of i."""
    out.write("source\ttarget\n")
    header = None
    node = 0
    edges = 0
    for line in lines:
        if line.startswith("%"):
            continue
        if header is None:
            header = line.split()
            if len(header) > 2 and header[2].strip("0"):
                sys.exit(f"weighted METIS (fmt {header[2]}) is not supported")
            continue
        node += 1
        for v in line.split():
            if int(v) > node:
                out.write(f"{node}\t{v}\n")
                edges += 1
    if header is None or node != int(header[0]) or edges != int(header[1]):
        sys.exit(f"the header says {header}; the file has {node} nodes and {edges} edges")


RECORD = re.compile(
    r"<(article|inproceedings|proceedings|book|incollection|phdthesis|mastersthesis|www|data)"
    r"\s[^>]*\bkey=\"([^\"]+)\""
)
AUTHOR = re.compile(r"<author\b[^>]*>(.*?)</author>")


def dblp(lines, out):
    """Each author of each publication; 'www' records (person pages) and 'data'
    records (research data) are not publications. Ids get an 'a:' or 'p:' prefix so
    that the two sides cannot share one."""
    out.write("author\tpaper\n")
    key = None
    for line in lines:
        m = RECORD.search(line)
        if m:
            key = None if m.group(1) in ("www", "data") else m.group(2)
        if key is None:
            continue
        for name in AUTHOR.findall(line):
            out.write(f"a:{name}\tp:{key}\n")


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in ("dimacs-gr", "metis", "dblp"):
        sys.exit(__doc__)
    convert = {"dimacs-gr": dimacs_gr, "metis": metis, "dblp": dblp}[sys.argv[1]]
    with open_text(sys.argv[2]) as lines:
        out = open(sys.stdout.fileno(), "w", encoding="utf-8", buffering=1 << 20, closefd=False)
        convert(lines, out)
        out.flush()


if __name__ == "__main__":
    main()
