// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the crate's tests share.

#![allow(dead_code, reason = "each test crate uses a part of it")]

use std::sync::Arc;

use everygraph_core::{Budget, Memory};

/// A budget of `limit` bytes, and the memory that draws on it.
pub fn budget(limit: u64) -> (Arc<Budget>, Memory) {
    let budget = Arc::new(Budget::new(limit));
    let memory = Memory::from(Arc::clone(&budget));
    (budget, memory)
}

/// A small deterministic generator, so that the tests need no dependency.
pub struct Lcg(pub u64);

impl Lcg {
    pub fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33) % everygraph_core::widen(bound)).unwrap()
    }
}
