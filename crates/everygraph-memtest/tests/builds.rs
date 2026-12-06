// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every budget the plan of a build admits or names completes (P-15, P-22): a build
//! admitted before any work completes, or reaches its cut and is refused there with a
//! budget that completes. Builds run as the command line runs them: planned
//! (`planner::build`), admitted into a process ledger of their budget, and decided at
//! their cut through `planner::Checkpoint`, with another call taking what the ledger has
//! left once the claim is lowered there.

#![allow(clippy::print_stderr, reason = "the sweep prints what each input does")]

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use everygraph_core::{
    Budget, InsufficientBudget, Memory, MemoryAccountant, MemoryKind, MemorySource, Pages,
    Rounding, par,
};
use everygraph_engine::planner::{self, BuildInput, Force, Machine, Origin, Request};
use everygraph_format::container::Provenance;
use everygraph_ingest::build::{
    BuildOptions, Cut, GraphOptions, MappedRows, Progress, Sample, Silent, build, check,
};
use everygraph_ingest::hooks::open_with_chunk;
use everygraph_ingest::ids::{KeyKind, MemoryScratch};
use everygraph_ingest::text::TextOptions;
use proptest::prelude::*;

fn threads(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

/// A machine of `cores` cores whose memory is not known, so that no budget is above it.
fn machine(cores: usize) -> Machine {
    Machine {
        cores: threads(cores),
        hardware_threads: threads(32),
        memory: None,
        storage: None,
        pages: Rounding::NONE,
    }
}

fn request(memory: u64) -> Request {
    Request {
        memory: Some((memory, Origin::Argument)),
        force: Force::default(),
        ..Request::default()
    }
}

/// How the identifiers of an input are named.
#[derive(Clone, Copy, Debug)]
enum Names {
    /// Integers from `from`: from 0, far from it, or at or above 2^32.
    Integers { from: u64 },
    /// Integers from 0, and a last row whose source is 5,000,000,000: the bitmap of
    /// integer identifiers is tried, then given up for the hashed form.
    Tail,
    /// Text, `n<i>`; with `long` above 0, the first `long` rows name their ends
    /// `l<pad><i>`, `pad` bytes longer, which come first in the identifiers' order.
    Text { long: u64, pad: usize },
}

impl Names {
    const INTEGERS: Self = Self::Integers { from: 0 };
    const TEXT: Self = Self::Text { long: 0, pad: 0 };
}

/// An input: `rows` random rows over `nodes` identifiers named as `names` says, read in
/// blocks of `block` bytes.
#[derive(Clone, Copy, Debug)]
struct Case {
    rows: u64,
    nodes: u64,
    block: usize,
    directed: bool,
    in_adjacency: bool,
    names: Names,
    cores: usize,
}

impl Case {
    /// The text and the input the planner reads.
    fn input(&self) -> (Vec<u8>, BuildInput) {
        let mut state = self.rows ^ self.nodes;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) % self.nodes
        };
        let mut text = Vec::new();
        for row in 0..self.rows {
            let (s, t) = (next(), next());
            let line = match self.names {
                Names::Integers { from } => format!("{} {}\n", from + s, from + t),
                Names::Tail => format!("{s} {t}\n"),
                Names::Text { long, pad } if row < long => {
                    let pad = "x".repeat(pad);
                    format!("l{pad}{s} l{pad}{t}\n")
                }
                Names::Text { .. } => format!("n{s} n{t}\n"),
            };
            text.extend_from_slice(line.as_bytes());
        }
        if matches!(self.names, Names::Tail) {
            text.extend_from_slice(b"5000000000 1\n");
        }
        let reader = open_with_chunk(
            MemorySource::new(&text[..]),
            &TextOptions::default(),
            self.block,
        )
        .unwrap();
        let sample = Sample::of(&reader).unwrap().unwrap();
        let graph = GraphOptions {
            directed: self.directed,
            ..GraphOptions::default()
        };
        let mut options = BuildOptions::new(graph, threads(1));
        options.in_adjacency = self.in_adjacency;
        if matches!(self.names, Names::Text { .. }) {
            options.ids = options.ids.with_kind(KeyKind::Bytes);
        }
        let input = BuildInput {
            sample,
            options,
            python: "eg.read(\"e.txt\", ".to_owned(),
        };
        (text, input)
    }
}

/// The distinct identifiers of `text`.
fn distinct(text: &[u8]) -> u64 {
    let names: HashSet<&[u8]> = text
        .split(|&b| b == b'\n' || b == b' ')
        .filter(|name| !name.is_empty())
        .collect();
    u64::try_from(names.len()).unwrap()
}

/// How a build ends.
#[derive(Debug, PartialEq, Eq)]
enum Built {
    /// It completed, with the graph's bytes.
    Done(Vec<u8>),
    /// Refused before any work.
    Before,
    /// Refused at its cut, naming this budget on its threads, called exact or not, and
    /// this one on one thread when it names one apart.
    AtCut {
        needs: u64,
        exact: bool,
        one: Option<u64>,
    },
    /// A reservation was refused with the build's own message: before its cut, past
    /// it, or once the transposition had begun.
    Failed {
        past_cut: bool,
        transposing: bool,
        why: String,
    },
}

/// The claim of a build, which notes when the transposition begins: it reserves the
/// out-adjacency it reads.
struct Noted {
    claim: Arc<Budget>,
    transposing: AtomicBool,
}

impl MemoryAccountant for Noted {
    fn try_reserve(
        &self,
        purpose: &'static str,
        kind: MemoryKind,
        bytes: u64,
    ) -> Result<(), InsufficientBudget> {
        if purpose == "out-adjacency" {
            self.transposing.store(true, Ordering::Relaxed);
        }
        self.claim.try_reserve(purpose, kind, bytes)
    }

    fn release(&self, purpose: &'static str, kind: MemoryKind, bytes: u64) {
        self.claim.release(purpose, kind, bytes);
    }

    fn available(&self) -> u64 {
        self.claim.available()
    }

    fn pages(&self) -> Pages {
        self.claim.pages()
    }

    fn trim_claim(&self, bytes: u64) {
        self.claim.trim_claim(bytes);
    }
}

/// The progress of a build that, once its claim is lowered at its cut, gives all the
/// process's ledger has left to another call.
struct Rival<'a> {
    checkpoint: &'a planner::Checkpoint<'a>,
    root: &'a Arc<Budget>,
    other: OnceLock<Budget>,
}

impl Progress for Rival<'_> {
    fn checkpoint(&self, cut: &Cut<'_>) -> Result<MappedRows, InsufficientBudget> {
        let rows = self.checkpoint.checkpoint(cut)?;
        let left = self.root.available();
        let other = Budget::within(self.root, left, left).expect("what the ledger has left");
        assert!(self.other.set(other).is_ok(), "one cut");
        Ok(rows)
    }
}

/// The build of `text` as `input` on `cores` threads within `budget`, committed and
/// checked in its claim (`build::check`) as the command line does.
fn gated(text: &[u8], block: usize, input: &BuildInput, cores: usize, budget: u64) -> Built {
    let plan = planner::build(input, &machine(cores), &request(budget)).unwrap();
    if !plan.fits() {
        return Built::Before;
    }
    let root = planner::process_ledger(budget, Pages::HEAP).unwrap();
    let (plan, claim) = plan.admit(&root).unwrap();
    let noted = Arc::new(Noted {
        claim,
        transposing: AtomicBool::new(false),
    });
    let memory = Memory::new(noted.clone());
    let reader = open_with_chunk(MemorySource::new(text), &TextOptions::default(), block).unwrap();
    let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
    let rival = Rival {
        checkpoint: &checkpoint,
        root: &root,
        other: OnceLock::new(),
    };
    let built = par::with_threads(threads(cores), || {
        build(
            &reader,
            plan.options(),
            &memory,
            &MemoryScratch,
            MemorySource::new(Vec::new()),
            &rival,
        )
        .and_then(|unfinished| unfinished.commit(Provenance::default()))
        .map(|(sink, _)| sink.into_inner())
        .and_then(|bytes| {
            check(MemorySource::new(&bytes[..]), &memory, &rival)?;
            Ok(bytes)
        })
    })
    .unwrap();
    match (built, checkpoint.refusal()) {
        (Ok(bytes), None) => Built::Done(bytes),
        (Err(_), Some(refusal)) => {
            let shortfall = refusal.shortfall.as_ref().unwrap();
            let ways = &refusal.ways_forward;
            Built::AtCut {
                needs: shortfall.needs_bytes,
                exact: shortfall.smallest_budget_bytes == Some(shortfall.needs_bytes),
                one: (ways.len() == 2).then(|| ways[0].needs_bytes.unwrap()),
            }
        }
        (Err(e), None) => Built::Failed {
            past_cut: rival.other.get().is_some(),
            transposing: noted.transposing.load(Ordering::Relaxed),
            why: e.to_string(),
        },
        (Ok(_), Some(refusal)) => panic!("a build that completed was refused: {refusal:?}"),
    }
}

/// The smallest budget a build of `input` on `cores` threads is admitted in.
fn admitted_least(input: &BuildInput, cores: usize) -> u64 {
    let admits = |b| {
        planner::build(input, &machine(cores), &request(b))
            .unwrap()
            .fits()
    };
    let mut admitted = 0_u64;
    let mut step = 1 << 32;
    while step > 0 {
        if !admits(admitted + step - 1) {
            admitted += step;
        }
        step /= 2;
    }
    admitted
}

/// Cases of the property: a few on every pull request, more where `PROPTEST_CASES`
/// says.
fn cases(default: u32) -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// How the identifiers of a random input are named: integers from 0, from far above it
/// or from at or above 2^32, with a last one at 5,000,000,000; text, with long names
/// first.
fn names() -> impl Strategy<Value = Names> {
    prop_oneof![
        3 => Just(Names::INTEGERS),
        1 => (1_u64 << 30..1 << 40).prop_map(|from| Names::Integers { from }),
        1 => Just(Names::Tail),
        3 => Just(Names::TEXT),
        1 => (1_u64..5_000, 50_usize..600).prop_map(|(long, pad)| Names::Text { long, pad }),
    ]
}

/// Random inputs: up to 300,000 rows in blocks of up to 4 MiB, or up to 2,500,000 rows
/// in blocks of 4 to 24 MiB, which a few threads read 20 MiB or more at once; over up to
/// 300,000 identifiers named as [`names`] says, directed with and without the
/// in-adjacency, on 1 to 8 threads.
fn inputs() -> impl Strategy<Value = Case> {
    (
        prop_oneof![
            6 => (1_u64..20_000, 4_096_usize..65_536),
            2 => (40_000_u64..300_000, 65_536_usize..(4 << 20)),
            1 => (1_000_000_u64..2_500_000, (4_usize << 20)..(24 << 20)),
        ],
        1_u64..300_000,
        (any::<bool>(), any::<bool>()),
        names(),
        1_usize..9,
    )
        .prop_map(
            |((rows, block), nodes, (directed, in_adjacency), names, cores)| Case {
                rows,
                nodes,
                block,
                directed,
                in_adjacency,
                names,
                cores,
            },
        )
}

/// Checks that `built`, the build of `case` (`text`, sampled as `sample`) at `budget`,
/// completed or was refused at its cut. Two refusals are left, each a box of #711: with
/// an in-adjacency to follow, one once the transposition has begun, whose own cut is not
/// planned; and in several blocks, before the cut, one of a holder that the input's
/// distinct identifiers size (the dictionary, the item counts, the blocks the counting
/// pass reads beside them) when the first block estimates fewer than there are.
fn reaches_its_cut(
    case: &Case,
    (text, sample): (&[u8], &Sample),
    budget: u64,
    built: &Built,
) -> Result<(), TestCaseError> {
    let follows = case.directed && case.in_adjacency;
    match built {
        Built::Done(_) | Built::AtCut { .. } => Ok(()),
        Built::Failed {
            transposing: true, ..
        } if follows => Ok(()),
        Built::Failed {
            past_cut: false,
            why,
            ..
        } if sample.blocks > 1
            && sample.nodes < distinct(text)
            && ["id dictionary", "item counts", "text blocks in flight"]
                .iter()
                .any(|h| why.contains(h)) =>
        {
            Ok(())
        }
        other => Err(TestCaseError::fail(format!(
            "{case:?} at {budget}: {other:?}"
        ))),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases(8)))]

    /// Every budget the plan of a build admits or names completes (P-15, P-22). One byte
    /// below the least it admits, it is refused before any work; at that least it does
    /// not fail before its cut ([`reaches_its_cut`]): it completes, or its cut refuses it
    /// and names a budget. That
    /// budget, and any larger one, completes with the bytes of a build with no limit, and
    /// so does the budget named on one thread; a byte below it, the cut refuses it again
    /// and names the same budget. With an in-adjacency to follow, the budget named is the
    /// out-adjacency's least, not called exact; once the transposition, whose own cut is
    /// not planned, has begun, it may still be refused.
    #[test]
    fn every_budget_a_build_admits_or_names_completes(
        case in inputs(),
        above in 0_u64..(4 << 20),
    ) {
        let (text, input) = case.input();
        let (block, cores) = (case.block, case.cores);
        let follows = case.directed && case.in_adjacency;
        let least = admitted_least(&input, cores);
        prop_assert_eq!(gated(&text, block, &input, cores, least - 1), Built::Before);
        let at = gated(&text, block, &input, cores, least);
        let sampled = (&text[..], &input.sample);
        reaches_its_cut(&case, sampled, least, &at)?;
        let Built::AtCut { needs, exact, one } = at else {
            return Ok(());
        };
        prop_assert_eq!(exact, !follows, "{:?}", case);
        let mut made = None;
        for budget in [needs, needs + above] {
            let built = gated(&text, block, &input, cores, budget);
            if follows {
                reaches_its_cut(&case, sampled, budget, &built)?;
                prop_assert!(!matches!(built, Built::AtCut { .. }), "{:?} at {}: {:?}", case, budget, built);
            } else if let Built::Done(bytes) = built {
                made.get_or_insert(bytes);
            } else {
                prop_assert!(false, "{:?} at {}: {:?}", case, budget, built);
            }
        }
        if let Some(bytes) = made {
            let below = gated(&text, block, &input, cores, needs - 1);
            prop_assert!(
                matches!(below, Built::AtCut { needs: n, .. } if n == needs),
                "{:?} at {}: {:?}", case, needs - 1, below
            );
            if let Some(one) = one {
                let alone = gated(&text, block, &input, 1, one);
                prop_assert!(matches!(alone, Built::Done(_)), "{:?} on 1 thread at {}: {:?}", case, one, alone);
            }
            let reader = open_with_chunk(MemorySource::new(&text[..]), &TextOptions::default(), block).unwrap();
            let mut options = input.options;
            options.threads = threads(cores);
            let unlimited = par::with_threads(threads(cores), || {
                build(&reader, &options, &Memory::unlimited(), &MemoryScratch, MemorySource::new(Vec::new()), &Silent)
                    .and_then(|u| u.commit(Provenance::default()))
                    .map(|(sink, _)| sink.into_inner())
            })
            .unwrap()
            .unwrap();
            prop_assert!(bytes == unlimited, "{:?}: the graph differs from the one built with no limit", case);
        }
    }
}

/// Builds at the least the plan admits them in reach their cut, where each holder of the
/// dictionary binds: its passes (integers in one block; text identifiers in one block
/// and in many; integers too sparse for the bitmap, whose table is held while the hashed
/// form is built), the bitmap's table, and the hash function's parts beside the item
/// counts (text identifiers in one block); where the blocks read at once take 20 MiB or
/// more, beside one worker of the dictionary (several blocks of 4 MiB on 4 and 8
/// threads, one block of 24 MiB); and where the bitmap of integer identifiers is tried,
/// then given up at an identifier of 5,000,000,000 (one block, on 1 and 3 threads).
#[test]
fn builds_reach_their_cut_at_the_least_they_are_admitted_in() {
    let case = |rows, nodes, block, (directed, in_adjacency), names, cores| Case {
        rows,
        nodes,
        block,
        directed,
        in_adjacency,
        names,
        cores,
    };
    let (integers, text) = (Names::INTEGERS, Names::TEXT);
    for c in [
        case(687, 218_545, 8_931, (false, false), integers, 1),
        case(19_575, 280_269, 35_956, (false, false), text, 4),
        case(9_947, 91_532, 5_155, (true, false), text, 3),
        case(2_832, 97_598, 42_835, (true, true), text, 2),
        case(897, 146_775, 39_619, (true, false), integers, 4),
        case(301, 201_986, 4_288, (true, false), integers, 5),
        case(199_946, 295_661, 3_855_049, (true, true), text, 1),
        case(2_000_000, 1_000, 4 << 20, (false, false), integers, 4),
        case(2_000_000, 1_000, 4 << 20, (false, false), integers, 8),
        case(2_000_000, 1_000, 24 << 20, (false, false), integers, 1),
        case(5_000, 50_000, 1 << 20, (false, false), Names::Tail, 1),
        case(5_000, 50_000, 1 << 20, (false, false), Names::Tail, 3),
        case(3_000, 50_000, 1 << 20, (false, false), Names::Tail, 1),
    ] {
        let (text, input) = c.input();
        let least = admitted_least(&input, c.cores);
        let at = gated(&text, c.block, &input, c.cores, least);
        assert!(
            matches!(at, Built::Done(_) | Built::AtCut { .. }),
            "{c:?} at {least}: {at:?}"
        );
    }
}

/// Integer identifiers far above the keys the input can hold end the bitmap at once: the
/// plan counts its table, not the segments up to them (1,000 rows over identifiers from
/// 1,000,000,000, which a budget of 6 MB holds, were admitted in 278 MB), and it counts
/// the same with identifiers from 2^32, which the bitmap never holds.
#[test]
fn far_integers_are_planned_as_the_hashed_form() {
    let least = |from| {
        let c = Case {
            rows: 1_000,
            nodes: 100_000,
            block: 1 << 20,
            directed: false,
            in_adjacency: false,
            names: Names::Integers { from },
            cores: 1,
        };
        let (text, input) = c.input();
        let least = admitted_least(&input, 1);
        let at = gated(&text, c.block, &input, 1, least);
        assert!(matches!(at, Built::Done(_)), "{c:?} at {least}: {at:?}");
        least
    };
    assert_eq!(least(1_000_000_000), least(1 << 32));
}

/// A random input of the sweep, from `seed`.
fn case(seed: u64) -> Case {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut draw = |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    let rows = if draw(4) == 0 {
        40_000 + draw(260_000)
    } else {
        1 + draw(20_000)
    };
    let block = if draw(4) == 0 {
        65_536 + usize::try_from(draw(4 << 20)).unwrap()
    } else {
        4_096 + usize::try_from(draw(61_440)).unwrap()
    };
    Case {
        rows,
        nodes: 1 + draw(300_000),
        block,
        directed: draw(2) == 0,
        in_adjacency: draw(2) == 0,
        names: if draw(2) == 0 {
            Names::TEXT
        } else {
            Names::INTEGERS
        },
        cores: 1 + usize::try_from(draw(8)).unwrap(),
    }
}

/// What builds at their admitted least do, input by input (`SWEEP=n` inputs).
#[test]
#[ignore = "a sweep that prints, for the record of a pull request"]
fn sweep_at_the_admitted_least() {
    let n: u64 = std::env::var("SWEEP")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    let mut failed = 0;
    for seed in 0..n {
        let c = case(seed);
        let (text, input) = c.input();
        let least = admitted_least(&input, c.cores);
        let at = gated(&text, c.block, &input, c.cores, least);
        let what = match &at {
            Built::Done(_) => "done".to_owned(),
            Built::AtCut { needs, exact, one } => {
                let then = gated(&text, c.block, &input, c.cores, *needs);
                let then = match then {
                    Built::Done(_) => "done".to_owned(),
                    other => format!("{other:?}"),
                };
                format!("at cut {needs} exact {exact} one {one:?}: then {then}")
            }
            other => format!("{other:?}"),
        };
        if matches!(at, Built::Failed { .. }) || what.contains("Failed") {
            failed += 1;
        }
        eprintln!(
            "{seed:>4} {c:?} blocks {} least {least}: {what}",
            input.sample.blocks
        );
    }
    eprintln!("{failed} of {n} failed");
}
