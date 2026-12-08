// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a Parquet reader is asked for ([`ParquetOptions`]) and what it settles
//! ([`ParquetLayout`]).

#[cfg(doc)]
use super::ParquetReader;
#[cfg(doc)]
use crate::text::Batch;
use crate::text::{ColumnSelector, IdType, OnInvalid, TimeUnit};

/// Options of [`ParquetReader::open`]. The default reads the source and target columns
/// the text reader would pick by name, else the first two, and refuses invalid rows.
#[derive(Clone, Debug)]
pub struct ParquetOptions {
    /// The source column. Default: the column named `from` or `source` if the table has
    /// the pair `from`/`to` or `source`/`target`, else the first.
    pub source: Option<ColumnSelector>,
    /// The target column. Default: `to` or `target` as for the source, else the second.
    pub target: Option<ColumnSelector>,
    /// A weight column, read as a 64-bit float.
    pub weight: Option<ColumnSelector>,
    /// A time column.
    pub time: Option<ColumnSelector>,
    /// An edge-type column, kept as bytes.
    pub kind: Option<ColumnSelector>,
    /// Other columns to keep, as bytes, in this order.
    pub extra: Vec<ColumnSelector>,
    /// The unit of a time column that holds plain numbers.
    pub time_unit: TimeUnit,
    /// What to do with invalid rows.
    pub on_invalid: OnInvalid,
    /// How many problems to keep for the report; all are counted.
    pub max_problems: usize,
}

impl Default for ParquetOptions {
    fn default() -> Self {
        Self {
            source: None,
            target: None,
            weight: None,
            time: None,
            kind: None,
            extra: Vec::new(),
            time_unit: TimeUnit::Seconds,
            on_invalid: OnInvalid::Refuse,
            max_problems: 10,
        }
    }
}

/// What [`ParquetReader::open`] settled. Positions index [`ParquetLayout::columns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParquetLayout {
    /// The names of the columns at the top of the schema.
    pub columns: Vec<String>,
    /// Position of the source column.
    pub source: usize,
    /// Position of the target column.
    pub target: usize,
    /// Position of the weight column.
    pub weight: Option<usize>,
    /// Position of the time column.
    pub time: Option<usize>,
    /// Position of the edge-type column.
    pub kind: Option<usize>,
    /// Positions of the extra columns, in the order of [`Batch::extra`].
    pub extra: Vec<usize>,
    /// [`IdType::Integer`], [`IdType::Signed`] or [`IdType::String`], from the type of
    /// the id columns.
    pub ids: IdType,
    /// Rows of the file, as its row groups declare them.
    pub rows: u64,
    /// Row groups of the file.
    pub row_groups: usize,
}
