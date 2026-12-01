#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Turn a registered dataset whose format `everygraph ingest` cannot read into a
tab-separated edge list on standard output.

    to_edge_list.py dimacs-gr FILE.gr.gz   # 9th DIMACS challenge: 'a u v w' -> u, v, w
    to_edge_list.py mtx FILE.tar.gz        # SuiteSparse Matrix Market archive -> u, v
    to_edge_list.py dblp FILE.xml.gz       # dblp XML -> author, paper (a bipartite graph)

Each output starts with a header line naming the columns. The input may be plain,
gzip, bzip2 or a gzipped tar archive (by suffix). Run it with `python3 -I`: the inputs
are untrusted data.
"""

import bz2
import gzip
import io
import re
import sys
import tarfile


def open_text(path):
    if path.endswith(".tar.gz"):
        # SuiteSparse puts the matrix in NAME/NAME.mtx, beside auxiliary NAME/NAME_*.mtx.
        archive = tarfile.open(path, "r:gz")
        for member in archive:
            parts = member.name.split("/")
            if len(parts) == 2 and parts[1] == parts[0] + ".mtx":
                return io.TextIOWrapper(archive.extractfile(member), encoding="utf-8", newline="\n")
        sys.exit(f"no NAME/NAME.mtx in {path}")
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


def mtx(lines, out):
    """'%' comments, a line 'rows cols entries', then 'i j' per entry (ids from 1). A
    pattern matrix has no values; a symmetric one lists each edge once."""
    out.write("source\ttarget\n")
    header = None
    entries = 0
    for line in lines:
        if line.startswith("%%MatrixMarket"):
            if "pattern" not in line:
                sys.exit(f"only pattern matrices are supported: {line.strip()}")
            continue
        if line.startswith("%"):
            continue
        if header is None:
            header = line.split()
            continue
        u, v = line.split()
        out.write(f"{u}\t{v}\n")
        entries += 1
    if header is None or entries != int(header[2]):
        sys.exit(f"the header says {header}; the file has {entries} entries")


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
    if len(sys.argv) != 3 or sys.argv[1] not in ("dimacs-gr", "mtx", "dblp"):
        sys.exit(__doc__)
    convert = {"dimacs-gr": dimacs_gr, "mtx": mtx, "dblp": dblp}[sys.argv[1]]
    with open_text(sys.argv[2]) as lines:
        out = open(sys.stdout.fileno(), "w", encoding="utf-8", buffering=1 << 20, closefd=False)
        convert(lines, out)
        out.flush()


if __name__ == "__main__":
    main()
