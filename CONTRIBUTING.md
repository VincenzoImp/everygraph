# Contributing to Everygraph

Issues and pull requests are welcome. In short:

1. Before larger work, find the issue for it or open one. The planned work is a set of
   issue files under `plan/issues/`, published as GitHub issues.
2. One pull request per issue. Run the checks below before you push.

What the project asks of every change:

- **Exact results inside the memory budget, on every graph and every machine.** No
  default or constant rests on a few graphs or on one host ("Clean code and honest
  numbers").
- **The simplest code that serves a needed feature.** Nothing unused, nothing duplicated,
  no old path left beside its replacement. A large refactor or a rename is welcome when
  the result is clearer.
- **Production practice first, papers second,** as the source of a design.
- **Few strong tests,** on small graphs of several families: property, oracle and
  metamorphic tests rather than many hand-written cases.
- **Only the present.** Code comments and documents describe what is; git history is the
  archive.

This file holds the coding rules of the Rust workspace and describes CI. How work is
planned, reviewed and merged is in [CLAUDE.md](CLAUDE.md); why the engine is shaped this
way is in [docs/DESIGN.md](docs/DESIGN.md). Licensing, review, the code of
conduct and the security policy are in the last section, "Licensing and review".

## Checks

Every pull request passes `tools/gate.sh` on current stable Rust. It is the one list of
the local checks, and each step names the CI job it runs (see "CI" below):

```sh
tools/gate.sh fast            # fmt, the lint job, the Windows-target clippy, the nested crates
tools/gate.sh full            # every Linux x86_64 check of ci-ok and of docs.yml
tools/gate.sh full --miri     # and the Miri and ThreadSanitizer runs, on the pinned nightly
tools/gate.sh full --oracle   # and the correctness oracle
tools/gate.sh list            # each step: its tier, its CI job, its command
```

Run `fast` before every push (`git config core.hooksPath tools/hooks` makes the `pre-push`
hook run it) and `full` once before the pull request opens, under a hard memory limit:
`systemd-run --user --scope -p MemoryMax=16G -p MemorySwapMax=0 tools/gate.sh full`.
`tools/check_gate_coverage.py`, a step of `full`, fails when a Linux job of `ci-ok` has no
step in the gate. GitHub alone runs macOS, Windows, Linux aarch64 and the no-OOM nightly
sizes. Offline, `cargo deny check bans licenses sources` skips the advisories.

The four clippy runs of the core are not redundant: the core is linted once for each
configuration its code can be compiled under (with and without `parallel`, 64-bit and
32-bit). The i686 runs also do what `cargo check --target i686-unknown-linux-gnu` would.
The native i686 tests need the 32-bit C runtime (`gcc-multilib` on Debian and Ubuntu);
without it the gate lists them as skipped, and the Miri run on i686 (`--miri`) is the
local substitute. The MSRV tests (`cargo +1.100`) run only while 1.100 is not the
current stable.

Miri is the way to *run* tests with a 32-bit `usize` on a machine without the 32-bit C
runtime, and the required check for any module that contains `unsafe`. It runs only the
tests that reach `unsafe` code ("`unsafe`" below): the other tests of the codec's
crate and of the kernels are safe code, which the native runs check. The adjacency
codec's tests run on the scalar decoder, then on the SSSE3 one (compiled in, so that
run-time detection finds it under Miri), on a sample (`cfg!(miri)`): the full corpus takes
about 15 minutes there. The core's runs skip the tests named `*full_size` (the numerics
golden vectors and the exact sum over chunks of 65,536), which take minutes under Miri;
the native test runs on every target cover them.

The runs on rayon's thread pool need `-Zmiri-tree-borrows -Zmiri-ignore-leaks` because of
rayon's dependencies, not because of this code: `crossbeam-epoch` keeps an intrusive list
that Miri's default aliasing model (Stacked Borrows) rejects, and rayon's global pool is
still alive when the test process ends. The other runs check our own code under the
default, stricter settings.

The gate and CI run Miri on the nightly named in `tools/nightly-toolchain` (with the
`miri` and `rust-src` components), not on whatever `nightly` is today, so that a Miri
regression upstream does not turn every run red. Moving the pin is a pull
request of its own.

### Fuzzing

Code that parses bytes has a fuzz target (CLAUDE.md § 6, issue #191), in a `fuzz/`
package of its crate that is not part of the workspace: `everygraph-format` has
`adjacency`, `container`, `columns`, `hierarchy` and `egmap` (the map file of
`everygraph-map`), `everygraph-ingest` has `text`. A target is a module of the package's
`src/`, with its libFuzzer binary in `fuzz_targets/`; each target's corpus is committed
under `fuzz/corpus/TARGET`. With `cargo-fuzz` and the pinned nightly:

```sh
tools/fuzz.sh replay                 # every corpus, once: what every CI run runs
tools/fuzz.sh run container 300      # fuzz one target for 300 seconds
tools/fuzz.sh merge container        # then keep only the new inputs that add coverage
tools/fuzz.sh compare                # every corpus in a release and a checked build
```

Every run refuses one allocation above 64 MiB, so that a size an input declares (a zstd
window) cannot become memory, and an input that runs for more than 10 seconds. Around
every target, `tools/fuzz-harness` checks two more bounds on each input: the units of
work the target counts (values decoded, lines read) and the heap bytes held (counted
by a global allocator) stay under `a × input length + b`, with `a` and
`b` set per target from its format. It also digests what the target saw: `tools/fuzz.sh
compare` replays each corpus in a release build, which has no overflow checks, and in a
build that has them, and requires the same digest for every input. Each package's
`examples/replay.rs` runs a corpus outside libFuzzer on any toolchain; Miri runs the
`adjacency` corpus through it (`tools/fuzz.sh miri adjacency`), and
`tools/check_fuzz_readers.py` gives the files the `container` and `egmap` corpora reach
to the Rust and the Python readers, which must agree. A build with `--cfg
everygraph_canary` plants an off-by-one in the adjacency encoder; `tools/fuzz.sh canary
SECONDS` must find it from an empty corpus. A crash leaves its input under
`fuzz/artifacts/TARGET`; the fix commits it to the corpus, so that the replay keeps it
fixed. Code that writes
has a fault-injection sweep: `everygraph_io::faults` (feature `faults`) fails the k-th
operation of any source or sink, and a test runs the work for every k
(`crates/everygraph-format/tests/faults.rs`).

### Mutation testing

cargo-mutants changes the code one small step at a time (a `+` becomes a `-`, a function
returns a default) and runs the tests: a mutant that no test fails on is a test gap. It is
pinned to version 27.1.0 (`cargo install cargo-mutants --version 27.1.0 --locked`), with
cargo-nextest as the test runner. `.cargo/mutants.toml` holds the options every run
shares; `tools/mutants.sh` runs what CI runs:

```sh
tools/mutants.sh diff origin/dev      # the product-code diff of your branch, and its mutant count
tools/mutants.sh pr 0/1                # test those mutants (k/n: one shard of n)
tools/mutants.sh crate everygraph-format  # every mutant of a crate: the milestone audit
tools/mutants.sh report                # the last run as Markdown
```

Run them under a hard memory limit, like the tests. The results are in
`target/mutants/mutants.out/` (`missed.txt`, `caught.txt`, a log per mutant).

**A mutation score is never presented as a correctness argument.** It measures how
strongly the tests react to small changes. Most real faults are coupled to some mutant,
but about one in six is coupled to none, mostly changed algorithms and numerical overflow
or NaN (Just et al., FSE'14; `docs/research/sota-testing.md`, challenge 8). Those are the
kernel bugs that the oracle and its metamorphic relations exist to catch.

What is mutated:

- **Nightly** (`mutants.yml`), the lines `dev` changed since the last nightly run in
  the product code of `tools/mutants.sh` (`everygraph-kernels`, `-engine`, `-format`,
  `-ingest`, `-community`, `-query`, and the core's `memory` module). Diff-only mutants
  keep a run to the changed code, most of them useful (Petrović et al., TSE'21).
- **At each milestone cleanup**, every mutant of each product crate (CLAUDE.md § 6), on
  the lab machine or with `gh workflow run mutants.yml -f package=CRATE -f shards=16`.
  The cleanup report lists the missed mutants per crate, each killed by a new test or
  explained. A whole run is thousands of mutants, too many for a nightly job in the
  shared queue.
- **Capacity arithmetic is kept.** cargo-mutants skips the arguments of `with_capacity`
  by default, as Google treats capacity arithmetic as arid. Here a wrong capacity breaks
  the memory promise, so `skip_calls_defaults = false`. Only a test that compares the
  budget's ledger with what a counting allocator saw can kill them: the format's
  `tests/heap.rs` and ingest's `tests/heap_peak.rs` hold such tests for every sizing
  rule of these crates, since a mutant of a crate does not run the no-OOM suite of
  `everygraph-memtest`. A survivor that only makes a reservation larger, or a plan more
  careful, is explained as such in the audit; one that makes a reservation smaller than
  what it covers is a test gap.
- **Arid code is not mutated**: `Display` and `Debug` implementations (message text) and
  the build's progress output (`exclude_re` in `.cargo/mutants.toml`). Add a pattern
  there, with its reason, rather than `#[mutants::skip]` in product code.
- Each mutant runs only the tests of its own crate, so the oracle's seeded-bug suite
  (about 90 s) never runs per mutant. nextest does not run doc tests: a mutant that only a
  doc test would catch is reported as missed.

## CI

GitHub Actions, the workflows under `.github/workflows/`, on GitHub-hosted runners only.
A pull request gets no hosted run (one branch alone: `gh workflow run ci.yml --ref <branch>`).
The workflows follow these rules:

1. One cheap gate, `lint` (at most 3 minutes), that every other job needs, the other
   platforms included.
2. One job per concern. Its name says the concern in a few words. A rerun repeats only
   that job.
3. Build once (`cargo nextest archive`, in two halves), test in partitions
   (`--partition hash:k/2`), and the tests of a minute or more in a job of their own.
4. Time limits come from measurement: the 99th percentile × 1.5, rounded up, and at
   least 10 minutes until the job has 20 measured runs. A job that reaches its limit is
   a defect to fix.
5. Tiers. A push to `dev` runs every job; nightly adds the exhaustive checks.
6. A test runs where its property can differ. Platform-neutral computation runs on Linux
   only. Miri runs only the tests that reach `unsafe` code ("`unsafe`" below).
7. Steps that use the network are separate steps, retried once.
8. A flaky test is quarantined: a nextest filter and an open issue, and it runs nightly.
   It is never retried silently.
9. Nothing but Rust build output goes under `target/`.
10. One aggregate job, `ci-ok`.

Each workflow says in its header comment when it runs and what its jobs do; each job's
`name:` says its concern. `tools/gate.sh list` names the CI job of each local step.

**A failed scheduled run opens an issue.** The workflows that run on a schedule or by
hand (`ci.yml`, `fuzz.yml`, `matrix.yml`, `determinism.yml`, `mutants.yml`) end with a
job `issue`, which runs only when another job of the run failed and the run was
scheduled, started by hand on `dev`, or (`ci.yml`) a push (never on a pull request or a
branch). It calls `.github/actions/report-failure`: for each failed job, the open issue
titled "WORKFLOW: JOB failed" gets a comment with the run, the commit and the failing
input; when none is open, a new one is opened with the same. The failing input is the
commits since `main` and the failed no-OOM records (`ci.yml`), the inputs that crashed
(`fuzz.yml`), the missed mutants (`mutants.yml`), or the matrix cells broken outside the
known list (`matrix.yml`). Close the issue with the fix; the next failure opens a new
one. Only the `issue` job gets `issues: write`.

Every run of `ci.yml` runs every job: a merged commit gets every job in the first run that
starts after it. A nightly run of a commit whose push run passed runs only lint (new advisories, a new
stable toolchain). Every job waits for lint to pass: a lint error fails one cheap job, not
every job of every platform.

The caches (`Swatinem/rust-cache`, sccache's entries in the GitHub Actions cache
(`SCCACHE_GHA_RW_MODE`), and `astral-sh/setup-uv`'s cache of the oracle's Python
packages) are written by runs on `dev` and read by every branch. Third-party actions
are pinned to a commit, with the version in a comment; workflows get `contents: read` and nothing
else (the lint job and the mutants plan read Actions runs; each `issue` job reads
Actions runs and writes issues; the docs check reads issues; the fuzz `corpus` job
pushes its branch).

**A push to a pull request starts only `docs.yml`.** Run `tools/gate.sh`
locally ("Checks") before you push.

What the checks of the checks in `tools/gate.sh` are for:

- **`tools/check_portability_canary.py`** breaks the portability rule on purpose. Each
  file under `tools/canary/portability/` is a probe (direct `std::fs`, file access
  through `Path`, clock reads, a DNS lookup, a thread, an inner `allow`, a
  `cfg(not(clippy))` block, a platform `cfg`, `std::os`, an I/O dependency); the
  script adds it to a scratch copy of the core under `target/portability-canary/`,
  runs the check the probe names, and fails unless that check fails with the message
  the probe expects. A check that has quietly stopped checking — `clippy.toml` moved,
  a list entry deleted, an allow-list widened — is caught this way. A new way around the
  rule gets a probe in the pull request that closes it. The probes under
  `tools/canary/allocation/` do the same for the allocation rule (below) in each kernel
  crate.
- **`tools/check_wasm_toy.py`** runs a toy kernel (degrees of a generated graph,
  through `ByteSource`, `NodeId` and `par`; `tools/wasm-toy/`) and the edge-map
  framework's kernels (PageRank, the proof WCC, BFS over the raw and the compressed source)
  natively with rayon and as wasm32 in Node, and compares the hashes. The determinism
  CI (m3-11) replaces it.
- **`tools/check_wasm_codec.py`** applies the wasm toy's pattern to the adjacency codec:
  the `simd128` decoder in Node must agree with the scalar one.
- **`tools/check_container_python.py`** has `everygraph-io`'s example `container_sample`
  write a container. `tools/eg_container.py`, a reader in Python written from
  `docs/spec/eg-container.md` alone, must then agree with the Rust reader, on the sample
  and on files patched to exercise the reading rules (fallback past a damaged or
  rule-breaking table, the tie between header blocks, required features of the older
  block). It must also verify the hashes and report a damaged section.
- **`tools/check_columns_python.py`** has the example `columns_sample` write property
  columns of every type (`docs/spec/eg-columns.md`). pyarrow, on a slice of a memory map
  of the file, must read the values given to the writer, with every buffer in the map at
  a multiple of 4096 where the layout section says; the statistics must equal those it
  recomputes exactly (`fractions.Fraction`); Polars must read the same values; and the
  sections pinned by the golden test of `crates/everygraph-format/tests/columns.rs` must
  be among those read. Then the same reading of every column of three graphs built by
  `everygraph ingest --weight --time` (one per `duplicates` option), which must also
  agree with the input as the script reads it. `--big` runs the 2^27-row check of the
  research decision B17
  (about 3 GB of memory, two minutes).
- **`tools/check_tsan.py`** runs the core's tests with default features (rayon) under
  ThreadSanitizer on the pinned nightly (`-Zsanitizer=thread -Zbuild-std`), and then
  `tools/canary/tsan/`, a toy kernel on `par` with a deliberate data race, which must be
  reported. Parallel kernels join it by having tests in their crate; the script then
  needs their package added next to the core's.

Not in CI yet: the threaded wasm32 build (issue #108, which describes the job).

## Clean code and honest numbers

These rules hold for every pull request. Existing code has no exemption: milestone F0
reworks what does not meet them.

**Lints.** Lint levels live only in `[workspace.lints]` of the root `Cargo.toml`, each
with its reason, and every crate has `[lints] workspace = true`. A crate lowers a level
at its root only with the reason beside it (the binaries allow printing). `dead_code`
and the other unused-code warnings are errors under `-D warnings`. Every `allow` names
its reason in a comment beside it.

**Nothing unused, nothing duplicated.** A pull request leaves behind:

- no unused dependency: `cargo machete` reports nothing for the product crates (run it
  yourself; CI does not run it yet, `f0-11-close`);
- no public item whose only caller is a test: make it private or delete it;
- no second copy of a helper that exists elsewhere in the workspace: move it to the
  crate both callers depend on;
- no old implementation beside the one that replaces it;
- no branch, scratch directory or prototype left behind once the product has the
  feature.

There is no line limit. The question in every review, and in the simplification pass
that ends each milestone (CLAUDE.md § 6), is whether each piece serves a needed feature
in its simplest form: can the module be smaller, with fewer types or fewer variants,
without losing a feature a user needs?

**Tests.** A test earns its place by the faults it would catch. Prefer a property, an
oracle comparison or a metamorphic relation to a list of hand-written cases, and run it
on small graphs of several families (a path, a star, a grid, a random and a skewed graph,
with duplicates, self-loops and isolated nodes), not on one. A test that no mutant can
make fail is rewritten or removed ("Mutation testing"). Tests of public behaviour go in
the crate's `tests/` directory; a source file holds only a short `#[cfg(test)] mod tests`
for private helpers; shared test helpers live once.

**Graphs by purpose.** Tiny generated graphs in CI. Medium real graphs of different
families for an A/B during development. A large graph only when the question is about
scale.

**Performance changes: the paired-round gate.** A claim that a change is faster or
slower comes from A and B run in paired, interleaved rounds inside one harness run,
with one of three verdicts: faster, slower, or no detectable change
(`run --interleave --compare-by`, bench/README.md "The regression gate"; `gate.yml` on
pushes to `dev`). Never compare against a stored number from another day.
`CLAUDE.md` § 3 says which numbers are official and which exploratory.

**The validation-matrix rule.** No default, constant or threshold rests on a few graphs
or on one machine (ADR 0030). A fixed constant (a segment, block, window or grain size)
is accepted only where the result is flat across the validation matrix
(`bench/matrix.toml`, run by `tools/matrix.py`, `bench/README.md` "The validation
matrix": graph families, sizes, budgets, and machine shapes from this host restricted to
the free GitHub runners on Linux, macOS and Windows).
Otherwise the value comes from counts of the graph and the operation, from rates
measured during the run, or from the user's budget. The pull request names the
matrix run that supports it, with its calibration and validation subsets.

**No numeric bars.** Acceptance is the guarantees — no out-of-memory, the same bits
across threads, platforms, budgets and storage tiers, a refusal that names the
smallest budget that works — plus a recorded like-for-like comparison with the best
known implementation. A gap is recorded with its cause and an issue; it is not a failed
target, and no criterion is written as "within N×" or "under N seconds".

## Crates

What each crate owns is in its crate docs (`src/lib.rs`; `src/main.rs` of
`everygraph-cli`). `everygraph-io` is the one crate for OS I/O.

The oracle's reference implementations are Python (NetworkX, python-igraph, scipy) in
`oracle/`, a `uv` project with a lock file. Python lives there and nowhere else: no engine
crate may depend on it. `oracle/run-ci.sh` is the oracle's part of the checks below.

A crate that has no content yet has no dependencies either. When a crate starts to use
the core it adds the dependency with `default-features = false`: a library does not
decide whether threads exist. The artifacts that ship with threads (the `everygraph`
command, the Python extension, the threaded browser build) enable
`everygraph-core/parallel`; Cargo's feature unification then turns it on for everything
they link. `parallel` is a default feature of the core, so that someone who depends on
`everygraph-core` alone gets threads without asking.

**Adding an algorithm** is its kernel and one declaration (ADR 0032): an
`everygraph_kernels::operation::Entry` in a file beside the kernel (`pagerank/entry.rs`
is one) with its parameters, result columns, capability sheet, counted work and run, and
one line in its crate's `operations()`. `everygraph-engine` collects the lists; it
dispatches, plans and keeps results through the entries, and the determinism grid and the
planner's bound checks pick the entry up. A new entry lands `experimental`. Python makes
a `Graph` method of it at import (`everygraph/_operations.py`); run
`tools/python_stubs.py` to write its stub, which CI checks. The command line makes a
subcommand of `run` and `explain` of it, with its options, help and JSON usage
(`everygraph-cli/src/operations.rs`).

For wasm32, CI builds the core, `everygraph-ingest` and the empty
`everygraph-wasm` for wasm32, and builds and lints `everygraph-format`, `everygraph-kernels`,
`everygraph-engine`, `everygraph-community`, `everygraph-map` and `everygraph-query` for it.

## The portability rule

`everygraph-core` does not open files, map memory, start threads, read the clock or the
environment, or call the operating system (DESIGN D2; the browser experiment in
FINDINGS § G). Code above it reaches bytes through `ByteSource` and threads through
`everygraph_core::par`.

No single tool can check that rule, so it is checked in pieces. Each piece covers what
is written next to it and nothing more:

| What is checked | By | What it does not cover |
|---|---|---|
| Named items of `std` that reach the file system (`std::fs`, the querying methods of `Path`), threads, the clock (`now` and `elapsed`), the environment, the process, the network (sockets, name resolution) and the standard streams (including `println!` and friends) | `crates/everygraph-core/clippy.toml`, through `disallowed_types`, `disallowed_methods` and `disallowed_macros` | An item that is not on the list. Clippy cannot disallow a module, so the list is kept by hand |
| That those lints cannot be switched off | `#![forbid(…)]` at the crate root: an inner `#[allow]` or `#[expect]`, also of a group such as `clippy::all`, is error E0453 under clippy | Removing the `forbid` line — next row |
| That the `forbid` line is present in every crate root of the core, that every entry of `clippy.toml` names something (clippy only warns about an entry it cannot resolve, and `-D warnings` does not make that an error), that code is compiled only under conditions the lint runs cover (`test`, `feature = "parallel"`, `target_pointer_width`), and that every dependency, direct or transitive, normal or build, is on an allow-list | `tools/check_core_portability.py` | Code pulled in from outside the crate directory with `include!` or `#[path]` |
| Anything under `std::os`, and dependencies that do not compile for the target | `cargo build -p everygraph-core --target wasm32-unknown-unknown --no-default-features` | Everything that compiles for wasm32 and fails when called: all of the rows above |
| System calls and foreign functions declared in the crate itself | `#![deny(unsafe_code)]` at the crate root (an `unsafe extern` block is rejected too); `tools/check_core_portability.py` checks that the line stays, that only `src/node_array/fill.rs` allows `unsafe` ("`unsafe`" below) and that no file declares or exports a foreign function | A foreign declaration the script's pattern does not match |

Two things follow from the table.

**Adding a dependency to `everygraph-core` is a portability decision.** A crate that
walks directories or starts a runtime builds for wasm32 and passes clippy and
`cargo deny`; only the allow-list in `tools/check_core_portability.py` stops it. To add
one: read what it does on a target without an OS, add it and its own dependencies to
`ALLOWED_DEPENDENCIES` in the same pull request, and say why in the description. The
same list is what keeps C and C++ out of the core (DESIGN D1): everything on it is pure
Rust. `deny.toml` adds two workspace-wide rules: rayon may be a direct dependency of
`everygraph-core` only, and memory maps come from memmap2 and only into `everygraph-io`.

**Adding a `cfg` condition to `everygraph-core` needs a lint run that compiles it.**
`#[cfg(not(clippy))]` hides code from every lint, and `#[cfg(windows)]` hides it from a
lint run on Linux. A new condition goes into `ALLOWED_CFG` together with a clippy
step of `tools/gate.sh` that selects it.

Not checked at all: **blocking**. `Mutex::lock`, `Condvar::wait`, `Barrier::wait` and a
channel's `recv` compile everywhere and can block a browser's main thread, which is not
allowed to wait. Code in the core must not block; today nothing verifies it.

The rule is enforced in full for `everygraph-core` only. Clippy reads the `clippy.toml`
nearest to the crate it checks, so the core's lists apply to no other crate.
`everygraph-format` keeps a copy of them in its own `clippy.toml` and forbids the lints
at its root; the script and the canary do not check that copy, and its dependencies are
checked only by the wasm32 builds and by review. The lists do not apply to `everygraph-io`
(see "Crates").

## The allocation rule

Every large buffer is reserved against the user's memory budget before it is allocated
(DESIGN D11; issue #31). Code that allocates takes a `Memory` handle and holds memory
through the types of `everygraph-core` that own both the buffer and its reservation:
`NodeArray` for an array of fixed length (per node, per community, per entry; one
segment on 64-bit targets, segments of at most 1 GiB on wasm32), `SegVec` for a vector
that grows (growth reserves first; segments of at most 1 GiB), `ScratchPool` for per-thread scratch (one buffer per chunk that can run at once, the
plan's thread count), and a `Reservation` kept next to anything else (a hash table) —
sized by the caller, so it is the last resort. A refusal is a typed error
(`MemoryError::Budget` carrying `InsufficientBudget { needed, available }`), never an
abort. A plan adds up the sizes first (`NodeArray::<T>::bytes_for` and `SegVec::<T>::bytes_for`, in `u64`) so that a
kernel is refused before it allocates anything.

In the kernel crates (`everygraph-kernels`, `everygraph-engine`, `everygraph-community`,
`everygraph-map`, `everygraph-query`) a `clippy.toml` disallows the ways of sizing a buffer directly —
`Vec::with_capacity`, `reserve`, `resize`, `vec![x; n]`, `HashMap::with_capacity` and
the like — and each crate root forbids the lint, so it cannot be allowed locally. The
five lists are identical; `tools/check_portability_canary.py` checks that each still
catches every entry. What no lint sees: growth through `push`, `extend`, `collect` and
`clone`. Small vectors use those; a large one is a review finding, and what catches it
is a counting global allocator in the kernel tests that asserts heap bytes ≤
`Budget::used()` plus a fixed slack (#53). `everygraph-ingest` and `everygraph-format` have
code but not yet this `clippy.toml`; the shared lint configuration (#166) adds it.

## The numerics rule

A result has the same bits on every supported platform (DESIGN D14). The rules are
R1–R15 of `docs/research/sota-numerics.md` § 4; the module docs of
`everygraph_core::math` and `everygraph_core::rng` say how to follow them. What is
checked:

| What is checked | By |
|---|---|
| No std transcendental (`sin`, `exp`, `ln`, `powf`, `powi`, … on `f64` and `f32`), no `libm::pow`, and no `rand`, `getrandom` or `fastrand` generator in a crate that produces results; use `everygraph_core::math` and `everygraph_core::rng` | The same list in the `clippy.toml` of the core, the format and the four kernel crates, and in the root `clippy.toml`, which every other crate without a `clippy.toml` of its own reads. `tools/numerics_lint.py` writes the seven copies, and its `--check` (in the lint job) fails if one differs. The canary probes every product crate. The harness has its own empty `clippy.toml`: its statistics are not results |
| No `rand` except through proptest, no `getrandom` except through `rand_core` and TLS, no `fastrand` | `deny.toml` |
| No float reduced by the edge-map framework's blocks: no `impl Reduce for` a type that holds `f32` or `f64` in a product crate; a float total goes through `ExactSum` | `tools/numerics_lint.py --check`, by a scan of the sources (the rule is in `everygraph_kernels::edge_map`, "Determinism") |
| A result does not depend on the thread count, chunking, source or repetition; the edge-map reduction and `par::map_ranges` add in their specified order | `crates/everygraph-determinism` (weighted graphs with weights over 2^-20 to 2^21; order probes, R15b), sampled on every pull request, in full in `determinism.yml` |
| The pinned functions, `sqrt`, `mul_add`, `ExactSum` and the generator give the same bits on x86-64, i686, aarch64, macOS, Windows and wasm32 | `crates/everygraph-core/tests/numerics_golden.rs` in every test run of the core, and in Node through `tools/check_wasm_toy.py` |

To change the numerics list, edit `tools/numerics_lint.py` and run it. Not checked by
any lint: `Iterator::sum` on floats (use `math::sum`), `f64::max` where signed zeros or
NaN can tie (use `total_cmp`), and float sums whose order depends on the schedule (use
`ExactSum`, or integers).

## Integers

Node ids are `u32`, edge offsets are `u64`, and `usize` is only an index into memory
(DESIGN D3). Use `NodeId` and `EdgeOffset` and their conversions; widening is infallible
and narrowing returns an error. A bare `as` that can truncate or change sign is a clippy
error (`cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss`): on wasm32 and
i686 it is a silent bug that tests on x86-64 never see. Sizes that describe data rather
than memory (file lengths, byte offsets, memory budgets) are `u64` on every target.

## `unsafe`

`unsafe` is allowed only in the modules that `python3 docs/tools/check_drift.py --unsafe`
lists: the Rust files outside `lab/` that allow `unsafe_code`. Each says in its module
comment why safe code is not enough and which Miri test reaches its `unsafe` code; the
check fails when one does not. Every other crate root forbids `unsafe_code`: each
`lib.rs`, each `main.rs`, and each file under `tests/` and `examples/`, which Cargo
compiles as crates of their own.

To add one, in a single pull request:

1. Remove `#![forbid(unsafe_code)]` from that crate's root. The workspace lint
   `unsafe_code = "deny"` still applies to the rest of the crate.
2. Put the `unsafe` code in one module with a safe public interface, and start that
   module with `#![allow(unsafe_code)]` and a module comment (`//!`) with a paragraph
   "Why safe code is not enough:", with the measurement if the reason is speed, and one
   "Miri test:" that names the command (or why none is possible).
3. Give every `unsafe` block a `// SAFETY:` comment that states the invariant it relies
   on, and one unsafe operation per block (`undocumented_unsafe_blocks` and
   `multiple_unsafe_ops_per_block` are `deny`).
4. Add tests that reach every `unsafe` block and pass under `cargo +nightly miri test`.
5. If the module is outside the core, add its Miri run to the sanitizers job of `ci.yml`.
   The pull request gets the independent review that CLAUDE.md § 4 requires for
   `unsafe` code.

Where we expect to need it next: the browser bindings (#108). The Python bindings forbid
`unsafe` in their own code; PyO3 generates the glue. The build pipeline and Leiden make
their disjoint parallel writes through the safe `par::scatter` (#189), not through the
lab's shared-memory writes. `everygraph-core` is expected to stay free of `unsafe`.

## Comments and documents

The rules for language, comments and documents are in the introduction of
[CLAUDE.md](CLAUDE.md).

## Rust version

The minimum supported Rust version is **1.100**, recorded as `rust-version` in the
workspace manifest. 1.100 stabilizes `std::alloc::Allocator` and `Vec::new_in` (release
notes of 1.100.0, "Stabilize custom allocators"): the memory accountant's page backend
(#167) gives `SegVec` segments an allocator, and the core cannot implement a container of
its own over foreign memory without `unsafe`. `Vec::try_with_capacity_in` is not stable in
1.100; code uses `Vec::new_in` and `try_reserve_exact`. Everything builds on stable. The
one planned exception is the threaded browser build (#108), which needs a nightly
toolchain pinned by that build's own script, not by a `rust-toolchain.toml` at the root,
which would move the whole workspace to nightly.

Raising the minimum is done in its own pull request, which says what needs the newer
release. Lints are run with current stable only: an older clippy is not expected to pass.

## Builds

The release profile uses fat LTO and one codegen unit. Nothing in the repository sets
`target-cpu=native`: a shipped binary must run on the user's CPU, so code that wants
AVX2 or NEON detects it at run time. The lab prototypes under `lab/` are excluded from
the workspace and keep their own flags.

The `dev` profile, which tests use, has `opt-level = 1` and line tables only (no debug
information for dependencies). So run tests without `--release`: the whole workspace
suite takes about a quarter of the CPU time it took at opt-level 0, and a rebuild after a
change does not repeat the link-time optimization. Use `--release` for measurements only.
Benchmark numbers come from the release profile: without LTO, PageRank took 1.6× the
CPU time (exploratory, interleaved, 2026-11-26), so a lighter profile would mislead.

## Dependencies and licences

Everygraph is licensed `Apache-2.0 OR MIT` (DESIGN D23). Every source file starts with
`// SPDX-License-Identifier: Apache-2.0 OR MIT`. `deny.toml` lists the licences a
dependency may carry (dev-dependencies included: `include-dev`); adding one to the list is a licensing decision, not a build fix.

`Cargo.lock` is committed, and it is what the checks run against: continuous integration
passes `--locked`, so a manifest change without the matching lock change fails. Updating
dependencies (`cargo update`) is a pull request of its own. The resolver is aware of
`rust-version`, so an update does not select a release that needs a newer Rust than the
minimum.

The core takes no C or C++ dependency (DESIGN D1); the dependency allow-list described
under "The portability rule" is what checks it. For the other crates nothing checks it
yet.

### What dependencies do at build time

A build script or a procedural macro runs on the builder's machine, with the builder's
rights. This scan of `Cargo.lock` (all features, all targets; `cargo metadata`, then a read
of each `build.rs` and macro crate) lists every crate that has one, and what it does.
**No build script or macro uses the network.** None writes outside its `OUT_DIR`, except
blake3 on Windows targets (below). A pull request that adds a crate with a build script
or a macro, or a `cargo update` that changes what one of them does, adds or updates its
row here.

"Shipped" means that the command line or the Python wheel builds the crate on Linux
x86_64. The other crates are built only for tests, the harness, another target or another
host.

| What it does | Crates |
|---|---|
| Reads `CARGO_CFG_*` and other variables Cargo sets, and prints `cargo:` lines (cfg flags, link search paths). Nothing else | shipped: ahash, crossbeam-deque, crossbeam-epoch, crossbeam-utils, flatbuffers, getrandom 0.4, libm, num-traits, pyo3, pyo3-macros-backend, rayon-core, serde_json; other: generic-array, jsonschema-value, parking_lot_core, portable-atomic, rustls, tiny-keccak, wasm-bindgen, the eight `windows_*` import-library crates |
| Runs `$RUSTC --version` (through `$RUSTC_WRAPPER` if set) to choose cfg flags | shipped: libc, paste, quote, zerocopy (which also reads its own `Cargo.toml`), zmij; other: crc32fast, getrandom 0.3, httparse |
| Compiles a probe file with `$RUSTC` into `OUT_DIR` to choose cfg flags | shipped: proc-macro2, rustix |
| Writes generated Rust into `OUT_DIR` from the compiler version or its own data | shipped: serde_core and target-lexicon (and `$RUSTC --version`), snap (its tag and CRC tables); other: crunchy (unrolling macros), ref-cast and serde (and `$RUSTC --version`), rustversion (the compiler version, read by its macro), unicode-general-category (tables) |
| Runs the Python interpreter (`PYO3_PYTHON`, or the one on `PATH`, unless maturin passes `PYO3_CONFIG_FILE`) to learn its version and ABI | shipped: pyo3-ffi, through pyo3-build-config |
| Runs the C compiler | shipped: blake3, whose `pure` feature (all our uses) builds no C: on x86 it only asks the compiler whether it supports AVX-512; on Windows targets it deletes `.asm` files that clang-cl leaves in its own directory. Other: ring (C and assembly, for the TLS of the harness's downloads), iana-time-zone-haiku (C++, on Haiku only) |
| Runs other programs | other: libc (`freebsd-version` on FreeBSD hosts, `emcc -dumpversion` for Emscripten), wasm-bindgen-shared (`git rev-parse HEAD` in its own directory, which fails outside a git checkout; it also hashes two of its source files) |
| Links a prebuilt static library from its package | other: wit-bindgen (`libwit_bindgen_cabi.a`, on wasm32 only) |
| Procedural macro that only transforms tokens | shipped: clap_derive, paste, pyo3-macros, seq-macro, zerocopy-derive; other: ref-cast-impl, serde_derive, strum_macros, wasm-bindgen-macro, windows-implement, windows-interface |
| Procedural macro with an outside input | rustversion (the compiler version, from its build script); const-random-macro, which draws OS randomness at build time for ahash on wasm32 only, so a wasm32 build of the Python package's Arrow export is not reproducible (`deny.toml`) |

The release binaries are checked for reproducible builds by `tools/check_reproducible.sh`:
two clean builds of the command line and of the wheel, at the same path, must give the
same bytes (workflow `reproducible.yml`, which the release runs before it publishes).

## Licensing and review

### Under which licence a contribution comes in

Inbound equals outbound: you license your contribution under the same terms the project
uses for that kind of file, and you keep your copyright. There is no contributor licence
agreement.

- Code — source, scripts, build files, workflows, code samples anywhere — is
  `Apache-2.0 OR MIT`: everyone who receives it may choose either licence. Your
  contribution must therefore be offered under both. Apache-2.0 adds an explicit patent
  licence from each contributor for their contribution (its section 3); MIT is shorter
  and compatible with GPL-2.0. Section 5 of Apache-2.0 says the same about inbound terms.
- Documentation and format specifications (`docs/`, `design/`, and Markdown outside
  `crates/` and `lab/`) are CC BY 4.0. [LICENSE-DOCS](LICENSE-DOCS) says exactly which
  paths it covers; code inside those files stays `Apache-2.0 OR MIT`.
- Code written by someone else is accepted only under a licence that `deny.toml` allows,
  with its copyright notice kept and an entry in
  [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Say in the pull request where it
  came from. Copyleft code is not accepted.

### AI-assisted contributions

Welcome, on the same terms as any other. The person who submits the pull request is its
author for every purpose here: they have read and understood the change, they answer for
it in review, and they confirm that the output does not reproduce code under a licence
the project cannot accept. Say in the pull request which tools were used. (The project itself is developed
by AI agents under [CLAUDE.md](CLAUDE.md); [GOVERNANCE.md](GOVERNANCE.md) explains who
is responsible for that work.)

### Review

Every change of code or of a specification reaches `dev` through a pull request that
follows `.github/pull_request_template.md` and passes the checks under "Checks". How a
pull request is scoped, reviewed and merged is in [CLAUDE.md](CLAUDE.md) § 2 and § 4.
Pull requests are merged by squash. A rework pull request holds no optimization. Its
author runs the per-list A/B on a low-degree graph (a road graph) before review. Who
decides, and how that changes as more people join, is in [GOVERNANCE.md](GOVERNANCE.md).
Behaviour in the project follows the [code of conduct](CODE_OF_CONDUCT.md); security
problems are reported privately as described in [SECURITY.md](SECURITY.md).

### What the project commits to

- The format specifications are public and versioned: every format the engine writes
  is specified in this repository under CC BY 4.0, with a version in the format itself.
- No feature is held back for a paid edition.
- No telemetry: the software does not send anything anywhere unless the user asks it to.
