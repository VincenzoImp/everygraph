// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the counting allocator compares a block with: every reservation made before it,
//! by any ledger and on any thread (issue #588). One test, on the main thread, as in
//! `counting.rs`.

#![forbid(unsafe_code)]

use std::sync::{Arc, Barrier};

use everygraph_core::{Memory, MemoryKind, Pages};
use everygraph_memtest::counting::{self, Counting};
use everygraph_memtest::harness;
use everygraph_memtest::ledger::Ledger;

#[global_allocator]
static HEAP: Counting = Counting;

const THREADS: usize = 8;
const ROUNDS: usize = 20_000;
const BLOCK: usize = 64 << 10;

fn main() {
    harness::main(
        stringify!(a_block_is_compared_with_every_reservation_made_before_it),
        a_block_is_compared_with_every_reservation_made_before_it,
    );
}

fn a_block_is_compared_with_every_reservation_made_before_it() {
    assert!(counting::installed());
    let ledger = || Arc::new(Ledger::new(None, Pages::HEAP, None));
    let (first, second) = (ledger(), ledger());
    let (a, b) = (Memory::from(Arc::clone(&first)), Memory::from(second));

    // Two writers in a fixed order: blocks that two reservations cover together.
    counting::start();
    let held = [
        a.reserve("first", MemoryKind::Anonymous, 1000).unwrap(),
        b.reserve("second", MemoryKind::Anonymous, 2000).unwrap(),
    ];
    let covered = vec![0_u8; 3000];
    assert_eq!(counting::untracked_by_phase(), []);
    drop((covered, held));

    // Writers on threads, in every order the schedule gives: each block is reserved
    // before it is allocated and released after it is freed, so nothing is beyond. The
    // measurement starts once every thread runs: a thread allocates as it starts, with
    // no reservation, at a time the schedule decides.
    let (running, measured) = (Barrier::new(THREADS + 1), Barrier::new(THREADS + 1));
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                running.wait();
                measured.wait();
                for _ in 0..ROUNDS {
                    let held = a.reserve("block", MemoryKind::Anonymous, BLOCK as u64);
                    drop(std::hint::black_box(vec![0_u8; BLOCK]));
                    drop(held);
                }
            });
        }
        running.wait();
        counting::start();
        measured.wait();
    });
    assert_eq!(counting::untracked_by_phase(), []);
    assert_eq!(first.budget().used(), 0);
}
