// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Which columns of a file are the source, the target, the weight and the time.

use super::meta::{Field, Leaf, Logical, Physical};
use super::{ParquetError, ParquetLayout, ParquetOptions, Plan, Role, Time, unsupported};
use crate::text::{ColumnSelector, IdType};

/// The layout and plan of `options` over `fields`, and the fields to read (each a
/// leaf, once).
pub(super) fn select(
    fields: &[Field],
    options: &ParquetOptions,
) -> Result<((ParquetLayout, Plan), Vec<usize>), ParquetError> {
    let names = || fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>();
    let find = |column: &ColumnSelector| -> Result<usize, ParquetError> {
        match column {
            ColumnSelector::Index(i) if *i < fields.len() => Ok(*i),
            ColumnSelector::Index(i) => Err(ParquetError::BeyondColumns {
                index: *i,
                columns: fields.len(),
            }),
            ColumnSelector::Name(name) => fields
                .iter()
                .position(|f| f.name == *name)
                .or_else(|| {
                    fields
                        .iter()
                        .position(|f| f.name.eq_ignore_ascii_case(name))
                })
                .ok_or_else(|| ParquetError::UnknownColumn {
                    name: name.clone(),
                    columns: names(),
                }),
        }
    };
    let named = |name: &str| {
        fields
            .iter()
            .position(|f| f.name.eq_ignore_ascii_case(name))
    };
    let pair = [("from", "to"), ("source", "target")]
        .into_iter()
        .find_map(|(a, b)| named(a).zip(named(b)));
    let pick = |column: &Option<ColumnSelector>, paired: Option<usize>, index: usize| match column {
        Some(c) => find(c),
        None => paired.map_or_else(|| find(&ColumnSelector::Index(index)), Ok),
    };
    let source = pick(&options.source, pair.map(|p| p.0), 0)?;
    let target = pick(&options.target, pair.map(|p| p.1), 1)?;
    let weight = options.weight.as_ref().map(find).transpose()?;
    let time = options.time.as_ref().map(find).transpose()?;
    let kind = options.kind.as_ref().map(find).transpose()?;
    let extra = options
        .extra
        .iter()
        .map(find)
        .collect::<Result<Vec<_>, _>>()?;

    let leaf = |f: usize, what: &str| -> Result<Leaf, ParquetError> {
        let field = &fields[f];
        match field.leaf {
            Some(leaf) if !leaf.repeated => Ok(leaf),
            Some(_) => Err(ParquetError::Unsupported(format!(
                "the list column {} as {what}",
                field.name
            ))),
            None => Err(ParquetError::Unsupported(format!(
                "the nested column {} as {what}",
                field.name
            ))),
        }
    };
    let wrong = |f: usize, what: &str| {
        let leaf = fields[f].leaf.expect("a leaf");
        ParquetError::Unsupported(format!(
            "the column {} of type {} as {what}",
            fields[f].name,
            describe(leaf)
        ))
    };
    let integer = |l: Leaf| {
        matches!(l.physical, Physical::Int32 | Physical::Int64)
            && matches!(l.logical, Logical::Plain | Logical::Unsigned)
    };
    let bytes = |l: Leaf| matches!(l.physical, Physical::ByteArray | Physical::Fixed(_));
    // An id is compared by its integer or its bytes: a column whose equal values may
    // differ in their bytes, or that holds numbers, is refused (design/DECISIONS.md).
    let id_role = |f: usize, what: &str| {
        let l = leaf(f, what)?;
        if integer(l) && l.logical == Logical::Unsigned {
            Ok(Role::Unsigned)
        } else if integer(l) {
            Ok(Role::Signed)
        } else if bytes(l) && l.logical != Logical::Other {
            Ok(Role::Bytes)
        } else {
            Err(wrong(f, what))
        }
    };
    let source_role = id_role(source, "a source")?;
    let target_role = id_role(target, "a target")?;
    if source_role != target_role {
        return Err(unsupported(
            "a source and a target column of different types",
        ));
    }
    if let Some(f) = weight {
        let l = leaf(f, "a weight")?;
        if !(integer(l) || matches!(l.physical, Physical::Float | Physical::Double)) {
            return Err(wrong(f, "a weight"));
        }
    }
    let time_role = time
        .map(|f| {
            let l = leaf(f, "a time")?;
            let number = integer(l) || matches!(l.physical, Physical::Float | Physical::Double);
            Ok(match (l.physical, l.logical) {
                (Physical::Int64, Logical::Timestamp(unit)) => Time::Timestamp(unit),
                (Physical::Int32, Logical::Date) => Time::Date,
                (Physical::Int96, Logical::Plain) => Time::Int96,
                _ if number => Time::Number(options.time_unit),
                _ => return Err(wrong(f, "a time")),
            })
        })
        .transpose()?;
    for f in kind.iter().chain(&extra) {
        let what = if Some(*f) == kind {
            "an edge type"
        } else {
            "an extra column"
        };
        if !bytes(leaf(*f, what)?) {
            return Err(wrong(*f, what));
        }
    }

    let mut read: Vec<usize> = Vec::new();
    let mut slot = |f: usize| match read.iter().position(|&r| r == f) {
        Some(s) => s,
        None => {
            read.push(f);
            read.len() - 1
        }
    };
    let plan = Plan {
        source: (slot(source), source_role),
        target: (slot(target), target_role),
        weight: weight.map(&mut slot),
        time: time.map(|f| (slot(f), time_role.expect("set with the time"))),
        kind: kind.map(&mut slot),
        extra: extra.iter().map(|&f| slot(f)).collect(),
    };
    let layout = ParquetLayout {
        columns: Vec::new(),
        source,
        target,
        weight,
        time,
        kind,
        extra,
        ids: match source_role {
            Role::Unsigned => IdType::Integer,
            Role::Signed => IdType::Signed,
            Role::Bytes => IdType::String,
        },
        rows: 0,
        row_groups: 0,
    };
    Ok(((layout, plan), read))
}

/// A column's type in messages: its physical type and what its logical type says.
fn describe(leaf: Leaf) -> String {
    let logical = match leaf.logical {
        Logical::Plain => "",
        Logical::Unsigned => " (unsigned)",
        Logical::String => " (string)",
        Logical::Timestamp(_) => " (timestamp)",
        Logical::Date => " (date)",
        Logical::Bytes | Logical::Other => " (with a logical type)",
    };
    format!("{}{logical}", leaf.physical.name())
}
