// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The canonical form of floats, the sum from +0.0, and the pinned `libm`.

use everygraph_core::math::{LIBM_VERSION, canonical, canonical_f32, sum};
use proptest::prelude::*;

use crate::support::config;

proptest! {
    #![proptest_config(config())]

    /// Every NaN, whatever its sign and payload, becomes the canonical quiet NaN, and
    /// -0.0 becomes +0.0; every other value keeps its bits. In both widths.
    #[test]
    fn canonical_maps_every_nan_and_negative_zero(bits in any::<u64>(), payload in any::<u64>()) {
        let nan = f64::from_bits(0x7FF0_0000_0000_0000 | (bits & 1 << 63) | (payload & 0x000F_FFFF_FFFF_FFFF).max(1));
        for x in [f64::from_bits(bits), nan, -0.0] {
            let expected = if x.is_nan() {
                0x7FF8_0000_0000_0000
            } else if x == 0.0 {
                0
            } else {
                x.to_bits()
            };
            prop_assert_eq!(canonical(x).to_bits(), expected);
        }
        let narrow = u32::try_from(bits >> 32).unwrap();
        let nan = f32::from_bits(0x7F80_0000 | (narrow & 1 << 31) | (narrow & 0x007F_FFFF).max(1));
        for x in [f32::from_bits(narrow), nan, -0.0] {
            let expected = if x.is_nan() {
                0x7FC0_0000
            } else if x == 0.0 {
                0
            } else {
                x.to_bits()
            };
            prop_assert_eq!(canonical_f32(x).to_bits(), expected);
        }
    }
}

#[test]
fn sum_starts_from_positive_zero() {
    assert_eq!(sum([]).to_bits(), 0);
    assert_eq!(sum([-0.0]).to_bits(), 0);
    assert_eq!(sum([0.5, 0.25, -1.0]), -0.25);
}

#[test]
fn libm_version_matches_the_pin() {
    let manifest = include_str!("../../Cargo.toml");
    let pin = format!("libm = {{ version = \"={LIBM_VERSION}\"");
    assert!(manifest.contains(&pin), "Cargo.toml must pin `{pin}`");
}
