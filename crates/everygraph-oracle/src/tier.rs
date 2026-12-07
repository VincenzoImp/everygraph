// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The size at which the tests run: one switch, `EVERYGRAPH_TIER`, for every crate
//! (CONTRIBUTING.md, "Tests").
//!
//! | `EVERYGRAPH_TIER` | Where | Sizes |
//! |---|---|---|
//! | `pr` (or unset) | the local gate, `tools/merge.sh` | a test of more than 10 s runs small |
//! | `nightly` | hosted CI on a push to `dev`, before `main` moves; the nightly runs | full size |
//! | `release` | the determinism workflow; before a release | the exhaustive grids |

use std::sync::OnceLock;

/// A test tier: see the module documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TestTier {
    /// Every merge.
    Pr,
    /// Every push to `dev` and every night.
    Nightly,
    /// The exhaustive sizes.
    Release,
}

impl TestTier {
    /// The value of this tier among one for each.
    #[must_use]
    pub fn pick<T>(self, pr: T, nightly: T, release: T) -> T {
        match self {
            Self::Pr => pr,
            Self::Nightly => nightly,
            Self::Release => release,
        }
    }
}

/// The tier `EVERYGRAPH_TIER` names; [`TestTier::Pr`] when it is not set.
///
/// # Panics
///
/// If it names no tier: a misspelt tier would run the small sizes silently.
#[must_use]
pub fn tier() -> TestTier {
    static TIER: OnceLock<TestTier> = OnceLock::new();
    *TIER.get_or_init(|| match std::env::var("EVERYGRAPH_TIER").as_deref() {
        Err(_) | Ok("pr") => TestTier::Pr,
        Ok("nightly") => TestTier::Nightly,
        Ok("release") => TestTier::Release,
        Ok(other) => panic!("EVERYGRAPH_TIER={other}: expected pr, nightly or release"),
    })
}
