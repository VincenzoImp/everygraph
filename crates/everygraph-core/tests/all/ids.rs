// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Node ids and edge offsets: their widths and the checked conversions to and from
//! `usize` and `u64`.

use everygraph_core::{EdgeOffset, NodeId, widen};

#[test]
fn node_id_is_a_plain_u32() {
    assert_eq!(size_of::<NodeId>(), 4);
    assert_eq!(align_of::<NodeId>(), align_of::<u32>());
    assert_eq!(NodeId::default(), NodeId::new(0));
    assert_eq!(NodeId::new(7).get(), 7);
    assert_eq!(u32::from(NodeId::from(7_u32)), 7);
    assert_eq!(NodeId::new(7).to_string(), "7");
}

#[test]
fn node_id_index_is_lossless_at_the_top_of_the_range() {
    let top = NodeId::new(u32::MAX);
    assert_eq!(widen(top.index()), u64::from(u32::MAX));
    assert_eq!(NodeId::try_from(top.index()), Ok(top));
}

#[test]
fn node_id_from_u64_is_checked() {
    assert_eq!(NodeId::try_from(0_u64), Ok(NodeId::new(0)));
    assert_eq!(
        NodeId::try_from(u64::from(u32::MAX)),
        Ok(NodeId::new(u32::MAX))
    );

    let first_too_large = u64::from(u32::MAX) + 1;
    let err = NodeId::try_from(first_too_large).unwrap_err();
    assert_eq!(err.value(), first_too_large);
    assert_eq!(NodeId::try_from(u64::MAX).unwrap_err().value(), u64::MAX);
    assert_eq!(
        err.to_string(),
        "node id 4294967296 does not fit in 32 bits (the largest node id is 4294967295)"
    );
}

#[test]
fn node_id_from_usize_is_checked() {
    assert_eq!(NodeId::try_from(41_usize), Ok(NodeId::new(41)));
}

/// Only a 64-bit `usize` can hold an index that is not a node id.
#[cfg(target_pointer_width = "64")]
#[test]
fn node_id_from_usize_rejects_indexes_above_u32() {
    let index = usize::try_from(u64::from(u32::MAX) + 1).unwrap();
    assert_eq!(NodeId::try_from(index).unwrap_err().value(), widen(index));
}

#[test]
fn node_ids_order_like_their_raw_values() {
    let mut ids = [NodeId::new(3), NodeId::new(u32::MAX), NodeId::new(0)];
    ids.sort_unstable();
    assert_eq!(ids.map(NodeId::get), [0, 3, u32::MAX]);
}

#[test]
fn edge_offset_is_a_plain_u64() {
    assert_eq!(size_of::<EdgeOffset>(), 8);
    assert_eq!(EdgeOffset::default(), EdgeOffset::new(0));
    assert_eq!(EdgeOffset::new(1 << 40).get(), 1 << 40);
    assert_eq!(u64::from(EdgeOffset::from(9_u64)), 9);
    assert_eq!(EdgeOffset::new(1 << 40).to_string(), "1099511627776");
}

#[test]
fn edge_offset_round_trips_every_usize() {
    for index in [0, 1, usize::MAX / 2, usize::MAX] {
        let offset = EdgeOffset::from(index);
        assert_eq!(offset.get(), widen(index));
        assert_eq!(offset.to_index(), Ok(index));
        assert_eq!(usize::try_from(offset), Ok(index));
    }
}

/// On a 64-bit target every offset is an index.
#[cfg(target_pointer_width = "64")]
#[test]
fn edge_offset_always_fits_a_64_bit_usize() {
    assert_eq!(EdgeOffset::new(u64::MAX).to_index(), Ok(usize::MAX));
}

/// The case the type exists for: 2^32 adjacency entries on a 32-bit target. On the
/// development machine this test runs only under Miri with
/// `--target i686-unknown-linux-gnu`; nothing runs tests on wasm32 yet.
#[cfg(target_pointer_width = "32")]
#[test]
fn edge_offset_above_4_gib_is_an_error_on_32_bit_targets() {
    let first_too_large = widen(usize::MAX) + 1;
    let err = EdgeOffset::new(first_too_large).to_index().unwrap_err();
    assert_eq!(err.value(), first_too_large);
    assert_eq!(
        err.to_string(),
        "edge offset 4294967296 cannot be addressed in memory on this platform (32-bit addresses)"
    );
    assert!(usize::try_from(EdgeOffset::new(u64::MAX)).is_err());
}
