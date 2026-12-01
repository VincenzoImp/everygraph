// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `NodeArray`: the elements, the segments and the ledger, plain and atomic, against a
//! model, in segments small enough to cross their ends on every target. These tests
//! reach the core's one `unsafe` block (`node_array/fill.rs`) and run under Miri.

#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use everygraph_core::{Budget, Memory, MemoryError, NodeArray, Placement, par};

fn budget(limit: u64) -> (Arc<Budget>, Memory) {
    let budget = Arc::new(Budget::new(limit));
    let memory = Memory::from(Arc::clone(&budget));
    (budget, memory)
}

/// A value that tells elements and their order apart.
fn value(i: usize) -> u64 {
    (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 7
}

/// Every way to read `array` gives `value(i)` at `i`, its segments follow the layout,
/// and the ledger holds exactly its bytes.
fn check(array: &NodeArray<u64>, len: usize, bits: Option<u32>, budget: &Budget) {
    assert_eq!(array.len(), len);
    assert_eq!(array.is_empty(), len == 0);
    assert_eq!(array.reserved_bytes(), 8 * len as u64);
    assert_eq!(budget.used(), array.reserved_bytes());
    assert_eq!(array.placement(), Placement::FirstTouch);
    assert!(array.iter().copied().eq((0..len).map(value)));
    assert!((0..len).all(|i| array[i] == value(i) && array.get(i) == Some(&value(i))));
    assert_eq!(array.get(len), None);
    let sizes: Vec<usize> = array.segments().map(<[u64]>::len).collect();
    let expected: Vec<usize> = match bits {
        Some(b) => (0..len)
            .step_by(1 << b)
            .map(|s| (len - s).min(1 << b))
            .collect(),
        None => (len > 0).then_some(len).into_iter().collect(),
    };
    assert_eq!(sizes, expected);
    assert_eq!(array.as_slice().is_some(), sizes.len() <= 1);
    if let Some(all) = array.as_slice() {
        assert!(all.iter().copied().eq((0..len).map(value)));
    }
}

#[test]
fn elements_segments_and_ledger_follow_the_layout() {
    let lens: &[usize] = if cfg!(miri) {
        &[0, 1, 7, 8, 9, 100]
    } else {
        &[0, 1, 7, 8, 9, 100, 4097, 100_000]
    };
    for &len in lens {
        for bits in [Some(0), Some(3), Some(5), None] {
            let (budget, memory) = budget(1 << 30);
            let mut array = match bits {
                Some(b) => NodeArray::try_from_fn_segmented(&memory, "test", len, b, value),
                None => NodeArray::try_from_fn(&memory, "test", len, value),
            }
            .unwrap();
            assert_eq!(array.purpose(), "test");
            check(&array, len, bits, &budget);
            for i in (0..len).step_by(3) {
                array[i] = !array[i];
            }
            assert!((0..len).all(|i| array[i] == if i % 3 == 0 { !value(i) } else { value(i) }));
            array.fill(5);
            assert!(array.iter().all(|&x| x == 5));
            for segment in array.segments_mut() {
                segment.fill(1);
            }
            assert_eq!(array.iter().sum::<u64>(), len as u64);
            drop(array);
            assert_eq!(budget.used(), 0, "the reservation is released on drop");
        }
    }
}

#[test]
fn atomics_are_written_in_parallel_across_segment_ends() {
    let (budget, memory) = budget(1 << 20);
    let len = if cfg!(miri) { 300 } else { 10_000 };
    let counts =
        NodeArray::try_from_fn_segmented(&memory, "counts", len, 4, |_| AtomicU32::new(0)).unwrap();
    assert!(counts.as_slice().is_none());
    // Every task adds to its own elements and to the next task's, so writes from
    // different threads meet at every segment end.
    let grain = std::num::NonZeroUsize::new(37).unwrap();
    par::for_each_range(len, grain, |r| {
        for i in r {
            counts[i].fetch_add(1, Relaxed);
            counts[(i + 37) % len].fetch_add(2, Relaxed);
        }
    });
    assert!(counts.iter().all(|c| c.load(Relaxed) == 3));
    assert_eq!(budget.used(), 4 * len as u64);
}

#[test]
fn a_refusal_allocates_nothing_and_names_the_size() {
    let (budget, memory) = budget(1000);
    let refused = NodeArray::try_from_fn(&memory, "too big", 126, value).unwrap_err();
    match refused {
        MemoryError::Budget(r) => assert_eq!((r.purpose, r.needed), ("too big", 1008)),
        other => panic!("{other}"),
    }
    assert_eq!((budget.used(), budget.peak()), (0, 0));
    let unaddressable = NodeArray::<u64>::bytes_for(u64::MAX / 4);
    assert_eq!(unaddressable, None);
    assert_eq!(NodeArray::<u64>::bytes_for(125), Some(1000));
    assert!(NodeArray::try_from_fn(&memory, "fits", 125, value).is_ok());
}

/// On 32-bit targets a segment holds at most 1 GiB (ADR 0002): 2^28 elements of four
/// bytes. Larger segments are refused before anything is reserved.
#[cfg(target_pointer_width = "32")]
#[test]
#[should_panic(expected = "larger than this target allows")]
fn segments_on_32_bit_targets_hold_at_most_one_gib() {
    let memory = Memory::unlimited();
    let _ = NodeArray::try_from_fn_segmented(&memory, "test", 0, 29, |_| 0_u32);
}

/// On 64-bit targets one segment holds any array.
#[cfg(target_pointer_width = "64")]
#[test]
fn segments_on_64_bit_targets_hold_any_array() {
    let memory = Memory::unlimited();
    let array = NodeArray::try_from_fn_segmented(&memory, "test", 3, 63, |_| 0_u8).unwrap();
    assert_eq!(array.as_slice(), Some(&[0, 0, 0][..]));
}
