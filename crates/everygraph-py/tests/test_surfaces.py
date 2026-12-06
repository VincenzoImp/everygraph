# SPDX-License-Identifier: Apache-2.0 OR MIT
"""The command line and Python on the same graph file, budget and threads: for every
operation of the registry, the same plan and the same result, bit for bit
(`f1-08-cli-planner`). The command is the one `EVERYGRAPH_CLI` names, which
`tools/check_python_package.sh` builds.

The plans are compared net of what only the command holds: it opens the graph for the
one call, so its plan has a stage `opening`, and its `graph indexes` also count the
dictionary's resident part and the rows it prints after the run, which a Python call
does not hold (`docs/api-sketch.md` § 5.3). The reserve beside the ledger follows
those, so it is left out too."""

from __future__ import annotations

import json
import os
import pathlib
import shutil
import subprocess

import pyarrow as pa
import pyarrow.ipc
import pytest

import everygraph as eg

CLI = os.environ.get("EVERYGRAPH_CLI")
pytestmark = pytest.mark.skipif(not CLI, reason="EVERYGRAPH_CLI names no built command")

BUDGET, THREADS = "1GB", 2
# A triangle with a tail, a separate path and a node with a loop: more than one
# component; with its pairs repeated, a weight of `edges` differs from `pairs`.
EDGES = "a b\nb c\nc a\nc i\nd e\ne f\nh h\n"
REPEATED = EDGES + "b a\na b\nf e\n"
ONLY_THE_COMMAND = {"graph indexes", "memory outside the ledger"}


def command(cwd: pathlib.Path, *args: str) -> subprocess.CompletedProcess[bytes]:
    env = {k: v for k, v in os.environ.items() if not k.startswith("EVERYGRAPH_")}
    return subprocess.run([CLI, *args], cwd=cwd, env=env, capture_output=True, check=False)


def net(plan: dict) -> dict:
    """The plan without what only the command holds, the paths, which name each
    surface's copy, and the free memory and disk, which change from one moment to the
    next."""

    def strip(value):
        if isinstance(value, dict):
            varies = ("path", "free_bytes", "memory_free_bytes")
            return {k: None if k in varies else strip(v) for k, v in value.items()}
        if isinstance(value, list):
            return [strip(v) for v in value]
        return value

    plan = strip(plan)
    # The peak is the most the holders of a stage add up to: the holders are compared one
    # by one, those that only the command holds left out.
    plan["estimate"].pop("peak_memory_bytes")
    plan["holders"] = [h for h in plan["holders"]
                       if h["stage"] != "opening" and h["name"] not in ONLY_THE_COMMAND]
    return plan


def calls(usage: dict):
    """Each call of each operation: its name, the words of the command after the graph,
    and the keywords of the Python method."""
    for op in usage["operations"]:
        flags = [(None, None)] + [(flag, form["option"]) for flag, form in op["flags"]]
        for flag, option in flags:
            words, keywords = [], {}
            for p in op["params"]:
                if "argument" in p:
                    words.append("a")
                    keywords[p["name"]] = "a"
            if flag is not None:
                words.append(option)
                keywords[flag] = True
            yield op["name"], words, keywords


@pytest.mark.parametrize("edges", [EDGES, REPEATED], ids=["pairs", "repeated"])
@pytest.mark.parametrize("directed", [False, True], ids=["undirected", "directed"])
def test_every_operation_gives_the_same_plan_and_bits_on_both_surfaces(tmp_path, directed, edges):
    (tmp_path / "g.txt").write_text(edges)
    built = command(tmp_path, "ingest", "g.txt", "--directed" if directed else "--undirected")
    assert built.returncode == 0, built.stderr.decode()
    # Each surface computes in its own copy: neither serves the other's kept result.
    shutil.copy(tmp_path / "g.eg", tmp_path / "py.eg")
    g = eg.open(tmp_path / "py.eg")
    usage = json.loads(command(tmp_path, "--json-usage").stdout)
    settings = ["--memory", BUDGET, "--threads", str(THREADS)]
    run = {"memory": BUDGET, "threads": THREADS, "progress": False}
    # Every plan first, while neither file keeps a result: a kept result changes the size
    # of the file the plan reads. A call the graph cannot take has a refused plan.
    admitted = []
    for name, words, keywords in calls(usage):
        what = f"{name} {words}"
        explained = command(tmp_path, "explain", name, "g.eg", *words, *settings, "--json")
        by_command = json.loads(explained.stdout)
        assert explained.returncode == (0 if by_command["refusal"] is None else 2), \
            f"{what}: {explained.stderr.decode()}"
        by_python = getattr(g, name)(**keywords, **run, dry_run=True).to_dict()
        assert net(by_command) == net(by_python), what
        if by_command["refusal"] is None:
            admitted.append((name, words, keywords))
    assert len(admitted) >= len(usage["operations"]), admitted

    for i, (name, words, keywords) in enumerate(admitted):
        what, out = f"{name} {words}", f"{i}.arrow"
        ran = command(tmp_path, "run", name, "g.eg", *words, *settings, "--out", out)
        assert ran.returncode == 0, f"{what}: {ran.stderr.decode()}"
        with pa.ipc.open_file(tmp_path / out) as reader:
            by_command = reader.read_all()
        by_python = getattr(g, name)(**keywords, **run).to_arrow()
        assert by_command.column_names == by_python.column_names, what
        for column in by_command.column_names:
            assert by_command[column].combine_chunks().equals(by_python[column].combine_chunks()), \
                f"{what}: {column}"
