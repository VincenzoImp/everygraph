// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Scratch pools: reserved whole when made, buffers lent clean to parallel chunks, a
//! poisoned buffer never lent again, misuse caught in debug builds.

use std::num::NonZeroUsize;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use everygraph_core::{
    Budget, InsufficientBudget, MAX_ALLOCATION_BYTES, Memory, MemoryError, ScratchPool, par, widen,
};

/// A pool reserves every slot when it is made, lends each buffer filled, refuses what
/// does not fit before it allocates, and gives everything back when dropped.
#[test]
fn the_pool_is_reserved_up_front_and_released_on_drop() {
    for (slots, len) in [(4, 25), (1, 0)] {
        let budget = Arc::new(Budget::new(1000));
        let memory = Memory::from(Arc::clone(&budget));
        let pool = ScratchPool::try_new(&memory, "local moving", slots, len, 7_u64).unwrap();
        assert_eq!(
            (pool.slots(), pool.len(), pool.is_empty()),
            (slots, len, len == 0)
        );
        let bytes = widen(slots * len * 8);
        assert_eq!((pool.reserved_bytes(), budget.used()), (bytes, bytes));
        assert_eq!(pool.with(|buffer| buffer.to_vec()).unwrap(), vec![7; len]);
        let left = 1000 - bytes;
        assert_eq!(
            ScratchPool::try_new(&memory, "refinement", 2, 13, 0_u64).map(|_| ()),
            if left >= 208 {
                Ok(())
            } else {
                Err(MemoryError::Budget(InsufficientBudget::new(
                    "refinement",
                    208,
                    left,
                )))
            }
        );
        drop(pool);
        assert_eq!(budget.used(), 0);
    }
}

/// Chunks running in parallel each get a clean buffer, and whatever the schedule
/// the answer is the same.
#[test]
fn parallel_chunks_share_the_pool() {
    let memory = Memory::unlimited();
    let pool = ScratchPool::try_new(&memory, "counts", 2, 16, 0_u32).unwrap();
    let total = AtomicU64::new(0);
    par::for_each_range(1000, NonZeroUsize::new(10).unwrap(), |range| {
        pool.with(|counts| {
            assert!(counts.iter().all(|&c| c == 0), "lent clean");
            for i in range.clone() {
                counts[i % 16] += 1;
            }
            let sum: u32 = counts.iter().sum();
            total.fetch_add(u64::from(sum), Ordering::Relaxed);
            counts.fill(0);
        })
        .unwrap();
    });
    assert_eq!(total.load(Ordering::Relaxed), 1000);
}

/// A buffer whose user panicked is not lent again: the next chunk gets a clean
/// (temporary) one.
#[test]
fn a_poisoned_buffer_is_not_lent_again() {
    let budget = Arc::new(Budget::new(100));
    let memory = Memory::from(Arc::clone(&budget));
    let pool = ScratchPool::try_new(&memory, "table", 1, 4, 0_u8).unwrap();
    let panicked = std::panic::catch_unwind(AssertUnwindSafe(|| {
        pool.with(|buffer| {
            buffer[0] = 9;
            panic!("chunk failed");
        })
    }));
    assert!(panicked.is_err());
    let clean = pool
        .with(|buffer| (buffer.iter().all(|&b| b == 0), budget.used()))
        .unwrap();
    assert_eq!(clean, (true, 8), "a clean temporary buffer, reserved");
    assert_eq!(budget.used(), 4);
}

/// Whether `debug_assert!` is compiled in, without a `cfg` the portability check
/// would have to allow.
fn debug_build() -> bool {
    let mut debug = false;
    debug_assert!({
        debug = true;
        true
    });
    debug
}

#[test]
fn debug_builds_catch_a_dirty_return_and_a_nested_use() {
    let memory = Memory::unlimited();
    let pool = ScratchPool::try_new(&memory, "table", 2, 4, 0_u32).unwrap();
    let dirty = std::panic::catch_unwind(AssertUnwindSafe(|| pool.with(|buffer| buffer[1] = 5)));
    assert_eq!(dirty.is_err(), debug_build());

    let pool = ScratchPool::try_new(&memory, "table", 2, 4, 0_u32).unwrap();
    let nested = std::panic::catch_unwind(AssertUnwindSafe(|| pool.with(|_| pool.with(|_| ()))));
    assert_eq!(nested.is_err(), debug_build());
    // Two different pools may be nested, and the thread's record is restored.
    let other = ScratchPool::try_new(&memory, "other", 1, 4, 0_u32).unwrap();
    assert!(pool.with(|_| other.with(|_| ()).is_ok()).unwrap());
    assert!(pool.with(|_| ()).is_ok());
}

#[test]
fn a_buffer_above_the_allocation_limit_is_refused() {
    let memory = Memory::unlimited();
    let too_big = usize::try_from(MAX_ALLOCATION_BYTES / 4 + 1).unwrap();
    assert!(matches!(
        ScratchPool::try_new(&memory, "dense", 1, too_big, 0_u32),
        Err(MemoryError::AllocationFailed {
            purpose: "dense",
            ..
        })
    ));
}
