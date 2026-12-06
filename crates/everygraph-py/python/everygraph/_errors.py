# SPDX-License-Identifier: Apache-2.0 OR MIT
"""The exceptions and the warning of `docs/api-sketch.md` § 3.10, whose text follows the
pattern of `docs/ux-contract.md` § 6.1: what; why, with the arithmetic; the ways
forward as code that can be copied; and what state things were left in."""

from __future__ import annotations

import dataclasses
import json
from collections.abc import Mapping
from typing import Any

from . import _native


@dataclasses.dataclass(frozen=True)
class Way:
    """One way forward: what the command line shows, the same as a Python call, its
    consequence (possibly empty), and the bytes it needs when that is known."""

    command: str
    python: str
    note: str = ""
    needs_bytes: int | None = None

    def to_dict(self) -> dict[str, Any]:
        out: dict[str, Any] = {"command": self.command, "python": self.python, "note": self.note}
        if self.needs_bytes is not None:
            out["needs_bytes"] = self.needs_bytes
        return out


class EverygraphError(Exception):
    """Every error raised by the engine. `str()` is the whole message; the same content
    is in the attributes, and `to_dict()` is the error document of
    `docs/ux-contract.md` § 6.1."""

    def __init__(
        self,
        message: str,
        *,
        why: str | None = None,
        arithmetic: Mapping[str, object] | None = None,
        ways_forward: list[Way] | None = None,
        changed: bool = False,
        written: bool = False,
        kept: Mapping[str, object] | None = None,
        machine_memory_bytes: int | None = None,
        **particular: Any,
    ) -> None:
        self.message = message
        self.why = why
        self.arithmetic = arithmetic
        self.ways_forward = list(ways_forward or [])
        self.changed = changed
        self.kept = kept
        self.machine_memory_bytes = machine_memory_bytes
        self._particular = particular
        self._written = written
        for key, value in particular.items():
            setattr(self, key, value)
        super().__init__(self._text())

    def _text(self) -> str:
        return text(self.message, self.why, self.ways_forward, self._written)

    def __str__(self) -> str:
        return self._text()

    def to_dict(self) -> dict[str, Any]:
        doc: dict[str, Any] = {
            "schema": 1,
            "error": type(self).__name__,
            "message": self.message,
            "ways_forward": [w.to_dict() for w in self.ways_forward],
            "changed": self.changed,
        }
        if self.why:
            doc["why"] = self.why
        if self.arithmetic is not None:
            doc["arithmetic"] = dict(self.arithmetic)
        if self.machine_memory_bytes is not None:
            doc["machine_memory_bytes"] = self.machine_memory_bytes
        if self.kept is not None:
            doc["kept"] = dict(self.kept)
        doc.update(self._particular)
        return doc


class InsufficientBudget(EverygraphError):
    """The state of an operation does not fit the memory budget. Raised before any work,
    or at a checkpoint of the run, where `when` is `"checkpoint"`: the run has counted
    what it needs, or the ledger refused a reservation. The graph file is unchanged."""


class InsufficientDisk(EverygraphError):
    """The scratch or output directory lacks room for the plan."""


class InvalidInput(EverygraphError):
    """The input cannot be read as described, or its data cannot be used as asked."""


class InvalidExpression(EverygraphError, ValueError):
    """The text of a filter does not parse, or names a column the graph lacks."""


class UnknownNode(EverygraphError, LookupError):
    """A call about one node names an identifier that is not in the graph."""


class Unsupported(EverygraphError):
    """The operation is not defined for this graph, or is above a size guard."""


class OutputExists(EverygraphError, FileExistsError):
    """The output path holds a file that Everygraph may not replace."""


class CorruptFile(EverygraphError):
    """A graph file fails its integrity checks, or was written by a format this version
    cannot read."""


_CLASSES = {cls.__name__: cls for cls in (EverygraphError, InsufficientBudget, InvalidInput, CorruptFile, OutputExists)}


class TruncatedWarning(UserWarning):
    """A result was cut short by its `limit` or its `timeout` (`docs/api-sketch.md`
    § 2.5)."""


def text(message: str, why: str | None, ways: list[Way], written: bool) -> str:
    """The message of `docs/ux-contract.md` § 6.1 as Python shows it (M-3): what, then
    why, each wrapped at 80 columns; the ways forward as calls; and whether nothing was
    written or nothing changed."""
    document = {"message": message, "why": why or "", "ways_forward": [w.to_dict() for w in ways]}
    return _native.error_text(json.dumps(document), written)


def _ways(document: Mapping[str, Any]) -> list[Way]:
    return [Way(w["command"], w["python"], w["note"], w.get("needs_bytes")) for w in document["ways_forward"]]


def _when(fields: Mapping[str, Any]) -> dict[str, str]:
    """`when` of a refusal for memory, where it says: absent, it came before any work
    (`docs/ux-contract.md` M-5)."""
    return {"when": fields["when"]} if "when" in fields else {}


def held_elsewhere(fields: Mapping[str, Any]) -> str | None:
    """What the other graphs and calls of the process hold of its budget, when that took
    the room a refused call needed (ADR 0031, "Promise 2")."""
    held = fields.get("held_elsewhere_bytes", 0)
    if not held:
        return None
    return (f"Other graphs and calls of this process hold {_native.size(held)} "
            f"of its budget of {_native.size(fields['process_budget_bytes'])}.")


def from_plan(fields: Mapping[str, Any], operation: str, where: str, *, written: bool = False) -> EverygraphError:
    """The exception of a plan's refusal, from the engine's `fields`: its error document
    and, for a budget, what it needs in words. `InsufficientBudget` in the words of
    story 8, or `Unsupported`; `where` names the graph, and `written` says that the call
    would have written a file."""
    document = json.loads(fields["document"])
    machine = document.get("machine_memory_bytes")
    common = {"ways_forward": _ways(document), "machine_memory_bytes": machine, "written": written}
    if document["error"] == "InsufficientBudget":
        arithmetic = document["arithmetic"]
        # At a checkpoint the run has counted what it needs (P-22).
        counted = document.get("when") == "checkpoint"
        lead = f"{operation}() cannot go on: it" if counted else f"{operation}()"
        message = f"{lead} {fields['needs']}; the budget is {_native.size(document['budget_bytes'])}."
        after = []
        if machine is not None and fields["beyond_machine"]:
            after.append(f"This machine has {_native.size(machine)} of memory in all, so no budget on it is enough.")
        if fields["on_disk"] and not counted:
            after.append("The edges stay on disk either way.")
        if elsewhere := held_elsewhere(fields):
            after.append(elsewhere)
        return InsufficientBudget(
            message,
            why=" ".join(after) or None,
            arithmetic=arithmetic,
            step=document["step"],
            needs_bytes=document["needs_bytes"],
            budget_bytes=document["budget_bytes"],
            smallest_budget_bytes=document["smallest_budget_bytes"],
            **_when(document),
            **common,
        )
    reason = document.get("reason", document["why"])
    return Unsupported(
        f"{operation}() cannot be done on {where}.",
        why=reason[:1].upper() + reason[1:] + ".",
        operation=operation,
        reason=reason,
        **common,
    )


def usage(document: Mapping[str, Any]) -> ValueError:
    """The `ValueError` of a budget above the machine (P-16), with its ways forward."""
    return ValueError(text(document["message"], document["why"], _ways(document), False))


_KNOWN = {"schema", "error", "message", "why", "arithmetic", "ways_forward", "changed", "kept", "machine_memory_bytes"}


def from_document(document: Mapping[str, Any], *, written: bool, machine_memory: int | None) -> EverygraphError:
    """The exception of an error document (`docs/ux-contract.md` M-5)."""
    cls = _CLASSES[document["error"]]
    particular = {k: v for k, v in document.items() if k not in _KNOWN}
    return cls(document["message"], why=document.get("why"), arithmetic=document.get("arithmetic"),
               ways_forward=_ways(document), written=written, machine_memory_bytes=machine_memory, **particular)


def raise_native(
    error: BaseException,
    operation: str,
    call: str,
    *,
    written: bool = False,
    machine_memory: int | None = None,
) -> None:
    """Raises the exception of a `NativeError(class, fields)` from `operation`, whose
    ways forward are `call` with an argument changed (`g.pagerank()`)."""
    cls, fields = error.args
    f = dict(fields)
    common = {"written": written, "machine_memory_bytes": machine_memory}
    if cls == "UsageError":
        raise usage(json.loads(f["document"])) from None
    document = _native.message(cls, json.dumps(f), operation, call, machine_memory)
    if document is not None:
        # A file in the way of a read is left as it was: nothing was changed.
        raise from_document(json.loads(document), written=written and cls != "OutputExists",
                            machine_memory=machine_memory) from None
    if cls == "InvalidInput":
        what = f["reason"]
        if "column" in f:
            why = f"The header has: {f['header']}." if "header" in f else None
            ways = [Way("name a column the header has", "name a column the header has")]
            extra = {"column": f["column"]}
        else:
            why, ways, extra = None, [], {}
        raise InvalidInput(f"Cannot read {f['file']}: {what}.", why=why, ways_forward=ways, **extra, **common) from None
    if cls == "Unsupported":
        raise Unsupported(
            f"{f['operation']}() is not available here: {f['reason']}.",
            operation=f["operation"],
            reason=f["reason"],
            **common,
        ) from None
    raise EverygraphError(f.get("message", str(fields)), **common) from None
