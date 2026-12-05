# Contributing to Everygraph

Issues and pull requests are welcome. In short:

1. Before larger work, find the issue for it or open one. The planned work is a set of
   issue files under `plan/issues/`, published as GitHub issues.
2. One pull request per issue. Run the checks below before you push.
3. Sign off every commit (`git commit -s`); see "Sign-off".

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
way is in [docs/DESIGN.md](docs/DESIGN.md). Licensing, sign-off, review, the code of
conduct and the security policy are in the last section, "Licensing, sign-off and
review".

## Checks

Every pull request passes these on current stable Rust. Continuous integration runs
all of them (see "CI" below); run them yourself before pushing, because a red run costs
a place in the shared queue and a round trip.

```sh
tools/check_fmt.sh                          # rustfmt: the workspace and the crates outside it
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p everygraph-core --no-default-features --all-targets -- -D warnings
cargo clippy -p everygraph-core --target i686-unknown-linux-gnu --all-targets -- -D warnings
cargo clippy -p everygraph-core --target i686-unknown-linux-gnu --no-default-features --all-targets -- -D warnings
python3 tools/check_core_portability.py
python3 tools/numerics_lint.py --check
cargo test --workspace                      # or: cargo nextest run --workspace
cargo test -p everygraph-core --no-default-features
cargo build -p everygraph-core --target wasm32-unknown-unknown --no-default-features
cargo build -p everygraph-ingest --target wasm32-unknown-unknown
cargo build -p everygraph-wasm --target wasm32-unknown-unknown
cargo clippy -p everygraph-format --target i686-unknown-linux-gnu --all-targets -- -D warnings
cargo clippy -p everygraph-format --target wasm32-unknown-unknown -- -D warnings
cargo clippy -p everygraph-kernels --target wasm32-unknown-unknown -- -D warnings
cargo clippy -p everygraph-engine --target wasm32-unknown-unknown -- -D warnings
cargo clippy -p everygraph-community --target wasm32-unknown-unknown -- -D warnings
cargo clippy -p everygraph-map --target wasm32-unknown-unknown -- -D warnings
cargo clippy -p everygraph-query --target wasm32-unknown-unknown -- -D warnings
RUSTFLAGS="-C target-feature=+simd128" CARGO_TARGET_DIR=target/wasm-simd128 \
  cargo clippy -p everygraph-format --target wasm32-unknown-unknown -- -D warnings
cargo deny check                            # offline: cargo deny check bans licenses sources
cargo machete crates tools bench/references # no unused dependency (cargo install cargo-machete)
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo build --workspace --release
```

And the checks of the checks, each one command (what they do: "CI" below):

```sh
python3 tools/check_portability_canary.py   # the portability checks still catch each probe
python3 tools/check_wasm_toy.py             # toy kernel and the edge-map kernels: native and wasm32 in Node agree
python3 tools/check_wasm_codec.py            # adjacency codec: simd128 in Node agrees with scalar
python3 tools/check_container_python.py     # .eg container: the Python reader reads what Rust wrote
uv run --script tools/check_columns_python.py  # columns: pyarrow and Polars read what Rust wrote
uv run --script tools/check_egmap_readers.py  # map file: the Python reader and the official PMTiles readers read what Rust wrote
tools/check_python_package.sh               # the Python package: maturin build, pytest against NetworkX
python3 tools/check_tsan.py                 # ThreadSanitizer; needs the pinned nightly
tools/check_nested_crates.sh                # clippy over the crates outside the workspace
```

`tools/ci_local.sh` runs both lists (not the release build) and the checks of `docs.yml`,
and prints which steps failed (`--miri` adds the Miri and ThreadSanitizer runs, `--oracle`
the oracle). Run it under a hard memory limit:
`systemd-run --user --scope -p MemoryMax=16G -p MemorySwapMax=0 tools/ci_local.sh`.
It covers Linux x86_64 only.

The four clippy runs are not redundant: the core is linted once for each configuration
its code can be compiled under (with and without `parallel`, 64-bit and 32-bit). The
i686 runs also do what `cargo check --target i686-unknown-linux-gnu` would.

On a Linux x86_64 machine with the 32-bit C runtime (`gcc-multilib` on Debian and
Ubuntu), the core's tests also run natively with a 32-bit `usize`, with and without
rayon. CI does this; without `gcc-multilib` the link fails (`cannot open crtn.o`), and
the Miri run on i686 below is the local substitute:

```sh
cargo test -p everygraph-core --target i686-unknown-linux-gnu
cargo test -p everygraph-core --target i686-unknown-linux-gnu --no-default-features
```

On the minimum supported toolchain (see "Rust version"):

```sh
cargo +1.100 test --workspace --locked
```

And these on nightly, because Miri is the way to *run* tests with a 32-bit `usize` on a
machine without the 32-bit C runtime, and the required check for any module that
contains `unsafe`:

```sh
cargo +nightly miri test -p everygraph-core --no-default-features -- --skip full_size
cargo +nightly miri test -p everygraph-core --no-default-features --target i686-unknown-linux-gnu -- --skip full_size
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri test -p everygraph-core -- --skip full_size
cargo +nightly miri test -p everygraph-format --test adjacency
cargo +nightly miri test -p everygraph-format --lib adjacency::
RUSTFLAGS="-C target-feature=+ssse3" cargo +nightly miri test -p everygraph-format --test adjacency
cargo +nightly miri test -p everygraph-io --test allocation_failure
cargo +nightly miri test -p everygraph-io --lib pages::
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-disable-isolation -Zmiri-ignore-leaks" cargo +nightly miri test -p everygraph-ingest --test heap_peak
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri test -p everygraph-kernels --lib edge_map::
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri test -p everygraph-memtest --test counting --test readers
cargo +nightly test -p everygraph-kernels --doc   # checks the error codes of compile_fail tests
```

The three codec commands run the adjacency codec's tests on the scalar decoder, then on
the SSSE3 one (compiled in, so that run-time detection finds it under Miri). Its tests run
a sample under Miri (`cfg!(miri)`): the full corpus takes about 15 minutes there. Miri
runs only the tests that reach `unsafe` code (the `unsafe` table below): the other tests
of the codec's crate and of the kernels are safe code, which the native runs check.

The core's runs skip the tests named `*full_size` (the numerics golden vectors and the
exact sum over chunks of 65,536), which take minutes under Miri; the native test runs on
every target cover them.

The third command runs the tests on rayon's thread pool. It needs the two flags because
of rayon's dependencies, not because of this code: `crossbeam-epoch` keeps an intrusive
list that Miri's default aliasing model (Stacked Borrows) rejects, and rayon's global
pool is still alive when the test process ends. The first two commands run our own code
under the default, stricter settings.

CI runs them on the nightly named in `tools/nightly-toolchain` (with the `miri` and
`rust-src` components), not on whatever `nightly` is today, so that a Miri regression
upstream does not turn every pull request red. To run exactly what CI runs, replace
`+nightly` by `+$(cat tools/nightly-toolchain)`. Moving the pin is a pull request of its
own.

### Fuzzing

Code that parses bytes has a fuzz target (CLAUDE.md § 6, issue #191), in a `fuzz/`
package of its crate that is not part of the workspace: `everygraph-format` has
`adjacency`, `container`, `columns`, `hierarchy` and `egmap` (the map file of
`everygraph-map`), `everygraph-ingest` has `text`. A target is a module of the package's
`src/`, with its libFuzzer binary in `fuzz_targets/`; each target's corpus is committed
under `fuzz/corpus/TARGET`. With `cargo-fuzz` and the pinned nightly:

```sh
tools/fuzz.sh replay                 # every corpus, once: what every pull request runs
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
tools/mutants.sh diff origin/main      # the product-code diff of your branch, and its mutant count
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

- **On a pull request** (`mutants.yml`), the lines it changed in the product code of
  `tools/mutants.sh` (`everygraph-kernels`, `-engine`, `-format`, `-ingest`, `-community`,
  `-query`, and the core's `memory` module). Diff-only mutants keep a change to a handful of mutants and
  most of them useful (Petrović et al., TSE'21).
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
A pull request's CI takes under 15 minutes (CLAUDE.md § 6). The workflows follow these
rules:

1. One cheap gate, `lint` (at most 3 minutes), that every other job needs, the other
   platforms included.
2. One job per concern. Its name says the concern in a few words. A rerun repeats only
   that job.
3. Build once (`cargo nextest archive`, in two halves), test in partitions
   (`--partition hash:k/2`), and the tests of a minute or more in a job of their own.
4. Time limits come from measurement: the 99th percentile × 1.5, rounded up, and at
   least 10 minutes until the job has 20 measured runs. A job that reaches its limit is
   a defect to fix.
5. Tiers. A pull request runs what its diff can break. A push to `main` runs everything:
   all platforms, the release build, the MSRV. Nightly runs the exhaustive checks.
6. A test runs where its property can differ. Platform-neutral computation runs on Linux
   only. Miri runs only the tests that reach `unsafe` code (the `unsafe` table below).
7. Steps that use the network are separate steps, retried once.
8. A flaky test is quarantined: a nextest filter and an open issue, and it runs nightly.
   It is never retried silently.
9. Nothing but Rust build output goes under `target/`.
10. One aggregate job, `ci-ok`.

| Workflow | When | Jobs (each step is a command from "Checks") |
|---|---|---|
| `ci.yml` | every pull request and every push to `main`, unless only documentation or results changed (`*.md`, `docs/`, `plan/`, `design/`, `lab/`, `bench/results/`); nightly at 03:41 UTC; by hand (`gh workflow run ci.yml --ref <branch>`, optionally `-f platform=macos\|windows\|linux-arm -f packages="-p <crate>"` for the platforms job) | **lint** (always): which jobs the run needs (below), fmt, the clippy runs (the codec's on i686 included), `check_core_portability.py`, `numerics_lint.py --check`, `cargo deny check`, `cargo machete` (no unused dependency outside `lab/` and the review's experiments), docs. **build a**, **build b** (always): `cargo nextest archive` of the workspace in two halves on two runners, a the crates up to the command line and b the rest (the oracle crate's tests only when the oracle job runs or a manifest changed), with sccache over the workspace crates. **doc tests** (always): doc tests, the core without default features. **test a 1/2 … b 2/2**: each archive, `--partition hash:k/2`, without the tests of a minute or more; **test b long**: those (test group `long` in `.config/nextest.toml`). **wasm** (always): the three wasm32 builds (core, ingest, everygraph-wasm), the wasm32 clippy runs (the codec with and without `simd128`, kernels, engine, community, map, query), the wasm toy (with the edge-map kernels), the wasm codec check (`simd128` in Node against scalar). **readers** (always): the container, columns and map-file checks against the Rust writers, the Python package. **canary** (always): the portability canary. **nested crates** (always): `tools/check_nested_crates.sh`. **i686**: the core's and the codec's tests natively on i686. **release** (full runs only): the release build. **platforms**: clippy, nextest and doc tests, and the wasm32 build of the core, on macOS arm64, Windows x86_64 and Linux aarch64; of `everygraph-core`, `-io`, `-format`, `-ingest`, `-host`, `-cli` and `-py` on a pull request, of the workspace otherwise (without `everygraph-memtest`); and, in a job of their own beside it, **read modes** (`everygraph-determinism`'s `tests/read_modes.rs`: a stream reads direct on Linux, buffered elsewhere, and gives the hashes recorded on Linux x86-64). **fuzz-replay** (always): `tools/fuzz.sh replay`. **fuzz-release** (always), one job per fuzz package: `tools/fuzz.sh compare`, and for `everygraph-format` `tools/check_fuzz_readers.py`. **fuzz-campaign** (advisory, not in ci-ok), on a pull request that changes a fuzz target's crate (`ci_changes.py`'s `fuzz_*` flags), after ci-ok: 5 minutes per target of that crate. **gate**, **mutants** (advisory, not in ci-ok): `gate.yml` and `mutants.yml`, called on a pull request after ci-ok, so that they never hold a runner a required job waits for. **ci-ok**: passes when every other job passed or was not needed. **oracle (corpus)**, **oracle (planner)**: `oracle/run-ci.sh` in two parallel parts (`ORACLE_PART`; the correctness oracle: Python references through `uv`, toy kernel, the edge-map kernels against the Python references, seeded bugs, golden files; `oracle/README.md`). **msrv**: the tests on 1.100, skipped while 1.100 is the current stable (the test job ran them on the same compiler, the oracle crate's included). **sanitizers**, four parallel parts: the Miri commands through `cargo miri nextest run` (I/O, codec and ingest; the core's `NodeArray` fill; the edge map and memtest, with the kernels' doc tests on nightly), and `check_tsan.py`. **miri-core** (full runs only), two parallel parts: the core's three Miri commands. **no-oom** (nightly and by hand only): `cargo test --release -p everygraph-memtest -- --ignored`, the no-OOM suite at the nightly sizes, the long search and the cgroup matrix, its records kept as an artifact and its failed records in the summary (a run the kernel kills has a record too, written by its parent). **issue** (nightly and by hand only, after ci-ok): a failed run opens or updates an issue (below). All but platforms on Linux x86_64 |
| `fuzz.yml` | nightly at 02:17 UTC; by hand | **nightly**: 1 hour per target, then `tools/fuzz.sh merge` (only the new inputs that add coverage over the committed corpus are kept); the corpus is uploaded as an artifact. **corpus** (on `main`): those inputs, with the ones of earlier nights not yet on `main`, committed by the workflow on one standing branch `fuzz-corpus`, replaced each night, with a pull request when none is open and the repository lets workflows open one (otherwise the summary names the branch); the branch is deleted when nothing is new. **canary**: `tools/fuzz.sh canary 3600`, its time to detect in the summary. **miri**: `tools/fuzz.sh miri adjacency`, scalar and SSSE3 ("Fuzzing" above). **issue**: a failed run opens or updates an issue, with the inputs that crashed |
| `mutants.yml` | called by `ci.yml` on a pull request that changes the product code of `tools/mutants.sh` (or the mutation tooling), after ci-ok; by hand for one crate | **plan**: `tools/mutants.sh diff HEAD^1`, and one shard per three mutants, at most four. **shard** (advisory): `tools/mutants.sh pr k/n` in a 10-minute box; missed mutants become annotations on the changed lines and a list in the run's summary; `mutants.out` is uploaded. Red only when cargo-mutants itself fails (bad diff, bad option, internal error). By hand: `tools/mutants.sh crate CRATE k/n` over the shards asked for ("Mutation testing" above). **issue** (by hand only): a failed run opens or updates an issue |
| `docs.yml` | every pull request and every push to `main` | the document checks: `docs/tools/check_adrs.py`, `check_drift.py` (closed issues named in `crates/`, `tools/` and `bench/`, line numbers in open issues, this table against `.github/workflows/`) and its tests, `check_api_sketch.py`, `check_graph_semantics.py`, `check_transcripts.py docs/ux-contract.md`, `check_schemas.py docs/ux-contract.md docs/api-sketch.md` (with `jsonschema`, through `uv`), `plan/publish.py VincenzoImp/everygraph --dry-run`, and the design system: `design/system/tools/build.py --check`, `measure.mjs` (Node), `lint_colours.py`. Standard library only, except the schema check |
| `dco.yml` | every pull request | the `Signed-off-by` check ("Sign-off" below) |
| `determinism.yml` | nightly at 01:53 UTC; by hand; pull requests that change it | **grid**: `everygraph-determinism` with `EVERYGRAPH_DETERMINISM=full` (every combination of 1, 2, 3, 8 and 32 threads, two chunkings and the three sources in memory (raw, the codec in the heap, mapped), and the buffered and direct streams once per graph, over a third of the CI corpus) and the determinism tests of the kernels, Leiden and the build, optimized. **schedules**: Miri with `-Zmiri-many-seeds` over seeds 0 to 15, in four jobs, on the tests of the core's `par`. **issue**: a failed scheduled or hand-started run opens or updates an issue. The sampled grid runs in `ci.yml`'s test job |
| `gate.yml` | called by `ci.yml` on a pull request that changes a crate the gate measures (bench, core, engine, format, ingest, io, kernels), `Cargo.lock` or the gate spec, after ci-ok; a push of such a change to `main` (build only, to warm the cache); by hand | **build** base and head (two parallel jobs, release). **paired rounds**: `everygraph-bench run gate --interleave --compare-by build=base --pool layout` on one free runner, each build in 4 code layouts; red when a pair is slower by more than δ or has too few rounds (bench/README.md, "The regression gate"). Its verdicts are in the summary; its times are not results |
| `matrix.yml` | weekly, Sundays at 04:17 UTC; by hand; pull requests that change it, `bench/matrix.toml`, `tools/matrix.py` or `crates/everygraph-bench/src/matrix/` | **debounce** (pull requests): 5 minutes, so that a newer push cancels the run before the runners start. **runner subset**, one job per runner (x86-64 Linux, arm64 Linux, macOS arm64, Windows): `tools/matrix.py laptop` over the `runner` subset of `bench/matrix.toml` (ADR 0030; bench/README.md, "The validation matrix"), its rows uploaded. **report**: `everygraph-bench matrix report --known bench/matrix.toml` over the rows of every machine; red when a guarantee fails outside the known list (`[[known]]` of `bench/matrix.toml`: the cells that break a guarantee for a cause an issue tracks, each entry with its issue). **issue** (weekly and by hand): a failed run opens or updates an issue, with the cells broken outside the list. On runners only counts, peaks, bits, refusals and ratios inside one job are results, never absolute times |
| `reproducible.yml` | by hand; called by the release workflow; pull requests that change it or `tools/check_reproducible.sh` | **build a**, **build b**: `tools/check_reproducible.sh build`, a clean release build of the command line and the wheel, without a Rust cache, on two runners. **compare**: `tools/check_reproducible.sh compare`, byte for byte ("What dependencies do at build time" below) |

**A failed scheduled run opens an issue.** The workflows that run on a schedule or by
hand (`ci.yml`, `fuzz.yml`, `matrix.yml`, `determinism.yml`, and `mutants.yml` by hand)
end with a job `issue`, which runs only when another job of the run failed and the run
was scheduled, or started by hand on `main` (never on a pull request or a push, and not
for a run by hand on a branch, which its author watches). It calls
`.github/actions/report-failure`: for each failed job, the open issue titled "WORKFLOW:
JOB failed" gets a comment with the run, the commit and the failing input; when none is open, a new one is
opened with the same. The failing input is the failed no-OOM records (`ci.yml`), the
inputs that crashed (`fuzz.yml`), or the matrix cells broken outside the known list
(`matrix.yml`). Close the issue with the fix; the next failure opens a new one. Only the
`issue` job gets `issues: write`.

Which jobs of `ci.yml` a pull request runs is decided by `.github/scripts/ci_changes.py`
in the lint job, from `git diff` of GitHub's merge commit against its base (run it
locally with `--base main` to see what your branch would run):

| Job | Runs on a pull request when it changes |
|---|---|
| lint, build, doc tests, test, wasm, readers, canary, nested crates, fuzz-replay, fuzz-release, ci-ok | always |
| gate, mutants | the crates and files of `gate.yml`'s and `mutants.yml`'s rows above |
| platforms (on the five crates), read modes | `crates/everygraph-core/`, `-io/`, `-format/`, `-ingest/`, `-cli/` |
| fuzz-campaign | `everygraph-format`, `everygraph-ingest`, `tools/fuzz.sh`, `tools/fuzz-harness/` |
| sanitizers (Miri, ThreadSanitizer), i686 | `crates/everygraph-core/`, a module of the `unsafe` table below, `tools/nightly-toolchain`, `tools/check_tsan.py`, `tools/canary/tsan/` |
| oracle, and the oracle crate's tests in build | `crates/everygraph-oracle/`, `oracle/`, the kernel crates (`everygraph-kernels`, `-community`, `-map`), `everygraph-engine`, `datasets/`, `crates/everygraph-bench/src/datasets/` |
| msrv | any `Cargo.toml` (`rust-version`, dependencies, profiles), `Cargo.lock`, a `rust-toolchain` file |
| everything, miri-core and release included | anything under `.github/`, or the pull request has the label **`full-ci`** |

Everything also runs on every push to `main`, and nightly unless `main`'s last commit
already passed a full run (then only lint, which hears of new advisories and of a new
stable toolchain). So nothing merged goes unchecked by any job for more than a day. What
a pull request may therefore leave to `main`: a newer *language* feature below the MSRV
in a change that touched no manifest (newer *std* APIs are caught on every run by
clippy's `incompatible_msrv`), a dependency bump in `Cargo.lock` that changes the core's
behaviour under Miri, and anything a kernel change breaks in the oracle's Python suite
through a crate not listed above. The coordinator adds `full-ci` to every Tier 2 pull
request (CLAUDE.md § 4) before merging it. Every job waits for lint to pass: a lint error
fails one cheap job, not every job of every platform.

A new push to a pull request cancels the run it replaces. The caches (`Swatinem/rust-cache`,
sccache's entries in the GitHub Actions cache (`SCCACHE_GHA_RW_MODE`), and
`astral-sh/setup-uv`'s cache of the oracle's Python packages) are written by runs on
`main` and read by every branch. Third-party actions are pinned
to a commit, with the version in a comment; workflows get `contents: read` and nothing
else (the lint job also reads Actions runs, for the nightly check; each `issue` job reads
Actions runs and writes issues; the fuzz `corpus` job pushes its branch).

**Push when the branch is ready for CI, not after every commit.** Every push to an open
pull request starts a run, which takes a place in the queue every agent shares, even when
the next push cancels it. Run
the checks of the crates you touched locally ("Checks"), commit as often as you like,
and push once the branch is ready to be checked — or push to a branch without a pull
request, which starts nothing.

What the scripts at the end of "Checks" are for:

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
pull requests). Never compare against a stored number from another day.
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

| Crate | What lives there | Must build for wasm32 |
|---|---|---|
| `everygraph-core` | id types, `ByteSource` and its writable counterpart `ByteSink`, the parallel facade, the memory accountant (`Budget`, `Memory`, `Reservation`), arrays of fixed length (`NodeArray`), vectors that grow (`SegVec`), per-thread scratch (`ScratchPool`), the `MemoryProbe` interface, the `Storage` a file is on | yes, enforced |
| `everygraph-io` | native `ByteSource` backends (file, mmap, direct I/O) and sinks (`FileSink` is the native `ByteSink`); the memory query of Linux, macOS and Windows (`SystemMemoryProbe`: what the system states of its memory, of a cgroup's or a job object's limit and of the commit charge), physical cores and the storage of a directory; with the feature `faults`, the fault-injecting wrapper of tests | no — the one crate for OS I/O |
| `everygraph-format` | the `.eg` container, the adjacency codec, property columns, and `verify` | yes, enforced (with and without `simd128`) |
| `everygraph-ingest` | text and Parquet readers, id dictionary, build pipeline | yes, built in CI (browser ingest, D22) |
| `everygraph-kernels` | the edge-map framework and the kernels | yes, built and linted in CI |
| `everygraph-engine` | the operations by name (`run`) and the planner that chooses how each runs within its budget; the command line and Python reach every operation through it | yes, built and linted in CI |
| `everygraph-community` | Leiden, the community table and modularity; the map hierarchy | yes, built and linted in CI |
| `everygraph-map` | layout, the `.egmap` file format, tile builder | yes, built and linted in CI |
| `everygraph-query` | point queries, shortest paths, views | yes, built and linted in CI |
| `everygraph-host` | what the command line and Python share around the engine's calls: a graph file opened for calls, its parts and plan in the process's ledger, the machine probed, a result kept in its file | no |
| `everygraph-cli` | the `everygraph` command | no |
| `everygraph-py` | Python bindings | no |
| `everygraph-wasm` | browser bindings | yes, built in CI |
| `everygraph-bench` | the `everygraph-bench` harness; the dataset registry and fetcher (`datasets/`) | no |
| `everygraph-oracle` | the correctness oracle: generators, references, comparators, invariants, the `KernelUnderTest` trait (a development crate, `publish = false`, used by other crates' tests only; see `oracle/README.md`) | no |
| `everygraph-memtest` | the no-OOM suite: a counting global allocator, an accountant that refuses its k-th reservation, generated graph families, every operation run in process and in a `systemd-run` scope (a development crate, `publish = false`; its tests are the suite) | no |
| `everygraph-determinism` | the determinism suite of DESIGN D14: the build, the kernels and Leiden at every thread count, chunking, source and repetition; order probes; Leiden on views and renumbered ids (a development crate, `publish = false`) | no |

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

"Must build for wasm32": CI builds the core, `everygraph-ingest` and the empty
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
| System calls and foreign functions declared in the crate itself | `#![deny(unsafe_code)]` at the crate root (an `unsafe extern` block is rejected too); `tools/check_core_portability.py` checks that the line stays, that only `src/node_array/fill.rs` allows `unsafe` (the `unsafe` table below) and that no file declares or exports a foreign function | A foreign declaration the script's pattern does not match |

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
command, in "Checks" above, that selects it.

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

`unsafe` is allowed only in modules named in the table below. Every other crate root
forbids `unsafe_code`: each `lib.rs`, each `main.rs`, and each file under `tests/` and
`examples/`, which Cargo compiles as crates of their own.

| Module | Why safe code is not enough | Miri test |
|---|---|---|
| `everygraph-io`, `src/sys.rs` | std has no memory maps, no file preallocation, no `posix_fadvise`, no `F_NOCACHE` and no way to read what memory macOS has free or Windows can commit. Blocks: memmap2's `MmapOptions::map` of a range of a file, sound under the invariant that no writer modifies the mapped bytes or truncates the file into them (`design/DECISIONS.md`, "Memory-mapped files are read through a safe constructor" and "Range maps of a graph file"; in-process the sinks refuse every write that would reach a mapped range, `src/claim.rs`), and `fallocate`, `posix_fadvise`, `sync_file_range` and `fcntl(F_NOCACHE)`, each taking only a borrowed file descriptor and integers; the `cachestat` system call, taking a borrowed file descriptor and pointers to two local structures of the layout of `linux/mman.h`; `mincore` over a read-only raw map of at most 16 MiB of a file, whose bytes are never read, into a local array of a byte per page; on Windows, `GlobalMemoryStatusEx`, `IsProcessInJob`, `QueryInformationJobObject` and `K32GetProcessMemoryInfo` of the memory probe, each passing a local structure of the size it states, and `GetCurrentProcess`; on macOS, `sysctlbyname`, `host_statistics64` and `host_page_size` of the memory probe, each writing a local value of the size it states, and `mach_host_self` with `mach_port_deallocate` for the port they ask | none possible: Miri cannot execute foreign calls or map files, nor model the map's real hazard, outside writers. Native tests instead (accepted in the review of PR #151): `tests/conformance.rs` reaches every block and checks that `fallocate` allocated the blocks on Linux; `tests/written.rs` reaches `sync_file_range`; `sys::tests::cached_bytes_follow_the_page_cache` checks `cachestat` and `mincore` against a read and `POSIX_FADV_DONTNEED`; `sinks_refuse_a_mapped_file_and_maps_refuse_a_file_being_written` and `a_file_sink_writes_beside_a_range_map_and_never_into_it` check the guard; `tests/container.rs` checks the lock across processes (`a_second_writer_is_refused_while_the_first_lives_and_not_after_kill_9`) and a range map against another process's commits; the macOS block runs on the macOS runner of `ci.yml`'s platforms job, the memory probes of macOS and Windows on its runners (`tests/memory_query.rs`, which checks the macOS figures against `sysctl` and `vm_stat` and the Windows ones against `GlobalMemoryStatusEx`; `tests/commit_limit.rs`, `tests/job_memory_limit.rs`) |
| `everygraph-io`, `src/pages.rs` | The page backend `PAGES` (#167): an allocator is an `unsafe impl Allocator`, and std has no anonymous maps. Blocks of 128 KiB or more are mapped on their own (at a 2 MiB boundary from 2 MiB on), resized with `mremap` on Linux, and kept for reuse or unmapped when freed; smaller blocks go to `Global`. Blocks: `mmap`, `munmap` (of a block, of the head and tail trimmed for alignment, and of the tail of a kept block cut to a request), zeroing a kept block given out zeroed, `mremap`, `sysconf`, `Global.deallocate`, `Global.grow` and `Global.shrink` for blocks that stay below the threshold, the copy of a resize between the two kinds, and the `unsafe impl` itself | `cargo +nightly miri test -p everygraph-io --lib pages::` (Miri has `mmap` and `munmap` of whole regions; the 2 MiB trim and `mremap` are left out under Miri and reached by the native tests and by `everygraph-ingest`'s `tests/retention.rs`) |
| `everygraph-io`, `src/heap.rs` | `Heap`, the global allocator of the command line and of the Python module (`f1-22-one-counted-allocator`): replacing the global allocator is an `unsafe impl GlobalAlloc`. Blocks of 128 KiB or more are mapped and unmapped through `src/pages.rs`; smaller blocks go to `System`, and their bytes are counted per thread. Blocks: `System.alloc`, `alloc_zeroed`, `dealloc` and `realloc` with the caller's arguments, the `mmap`, `munmap` and `mremap` of `src/pages.rs` for mapped blocks, the copy of a resize between the two kinds, the layout of a `realloc`, and the `unsafe impl` itself | `cargo +nightly miri test -p everygraph-io --lib heap::` (the resizes across the threshold, called directly; `mremap` is left out under Miri and reached by `tests/heap.rs`, which installs `Heap` as the global allocator and checks its count against the blocks held on 8 threads) |
| `everygraph-core`, `src/node_array/fill.rs` | A `NodeArray` is written once, when it is made, in parallel, so that the threads that run the work touch its pages first. Safe code writes a `Vec` only after its elements exist, which takes a serial pass over every page first. One block: `Vec::set_len` after a parallel write of every element of the spare capacity | `MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri test -p everygraph-core --test node_array` (on rayon), and the core's Miri runs listed above, without default features, on x86-64 and i686 |
| `crates/everygraph-io/tests/allocation_failure.rs`, module `refusing` | A test that makes the allocator refuse, to reach every `MemoryError::AllocationFailed` path of `SegVec`, `NodeArray` and `ScratchPool`: replacing the global allocator is an `unsafe impl GlobalAlloc`. It is not in `everygraph-core` because the core's crate roots other than `lib.rs` forbid `unsafe`, its tests included | `cargo +nightly miri test -p everygraph-io --test allocation_failure` |
| `crates/everygraph-io/tests/support/job.rs` (Windows only; included by `tests/commit_limit.rs` and `tests/job_memory_limit.rs`), and the function `status` of `tests/memory_query.rs` | Tests that put their own process in a job object with a memory limit, to check that the ledger refuses an array beyond the commit charge before Windows would and that the probe counts the job's other processes: `CreateJobObjectW`, `SetInformationJobObject` and `AssignProcessToJobObject`, with a local structure of the size it states, and `GetCurrentProcess`; and a test that reads `GlobalMemoryStatusEx` into a local structure of the size it states, as the oracle of the probe's Windows figures | none possible: Miri cannot execute foreign calls; the Windows runner of `ci.yml`'s platforms job runs it |
| `crates/everygraph-format/tests/heap.rs` and `crates/everygraph-ingest/tests/heap_peak.rs`, module `counting` | Tests that compare each reservation of the format and of ingest with the heap the counting allocator sees (#610): each includes `everygraph-memtest`'s `src/counting.rs` with `#[path]`, so that a mutant of these crates meets them, and installs it as its global allocator. No `unsafe` of their own | that of `everygraph-memtest`, `src/counting.rs` |
| `everygraph-kernels`, `src/edge_map/` (the brand and the unchecked indexing are in `node.rs`; the drivers turn checked lists into nodes; `Raw` hands out slices of the arrays it checked once, borrowed or owned; `Compressed` hands out the lists of its decode batch, checked after each decode; a `View` hands out each filtered list from its reader's buffer, checked after it is written, or its `Raw` copy; the sources state their guarantee in `unsafe impl Source`) | Kernels index per-node state with the targets of lists many times per entry, and the compiler cannot see that they are in range. Each source checks its lists once, in the memory it hands them out from, and a `Node<'g>` carries the proof (a generative lifetime brand, as in `GhostCell`). The bounds checks cost up to a third of the time of WCC on orkut at one thread (interleaved A/B against `79446ebc88b2:lab/b1-core`, PR #202). `Raw` over a memory map relies also on the invariant of `everygraph-io`, `src/sys.rs` (no writer changes a mapped file) | `MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri test -p everygraph-kernels --lib edge_map::`, and `everygraph-memtest`'s `--test readers` (the readers' heap against their reservations, on threads): the unit tests drive `scan`, `scan_until`, `frontier`, `push_with`, `vertices` and random access over `Raw` (borrowed and owned in parts), `Compressed` (in memory and streamed in windows) and `View` (as a mask and materialized) built in memory, with a corrupt list; the brand's `compile_fail` doc tests run on nightly (`cargo +nightly test -p everygraph-kernels --doc`), which checks their error code |
| `everygraph-memtest`, `src/counting.rs` | The no-OOM suite's counting allocator (#53): the bytes in use, their peak, and the most bytes beyond the ledger by phase, for every test binary of the crate that installs it, and for the reservation tests of the format and of ingest, which include it. Replacing the global allocator is an `unsafe impl GlobalAlloc`; each block is one call to `System` | `MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri test -p everygraph-memtest --test counting --test readers` |
| `tools/fuzz-harness/src/counting.rs` | The fuzz harness's counting allocator (#191): the bytes in use and their peak, to bound the heap of each fuzz input. Replacing the global allocator is an `unsafe impl GlobalAlloc`; each block is one call to `System`. Not `everygraph-memtest`'s, which would turn on the core's `parallel` feature in the fuzz builds | `tools/fuzz.sh miri adjacency` (the replay installs it) |
| `everygraph-format`, `src/adjacency/` (the `unsafe` code is in `simd.rs`) | Stream VByte decodes four words with one SIMD byte shuffle and a fused prefix sum (SSSE3, NEON, wasm `simd128`); loads, stores and calls of feature-enabled functions are `unsafe`. The lab's scalar prefix-sum pass was 1.17–1.25× slower on single-thread `PageRank` (FINDINGS § M1-13) | `crates/everygraph-format/tests/adjacency.rs` under both Miri commands above (scalar, then SSSE3 compiled in); NEON is run by the arm64 runner of `ci.yml`'s platforms job; `simd128` by `tools/check_wasm_codec.py` in Node |

To add one, in a single pull request:

1. Remove `#![forbid(unsafe_code)]` from that crate's root. The workspace lint
   `unsafe_code = "deny"` still applies to the rest of the crate.
2. Put the `unsafe` code in one module with a safe public interface, and start that
   module with `#![allow(unsafe_code)]` and a module comment that says why safe code is
   not enough, with the measurement if the reason is speed.
3. Give every `unsafe` block a `// SAFETY:` comment that states the invariant it relies
   on, and one unsafe operation per block (`undocumented_unsafe_blocks` and
   `multiple_unsafe_ops_per_block` are `deny`).
4. Add tests that reach every `unsafe` block and pass under `cargo +nightly miri test`.
5. Add the module to the table above, written in backticks as its path
   (`` `crates/everygraph-io/src/sys.rs` ``, a directory ending in `/`) or as the crate
   followed by the path inside it (`` `everygraph-io`, `src/sys.rs` ``): CI reads that
   column to run the sanitizers job when the module changes. If the module is outside
   the core, add its Miri run to that job in `ci.yml`. The pull request gets the independent review that CLAUDE.md § 4
   requires for `unsafe` code.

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

## Licensing, sign-off and review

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

### Sign-off

Every commit carries a `Signed-off-by:` line with your name and the same e-mail address
as the commit's author. By adding it you certify the
[Developer Certificate of Origin 1.1](https://developercertificate.org/): in short, that
you wrote the change or otherwise have the right to submit it under the project's
licences, and that you understand the contribution and your sign-off are public and kept
for good.

```sh
git commit -s                       # adds the line from user.name and user.email
git commit --amend -s               # adds it to the last commit
git rebase --signoff origin/main    # adds it to every commit of the branch
```

`.github/workflows/dco.yml` checks every commit of a pull request. It always runs on
pull requests from forks, and on every pull request while the repository variable
`DCO_ALL_PULL_REQUESTS` is `true` (it is). When you merge `origin/main`
into a branch, sign the merge commit too: `git merge --signoff origin/main`.

### AI-assisted contributions

Welcome, on the same terms as any other. The person who submits the pull request is its
author for every purpose here: they have read and understood the change, they answer for
it in review, and their sign-off certifies the Developer Certificate of Origin for it —
including that the output does not reproduce code under a licence the project cannot
accept. Say in the pull request which tools were used. (The project itself is developed
by AI agents under [CLAUDE.md](CLAUDE.md); [GOVERNANCE.md](GOVERNANCE.md) explains who
is responsible for that work.)

### Review

Every change of code or of a specification reaches `main` through a pull request that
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
