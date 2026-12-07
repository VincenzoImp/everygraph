// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Result tables as CSV and JSON text: every column type, nulls, values that are not
//! finite, text to escape, and rows spread over batches.

#![forbid(unsafe_code)]

#[path = "support/scratch.rs"]
mod scratch_dir;

use std::fs::{self, File};
use std::io;

use everygraph_io::table::{Format, TableWriter, Type, Values};
use scratch_dir::scratch;

const COLUMNS: [(&str, Type); 6] = [
    ("name", Type::Text(true)),
    ("n", Type::I64(true)),
    ("u", Type::U64(false)),
    ("k", Type::U32(true)),
    ("x", Type::F64),
    ("y", Type::F32),
];

/// The table, written in two batches, as the file's text.
fn written(format: Format) -> String {
    let path = scratch(&format!("{format:?}")).join("t");
    let mut table = TableWriter::create(File::create(&path).unwrap(), format, &COLUMNS).unwrap();
    table
        .write(&[
            Values::Text(&[Some("a,b".to_owned()), None]),
            Values::I64(&[Some(-1), None]),
            Values::U64(&[Some(1), Some(2)]),
            Values::U32(&[7, 8], Some(&[true, false])),
            Values::F64(&[1.5, f64::NAN]),
            Values::F32(&[f32::INFINITY, 0.25]),
        ])
        .unwrap();
    table
        .write(&[
            Values::Text(&[Some("a b\u{1}".to_owned())]),
            Values::I64(&[Some(3)]),
            Values::U64(&[None]),
            Values::U32(&[9], None),
            Values::F64(&[f64::NEG_INFINITY]),
            Values::F32(&[-0.5]),
        ])
        .unwrap();
    let error = table.write(&[Values::U64(&[Some(1)])]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "too few columns");
    let ragged = [
        Values::Text(&[None]),
        Values::I64(&[None]),
        Values::U64(&[None, None]),
        Values::U32(&[1], None),
        Values::F64(&[1.0]),
        Values::F32(&[1.0]),
    ];
    let error = table.write(&ragged).unwrap_err();
    assert_eq!(
        error.kind(),
        io::ErrorKind::InvalidInput,
        "columns of different lengths"
    );
    table.finish().unwrap();
    fs::read_to_string(path).unwrap()
}

#[test]
fn csv_has_a_header_and_empty_nulls() {
    assert_eq!(
        written(Format::Csv),
        "name,n,u,k,x,y\n\"a,b\",-1,1,7,1.5,inf\n,,2,,NaN,0.25\na b\u{1},3,,9,-inf,-0.5\n"
    );
}

#[test]
fn json_has_null_for_nulls_and_for_values_that_are_not_finite() {
    assert_eq!(
        written(Format::Json),
        concat!(
            "[\n",
            r#"{"name":"a,b","n":-1,"u":1,"k":7,"x":1.5,"y":null},"#,
            "\n",
            r#"{"name":null,"n":null,"u":2,"k":null,"x":null,"y":0.25},"#,
            "\n",
            r#"{"name":"a b\u0001","n":3,"u":null,"k":9,"x":null,"y":-0.5}"#,
            "\n]\n",
        )
    );
}
