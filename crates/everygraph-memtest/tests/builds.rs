// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every budget the plan of a build admits or names completes (P-15, P-22): a build
//! admitted before any work completes, or reaches a checkpoint and is refused there with
//! a budget that completes. Builds run as the command line runs them: planned
//! (`planner::build`), admitted into a process ledger of their budget, and decided at
//! their checkpoints through `planner::Checkpoint` (the identifiers read, the cut, and the
//! transposition's cut when the in-adjacency follows), with another call taking what the
//! ledger has left each time the claim is lowered there.

#![allow(clippy::print_stderr, reason = "the sweep prints what each input does")]

use std::num::NonZeroUsize;
use std::sync::{Arc, OnceLock};

use everygraph_core::{
    Budget, InsufficientBudget, Memory, MemoryAccountant, MemorySource, Pages, Rounding, par,
};
use everygraph_engine::planner::{self, BuildInput, Force, Machine, Origin, Request};
use everygraph_format::container::Provenance;
use everygraph_ingest::build::{
    BuildOptions, Cut, Duplicates, GraphOptions, Identifiers, MappedRows, Progress, Sample, Silent,
    Transposition, build, check,
};
use everygraph_ingest::hooks::{key_hash, open_with_chunk};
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
    /// Integers from 0, `step` apart: the bitmap of integer identifiers holds them in
    /// arrays or in bitmaps, a first block does not show how many, and the dense rule
    /// keeps it or not; or it ends where they pass its limit.
    Spread { step: u64 },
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
                Names::Spread { step } => format!("{} {}", s * step, t * step),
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
        let input = input_of(&text, self.block, options);
        (text, input)
    }
}

/// The input the planner reads of `text`, read in blocks of `block` bytes, built with
/// `options`.
fn input_of(text: &[u8], block: usize, options: BuildOptions) -> BuildInput {
    let reader = open_with_chunk(MemorySource::new(text), &text_options(text), block).unwrap();
    BuildInput {
        sample: Sample::of(&reader).unwrap().unwrap(),
        options,
        python: "eg.read(\"e.txt\", ".to_owned(),
    }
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
        at: At,
        needs: u64,
        exact: bool,
        one: Option<u64>,
    },
    /// A reservation was refused with the build's own message, before its cut or past
    /// it.
    Failed { past_cut: bool, why: String },
}

/// The checkpoint that refused a build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    /// Once its identifiers are read: it names a budget that reaches its cut.
    Identifiers,
    /// Once its dictionary failed on its budget, the identifiers read: planned again with
    /// what holds whatever they are. Identifiers chosen against the hash end here, and
    /// others only where they fall beyond a bound of the plan.
    Replanned,
    /// Its cut, or the transposition's.
    Cut,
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
    fn identifiers(&self, read: &Identifiers) -> Result<(), InsufficientBudget> {
        self.checkpoint.identifiers(read)
    }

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
            let identified = checkpoint.identified().is_some_and(|p| !p.fits());
            Built::AtCut {
                at: match (checkpoint.replanned(), identified) {
                    (true, _) => At::Replanned,
                    (false, true) => At::Identifiers,
                    (false, false) => At::Cut,
                },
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
/// or from at or above 2^32, with a last one at 5,000,000,000, or spread 2 to 5,000
/// apart; text, with long names first.
fn names() -> impl Strategy<Value = Names> {
    prop_oneof![
        3 => Just(Names::INTEGERS),
        1 => (1_u64 << 30..1 << 40).prop_map(|from| Names::Integers { from }),
        1 => Just(Names::Tail),
        2 => prop_oneof![2_u64..64, 64_u64..5_000].prop_map(|step| Names::Spread { step }),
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

/// Whether `built` completed or was refused at a checkpoint, its dictionary not having
/// failed on its budget: what a build of identifiers not chosen against the hash does.
fn decided(built: &Built) -> bool {
    match built {
        Built::Done(_) => true,
        Built::AtCut { at, .. } => *at != At::Replanned,
        Built::Before | Built::Failed { .. } => false,
    }
}

/// Checks that `built`, the build of `case` at `budget`, completed or was refused at a
/// checkpoint ([`decided`]).
fn reaches_its_cut(case: &Case, budget: u64, built: &Built) -> Result<(), TestCaseError> {
    if decided(built) {
        return Ok(());
    }
    let why = format!("{case:?} at {budget}: {built:?}");
    Err(TestCaseError::fail(why))
}

/// Follows the refusals of the build of `case` from `budget`, where it is `built`, that
/// name a least, not an exact budget: each names a larger budget, which the build passes
/// that checkpoint in, and completes, or is refused at a later one. Once its identifiers
/// are read the build is refused with the least that reaches its cut; at the first cut,
/// with an in-adjacency to follow, with the least its out-adjacency needs. The least
/// named on one thread once the identifiers are read reaches the cut on one thread.
/// Returns the last budget and how the build ended there.
fn follow(
    case: &Case,
    input: &BuildInput,
    text: &[u8],
    (mut budget, mut built): (u64, Built),
) -> Result<(u64, Built), TestCaseError> {
    let follows = case.directed && case.in_adjacency;
    let mut last = None;
    while let Built::AtCut {
        at,
        needs,
        exact: false,
        one,
    } = built
    {
        prop_assert!(needs > budget, "{:?} at {}: names {}", case, budget, needs);
        if let (At::Identifiers, Some(one)) = (at, one) {
            let alone = gated(text, case.block, input, 1, one);
            reaches_its_cut(case, one, &alone)?;
            prop_assert!(
                !matches!(
                    alone,
                    Built::AtCut {
                        at: At::Identifiers,
                        ..
                    }
                ),
                "{:?} on 1 thread at {}: {:?}",
                case,
                one,
                alone
            );
        }
        prop_assert!(
            at == At::Identifiers || follows,
            "{:?} at {}: not exact",
            case,
            budget
        );
        prop_assert!(
            last.is_none_or(|l| l == At::Identifiers && at == At::Cut),
            "{:?} at {}: {:?} after {:?}",
            case,
            budget,
            at,
            last
        );
        last = Some(at);
        budget = needs;
        built = gated(text, case.block, input, case.cores, budget);
        reaches_its_cut(case, budget, &built)?;
    }
    Ok((budget, built))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases(8)))]

    /// Every budget the plan of a build admits or names completes (P-15, P-22). One byte
    /// below the least it admits, it is refused before any work; at that least no
    /// reservation fails ([`reaches_its_cut`]): it completes, or a checkpoint refuses it
    /// and names a budget. A refusal once the identifiers are read names a budget that
    /// reaches the cut, and with an in-adjacency to follow the first cut names the
    /// out-adjacency's least, neither called exact: there the build completes or a later
    /// checkpoint refuses it ([`follow`]), up to an exact budget. The exact budget, and
    /// any larger one, completes, and so does the budget named on one thread; a byte
    /// below it, the same checkpoint refuses it again and names the same budget. Every
    /// build that completes makes the bytes of a build with no limit.
    #[test]
    fn every_budget_a_build_admits_or_names_completes(
        case in inputs(),
        above in 0_u64..(4 << 20),
    ) {
        let (text, input) = case.input();
        let (block, cores) = (case.block, case.cores);
        let least = admitted_least(&input, cores);
        prop_assert_eq!(gated(&text, block, &input, cores, least - 1), Built::Before);
        let unlimited = unlimited(&text, block, &input, cores);
        let done = |budget: u64, built: Built| match built {
            Built::Done(bytes) => {
                prop_assert!(bytes == unlimited, "{:?} at {}: the graph differs from the one built with no limit", case, budget);
                Ok(())
            }
            other => Err(TestCaseError::fail(format!("{case:?} at {budget}: {other:?}"))),
        };
        let at = gated(&text, block, &input, cores, least);
        reaches_its_cut(&case, least, &at)?;
        let (needs, one) = match follow(&case, &input, &text, (least, at))? {
            (_, Built::AtCut { needs, exact: true, one, .. }) => (needs, one),
            (budget, built) => return done(budget, built),
        };
        for budget in [needs, needs + above] {
            done(budget, gated(&text, block, &input, cores, budget))?;
        }
        let below = gated(&text, block, &input, cores, needs - 1);
        prop_assert!(
            matches!(below, Built::AtCut { needs: n, exact: true, at: At::Cut, .. } if n == needs),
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
        assert!(decided(&at), "{c:?} at {least}: {at:?}");
    }
}

/// A build whose first block counts far fewer identifiers than the input has is decided
/// once its identifiers are read, before its dictionary is built: refused there with the
/// least that reaches its cut, where it completes or is refused with an exact budget that
/// completes. Admitted at its least on the first block's count, this input was refused
/// inside the dictionary's passes ("id dictionary distinct keys"): text whose first rows
/// name long identifiers (9,345 rows, 139 blocks, 340 identifiers estimated of 9,212).
/// Plain text in 9 blocks whose first block counts 19,382 identifiers of 20,487 completes
/// in the least it is admitted in: its identifiers, each counted once for a table that
/// takes it, not as often as it is read, fit what the plan counted.
#[test]
fn a_build_whose_first_block_undercounts_its_identifiers_is_decided_once_they_are_read() {
    let long_first = Case {
        rows: 9_345,
        nodes: 165_989,
        block: 32_941,
        directed: true,
        in_adjacency: false,
        names: Names::Text {
            long: 4_781,
            pad: 464,
        },
        shape: Shape {
            time: true,
            duplicates: Duplicates::Sum,
            hubs: Some(Hubs::Out),
            ..Shape::PLAIN
        },
        cores: 2,
    };
    let plain = Case {
        rows: 15_151,
        nodes: 36_267,
        block: 22_562,
        directed: false,
        in_adjacency: true,
        names: Names::TEXT,
        shape: Shape {
            duplicates: Duplicates::Collapse,
            ..Shape::PLAIN
        },
        cores: 3,
    };
    {
        let (text, input) = plain.input();
        let least = admitted_least(&input, plain.cores);
        let done = gated(&text, plain.block, &input, plain.cores, least);
        assert!(
            done == Built::Done(unlimited(&text, plain.block, &input, plain.cores)),
            "{plain:?} at {least}: {done:?}"
        );
    }
    for c in [long_first] {
        let (text, input) = c.input();
        let least = admitted_least(&input, c.cores);
        let at = gated(&text, c.block, &input, c.cores, least);
        assert!(
            matches!(
                at,
                Built::AtCut {
                    at: At::Identifiers,
                    exact: false,
                    ..
                }
            ),
            "{c:?} at {least}: {at:?}"
        );
        let (budget, built) = follow(&c, &input, &text, (least, at)).unwrap();
        let budget = match built {
            Built::AtCut {
                needs, exact: true, ..
            } => needs,
            _ => budget,
        };
        let done = gated(&text, c.block, &input, c.cores, budget);
        assert!(
            done == Built::Done(unlimited(&text, c.block, &input, c.cores)),
            "{c:?} at {budget}: {done:?}"
        );
    }
}

/// The checkpoints that refuse the builds of `text`, its identifiers text (`kind`) or
/// detected, read in blocks of `block` bytes on `cores` threads, from the least they are
/// admitted in: each budget a checkpoint names is larger and is built in turn, and the
/// last completes with the bytes of a build with no limit.
fn refused_from_its_least(
    text: &[u8],
    block: usize,
    cores: usize,
    kind: Option<KeyKind>,
) -> Vec<At> {
    let mut options = BuildOptions::new(GraphOptions::default(), threads(1));
    options.ids.kind = kind;
    let input = input_of(text, block, options);
    let mut budget = admitted_least(&input, cores);
    let mut refused = Vec::new();
    while refused.len() < 4 {
        match gated(text, block, &input, cores, budget) {
            Built::Done(bytes) => {
                eprintln!("at {budget}: done");
                assert!(
                    bytes == unlimited(text, block, &input, cores),
                    "at {budget}"
                );
                return refused;
            }
            Built::AtCut { at, needs, .. } if needs > budget => {
                eprintln!("at {budget}: {at:?} names {needs}");
                refused.push(at);
                budget = needs;
            }
            other => panic!("at {budget}: {other:?}"),
        }
    }
    panic!("no budget named completes: {refused:?}");
}

/// Text of 300,000 identifiers `<prefix><i>`, one in 700 of them 60,000 bytes long (429):
/// 100 short ones, then the long ones, then the rest, each in two rows.
fn rare_long(prefix: &str) -> Vec<u8> {
    let long = |i: &u64| i.is_multiple_of(700);
    let all = 0..300_000_u64;
    let short = all.clone().filter(|i| !long(i));
    let order = (short.clone().take(100))
        .chain(all.filter(long))
        .chain(short.skip(100));
    let keys: Vec<Vec<u8>> = order
        .map(|i| {
            let mut key = format!("{prefix}{i}").into_bytes();
            if long(&i) {
                key.resize(60_000, b'x');
            }
            key
        })
        .collect();
    let mut text = Vec::new();
    for pair in keys.windows(2) {
        text.extend_from_slice(&pair.join(&b' '));
        text.push(b'\n');
    }
    text
}

/// Identifiers not chosen against the hash complete at the budget named once they are
/// read, and their dictionary never fails on its budget: a sketch of 4,096 identifiers
/// keeps 6 of 429 long ones among 300,000 on average, and none with these prefixes (about one
/// input in 350). The long ones come together in the identifiers' order, in one bucket
/// of the dictionary's order, which holds them all: where a bin with none kept counts
/// 4 in 4,096 of the identifiers, 317, the dictionary fails at the budget named
/// ("57213970 bytes needed for id dictionary order bucket"). In blocks of 1 MiB on 2
/// threads.
#[test]
fn long_identifiers_a_sketch_keeps_none_of_complete_at_the_budget_named() {
    for prefix in ["n24_", "n468_"] {
        let refused = refused_from_its_least(&rare_long(prefix), 1 << 20, 2, Some(KeyKind::Bytes));
        assert_eq!(refused, [At::Identifiers], "{prefix}");
    }
}

/// Text whose first block of 64 KiB names 2 identifiers (`a b` repeated), then the
/// identifiers `k<i>` of `0..n` that `keep` keeps, `len(i)` bytes long, in rows of two.
fn after_two(n: u64, len: impl Fn(u64) -> usize, keep: impl Fn(&[u8]) -> bool) -> Vec<u8> {
    let mut text = b"a b\n".repeat(16 << 10);
    let mut row = Vec::new();
    for i in 0..n {
        let mut key = format!("k{i}").into_bytes();
        key.resize(len(i).max(key.len()), b'x');
        if keep(&key) {
            row.push(key);
        }
        if row.len() == 2 {
            text.extend_from_slice(&row.join(&b' '));
            text.push(b'\n');
            row.clear();
        }
    }
    text
}

/// Identifiers chosen against the dictionary's hash with seed 0, whose first block names
/// 2, end in a refusal at a checkpoint, and each budget named completes (2 threads,
/// blocks of 64 KiB). A sketch that disagrees with its sample is read again with the
/// next seed, and the build is decided once its identifiers are read, as any other:
/// (a) 150,000 identifiers, those whose hash has its top bit set, which the sketch
/// counts as 8,478; (b) 300,000, one in six of 1,000 bytes and those whose hash is in
/// the lowest 1/32 left out, so that no long one is in the sketch. (c) 400,000, those
/// whose hash has its top bit set with seeds 0 to 2: every seed disagrees, and the build
/// is planned from the identifiers read, wherever they fall, and built with seed 3.
/// (d) 230,000 against both halves of the hash: of those whose hash is below 2^61 the
/// first 6,000, of the others those the sample leaves out. The sketch counts a quarter
/// of them and agrees with its sample; the dictionary then fails on its budget, and the
/// build is planned again from the identifiers read, wherever they fall: the one refusal
/// of that kind, and the budget it names completes.
#[test]
fn identifiers_chosen_against_the_hash_complete_at_a_budget_named() {
    let hi = |key: &[u8], seed| key_hash(key, seed).0;
    let top = after_two(150_000, |_| 0, |k| hi(k, 0) >> 63 == 1);
    let len = |i: u64| if i.is_multiple_of(6) { 1_000 } else { 0 };
    let long_hidden = after_two(300_000, len, |k| k.len() < 1_000 || hi(k, 0) >> 59 != 0);
    let every_seed = after_two(
        400_000,
        |_| 0,
        |k| (0..3).all(|seed| hi(k, seed) >> 63 == 1),
    );
    let low = std::cell::Cell::new(0);
    let both_halves = after_two(
        230_000,
        |_| 0,
        |k| {
            let (hi, lo) = key_hash(k, 0);
            if hi >> 61 == 0 {
                low.set(low.get() + 1);
                low.get() <= 6_000
            } else {
                lo.trailing_zeros() < 10
            }
        },
    );
    let decided = [At::Identifiers];
    for (text, refused) in [
        (top, &decided[..]),
        (long_hidden, &decided[..]),
        (every_seed, &decided[..]),
        (both_halves, &[At::Identifiers, At::Replanned][..]),
    ] {
        let from_its_least = refused_from_its_least(&text, 64 << 10, 2, Some(KeyKind::Bytes));
        assert_eq!(from_its_least, refused);
    }
}

/// Integer identifiers far above the keys the input can hold end the bitmap at once: the
/// plan counts the set with no identifier, not a bitmap up to them. 1,000 rows over
/// identifiers from 1,000,000,000 are admitted in the least of the same rows over
/// identifiers from 2^32, which the bitmap never holds.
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
        names: match draw(3) {
            0 => Names::TEXT,
            1 => Names::INTEGERS,
            _ => Names::Spread {
                step: 2 + draw(5_000),
            },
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
    let (mut before, mut after, mut replanned) = (0, 0, 0);
    for seed in 0..n {
        let c = case(seed);
        let (text, input) = c.input();
        let least = admitted_least(&input, c.cores);
        let mut budget = least;
        let mut what = String::new();
        for _ in 0..4 {
            match gated(&text, c.block, &input, c.cores, budget) {
                Built::Done(_) => {
                    what.push_str("done");
                    break;
                }
                Built::AtCut {
                    at,
                    needs,
                    exact,
                    one,
                } => {
                    what.push_str(&format!("at {at:?} {needs} exact {exact} one {one:?}; "));
                    replanned += u64::from(at == At::Replanned);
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
    eprintln!(
        "{n} inputs: {before} failed before the cut, {after} after it, {replanned} planned again"
    );
}

/// Integer identifiers whose first block is dense (87,000 rows `2i 2i+1` in blocks of
/// 1 MiB) and whose later blocks name 3,000 more, 65,536 apart (`0 k*65536` among 8 MiB
/// of `5 7`), all below the bitmap's limit.
fn sparse_after_a_dense_block() -> Vec<u8> {
    let mut text = Vec::new();
    for i in 0..87_000_u64 {
        text.extend_from_slice(format!("{} {}\n", 2 * i, 2 * i + 1).as_bytes());
    }
    let filler = (8_usize << 20) / 4 / 3_000;
    for k in 1..=3_000_u64 {
        text.extend_from_slice(&b"5 7\n".repeat(filler));
        text.extend_from_slice(format!("0 {}\n", k * 65_536).as_bytes());
    }
    text
}

/// Integer identifiers whose first block of 64 KiB names 2 (`0 1` repeated), then `n`
/// more, `step` apart, in rows of two.
fn integers_after_two(n: u64, step: u64) -> Vec<u8> {
    let mut text = b"0 1\n".repeat(16 << 10);
    for i in (0..n).step_by(2) {
        text.extend_from_slice(format!("{} {}\n", i * step, (i + 1) * step).as_bytes());
    }
    text
}

/// The bitmap of integer identifiers takes what its identifiers give wherever they fall,
/// 260 bytes for a range of 65,536 that has at most 96 of them, and a budget that does
/// not hold it beside the blocks read is decided at a checkpoint, as any other.
/// Identifiers 65,536 apart after a dense first block reach the cut at the admitted
/// least on 1 and 4 threads. 2,000,000 identifiers after a first block that names 2,
/// 48 apart (the dense rule keeps their bitmap, of 12 MB) and 1,000 apart (hashed, from
/// a set of 9 MB), which the admitted least does not hold: the identifiers are counted
/// without it and the build is refused once they are read, naming a budget that holds
/// the bitmap and reaches the cut. And 6,000 identifiers 65,536 apart among 16 MiB of
/// `5 7` after a first block of it, in blocks of 4 MiB on one thread: the budget named
/// once they are read is the one that holds a block, their bitmap and one worker, with
/// nothing to spare, and reaches the cut.
#[test]
fn a_bitmap_larger_than_the_first_block_gives_is_decided_at_a_checkpoint() {
    for cores in [1, 4] {
        let refused = refused_from_its_least(&sparse_after_a_dense_block(), 1 << 20, cores, None);
        assert_eq!(refused, [At::Cut], "{cores} threads");
    }
    for step in [48, 1_000] {
        let text = integers_after_two(2_000_000, step);
        let refused = refused_from_its_least(&text, 64 << 10, 2, None);
        assert_eq!(refused, [At::Identifiers, At::Cut], "{step} apart");
    }
    let mut text = b"5 7\n".repeat(1 << 20);
    for k in 1..=6_000_u64 {
        text.extend_from_slice(&b"5 7\n".repeat(500));
        text.extend_from_slice(format!("0 {}\n", k * 65_536).as_bytes());
    }
    let refused = refused_from_its_least(&text, 4 << 20, 1, None);
    assert_eq!(
        refused,
        [At::Identifiers, At::Cut],
        "one worker beside a block"
    );
}
