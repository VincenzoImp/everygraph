#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""The workspace packages that a change touches, and those that depend on them.

A file belongs to the package whose directory holds it (the deepest one). The files are
those that differ between the merge base of BASE and HEAD and the work tree, and the new
files git does not ignore. A changed file outside every package touches every package,
since builds and tests read such files (Cargo.lock, .config/, datasets.toml, oracle/,
docs/): the output is then `--workspace`. Only plan/, lab/, design/ and docs/research/
touch none. Otherwise the output is one `-p NAME` per line, with the packages that depend
on a touched one, transitively: by normal, dev and build dependencies, and by a source
file that names a file of another package (`#[path = "..."]`, `include_str!`,
`include_bytes!`). Nothing when no package is touched. Standard library only; reads
`cargo metadata`.

Usage: python3 tools/changed_crates.py BASE
"""

import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NO_PACKAGE = ("plan/", "lab/", "design/", "docs/research/")
NAMED_FILE = re.compile(r'(?:#\[path\s*=\s*|include_(?:str|bytes)!\(\s*)"([^"]+)"')


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def changed_files(base):
    merge_base = git("merge-base", base, "HEAD").strip()
    files = git("diff", "--name-only", "--no-renames", merge_base).splitlines()
    files += git("ls-files", "--others", "--exclude-standard").splitlines()
    return sorted(set(files))


def packages():
    """{name: (directory relative to the root, {names of its workspace dependencies})}."""
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout)
    names = {p["name"] for p in meta["packages"]}
    out = {}
    for p in meta["packages"]:
        rel = pathlib.Path(p["manifest_path"]).parent.relative_to(ROOT).as_posix()
        deps = {d["name"] for d in p["dependencies"]} & names
        out[p["name"]] = (rel, deps)
    for name, (rel, deps) in out.items():
        deps |= named_packages(rel, out) - {name}
    return out


def owner(f, pkgs):
    """The package whose directory holds the file `f` (relative to the root), or None."""
    best = None
    for name, (rel, _) in pkgs.items():
        if rel != "." and f.startswith(rel + "/"):
            if best is None or len(rel) > len(pkgs[best][0]):
                best = name
    return best


def named_packages(rel, pkgs):
    """The packages that own a file named by a source file under the directory `rel`."""
    out = set()
    for path in (ROOT / rel).rglob("*.rs"):
        for target in NAMED_FILE.findall(path.read_text(errors="replace")):
            f = os.path.relpath(os.path.normpath(path.parent / target), ROOT)
            if (o := owner(pathlib.Path(f).as_posix(), pkgs)) is not None:
                out.add(o)
    return out


def touched(files, pkgs):
    """The names of the packages that hold a file of `files`, or None for every package."""
    hit = set()
    for f in files:
        if f.startswith(NO_PACKAGE):
            continue
        o = owner(f, pkgs)
        if o is None:
            return None
        hit.add(o)
    return hit


def with_dependents(names, pkgs):
    out, todo = set(names), list(names)
    while todo:
        n = todo.pop()
        for name, (_, deps) in pkgs.items():
            if n in deps and name not in out:
                out.add(name)
                todo.append(name)
    return out


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__.strip().splitlines()[-1])
    pkgs = packages()
    hit = touched(changed_files(sys.argv[1]), pkgs)
    if hit is None:
        print("--workspace")
        return
    for name in sorted(with_dependents(hit, pkgs)):
        print(f"-p {name}")


if __name__ == "__main__":
    main()
