---
id: gdal-2026-cli
title: "GDAL's unified command line (`gdal raster info`, `gdal vector convert`, pipelines): RFC 104 and documentation"
authors: Even Rouault and GDAL contributors
year: 2026
venue: software documentation (GDAL 3.11 and later; RFC 104)
fulltext: https://gdal.org/en/latest/development/rfc/rfc104_gdal_cli.html ; https://gdal.org/en/latest/programs/index.html ; https://gdal.org/en/latest/programs/gdal_syntax.html
read: full
read_parts: [RFC 104 full reStructuredText source (OSGeo/gdal master, doc/source/development/rfc/rfc104_gdal_cli.rst, local /home/tux/graphlab/scratch/r12/dl2/), read 2026-11-30: summary, motivation, CLI specification, implementation details (GDALAlgorithm, GDALAlgorithmArg, registry, C API, SWIG), scope, compatibility, testing; the per-command examples skimmed; programs index and syntax page through WebFetch summaries]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software documentation)
cites: []
cited_by: [clig-2026]
---
**Problem and contract.** GDAL's legacy tools (`gdalinfo`, `ogr2ogr`, `gdal_translate`…)
grew "inconsistent naming of utilities (underscore or not?), options and input/output
parameter" (RFC 104). GDAL 3.11 adds one front end, `gdal`, "provisionally" until frozen
in a later major release; the legacy tools stay.

**How it works.** `gdal <group> [<subgroup>] <action> [options] [positionals]`:
noun then verb (`gdal raster info`, `gdal vector convert`), plus top-level shortcuts
(`gdal info`, `gdal convert`). Reserved switches keep one meaning everywhere (`-i/--input`,
`-o/--output`, `--overwrite`, `-f/--of`, `--co`). `--progress` shows a bar. Pipelines chain
steps with `!` (`gdal vector pipeline read … ! reproject … ! write …`). `--json-usage`
prints a command's usage as JSON "for applications that generate graphical interfaces".
`--layer=?` lists possible values in any shell. Underneath, every command is a
`GDALAlgorithm` in a `GDALAlgorithmRegistry`; the C API and the SWIG (Python) bindings
map the same classes, and plugins can extend the registry (RFC 104).

**What the full RFC adds.** The motivation cites the GDAL user survey of Oct-Nov 2024:
"a significant proportion" of users use the CLI "and they suffer from inconsistencies"
(the survey itself is not in the RFC). `GDALAlgorithmArg` holds, per argument: long
name, one-letter short name, description, advertised aliases and **hidden aliases** for
old spellings and common typos ("srs" vs "crs"), a type, a help category (Common, Basic,
Advanced, Esoteric), a mutual-exclusion group, min and max counts, choices, a default,
and validation callbacks. `ValidateArguments()` runs both on CLI parsing and on
programmatic use, so the CLI and the API share one set of checks. `Run(progress, data)`
takes one progress callback for every front end. The C API exposes all of this,
including `GDALAlgorithmGetUsageAsJSON`; SWIG maps it to Python, and most tests run
through Python. The `gdal` binary is a ~50-line launcher. Cost signal: the first
candidate implementation was "already 10,000 new lines of code"; the author wrote the
parser by hand because extending argparser was harder. New commands were released as
experimental first, "before stabilizing command and option names".

**Results, with their conditions.** Not applicable.

**Limits.** The RFC is a design document; adoption and user effect are not measured.
The pipeline syntax page was not read.

**Takeaways for Everygraph.**
- GDAL's redesign is the strongest outside evidence for the approved shape of the
  Everygraph command (`cli.md` Choice 5: one command, subcommands, consistent options).
  GDAL chose noun-verb, Everygraph verb-noun (`run pagerank`); clig.dev accepts either if
  consistent. No change.
- **One registry for CLI, API and help.** GDAL derives the command line, the bindings
  and a JSON usage description from one algorithm registry. Everygraph writes each
  operation's names and options in the api-sketch, the `clap` structs, the Python
  wrappers and the planner separately. A single operation table (name, parameters with
  types and defaults, CLI spelling, cost declaration) from which `clap` arguments,
  Python signatures, `--help`, completions and a `--json-usage`-like description are
  generated is the extension point r11 asks about ("capability sheet the planner can
  read"). Where: r11 architecture note; m8-12; m6-01. Cost: medium, risk of a code
  generator. Test: adding one algorithm touches one file plus its kernel.
- The full read adds three concrete parts for T9: one validation function shared by the
  CLI and the API (Everygraph checks options in clap and again in Python); hidden aliases
  for renamed options (the cheap way to keep the CLI stable while names change before
  1.0); and the cost: GDAL's registry took about 10,000 lines at first. For Everygraph
  the table can be much smaller (one Rust `const` table of operations), but T9 stays
  "medium" and needs the duplication count of synthesis § 6 first.
- `--json-usage` style output would let the desktop shell (m9-06) and notebook
  widgets build forms without duplicating option lists.

**Safe claims and do-not-claim.** Safe: "GDAL 3.11 added a unified `gdal` command backed
by one algorithm registry, keeping the legacy tools". Do not claim users prefer it; no
study.

**Citation leads.** GDAL CLI migration guide; the 2025 "GDAL Command Line Interface
Modernization" webinar.

**Decision proposed.** experiment (one operation table driving CLI and Python), via r11.
