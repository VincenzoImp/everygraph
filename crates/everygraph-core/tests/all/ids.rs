// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Node ids and edge offsets: their widths and the checked conversions to and from
//! `usize` and `u64`, over the whole range of each.

use everygraph_core::{EdgeOffset, NodeId, widen};
use proptest::prelude::*;

use crate::support::config;

/// Values near zero, near the top of `u32` and near the top of `u64`, and any other.
fn edges_of_u64() -> impl Strategy<Value = u64> {
    let top = u64::from(u32::MAX);
    prop_oneof![
        0..4_u64,
        top - 2..=top + 2,
        u64::MAX - 2..=u64::MAX,
        any::<u64>(),
    ]
}

#[test]
fn ids_and_offsets_are_plain_integers_in_memory() {
    assert_eq!(size_of::<NodeId>(), size_of::<u32>());
    assert_eq!(align_of::<NodeId>(), align_of::<u32>());
    assert_eq!(size_of::<EdgeOffset>(), size_of::<u64>());
    assert_eq!(NodeId::default(), NodeId::new(0));
    assert_eq!(EdgeOffset::default(), EdgeOffset::new(0));
}

proptest! {
    #![proptest_config(config())]

    /// A node id holds any `u32` unchanged: as an integer, an index, a string and in
    /// its order.
    #[test]
    fn a_node_id_is_its_u32(raw in any::<u32>(), other in any::<u32>()) {
        let id = NodeId::new(raw);
        prop_assert_eq!(id.get(), raw);
        prop_assert_eq!(u32::from(NodeId::from(raw)), raw);
        prop_assert_eq!(widen(id.index()), u64::from(raw));
        prop_assert_eq!(NodeId::try_from(id.index()), Ok(id));
        prop_assert_eq!(id.to_string(), raw.to_string());
        prop_assert_eq!(id.cmp(&NodeId::new(other)), raw.cmp(&other));
    }

    /// A `u64` or a `usize` becomes a node id exactly when it fits in 32 bits; the
    /// error keeps the value.
    #[test]
    fn a_wide_value_becomes_a_node_id_only_when_it_fits(value in edges_of_u64()) {
        let fits = u32::try_from(value).ok();
        match NodeId::try_from(value) {
            Ok(id) => prop_assert_eq!(Some(id.get()), fits),
            Err(error) => {
                prop_assert_eq!(fits, None);
                prop_assert_eq!(error.value(), value);
            }
        }
        if let Ok(index) = usize::try_from(value) {
            prop_assert_eq!(
                NodeId::try_from(index).map_err(|e| e.value()),
                NodeId::try_from(value).map_err(|e| e.value())
            );
        }
    }

    /// An edge offset holds any `u64`, and is an index exactly when it fits in this
    /// target's `usize`; any `usize` round-trips through it.
    #[test]
    fn an_edge_offset_is_its_u64_and_an_index_when_it_fits(raw in edges_of_u64()) {
        let offset = EdgeOffset::new(raw);
        prop_assert_eq!(offset.get(), raw);
        prop_assert_eq!(u64::from(EdgeOffset::from(raw)), raw);
        prop_assert_eq!(offset.to_string(), raw.to_string());
        match usize::try_from(raw) {
            Ok(index) => {
                prop_assert_eq!(offset.to_index(), Ok(index));
                prop_assert_eq!(usize::try_from(offset), Ok(index));
                prop_assert_eq!(EdgeOffset::from(index), offset);
            }
            Err(_) => {
                prop_assert_eq!(offset.to_index().map_err(|e| e.value()), Err(raw));
                prop_assert!(usize::try_from(offset).is_err());
            }
        }
    }
}

#[test]
fn a_node_id_that_does_not_fit_says_so_in_a_sentence() {
    let first_too_large = u64::from(u32::MAX) + 1;
    assert_eq!(
        NodeId::try_from(first_too_large).unwrap_err().to_string(),
        "node id 4294967296 does not fit in 32 bits (the largest node id is 4294967295)"
    );
}

/// The case the type exists for: 2^32 adjacency entries on a 32-bit target. On the
/// development machine this test runs only under Miri with
/// `--target i686-unknown-linux-gnu`.
#[cfg(target_pointer_width = "32")]
#[test]
fn an_offset_above_4_gib_says_so_in_a_sentence_on_32_bit_targets() {
    let error = EdgeOffset::new(widen(usize::MAX) + 1)
        .to_index()
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "edge offset 4294967296 cannot be addressed in memory on this platform (32-bit addresses)"
    );
}
