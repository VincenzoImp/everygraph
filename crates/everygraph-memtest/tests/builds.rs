// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every budget the plan of a build admits or names completes (P-15, P-22): a build
//! admitted before any work completes, or reaches its cut and is refused there with a
//! budget that completes. Builds run as the command line runs them: planned
//! (`planner::build`), admitted into a process ledger of their budget, and decided at
//! their cut through `planner::Checkpoint`, with another call taking what the ledger has
//! left once the claim is lowered there.

#![allow(clippy::print_stderr, reason = "the sweep prints what each input does")]

use std::num::NonZeroUsize;
use std::sync::{Arc, OnceLock};

use everygraph_core::{
    Budget, InsufficientBudget, Memory, MemoryAccountant, MemorySource, Pages, Rounding, par,
};
use everygraph_engine::planner::{self, BuildInput, Force, Machine, Origin, Request};
use everygraph_format::container::Provenance;
use everygraph_ingest::build::{
    BuildOptions, Cut, GraphOptions, MappedRows, Progress, Sample, Silent, build,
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

/// An input: `rows` random rows over `nodes` identifiers, read in blocks of `block`
/// bytes, named by integers or, with `text`, by text.
#[derive(Clone, Copy, Debug)]
struct Case {
    rows: u64,
    nodes: u64,
    block: usize,
    directed: bool,
    in_adjacency: bool,
    text: bool,
    cores: usize,
}

impl Case {
    /// The text and the input the planner reads.
    fn input(&self) -> (Vec<u8>, BuildInput) {
        let prefix = if self.text { "n" } else { "" };
        let mut state = self.rows ^ self.nodes;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) % self.nodes
        };
        let text: Vec<u8> = (0..self.rows)
            .flat_map(|_| format!("{prefix}{} {prefix}{}\n", next(), next()).into_bytes())
            .collect();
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
        if self.text {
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
    /// A reservation was refused with the build's own message, before its cut or past
    /// it.
    Failed { past_cut: bool, why: String },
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

/// The build of `text` as `input` on `cores` threads within `budget`.
fn gated(text: &[u8], block: usize, input: &BuildInput, cores: usize, budget: u64) -> Built {
    let plan = planner::build(input, &machine(cores), &request(budget)).unwrap();
    if !plan.fits() {
        return Built::Before;
    }
    let root = planner::process_ledger(budget, Pages::HEAP).unwrap();
    let (plan, claim) = plan.admit(&root).unwrap();
    let memory = Memory::from(claim);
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

/// Random inputs: up to 300,000 rows over up to 300,000 identifiers, integers or text,
/// in one block or many, directed with and without the in-adjacency, on 1 to 8 threads.
fn inputs() -> impl Strategy<Value = Case> {
    (
        prop_oneof![3 => 1_u64..20_000, 1 => 40_000_u64..300_000],
        1_u64..300_000,
        prop_oneof![3 => 4_096_usize..65_536, 1 => 65_536_usize..(4 << 20)],
        (any::<bool>(), any::<bool>(), any::<bool>()),
        1_usize..9,
    )
        .prop_map(
            |(rows, nodes, block, (directed, in_adjacency, text), cores)| Case {
                rows,
                nodes,
                block,
                directed,
                in_adjacency,
                text,
                cores,
            },
        )
}

/// Checks that `built`, the build of `case` read in `blocks` blocks at `budget`,
/// completed or was refused at its cut. Two refusals are left, each a box of #711: with
/// an in-adjacency to follow, one past the first cut, in the transposition, whose own cut
/// is not planned; and in several blocks, one of a holder that the input's distinct
/// identifiers size (the dictionary, the item counts, the blocks the counting pass reads
/// beside them): before the read, the plan estimates them from the first block.
fn reaches_its_cut(
    case: &Case,
    blocks: u64,
    budget: u64,
    built: &Built,
) -> Result<(), TestCaseError> {
    let follows = case.directed && case.in_adjacency;
    match built {
        Built::Done(_) | Built::AtCut { .. } => Ok(()),
        Built::Failed { past_cut: true, .. } if follows => Ok(()),
        Built::Failed {
            past_cut: false,
            why,
        } if blocks > 1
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
    /// out-adjacency's least, not called exact; past it the transposition, whose own cut
    /// is not planned, may still be refused.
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
        reaches_its_cut(&case, input.sample.blocks, least, &at)?;
        let Built::AtCut { needs, exact, one } = at else {
            return Ok(());
        };
        prop_assert_eq!(exact, !follows, "{:?}", case);
        let mut made = None;
        for budget in [needs, needs + above] {
            let built = gated(&text, block, &input, cores, budget);
            if follows {
                reaches_its_cut(&case, input.sample.blocks, budget, &built)?;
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
/// counts (text identifiers in one block).
#[test]
fn builds_reach_their_cut_at_the_least_they_are_admitted_in() {
    let case = |rows, nodes, block, (directed, in_adjacency, text), cores| Case {
        rows,
        nodes,
        block,
        directed,
        in_adjacency,
        text,
        cores,
    };
    for c in [
        case(687, 218_545, 8_931, (false, false, false), 1),
        case(19_575, 280_269, 35_956, (false, false, true), 4),
        case(9_947, 91_532, 5_155, (true, false, true), 3),
        case(2_832, 97_598, 42_835, (true, true, true), 2),
        case(897, 146_775, 39_619, (true, false, false), 4),
        case(301, 201_986, 4_288, (true, false, false), 5),
        case(199_946, 295_661, 3_855_049, (true, true, true), 1),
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
        text: draw(2) == 0,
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
