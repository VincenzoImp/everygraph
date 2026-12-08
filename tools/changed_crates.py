#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""The workspace packages that a change touches, and those that depend on them.

A file belongs to the package whose directory holds it (the deepest one). The files are
those that differ between the merge base of BASE and HEAD and the work tree, and the new
files git does not ignore. A change to a file that every build reads (the root Cargo.toml
and Cargo.lock, the toolchain, .cargo/, .config/) touches every package: the output is
then `--workspace`. Otherwise it is one `-p NAME` per line, with the packages that depend
on a touched one (normal, dev and build dependencies, transitively); nothing when no
package is touched. Standard library only; reads `cargo metadata`.

Usage: python3 tools/changed_crates.py BASE
"""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
EVERY_BUILD = ("Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml")
EVERY_BUILD_DIRS = (".cargo/", ".config/")


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def changed_files(base):
    merge_base = git("merge-base", base, "HEAD").strip()
    files = git("diff", "--name-only", merge_base).splitlines()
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
    return out


def touched(files, pkgs):
    """The names of the packages that hold a file of `files`, or None for every package."""
    hit = set()
    for f in files:
        if f in EVERY_BUILD or f.startswith(EVERY_BUILD_DIRS):
            return None
        best = None
        for name, (rel, _) in pkgs.items():
            if rel != "." and f.startswith(rel + "/"):
                if best is None or len(rel) > len(pkgs[best][0]):
                    best = name
        if best is not None:
            hit.add(best)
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
