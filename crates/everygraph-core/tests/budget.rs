// SPDX-License-Identifier: Apache-2.0 OR MIT

//! One ledger per process (ADR 0031, "Promise 2"): budgets made within a root reserve
//! from it, a claim is reserved at once and used first, and a root counts the blocks its
//! allocator keeps.

#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use std::alloc::Global;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use everygraph_core::{Budget, InsufficientBudget, Kept, Memory, MemoryKind, Pages, par};

const ANON: MemoryKind = MemoryKind::Anonymous;

/// Calls inside a root, on many threads at once, reserving and releasing at random: the
/// root never passes its limit, a call never passes its own, and the root holds exactly
/// what the calls hold plus what is left of their claims; once they are dropped, nothing.
#[test]
fn calls_inside_a_root_share_its_limit_and_balance() {
    let root = Arc::new(Budget::new(10_000));
    let calls: Vec<Arc<Budget>> = (0..4_u64)
        .map(|i| Arc::new(Budget::within(&root, 3_000, 500 * i).unwrap()))
        .collect();
    let memories: Vec<Memory> = calls.iter().map(|c| Memory::from(Arc::clone(c))).collect();
    let granted = AtomicU64::new(0);
    par::for_each_range(4_000, std::num::NonZeroUsize::new(1).unwrap(), |range| {
        for i in range {
            let memory = &memories[i % 4];
            let bytes = 1 + (i as u64 * 7919) % 900;
            if let Ok(held) = memory.reserve("state", ANON, bytes) {
                granted.fetch_add(1, Ordering::Relaxed);
                assert!(root.used() <= 10_000);
                assert!(calls[i % 4].used() <= 3_000);
                // Some are held across the next reservations of the thread.
                if i % 3 == 0 {
                    let more = memory.reserve("more", ANON, bytes / 2);
                    assert!(root.used() <= 10_000);
                    drop(more);
                }
                drop(held);
            }
        }
    });
    assert!(granted.load(Ordering::Relaxed) > 100);
    let claims: u64 = (0..4).map(|i| 500 * i).sum();
    assert_eq!(root.used(), claims, "the claims are held, unused");
    // A call that ends gives back its claim; its own reservations stay in the root.
    let kept = memories[3].reserve("result", ANON, 1_200).unwrap();
    assert_eq!(root.used(), claims + 1_200 - 1_200, "the claim pays first");
    calls[3].settle();
    assert_eq!(root.used(), claims - 1_500 + 1_200);
    drop(kept);
    assert_eq!(root.used(), claims - 1_500);
    drop(memories);
    drop(calls);
    assert_eq!(root.used(), 0);
}

/// A call that does not fit beside what others hold is refused when it claims, before
/// any work, and nothing is reserved; a reservation beyond the claim that the root does
/// not have is refused with what the call could still take.
#[test]
fn a_claim_or_a_reservation_the_root_lacks_is_refused() {
    let root = Arc::new(Budget::new(1_000));
    let first = Budget::within(&root, 1_000, 700).unwrap();
    assert_eq!(
        Budget::within(&root, 1_000, 400).unwrap_err(),
        InsufficientBudget::new("graphs and calls", 400, 300)
    );
    assert_eq!(root.used(), 700);
    let second = Arc::new(Budget::within(&root, 1_000, 100).unwrap());
    let memory = Memory::from(Arc::clone(&second));
    let held = memory.reserve("ranks", ANON, 250).unwrap();
    assert_eq!(memory.available(), 50);
    assert_eq!(
        memory.reserve("frontier", ANON, 51).unwrap_err(),
        InsufficientBudget::new("frontier", 51, 50)
    );
    assert_eq!((second.used(), root.used()), (250, 950));
    drop(first);
    assert_eq!(memory.available(), 750);
    drop(held);
    assert_eq!(root.used(), 100);
}

/// File-backed memory passes to the root unlimited, as in any budget.
#[test]
fn file_backed_memory_is_recorded_in_the_root() {
    let root = Arc::new(Budget::new(10));
    let call = Arc::new(Budget::within(&root, 10, 0).unwrap());
    let memory = Memory::from(Arc::clone(&call));
    let map = memory
        .reserve("mapped", MemoryKind::FileBacked, 1 << 40)
        .unwrap();
    assert_eq!(root.report().file_backed, 1 << 40);
    drop(map);
    assert_eq!(root.report().file_backed, 0);
}

/// Kept bytes, and the last room the root told them.
struct Shelf(AtomicU64, AtomicU64);

impl Kept for Shelf {
    fn bytes(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }

    fn give_back(&self, bytes: u64) {
        let kept = self.0.load(Ordering::Relaxed);
        self.0.store(kept.saturating_sub(bytes), Ordering::Relaxed);
    }

    fn room(&self, bytes: u64) {
        self.1.store(bytes, Ordering::Relaxed);
    }
}

static SHELF: Shelf = Shelf(AtomicU64::new(0), AtomicU64::new(u64::MAX));

/// A root counts what its pages keep: a reservation that would take the ledger and what
/// is kept above the limit has some given back first, and the reservation is never
/// refused for it. After each change of the ledger the root tells the pages the room
/// left beside what it holds; the part of a claim not used yet is room, until the call
/// uses it.
#[test]
fn a_root_has_kept_blocks_given_back_before_it_passes_its_limit() {
    let room = || SHELF.1.load(Ordering::Relaxed);
    let pages = Pages::new("kept", &Global).keeping(&SHELF);
    let root = Arc::new(Budget::new(1_000).with_pages(pages));
    let memory = Memory::from(Arc::clone(&root));
    SHELF.0.store(600, Ordering::Relaxed);
    let a = memory.reserve("a", ANON, 300).unwrap();
    assert_eq!(SHELF.bytes(), 600, "within the limit, the blocks stay");
    assert_eq!(room(), 700);
    let b = memory.reserve("b", ANON, 500).unwrap();
    assert_eq!(SHELF.bytes(), 200, "800 held leave room for 200 kept");
    assert_eq!(room(), 200);
    // A budget inside the root leaves the kept blocks to the root.
    let call = Arc::new(Budget::within(&root, 1_000, 0).unwrap());
    let c = Memory::from(Arc::clone(&call))
        .reserve("c", ANON, 150)
        .unwrap();
    assert_eq!(SHELF.bytes(), 50);
    assert_eq!(room(), 50);
    drop(b);
    assert_eq!(room(), 550, "a release makes room");
    drop((a, c, call));
    assert_eq!(room(), 1_000);
    // A claim not used yet leaves its room to what is kept; what is reserved inside it
    // takes the room back.
    let call = Arc::new(Budget::within(&root, 1_000, 500).unwrap());
    SHELF.0.store(600, Ordering::Relaxed);
    let inside = Memory::from(Arc::clone(&call));
    let d = inside.reserve("d", ANON, 100).unwrap();
    assert_eq!(SHELF.bytes(), 600, "100 held leave room for 600 kept");
    assert_eq!(room(), 900);
    let e = inside.reserve("e", ANON, 350).unwrap();
    assert_eq!(SHELF.bytes(), 550, "450 held leave room for 550 kept");
    let f = inside.reserve("f", ANON, 150).unwrap();
    assert_eq!(SHELF.bytes(), 400, "beyond the claim: 600 held");
    assert_eq!(room(), 400);
    drop(f);
    assert_eq!(room(), 550, "what goes back to the claim is room again");
    call.settle();
    assert_eq!(room(), 550);
    drop((d, e, call));
    assert_eq!(room(), 1_000);
    assert_eq!(root.used(), 0);
}

/// The root reports what the budgets inside it hold under one purpose, whatever they
/// reserved it for and in whatever order they give it back: nothing is left over.
#[test]
fn the_root_report_balances_whatever_the_order_of_release() {
    let root = Arc::new(Budget::new(1_000));
    let call = Arc::new(Budget::within(&root, 1_000, 100).unwrap());
    let memory = Memory::from(Arc::clone(&call));
    let a = memory.reserve("a", ANON, 100).unwrap();
    let b = memory.reserve("b", ANON, 50).unwrap();
    drop(a);
    drop(b);
    call.settle();
    let report = root.report();
    assert_eq!(report.used, 0);
    assert!(
        report.purposes.iter().all(|p| p.current == 0),
        "{:?}",
        report.purposes
    );
}
