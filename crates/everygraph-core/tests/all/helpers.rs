// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The small helpers several crates share: LEB128 integers, hexadecimal, padding,
//! the integer conversions, and a clock passed by reference.

use everygraph_core::leb128::{self, Leb128Error, MAX_BYTES};
use everygraph_core::{Clock, hex, index, pad8, seconds, to_f64, usize_of, widen};
use proptest::prelude::*;

use crate::support::config;

/// The LEB128 bytes of `value`, written the slow way: seven bits a byte, low bits first.
fn leb128_of(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let low = value.to_le_bytes()[0] & 0x7f;
        value >>= 7;
        if value == 0 {
            out.push(low);
            return out;
        }
        out.push(low | 0x80);
    }
}

proptest! {
    #![proptest_config(config())]

    /// Every `u64` is written in the fewest bytes, read back after any prefix, and
    /// leaves the position just past it; any shorter cut ends inside it.
    #[test]
    fn leb128_round_trips_every_u64(value in any::<u64>(), prefix in prop::collection::vec(any::<u8>(), 0..4)) {
        let expected = leb128_of(value);
        prop_assert!(expected.len() <= MAX_BYTES);
        let mut buffer = [0; MAX_BYTES];
        prop_assert_eq!(leb128::encode(value, &mut buffer), &expected[..]);
        let mut bytes = prefix.clone();
        leb128::write(&mut bytes, value);
        prop_assert_eq!(&bytes[prefix.len()..], &expected[..]);
        bytes.push(0xff);
        let mut at = prefix.len();
        prop_assert_eq!(leb128::read(&bytes, &mut at), Ok(value));
        prop_assert_eq!(at, prefix.len() + expected.len());
        for cut in prefix.len()..bytes.len() - 2 {
            let mut at = prefix.len();
            prop_assert_eq!(leb128::read(&bytes[..=cut], &mut at), Err(Leb128Error::End));
        }
    }

    /// Hexadecimal is two lowercase digits a byte, as `format!` writes them.
    #[test]
    fn hex_is_two_lowercase_digits_a_byte(bytes in prop::collection::vec(any::<u8>(), 0..40)) {
        let expected: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        prop_assert_eq!(hex(&bytes), expected);
    }

    /// `pad8` is the least multiple of 8 not below its input; the conversions keep
    /// every value they take.
    #[test]
    fn padding_and_conversions_keep_their_values(n in 0..usize::MAX - 8, raw in any::<u32>()) {
        let padded = pad8(n);
        prop_assert!(padded.is_multiple_of(8) && padded >= n && padded - n < 8);
        prop_assert_eq!(widen(n), u64::try_from(n).unwrap());
        prop_assert_eq!(index(widen(n)), n);
        prop_assert_eq!(widen(usize_of(raw)), u64::from(raw));
        prop_assert_eq!(to_f64(u64::from(raw)), f64::from(raw));
    }
}

/// A value of more than 64 bits is refused, at the tenth byte or after it.
#[test]
fn leb128_refuses_a_value_beyond_64_bits() {
    let mut top = leb128_of(u64::MAX);
    *top.last_mut().unwrap() = 0x02;
    let longer = [&[0x80; MAX_BYTES][..], &[0x00]].concat();
    for bytes in [top, longer] {
        assert_eq!(leb128::read(&bytes, &mut 0), Err(Leb128Error::TooLarge));
    }
}

#[test]
fn seconds_are_nanoseconds_over_a_billion() {
    assert_eq!(seconds(1_500_000_000), 1.5);
    assert_eq!(seconds(0), 0.0);
}

/// A clock passed by reference reads as the clock itself.
#[test]
fn a_clock_by_reference_reads_as_the_clock() {
    struct Fixed;
    impl Clock for Fixed {
        fn now_ns(&self) -> u64 {
            7
        }
        fn thread_cpu_ns(&self) -> Option<u64> {
            Some(9)
        }
    }
    fn read(clock: &impl Clock) -> (u64, Option<u64>) {
        (clock.now_ns(), clock.thread_cpu_ns())
    }
    assert_eq!(read(&&Fixed), (7, Some(9)));
}
