// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the crate's tests share.

#![allow(dead_code, reason = "each test crate uses a part of it")]

use std::sync::Arc;

use everygraph_core::{Budget, Memory, index, widen};
use everygraph_oracle::rng::SplitMix64;
use proptest::prelude::ProptestConfig;

/// A budget of `limit` bytes, and the memory that draws on it.
pub fn budget(limit: u64) -> (Arc<Budget>, Memory) {
    let budget = Arc::new(Budget::new(limit));
    let memory = Memory::from(Arc::clone(&budget));
    (budget, memory)
}

/// Few cases under Miri, which interprets every instruction.
pub fn config() -> ProptestConfig {
    everygraph_oracle::strategies::config(if cfg!(miri) { 4 } else { 256 })
}

/// Indexes from the oracle's generator, whose stream is fixed.
pub struct Rng(SplitMix64);

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self(SplitMix64::new(seed))
    }

    /// A uniform index in `0..bound`; `bound` is above zero.
    pub fn below(&mut self, bound: usize) -> usize {
        index(self.0.below(widen(bound)))
    }
}
