# SPDX-License-Identifier: Apache-2.0 OR MIT
# Written by tools/python_stubs.py from the registry: do not edit.
"""The operations of the registry as `Graph` methods (`_operations.py`)."""

from typing import Literal

from ._graph import Node, Nodes, ProgressArg, Size
from ._plan import Plan
from ._table import Table

class Operations:
    def pagerank(self, *, damping: float = 0.85, max_iter: int = 100, personalize: Nodes | None = None, precision: Literal["full", "low"] = "full", tol: float = 1e-06, weight: bool | str = True, memory: Size | None = None, threads: int | None = None, dry_run: bool = False, progress: ProgressArg = True) -> Table | Plan:
        """The PageRank of each node.

        Columns: `node`, `pagerank`.
            pagerank: the PageRank of the node

        `meta` has:
            iterations: the iterations run
            converged: whether the change fell below tol

        Parameters:
            damping: the probability of following an edge; between 0 and 1
            max_iter: iterations at most
            personalize: restart at these nodes only; such a result is not kept in the file
            precision: 64-bit or 32-bit state
            tol: stop when the sum of changes is below it; at least 0
            weight: True: a pair counts its edges; False: each pair counts 1 (§ 2.4)

        With `memory`, `threads`, `dry_run` and `progress` as every planned call (§ 2.4).
        """

    def communities(self, *, resolution: float = 1.0, iterations: int = 1, memory: Size | None = None, threads: int | None = None, dry_run: bool = False, progress: ProgressArg = True) -> Table | Plan:
        """The community of each node, by Leiden.

        Columns: `node`, `community`.
            community: the number of the node's community

        `meta` has:
            iterations: the iterations run

        Parameters:
            resolution: larger gives more, smaller communities; at least 0
            iterations: iterations of Leiden; at least 1

        With `memory`, `threads`, `dry_run` and `progress` as every planned call (§ 2.4).
        """

    def bfs(self, source: Node, *, max_hops: int | None = None, direction: Literal["out", "in", "both"] = "out", memory: Size | None = None, threads: int | None = None, dry_run: bool = False, progress: ProgressArg = True) -> Table | Plan:
        """Hops from a node to every node.

        Columns: `node`, `distance`, `parent`.
            distance: hops from the source
            parent: the node before it on a shortest path from the source

        `meta` has:
            reached: the nodes reached
            hops: the largest distance reached

        Parameters:
            source: the node to search from
            max_hops: stop at this distance
            direction: the edges followed on a directed graph

        With `memory`, `threads`, `dry_run` and `progress` as every planned call (§ 2.4).
        """

    def components(self, *, strong: bool = False, memory: Size | None = None, threads: int | None = None, dry_run: bool = False, progress: ProgressArg = True) -> Table | Plan:
        """The connected component of each node, numbered from 0 by decreasing size.

        Columns: `node`, `component`.
            component: the number of the node's component, from 0 by decreasing size

        `meta` has:
            components: the number of components
            largest: the nodes of the largest component

        Parameters:
            strong: the strongly connected component of each node of a directed graph, numbered from 0 by decreasing size

        With `memory`, `threads`, `dry_run` and `progress` as every planned call (§ 2.4).
        """

    def kcore(self, *, memory: Size | None = None, threads: int | None = None, dry_run: bool = False, progress: ProgressArg = True) -> Table | Plan:
        """The core number of each node.

        Columns: `node`, `core`.
            core: the core number of the node

        `meta` has:
            largest_core: the largest core number

        With `memory`, `threads`, `dry_run` and `progress` as every planned call (§ 2.4).
        """

    def degrees(self, *, memory: Size | None = None, threads: int | None = None, dry_run: bool = False, progress: ProgressArg = True) -> Table | Plan:
        """The edges at each node, a kept loop counted twice; on a directed graph, the edges out of it.

        Columns: `node`, `degree`.
        On a directed graph: `node`, `in_degree`, `out_degree`, `degree`.
            degree: the neighbours of the node, in either direction
            in_degree: the edges into the node
            out_degree: the edges out of the node

        With `memory`, `threads`, `dry_run` and `progress` as every planned call (§ 2.4).
        """
