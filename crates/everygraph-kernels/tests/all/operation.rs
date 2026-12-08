// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the engine plans a call with, from its entry (`everygraph_kernels::operation`):
//! a byte formula as one count times a size, and the checkpoint that an entry declares
//! and that its run's lanes carry to the kernel. The engine's planning at the
//! checkpoint is tested in `everygraph-engine` (`tests/declared`).

#![forbid(unsafe_code)]

use everygraph_core::{InsufficientBudget, Memory};
use everygraph_kernels::edge_map::{EdgeMap, Raw, Settings};
use everygraph_kernels::operation::{Bytes, Checkpoint, Counted, Counts, KernelInput, ListCounts};

/// A formula's value is each of its sizes times its count, plus its fixed part, however
/// it is built. It has one term when exactly one of its sizes per node, per entry and
/// per worker is not 0 and it has no fixed part: that size and its own count.
#[test]
fn a_formula_is_its_sizes_times_their_counts() {
    let counts = Counts {
        nodes: 7,
        entries: 11,
        max_degree: 3,
        directed: false,
        in_lists: false,
        repeats: false,
        workers: 13,
    };
    let sizes = [0, 1, 5];
    let formulas = sizes.iter().flat_map(|&n| sizes.map(|e| (n, e)));
    let formulas = formulas.flat_map(|(n, e)| sizes.map(|w| (n, e, w)));
    for (per_node, per_entry, per_worker, fixed) in
        formulas.flat_map(|(n, e, w)| [0, 1].map(|f| (n, e, w, f)))
    {
        let bytes = Bytes::nodes(per_node)
            .and_entries(per_entry)
            .and_workers(per_worker)
            .and(fixed);
        let fixed_first = Bytes::fixed(fixed)
            .and_entries(per_entry)
            .and_workers(per_worker);
        assert_eq!(
            fixed_first,
            Bytes {
                per_node: 0,
                ..bytes
            }
        );
        let terms = [
            (u64::from(counts.nodes), per_node),
            (counts.entries, per_entry),
            (counts.workers, per_worker),
        ];
        let mut set = terms.iter().filter(|(_, size)| *size > 0);
        let one = match (set.next(), set.next(), fixed) {
            (Some(&term), None, 0) => Some(term),
            _ => None,
        };
        let value = terms.iter().map(|(count, size)| count * size).sum::<u64>() + fixed;
        assert_eq!(bytes.of(&counts), value, "{bytes:?}");
        assert_eq!(bytes.term(&counts), one, "{bytes:?}");
    }
}

/// A checkpoint that refuses every count.
#[derive(Debug)]
struct Refusing;

impl Checkpoint for Refusing {
    fn reached(&self, counted: Counted<'_>) -> Result<(), InsufficientBudget> {
        let (holder, bytes) = counted.holders[0];
        Err(InsufficientBudget::new(holder, bytes, 0))
    }
}

/// An entry says what its kernel counts before its checkpoint, and the kernel reaches
/// the checkpoint its run gives the lanes; a run that nothing plans passes every count.
#[test]
fn the_kernel_reaches_the_checkpoint_of_its_run() {
    const KEPT: &str = "the lists it keeps";
    let entry = everygraph_kernels::operations()[0];
    assert_eq!(entry.checkpoint, None);
    assert_eq!(entry.checkpoint(KEPT).checkpoint, Some(KEPT));
    let (offsets, targets) = (vec![0_u64, 1, 1], vec![1_u32]);
    let csr = Raw::new(&offsets, &targets).unwrap();
    let memory = Memory::unlimited();
    EdgeMap::with(&csr, &memory, Settings::default(), |plan| {
        let counted = Counted {
            holders: &[(KEPT, 64)],
            lists: ListCounts {
                nodes: 2,
                entries: 1,
            },
        };
        let lanes = KernelInput::out(&plan, false);
        assert_eq!(lanes.checkpoint.reached(counted), Ok(()));
        let lanes = lanes.with_checkpoint(&Refusing);
        assert_eq!(
            lanes.checkpoint.reached(counted),
            Err(InsufficientBudget::new(KEPT, 64, 0))
        );
    });
}
