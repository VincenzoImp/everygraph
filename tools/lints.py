#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Writes, or checks, every `clippy.toml` of the workspace from tools/lints.toml.

Clippy reads the `clippy.toml` nearest to the crate it checks and does not merge files,
so each crate that takes a list carries its own copy. tools/lints.toml holds the lists
(numerics, portability, allocation) and says which crate takes which; this script is the
one writer of the copies. A crate not named there reads the root `clippy.toml`.

With `--check` it fails when a `clippy.toml` differs from what it would write, or when a
crate has a `clippy.toml` that tools/lints.toml does not name. It also fails on an
`impl Reduce for` a type that holds `f32` or `f64` in the sources of a product crate:
the edge-map framework adds a `Reduce` by reduction blocks, which a mask and a
materialized view cut differently, so a float reduced that way can change its bits
(`everygraph_kernels::edge_map`, "Determinism"). Such a float goes through `ExactSum`.

Usage: python3 tools/lints.py           (rewrites the files)
       python3 tools/lints.py --check   (exit status 1 if one differs)
"""

import itertools
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
RULES = ROOT / "tools" / "lints.toml"
TABLES = {"types": "disallowed-types", "methods": "disallowed-methods",
          "macros": "disallowed-macros"}
HEADER = ("# SPDX-License-Identifier: Apache-2.0 OR MIT\n"
          "#\n"
          "# Written by tools/lints.py from tools/lints.toml: edit the lists there, then run it.\n")


def expand(path):
    """Each path that `path` stands for: `{a,b}` is each of `a` and `b`."""
    parts = re.split(r"\{([^}]*)\}", path)
    choices = [[p] if i % 2 == 0 else p.split(",") for i, p in enumerate(parts)]
    return ["".join(c) for c in itertools.product(*choices)]


def quoted(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def entries(rules):
    """The lines of one table for a list's `rules`."""
    lines = []
    for rule in rules:
        extra = ", allow-invalid = true" if rule.get("allow-invalid") else ""
        for pattern in rule["paths"]:
            for path in expand(pattern):
                why = rule["reason"].replace("{name}", path.rsplit("::", 1)[-1])
                lines.append(f"    {{ path = {quoted(path)}, reason = {quoted(why)}{extra} }},\n")
    return lines


def render(rules, crate):
    """The `clippy.toml` of `crate` (`root` for the root file)."""
    names = rules["crates"][crate]
    text = HEADER
    if names:
        text += f"# Lists: {', '.join(names)}.\n"
    else:
        text += "# No lists: present so that the root clippy.toml does not apply.\n"
    for kind, table in TABLES.items():
        body = []
        for name in names:
            lines = entries(rules["lists"][name].get(kind, []))
            if lines:
                body += [f"    # {name}\n"] + lines
        if body:
            text += f"\n{table} = [\n" + "".join(body) + "]\n"
    idents = rules["doc-valid-idents"].get(crate)
    if idents:
        text += f"\ndoc-valid-idents = [{', '.join(quoted(i) for i in idents)}]\n"
    return text


def target(crate):
    return ROOT / "clippy.toml" if crate == "root" else ROOT / "crates" / crate / "clippy.toml"


PRODUCT = ("core", "format", "io", "ingest", "kernels", "engine", "community", "map", "query",
           "cli", "py", "wasm")
REDUCE_IMPL = re.compile(r"impl\s*(?:<[^>{]*>)?\s*(?:[\w:]+::)?Reduce\s+for\s+([^{]+?)\s*\{")
FLOAT = re.compile(r"\bf(?:32|64)\b")


def definition(text, name):
    """The text of the `struct` or `enum` named `name` in `text`, or ''."""
    m = re.search(r"\b(?:struct|enum)\s+" + re.escape(name) + r"\b", text)
    if not m:
        return ""
    depth, i = 0, m.end()
    while i < len(text):
        c = text[i]
        if c in "({":
            depth += 1
        elif c in ")}":
            depth -= 1
            if depth == 0:
                return text[m.end():i + 1]
        elif c == ";" and depth == 0:
            return text[m.end():i]
        i += 1
    return text[m.end():]


def float_reductions():
    """`path: type` for each `impl Reduce for` a type with a float in a product crate."""
    found = []
    for crate in PRODUCT:
        for path in sorted((ROOT / "crates" / f"everygraph-{crate}" / "src").rglob("*.rs")):
            text = path.read_text(encoding="utf-8")
            for m in REDUCE_IMPL.finditer(text):
                ty = m.group(1).strip()
                name = re.match(r"\w+", ty)
                body = definition(text, name.group(0)) if name else ""
                if FLOAT.search(ty) or FLOAT.search(body):
                    found.append(f"{path.relative_to(ROOT)}: {ty}")
    return found


def main(check):
    rules = tomllib.loads(RULES.read_text(encoding="utf-8"))
    failures, written = [], 0
    for crate in rules["crates"]:
        path = target(crate)
        wanted = render(rules, crate)
        if path.exists() and path.read_text(encoding="utf-8") == wanted:
            continue
        if check:
            failures.append(f"{path.relative_to(ROOT)} differs from what tools/lints.py writes")
        else:
            path.write_text(wanted, encoding="utf-8")
            written += 1
    for path in sorted((ROOT / "crates").glob("*/clippy.toml")):
        if path.parent.name not in rules["crates"]:
            failures.append(f"{path.relative_to(ROOT)} is not named in tools/lints.toml")
    if check:
        failures += [f"{f}: a float reduced by blocks; use `ExactSum`" for f in float_reductions()]
    for f in failures:
        print(f"FAILED: {f}")
    if failures:
        print("Edit tools/lints.toml and run python3 tools/lints.py.")
        return 1
    print("ok: every clippy.toml is the one tools/lints.toml makes" if check else
          f"wrote {written} of {len(rules['crates'])} files")
    return 0


if __name__ == "__main__":
    sys.exit(main("--check" in sys.argv[1:]))
