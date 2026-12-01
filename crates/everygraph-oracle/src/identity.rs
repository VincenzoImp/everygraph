// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The graph identity of `docs/spec/eg-container.md` § 6, computed from the text of the
//! specification on plain lists, for tests that check the engine's digest against it.
//! The hash function is the caller's (BLAKE3 in the specification), so that this crate
//! needs no hashing dependency of its own.

/// Nodes, and entries, per group of the lists.
const GROUP: u64 = 1 << 16;

/// The graph identity of a graph whose out-adjacency holds `lists`: for each node, its
/// neighbours in increasing order with the stored events of each pair. `hash` is
/// BLAKE3 with a 32-byte output.
#[must_use]
pub fn graph_identity(
    directed: bool,
    lists: &[Vec<(u32, u64)>],
    hash: impl Fn(&[u8]) -> [u8; 32],
) -> [u8; 32] {
    let pairs: u64 = lists.iter().map(|l| l.len() as u64).sum();
    let events: u64 = lists.iter().flatten().map(|&(_, m)| m).sum();
    // A group starts at node 0, at every multiple of GROUP, and at every node whose
    // list starts in a later run of GROUP entries than the list before it.
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    let mut group = Vec::new();
    let (mut before, mut previous) = (0_u64, 0_u64);
    for (v, list) in (0_u64..).zip(lists) {
        let starts = v % GROUP == 0 || before / GROUP != previous / GROUP;
        if starts && v > 0 {
            leaves.push(hash(&group));
            group.clear();
        }
        group.extend_from_slice(&(list.len() as u64).to_le_bytes());
        for &(t, m) in list {
            group.extend_from_slice(&t.to_le_bytes());
            if events > pairs {
                group.extend_from_slice(&m.to_le_bytes());
            }
        }
        previous = before;
        before += list.len() as u64;
    }
    let mut top = b"EGGRAPH\0".to_vec();
    top.extend_from_slice(&(lists.len() as u64).to_le_bytes());
    top.push(u8::from(directed));
    top.extend_from_slice(&pairs.to_le_bytes());
    top.extend_from_slice(&events.to_le_bytes());
    if !lists.is_empty() {
        leaves.push(hash(&group));
    }
    for leaf in &leaves {
        top.extend_from_slice(leaf);
    }
    hash(&top)
}
