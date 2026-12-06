// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every budget the plan of a build admits or names completes (P-15, P-22): a build
//! admitted before any work completes, or reaches a checkpoint and is refused there with
//! a budget that completes. Builds run as the command line runs them: planned
//! (`planner::build`), admitted into a process ledger of their budget, and decided at
//! their checkpoints through `planner::Checkpoint` (the cut, and the transposition's cut
//! when the in-adjacency follows), with another call taking what the ledger has left
//! each time the claim is lowered there.

#![allow(clippy::print_stderr, reason = "the sweep prints what each input does")]

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::sync::{Arc, OnceLock};

use everygraph_core::{
    Budget, InsufficientBudget, Memory, MemoryAccountant, MemorySource, Pages, Rounding, par,
};
use everygraph_engine::planner::{self, BuildInput, Force, Machine, Origin, Request};
use everygraph_format::container::Provenance;
use everygraph_ingest::build::{
    BuildOptions, Cut, Duplicates, GraphOptions, MappedRows, Progress, Sample, Silent,
    Transposition, build, check,
};
use everygraph_ingest::hooks::open_with_chunk;
use everygraph_ingest::ids::{KeyKind, MemoryScratch};
use everygraph_ingest::text::{Header, TextOptions};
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

/// What an input stores beside its pairs, and how its rows fall.
#[derive(Clone, Copy, Debug)]
struct Shape {
    /// A weight and a time column, named in a header.
    weight: bool,
    time: bool,
    duplicates: Duplicates,
    /// The rows start at one of 8 identifiers, whose out-lists are long; or end at one,
    /// whose in-list is long.
    hubs: Option<Hubs>,
}

/// Which lists of the hubs of an input are long.
#[derive(Clone, Copy, Debug)]
enum Hubs {
    Out,
    In,
}

impl Shape {
    /// Pairs alone, from random rows.
    const PLAIN: Self = Self {
        weight: false,
        time: false,
        duplicates: Duplicates::Events,
        hubs: None,
    };
}

/// How the text of an input is read: a header, when it starts with one, names the
/// weight and time columns read.
fn text_options(text: &[u8]) -> TextOptions {
    let header = text.split(|&b| b == b'\n').next().unwrap_or_default();
    if !header.starts_with(b"source ") {
        return TextOptions::default();
    }
    let named = |name: &str| {
        let mut fields = header.split(|&b| b == b' ');
        fields.any(|f| f == name.as_bytes()).then(|| name.into())
    };
    TextOptions {
        header: Header::Present,
        weight: named("weight"),
        time: named("time"),
        ..TextOptions::default()
    }
}

/// An input: `rows` random rows over `nodes` identifiers named as `names` says, as
/// `shape` says, read in blocks of `block` bytes.
#[derive(Clone, Copy, Debug)]
struct Case {
    rows: u64,
    nodes: u64,
    block: usize,
    directed: bool,
    in_adjacency: bool,
    names: Names,
    shape: Shape,
    cores: usize,
}

impl Case {
    /// The text and the input the planner reads.
    fn input(&self) -> (Vec<u8>, BuildInput) {
        let shape = self.shape;
        let mut state = self.rows ^ self.nodes;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) % self.nodes
        };
        // The weight and the time of row `row`, and the end of its line.
        let columns = |row: u64| {
            let mut line = String::new();
            if shape.weight {
                line += &format!(" {}", f64::from(u32::try_from(row % 64).unwrap()) / 16.0);
            }
            if shape.time {
                line += &format!(" {}", row % 1_000);
            }
            line + "\n"
        };
        let mut text = Vec::new();
        if shape.weight || shape.time {
            text.extend_from_slice(b"source target");
            if shape.weight {
                text.extend_from_slice(b" weight");
            }
            if shape.time {
                text.extend_from_slice(b" time");
            }
            text.push(b'\n');
        }
        for row in 0..self.rows {
            let (s, t) = match (next(), next(), shape.hubs) {
                (s, t, Some(Hubs::Out)) => (s % 8, t),
                (s, _, Some(Hubs::In)) => (s, 0),
                (s, t, None) => (s, t),
            };
            let mut line = match self.names {
                Names::Integers { from } => format!("{} {}", from + s, from + t),
                Names::Tail => format!("{s} {t}"),
                Names::Text { long, pad } if row < long => {
                    let pad = "x".repeat(pad);
                    format!("l{pad}{s} l{pad}{t}")
                }
                Names::Text { .. } => format!("n{s} n{t}"),
            };
            line += &columns(row);
            text.extend_from_slice(line.as_bytes());
        }
        if matches!(self.names, Names::Tail) {
            let line = format!("5000000000 1{}", columns(self.rows));
            text.extend_from_slice(line.as_bytes());
        }
        let reader = open_with_chunk(
            MemorySource::new(&text[..]),
            &text_options(&text),
            self.block,
        )
        .unwrap();
        let sample = Sample::of(&reader).unwrap().unwrap();
        let graph = GraphOptions {
            directed: self.directed,
            duplicates: shape.duplicates,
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

/// The distinct identifiers of `text`: the first two fields of each row, past a header.
fn distinct(text: &[u8]) -> u64 {
    let rows = text.split(|&b| b == b'\n');
    let names: HashSet<&[u8]> = rows
        .filter(|row| !row.starts_with(b"source "))
        .flat_map(|row| row.split(|&b| b == b' ').take(2))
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
    /// Refused at a checkpoint, naming this budget on its threads, called exact or not,
    /// and this one on one thread when it names one apart.
    AtCut {
        needs: u64,
        exact: bool,
        one: Option<u64>,
    },
    /// A reservation was refused with the build's own message, before its cut or past
    /// it.
    Failed { past_cut: bool, why: String },
}

/// The progress of a build that, each time its claim is lowered at a checkpoint, gives
/// all the process's ledger has left to another call.
struct Rival<'a> {
    checkpoint: &'a planner::Checkpoint<'a>,
    root: &'a Arc<Budget>,
    others: [OnceLock<Budget>; 2],
}

impl Rival<'_> {
    /// Another call takes what the ledger has left after checkpoint `at`.
    fn take(&self, at: usize) {
        let left = self.root.available();
        let other = Budget::within(self.root, left, left).expect("what the ledger has left");
        assert!(self.others[at].set(other).is_ok(), "one checkpoint {at}");
    }
}

impl Progress for Rival<'_> {
    fn checkpoint(&self, cut: &Cut<'_>) -> Result<MappedRows, InsufficientBudget> {
        let rows = self.checkpoint.checkpoint(cut)?;
        self.take(0);
        Ok(rows)
    }

    fn transposition(&self, cut: &Transposition<'_>) -> Result<(), InsufficientBudget> {
        self.checkpoint.transposition(cut)?;
        self.take(1);
        Ok(())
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
    let memory = Memory::from(claim);
    let reader = open_with_chunk(MemorySource::new(text), &text_options(text), block).unwrap();
    let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
    let rival = Rival {
        checkpoint: &checkpoint,
        root: &root,
        others: [OnceLock::new(), OnceLock::new()],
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
            past_cut: rival.others[0].get().is_some(),
            why: e.to_string(),
        },
        (Ok(_), Some(refusal)) => panic!("a build that completed was refused: {refusal:?}"),
    }
}

/// The bytes of the graph of `text` as `input` built on `cores` threads with no limit.
fn unlimited(text: &[u8], block: usize, input: &BuildInput, cores: usize) -> Vec<u8> {
    let reader = open_with_chunk(MemorySource::new(text), &text_options(text), block).unwrap();
    let mut options = input.options;
    options.threads = threads(cores);
    par::with_threads(threads(cores), || {
        build(
            &reader,
            &options,
            &Memory::unlimited(),
            &MemoryScratch,
            MemorySource::new(Vec::new()),
            &Silent,
        )
        .and_then(|u| u.commit(Provenance::default()))
        .map(|(sink, _)| sink.into_inner())
    })
    .unwrap()
    .unwrap()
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

/// The shapes of random inputs: no column, a weight, a time or both, under each
/// `duplicates` option; rows from 8 hubs one time in three, and into one one time in
/// three.
fn shapes() -> impl Strategy<Value = Shape> {
    let duplicates = prop_oneof![
        Just(Duplicates::Events),
        Just(Duplicates::Sum),
        Just(Duplicates::Collapse)
    ];
    let hubs = prop_oneof![Just(None), Just(Some(Hubs::Out)), Just(Some(Hubs::In))];
    (any::<(bool, bool)>(), duplicates, hubs).prop_map(|((weight, time), duplicates, hubs)| Shape {
        weight,
        time,
        duplicates,
        hubs,
    })
}

/// Random inputs: up to 300,000 rows in blocks of up to 4 MiB, or up to 2,500,000 rows
/// in blocks of 4 to 24 MiB, which a few threads read 20 MiB or more at once; over up to
/// 300,000 identifiers named as [`names`] says, shaped as [`shapes`] says, directed with
/// and without the in-adjacency, on 1 to 8 threads. Rows into one identifier come by the
/// 100,000 at least, with the in-adjacency that holds them: the transposition's cut
/// binds.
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
        shapes(),
        1_usize..9,
    )
        .prop_map(
            |((rows, block), nodes, (directed, in_adjacency), names, shape, cores)| {
                let (rows, directed, in_adjacency) = match shape.hubs {
                    Some(Hubs::In) => (rows.max(100_000 + rows % 200_000), true, true),
                    _ => (rows, directed, in_adjacency),
                };
                Case {
                    rows,
                    nodes,
                    block,
                    directed,
                    in_adjacency,
                    names,
                    shape,
                    cores,
                }
            },
        )
}

/// The holders a build sizes before its cut by the input's distinct identifiers: the
/// dictionary's, the item counts, and the blocks the counting pass reads beside them.
const PER_NODE: [&str; 8] = [
    "id dictionary distinct keys",
    "id dictionary write buffers",
    "id dictionary hash function",
    "id dictionary order bucket",
    "id dictionary renumbering",
    "id dictionary dense bitmap",
    "item counts",
    "text blocks in flight",
];

/// Whether `why` is the ledger's refusal of one of [`PER_NODE`].
fn per_node(why: &str) -> bool {
    let Some((needed, rest)) = why.split_once(" bytes needed for ") else {
        return false;
    };
    let Some((purpose, _)) = rest.split_once(" but only ") else {
        return false;
    };
    needed.parse::<u64>().is_ok() && PER_NODE.contains(&purpose)
}

/// Checks that `built`, the build of `case` (`text`, sampled as `sample`) at `budget`,
/// completed or was refused at a checkpoint. One refusal is left, a box of #711: in
/// several blocks, before the cut, the ledger's refusal of a holder that the input's
/// distinct identifiers size ([`PER_NODE`]) when the first block estimates fewer than
/// there are.
fn reaches_its_cut(
    case: &Case,
    (text, sample): (&[u8], &Sample),
    budget: u64,
    built: &Built,
) -> Result<(), TestCaseError> {
    match built {
        Built::Done(_) | Built::AtCut { .. } => Ok(()),
        Built::Failed {
            past_cut: false,
            why,
        } if sample.blocks > 1 && sample.nodes < distinct(text) && per_node(why) => Ok(()),
        other => Err(TestCaseError::fail(format!(
            "{case:?} at {budget}: {other:?}"
        ))),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases(8)))]

    /// Every budget the plan of a build admits or names completes (P-15, P-22). One byte
    /// below the least it admits, it is refused before any work; at that least it does
    /// not fail before its cut ([`reaches_its_cut`]): it completes, or a checkpoint
    /// refuses it and names a budget. With an in-adjacency to follow, the first cut names
    /// the out-adjacency's least, not called exact: there the build completes or the
    /// transposition's cut refuses it with an exact budget. The exact budget, and any
    /// larger one, completes, and so does the budget named on one thread; a byte below
    /// it, the same checkpoint refuses it again and names the same budget. Every build
    /// that completes makes the bytes of a build with no limit.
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
        let sampled = (&text[..], &input.sample);
        let unlimited = unlimited(&text, block, &input, cores);
        let done = |budget: u64, built: Built| match built {
            Built::Done(bytes) => {
                prop_assert!(bytes == unlimited, "{:?} at {}: the graph differs from the one built with no limit", case, budget);
                Ok(())
            }
            other => Err(TestCaseError::fail(format!("{case:?} at {budget}: {other:?}"))),
        };
        let at = gated(&text, block, &input, cores, least);
        reaches_its_cut(&case, sampled, least, &at)?;
        let (needs, one) = match at {
            Built::AtCut { needs, exact: false, .. } => {
                prop_assert!(follows, "{:?} at {}: not exact", case, least);
                match gated(&text, block, &input, cores, needs) {
                    Built::AtCut { needs: then, exact: true, one } => (then, one),
                    built => return done(needs, built),
                }
            }
            Built::AtCut { needs, exact: true, one } => (needs, one),
            Built::Done(_) => return done(least, at),
            Built::Failed { .. } | Built::Before => return Ok(()),
        };
        for budget in [needs, needs + above] {
            done(budget, gated(&text, block, &input, cores, budget))?;
        }
        let below = gated(&text, block, &input, cores, needs - 1);
        prop_assert!(
            matches!(below, Built::AtCut { needs: n, exact: true, .. } if n == needs),
            "{:?} at {}: {:?}", case, needs - 1, below
        );
        if let Some(one) = one {
            let alone = gated(&text, block, &input, 1, one);
            prop_assert!(matches!(alone, Built::Done(_)), "{:?} on 1 thread at {}: {:?}", case, one, alone);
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
        shape: Shape::PLAIN,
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
            shape: Shape::PLAIN,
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
        shape: Shape::PLAIN,
        cores: 1 + usize::try_from(draw(8)).unwrap(),
    }
}

/// What builds at their admitted least do, input by input (`SWEEP=n` inputs): each
/// budget a checkpoint names is built in turn, until one completes or fails.
#[test]
#[ignore = "a sweep that prints, for the record of a pull request"]
fn sweep_at_the_admitted_least() {
    let n: u64 = std::env::var("SWEEP")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    let (mut before, mut after) = (0, 0);
    for seed in 0..n {
        let c = case(seed);
        let (text, input) = c.input();
        let least = admitted_least(&input, c.cores);
        let mut budget = least;
        let mut what = String::new();
        for _ in 0..3 {
            match gated(&text, c.block, &input, c.cores, budget) {
                Built::Done(_) => {
                    what.push_str("done");
                    break;
                }
                Built::AtCut { needs, exact, one } => {
                    what.push_str(&format!("at cut {needs} exact {exact} one {one:?}; "));
                    budget = needs;
                }
                Built::Failed { past_cut, why } => {
                    if past_cut {
                        after += 1;
                    } else {
                        before += 1;
                    }
                    what.push_str(&format!("FAILED past cut {past_cut} at {budget}: {why}"));
                    break;
                }
                Built::Before => {
                    what.push_str(&format!("FAILED: refused before any work at {budget}"));
                    after += 1;
                    break;
                }
            }
        }
        eprintln!(
            "{seed:>4} {c:?} blocks {} least {least}: {what}",
            input.sample.blocks
        );
    }
    eprintln!("{n} inputs: {before} failed before the cut, {after} after it");
}
