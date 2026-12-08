// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The canonical form of floats, the sum from +0.0, and the pinned `libm`.

use everygraph_core::math::{LIBM_VERSION, canonical, canonical_f32, sum};

#[test]
fn canonical_maps_every_nan_and_negative_zero() {
    let nans = [
        f64::NAN,
        -f64::NAN,
        f64::from_bits(0x7FF0_0000_0000_0001),
        f64::from_bits(0xFFF8_0000_0000_1234),
    ];
    let nans_f32 = [
        f32::NAN,
        -f32::NAN,
        f32::from_bits(0x7F80_0001),
        f32::from_bits(0xFFC0_1234),
    ];
    for (x, y) in nans.into_iter().zip(nans_f32) {
        assert_eq!(canonical(x).to_bits(), 0x7FF8_0000_0000_0000);
        assert_eq!(canonical_f32(y).to_bits(), 0x7FC0_0000);
    }
    assert_eq!(canonical(-0.0).to_bits(), 0);
    assert_eq!(canonical_f32(-0.0).to_bits(), 0);
    for x in [
        1.5,
        -2.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE / 4.0,
    ] {
        assert_eq!(canonical(x).to_bits(), x.to_bits());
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
