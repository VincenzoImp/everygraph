---
id: gdal-2026-algorithm-registry
title: GDAL's algorithm registry (`GDALAlgorithm`, `GDALAlgorithmRegistry`) behind the unified `gdal` command
authors: Even Rouault and GDAL contributors
year: 2026
venue: software (GDAL master; the `gdal` command since 3.11, RFC 104)
code: https://github.com/OSGeo/gdal @ 92efe385040845f5cea42b4222a165ee959732a1 (MIT); files fetched to /home/tux/graphlab/scratch/competitors/gdal-r11/
record: none (software)
read: code
read_parts: [gcore/gdalalgorithm_cpp.h (GDALAlgorithmRegistry, lines 2335–2395; GetUsageForCLI, GetUsageAsJSON, ParseCommandLineArguments, lines 2453–2700), apps/gdalalg_raster_info.cpp (whole), apps/gdalalg_raster.cpp (registration), swig/include/Algorithm.i (lines 360–405)]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Code check of r12-interfaces' card `gdal-2026-cli` (read there through summaries), because
its T9 feeds proposal A1.

**Problem and contract.** One definition per command, from which the command line, the
help, a JSON usage description and the language bindings follow.

**How it works.**
- Each algorithm is a class. Its constructor declares every argument once with `AddArg`
  (name, alias, description, bound variable, choices, default, minimum, category,
  mutual-exclusion group) and validation actions (`gdalalg_raster_info.cpp`, the
  constructor, about 90 lines for 20 arguments).
- `GDALAlgorithmRegistry::Register<MyAlgorithm>()` stores the name, aliases and a factory
  (`gdalalgorithm_cpp.h:2361-2371`). A group registers its members one line each:
  `gdalalg_raster.cpp` has 45 `RegisterSubAlgorithm<…>()` lines.
- The base class derives `ParseCommandLineArguments`, `GetUsageForCLI` and
  `GetUsageAsJSON` from the declared arguments (`gdalalgorithm_cpp.h:2646-2699`).
- The SWIG binding is generic: one `Algorithm` wrapper exposes `ParseCommandLineArguments`
  and `Run` for every algorithm (`swig/include/Algorithm.i:367-401`); no per-algorithm
  binding code.

**Results, with their conditions.** Wiring cost of one algorithm, read from the code: one
registration line plus the class. No memory or cost declaration exists.

**Limits.** Arguments are declared imperatively in a constructor, not as data; the C++
class holds both the declaration and the run.

**Takeaways for Everygraph.**
- Confirms the shape of A1 with code: declare parameters once beside the operation; derive
  CLI parsing, help and a machine-readable usage from that declaration; keep bindings
  generic over operations. Everygraph writes each operation's options in 4 places (r12
  T9) and names each operation in 8 files (synthesis § 3.1 fact 2).
- What GDAL lacks and we need: a memory and cost declaration in the same entry (T7).
- Where: A1, A2; m6-01, m8-12. Cost: medium. Test: add one operation by touching its
  kernel module and one registration line; CLI help and Python list it.

**Safe claims and do-not-claim.** Safe: "GDAL derives CLI parsing, usage text and JSON
usage from arguments declared once per algorithm, and registers each algorithm with one
line." Do not claim GDAL generates Python signatures per algorithm: its binding is
generic.

**Citation leads.** RFC 104; clap's derive API as the Rust counterpart (r12).

**Decision proposed.** adopt as evidence for A1.
