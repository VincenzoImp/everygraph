// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The errors of the format: what each says and what it carries.

#![forbid(unsafe_code)]

use everygraph_core::{ReadError, WriteError};
use everygraph_format::container::ContainerError;

/// A failure of the bytes below is the source of the error that carries it, through the
/// container and the columns; other errors have no source.
#[test]
fn a_read_or_write_failure_is_the_source_of_the_error() {
    use std::error::Error as _;

    use everygraph_format::columns::ColumnError;

    let read = || ReadError::Backend("the disk".into());
    let write = || WriteError::Backend("the disk".into());
    let carried: [(Box<dyn std::error::Error>, String); 4] = [
        (Box::new(ContainerError::Read(read())), read().to_string()),
        (
            Box::new(ContainerError::Write(write())),
            write().to_string(),
        ),
        (Box::new(ColumnError::Read(read())), read().to_string()),
        (
            Box::new(ColumnError::Container(ContainerError::Read(read()))),
            ContainerError::Read(read()).to_string(),
        ),
    ];
    for (error, cause) in carried {
        assert_eq!(
            error.source().map(ToString::to_string),
            Some(cause),
            "{error}"
        );
    }
    assert!(ContainerError::NotAContainer.source().is_none());
    assert!(ColumnError::Invalid("a column").source().is_none());
}
