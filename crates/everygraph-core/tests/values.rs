// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The small value types: names that read back, the rounding of page blocks, and the
//! value an overflow reports.

#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use std::alloc::Global;

use std::error::Error as _;

use everygraph_core::{
    EdgeOffset, InsufficientBudget, MemoryError, NoDirect, Pages, ReadMode, Rounding, WriteError,
    usize_of,
};

/// Each read mode has its own name, and reads back from it; other names do not.
#[test]
fn read_modes_read_back_from_their_names() {
    let names = ReadMode::ALL.map(ReadMode::name);
    assert_eq!(names, ["mapped", "buffered", "direct"]);
    for mode in ReadMode::ALL {
        assert_eq!(ReadMode::from_name(mode.name()), Some(mode));
        assert_eq!(mode.to_string(), mode.name());
    }
    assert_eq!(ReadMode::from_name("cached"), None);
    let why = [
        NoDirect::Platform,
        NoDirect::MemoryBacked,
        NoDirect::Refused,
        NoDirect::Unopened,
    ]
    .map(NoDirect::why);
    assert!(why.iter().all(|w| w.len() > 20), "{why:?}");
    assert!(
        (1..why.len()).all(|i| !why[..i].contains(&why[i])),
        "{why:?}"
    );
}

/// A block from the rounding's threshold holds whole pages, a smaller one its size; at
/// most a page less one byte is added to each block.
#[test]
fn blocks_round_up_to_whole_pages_from_the_threshold() {
    let r = Rounding {
        from: 8192,
        page: 4096,
    };
    for (bytes, held) in [
        (1, 1),
        (8191, 8191),
        (8192, 8192),
        (8193, 12288),
        (12288, 12288),
    ] {
        assert_eq!(r.block(bytes), held, "{bytes}");
        assert!(held - bytes <= r.most(1));
    }
    assert_eq!((r.most(0), r.most(3)), (0, 3 * 4095));
    assert_eq!(Rounding::NONE.most(5), 0);
    static GLOBAL: Global = Global;
    let pages = Pages::new("test pages", &GLOBAL).with_rounding(|| Rounding { from: 1, page: 64 });
    assert_eq!(pages.name(), "test pages");
    assert_eq!(pages.rounding().block(65), 128);
}

/// An offset too large for this target's index type reports itself.
#[test]
fn an_offset_that_does_not_fit_reports_its_value() {
    assert_eq!(usize_of(u32::MAX), usize::try_from(u32::MAX).unwrap());
    if usize::BITS < 64 {
        let err = EdgeOffset::new(u64::MAX).to_index().unwrap_err();
        assert_eq!(err.value(), u64::MAX);
    }
}

/// An error that carries another has it as its source; the others have none.
#[test]
fn errors_keep_their_cause() {
    let backend = WriteError::Backend("the disk".into());
    assert_eq!(
        backend.source().map(ToString::to_string).as_deref(),
        Some("the disk")
    );
    assert!(WriteError::TooLarge { len: 1 }.source().is_none());
    let refused = InsufficientBudget::new("a test", 10, 5);
    let budget = MemoryError::Budget(refused);
    assert_eq!(
        budget.source().map(ToString::to_string),
        Some(refused.to_string())
    );
    let failed = MemoryError::AllocationFailed {
        purpose: "a test",
        bytes: 1,
    };
    assert!(failed.source().is_none());
}
