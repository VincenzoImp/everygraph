---
id: gdal-2026-cli
title: "GDAL's unified command line (`gdal raster info`, `gdal vector convert`, pipelines): RFC 104 and documentation"
authors: Even Rouault and GDAL contributors
year: 2026
venue: software documentation (GDAL 3.11 and later; RFC 104)
fulltext: https://gdal.org/en/latest/development/rfc/rfc104_gdal_cli.html ; https://gdal.org/en/latest/programs/index.html ; https://gdal.org/en/latest/programs/gdal_syntax.html
read: secondary
read_parts: [RFC 104 motivation and design (WebFetch summary with quotes); programs index; syntax page]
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

**Results, with their conditions.** Not applicable.

**Limits.** Read through fetched summaries of three pages; the pipeline syntax page was
not read.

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
- `--json-usage` style output would let the desktop shell (m9-06) and notebook
  widgets build forms without duplicating option lists.

**Safe claims and do-not-claim.** Safe: "GDAL 3.11 added a unified `gdal` command backed
by one algorithm registry, keeping the legacy tools". Do not claim users prefer it; no
study.

**Citation leads.** GDAL CLI migration guide; the 2025 "GDAL Command Line Interface
Modernization" webinar.

**Decision proposed.** experiment (one operation table driving CLI and Python), via r11.
