// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Results kept in the graph file (`docs/spec/eg-container.md` § 6, "Results"): the
//! graph identity and the column digests as the graph's records give them, the key a
//! result is found by, the inputs that make it stale, and result sections of typed
//! values.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use everygraph_core::{ByteSink, ByteSource, ReadError};

use super::read::{Container, Section, read_record};
use super::stored::{DOMAIN, Descriptor, Domain, FACTS, Role, SCHEMA};
use super::write::Writer;
use super::{ContainerError, Entry, GRAPH_ADJACENCY, Input, Kind, Provenance, RESULTS};
use crate::identity::sections_hash;

const MAGIC: [u8; 8] = *b"EGRES\0\0\0";
/// Magic, value type, reserved: the values start 16 bytes into the section.
const HEAD: usize = 16;
/// Bytes encoded or decoded at a time.
const CHUNK: usize = 1 << 14;
/// The parameters every result key holds (spec § 6).
const RESERVED: [&str; 3] = ["deterministic", "graph", "version"];
/// Settings that cannot change a result, and so never enter its key
/// (`docs/api-sketch.md` § 2.8).
const NOT_IN_KEY: [&str; 4] = ["memory", "progress", "temp_dir", "threads"];

/// The parameter of a provenance record that holds a graph identity: in the graph's
/// record, the identity of the graph the file holds; in a result's, the identity of
/// the graph it was computed on (spec § 6).
const GRAPH: &str = "graph";
/// The section whose provenance record holds the graph identity.
const GRAPH_INDEX: &str = "adjacency.out.index";
/// The parameter of the graph's record that names the sections the identity was
/// computed from ([`sections_hash`]).
const GRAPH_SECTIONS: &str = "graph.sections";
/// The algorithm a result's record gives an input that is a property column it read:
/// the input's digest is then the column's [`ColumnDigest`] (spec § 6).
pub const COLUMN_INPUT: &str = "eg-column";
/// The algorithm a result's record gives an input that is a section of the file (a
/// result it read), by its section hash.
pub const SECTION_INPUT: &str = "eg-section";

macro_rules! digest {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name([u8; 32]);

        impl $name {
            /// The digest whose bytes are `bytes`.
            #[must_use]
            pub const fn from_bytes(bytes: [u8; 32]) -> Self {
                Self(bytes)
            }

            /// The 32 bytes.
            #[must_use]
            pub const fn as_bytes(&self) -> &[u8; 32] {
                &self.0
            }

            /// The digest written as 64 lowercase hexadecimal digits, as a provenance
            /// record holds it; `None` for any other text.
            #[must_use]
            pub fn parse(text: &str) -> Option<Self> {
                let digit = |c: u8| match c {
                    b'0'..=b'9' => Some(c - b'0'),
                    b'a'..=b'f' => Some(c - b'a' + 10),
                    _ => None,
                };
                let text = text.as_bytes();
                if text.len() != 64 {
                    return None;
                }
                let mut out = [0u8; 32];
                for (b, pair) in out.iter_mut().zip(text.chunks_exact(2)) {
                    *b = digit(pair[0])? << 4 | digit(pair[1])?;
                }
                Some(Self(out))
            }
        }

        /// 64 lowercase hexadecimal digits, as a provenance record writes it.
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({self})", stringify!($name))
            }
        }
    };
}

digest!(
    /// What a result was computed on: a digest of the logical graph, over its node
    /// count, whether it is directed, and the lists of its out-adjacency with their
    /// events (spec § 6). The build computes it
    /// ([`identity::compute`](crate::identity::compute)) and writes it into the graph's
    /// provenance record, where readers find it. A re-encoding of the same graph keeps
    /// it; the dictionary, the property columns and the in-adjacency do not enter it.
    GraphIdentity
);

digest!(
    /// A digest of the values of one property column, independent of how they are
    /// encoded (spec § 6, "Column digests"). A result names the digest of each column it
    /// read, so that it is served only while that column holds the same values.
    ColumnDigest
);

impl GraphIdentity {
    /// The identity of a file that holds no graph: that of the graph of no node,
    /// undirected.
    #[must_use]
    pub fn of_no_graph() -> Self {
        crate::identity::graph_identity(0, false, 0, 0, &[])
    }
}

impl ColumnDigest {
    /// The input a result's record names for column section `column`
    /// (`<scope>/arrow/<name>`) with this digest.
    #[must_use]
    pub fn input(self, column: &str) -> Input {
        Input {
            name: column.to_owned(),
            bytes: 0,
            modified: None,
            algorithm: COLUMN_INPUT.to_owned(),
            digest: self.0.to_vec(),
        }
    }

    /// The parameter of a provenance record that holds the digest of column section
    /// `column`: `digest.` and the section's name. Its value is the digest, a space and
    /// the hash of the section it was computed from (spec § 6).
    #[must_use]
    pub fn parameter(column: &str) -> String {
        format!("digest.{column}")
    }
}

/// The identity of the graph whose out-adjacency `get` finds, as its record gives it,
/// while the record was made for the sections the file holds (spec § 6); `read`
/// decodes a record.
fn recorded_identity<'e>(
    get: impl Fn(&str) -> Option<&'e Entry>,
    read: impl FnOnce(&str) -> Result<Provenance, ContainerError>,
) -> Result<GraphIdentity, ContainerError> {
    let Some(index) = get(GRAPH_INDEX) else {
        return Ok(GraphIdentity::of_no_graph());
    };
    let data = get(&format!("{GRAPH_ADJACENCY}.data")).ok_or(ContainerError::NoIdentity)?;
    let events = get(&format!("{GRAPH_ADJACENCY}.events"));
    let record = index
        .provenance
        .as_deref()
        .ok_or(ContainerError::NoIdentity)?;
    let parameters = read(record)?.parameters;
    let made_for = parameters.get(GRAPH_SECTIONS).and_then(|v| parse_hex(v));
    if made_for != Some(sections_hash(index, data, events)) {
        return Err(ContainerError::NoIdentity);
    }
    parameters
        .get(GRAPH)
        .and_then(|v| GraphIdentity::parse(v))
        .ok_or(ContainerError::NoIdentity)
}

/// The digest of column section `column`, whose entry is `entry`, as its record gives
/// it; `None` when there is no such column, its record gives no digest, or the digest
/// was computed from other bytes than the section holds (spec § 6).
fn recorded_digest(
    entry: Option<&Entry>,
    column: &str,
    read: impl FnOnce(&str) -> Result<Provenance, ContainerError>,
) -> Result<Option<ColumnDigest>, ContainerError> {
    let Some((entry, record)) = entry
        .filter(|e| e.kind == Kind::COLUMN)
        .and_then(|e| Some((e, e.provenance.as_deref()?)))
    else {
        return Ok(None);
    };
    let parameters = read(record)?.parameters;
    let Some((digest, made_for)) = parameters
        .get(&ColumnDigest::parameter(column))
        .and_then(|v| v.split_once(' '))
    else {
        return Ok(None);
    };
    if parse_hex(made_for) != Some(entry.hash) {
        return Ok(None);
    }
    Ok(ColumnDigest::parse(digest))
}

/// 64 lowercase hexadecimal digits as 32 bytes.
fn parse_hex(text: &str) -> Option<[u8; 32]> {
    ColumnDigest::parse(text).map(|d| d.0)
}

/// The inputs of `record`, and of every result it read, recursively, that the file no
/// longer holds as they were (spec § 6, "Lineage"): a column whose digest changed, that
/// is gone, or whose record cannot be read; a section of the file whose bytes changed,
/// that is gone, or a result whose record cannot be read. An input that names a file
/// outside (`blake3`) is not checked. Each record is read once.
fn changed_inputs<'e>(
    record: &Provenance,
    get: impl Fn(&str) -> Option<&'e Entry>,
    read: impl Fn(&str) -> Result<Provenance, ContainerError>,
) -> Result<Vec<String>, ContainerError> {
    // A record that cannot be read vouches for nothing; a source that fails is an error.
    let readable = |r: Result<Provenance, ContainerError>| match r {
        Err(e @ ContainerError::Read(ReadError::Backend(_))) => Err(e),
        other => Ok(other.ok()),
    };
    let mut changed = Vec::new();
    let mut seen = BTreeSet::new();
    let mut below: Vec<Provenance> = Vec::new();
    let mut next = Some(record.clone());
    while let Some(record) = next.take().or_else(|| below.pop()) {
        for input in &record.inputs {
            let same = match input.algorithm.as_str() {
                COLUMN_INPUT => match recorded_digest(get(&input.name), &input.name, &read) {
                    Err(e @ ContainerError::Read(ReadError::Backend(_))) => return Err(e),
                    digest => digest
                        .ok()
                        .flatten()
                        .is_some_and(|d| d.0[..] == input.digest[..]),
                },
                SECTION_INPUT => match get(&input.name) {
                    Some(e) => {
                        // A section of a result it read, whatever its kind: the result's
                        // inputs are checked too.
                        let result =
                            |r: &&str| r.starts_with(RESULTS) && r.ends_with(".provenance");
                        let mut whole = true;
                        if let Some(r) = e.provenance.as_deref().filter(result)
                            && seen.insert(r.to_owned())
                        {
                            match readable(read(r))? {
                                Some(p) => below.push(p),
                                None => whole = false,
                            }
                        }
                        whole && e.hash[..] == input.digest[..]
                    }
                    None => false,
                },
                _ => continue,
            };
            if !same && !changed.contains(&input.name) {
                changed.push(input.name.clone());
            }
        }
    }
    Ok(changed)
}

/// What a stored result is found by: the graph it was computed on, the operation and
/// its version, whether the run was deterministic, and every parameter that can change
/// the result (`docs/api-sketch.md` § 2.8). The memory budget, the thread count and
/// anything else that cannot change the result are not part of it.
///
/// A result of a newer version of the operation, or a `fast` run, is a different key,
/// so it is never served for a request it does not answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultKey {
    graph: GraphIdentity,
    operation: String,
    parameters: BTreeMap<String, String>,
}

impl ResultKey {
    /// The key of `operation` (such as `"pagerank"`) at algorithm version `version`,
    /// run deterministically or not, on the graph `graph`. Add the parameters with
    /// [`with`](Self::with).
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] for an empty operation or one with a `/`,
    /// which the section name could not hold as one part.
    pub fn new(
        graph: GraphIdentity,
        operation: &str,
        version: u32,
        deterministic: bool,
    ) -> Result<Self, ContainerError> {
        if operation.is_empty() || operation.contains('/') {
            return Err(ContainerError::InvalidResult(
                "an operation name is not empty and holds no '/'",
            ));
        }
        let parameters = [
            ("deterministic", deterministic.to_string()),
            ("graph", graph.to_string()),
            ("version", version.to_string()),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
        Ok(Self {
            graph,
            operation: operation.to_owned(),
            parameters,
        })
    }

    /// Adds parameter `name` with `value`, written as spec § 6 says (counts and seeds
    /// in decimal, floating-point values as Rust's `{}` writes them).
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] for `deterministic`, `graph` and `version`,
    /// which [`new`](Self::new) sets; for a name under `schema.`, which
    /// [`describe`](Self::describe) sets, or under `run.`, which holds the facts of a
    /// run; and for `memory`, `threads`, `temp_dir` and `progress`, which cannot change a
    /// result.
    pub fn with(mut self, name: &str, value: &str) -> Result<Self, ContainerError> {
        if name.starts_with(SCHEMA) || name.starts_with(FACTS) {
            return Err(ContainerError::InvalidResult(
                "schema. is the descriptor's and run. the facts', not a key's parameter",
            ));
        }
        if RESERVED.contains(&name) {
            return Err(ContainerError::InvalidResult(
                "deterministic, graph and version are set by ResultKey::new",
            ));
        }
        if NOT_IN_KEY.contains(&name) {
            return Err(ContainerError::InvalidResult(
                "memory, threads, temp_dir and progress cannot change a result",
            ));
        }
        self.parameters.insert(name.to_owned(), value.to_owned());
        Ok(self)
    }

    /// The same key, for a result of `domain` whose columns have these names and roles
    /// (spec § 6, "The stored form of a result").
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] when the key has a descriptor already, for two
    /// columns of one name, and as [`Descriptor::of`].
    pub fn describe<'c>(
        mut self,
        domain: Domain,
        columns: impl IntoIterator<Item = (&'c str, Role)>,
    ) -> Result<Self, ContainerError> {
        if self.parameters.keys().any(|k| k.starts_with(SCHEMA)) {
            return Err(ContainerError::InvalidResult("a key described twice"));
        }
        let mut described = Descriptor {
            domain,
            columns: Vec::new(),
        };
        for (name, role) in columns {
            if described.role(name).is_some() {
                return Err(ContainerError::InvalidResult("two columns of one name"));
            }
            described.columns.push((name.to_owned(), role));
        }
        described.columns.sort_by(|a, b| a.0.cmp(&b.0));
        described.write(&mut self.parameters);
        Descriptor::of(&self.parameters)?;
        Ok(self)
    }

    /// Its descriptor, `None` for a key of a result with parts (spec § 6).
    ///
    /// # Errors
    ///
    /// As [`Descriptor::of`].
    pub fn descriptor(&self) -> Result<Option<Descriptor>, ContainerError> {
        Descriptor::of(&self.parameters)
    }

    /// The graph the result is of.
    #[must_use]
    pub const fn graph(&self) -> GraphIdentity {
        self.graph
    }

    /// The operation.
    #[must_use]
    pub fn operation(&self) -> &str {
        &self.operation
    }

    /// Every parameter, those [`new`](Self::new) sets included, as the provenance
    /// record holds them.
    #[must_use]
    pub const fn parameters(&self) -> &BTreeMap<String, String> {
        &self.parameters
    }

    /// The name of the result's section (spec § 6): `results/<operation>/<32
    /// hexadecimal digits of the key's hash>`. Its provenance record is that name and
    /// `.provenance`.
    ///
    /// # Errors
    ///
    /// [`ContainerError::TooLarge`] for a key whose record would exceed 16 MiB.
    pub fn section_name(&self) -> Result<String, ContainerError> {
        let key = Provenance {
            operation: self.operation.clone(),
            parameters: self.parameters.clone(),
            ..Provenance::default()
        }
        .encode()?;
        let hash = blake3::hash(&key);
        let digits: String = hash.as_bytes()[..16]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok(format!("results/{}/{digits}", self.operation))
    }

    /// Whether `record` is a record of this key: the facts of its run aside, its
    /// operation and parameters are the key's.
    pub(crate) fn matches(&self, record: &Provenance) -> bool {
        record.operation == self.operation
            && record
                .parameters
                .iter()
                .filter(|(k, _)| !k.starts_with(FACTS))
                .eq(self.parameters.iter())
    }
}

/// The type of the values of a result section (spec § 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValueType {
    /// `u32`, such as a component or community label.
    U32,
    /// `u64`, such as a count.
    U64,
    /// IEEE 754 binary32.
    F32,
    /// IEEE 754 binary64, such as a `PageRank` score.
    F64,
}

impl ValueType {
    const fn code(self) -> u32 {
        match self {
            Self::U32 => 1,
            Self::U64 => 2,
            Self::F32 => 3,
            Self::F64 => 4,
        }
    }

    const fn from_code(code: u32) -> Option<Self> {
        match code {
            1 => Some(Self::U32),
            2 => Some(Self::U64),
            3 => Some(Self::F32),
            4 => Some(Self::F64),
            _ => None,
        }
    }

    /// Bytes per value.
    #[must_use]
    pub const fn size(self) -> usize {
        match self {
            Self::U32 | Self::F32 => 4,
            Self::U64 | Self::F64 => 8,
        }
    }
}

/// A value a result section holds: `u32`, `u64`, `f32` or `f64`, little-endian.
pub trait Value: Copy {
    /// Its type in the section.
    const TYPE: ValueType;
    /// Writes the value into `out`, [`ValueType::size`] bytes. Floating-point values
    /// are written canonically (spec § 1): NaN as the quiet NaN, −0.0 as +0.0.
    fn to_le(self, out: &mut [u8]);
    /// Reads a value from [`ValueType::size`] bytes.
    fn from_le(bytes: &[u8]) -> Self;
}

macro_rules! value {
    ($t:ty, $type:ident, $canonical:expr) => {
        impl Value for $t {
            const TYPE: ValueType = ValueType::$type;
            fn to_le(self, out: &mut [u8]) {
                let canonical: fn($t) -> $t = $canonical;
                out.copy_from_slice(&canonical(self).to_le_bytes());
            }
            fn from_le(bytes: &[u8]) -> Self {
                <$t>::from_le_bytes(bytes.try_into().expect("one value"))
            }
        }
    };
}

value!(u32, U32, |v| v);
value!(u64, U64, |v| v);
// `-0.0 == 0.0`, so both zeros are written as +0.0.
value!(f32, F32, |v| if v.is_nan() {
    f32::NAN
} else if v == 0.0 {
    0.0
} else {
    v
});
value!(f64, F64, |v| if v.is_nan() {
    f64::NAN
} else if v == 0.0 {
    0.0
} else {
    v
});

/// A result found in a graph file: see [`Container::find_result`].
#[derive(Debug)]
pub struct StoredResult<'a, S> {
    name: String,
    section: Section<'a, S>,
    value_type: ValueType,
    len: u64,
    provenance: Provenance,
}

impl<S: ByteSource> StoredResult<'_, S> {
    /// The name of its section.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The type of the values.
    #[must_use]
    pub const fn value_type(&self) -> ValueType {
        self.value_type
    }

    /// The number of values.
    #[must_use]
    pub const fn len(&self) -> u64 {
        self.len
    }

    /// Whether there are none.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// How the result was made: its key, the engine, the times.
    #[must_use]
    pub const fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// Fills `out` with the values from number `first` on.
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] when `T` is not the type of the values or
    /// `out` reaches past the last one; [`ContainerError::Read`] when the source fails.
    pub fn read<T: Value>(&self, first: u64, out: &mut [T]) -> Result<(), ContainerError> {
        if T::TYPE != self.value_type {
            return Err(ContainerError::InvalidResult(
                "the result holds values of another type",
            ));
        }
        if first
            .checked_add(out.len() as u64)
            .is_none_or(|end| end > self.len)
        {
            return Err(ContainerError::InvalidResult(
                "a read past the last value of the result",
            ));
        }
        let size = T::TYPE.size();
        let mut buf = [0u8; CHUNK];
        let mut at = HEAD as u64 + first * size as u64;
        for values in out.chunks_mut(CHUNK / size) {
            let bytes = &mut buf[..values.len() * size];
            self.section.read_at(at, bytes)?;
            for (value, b) in values.iter_mut().zip(bytes.chunks_exact(size)) {
                *value = T::from_le(b);
            }
            at += bytes.len() as u64;
        }
        Ok(())
    }
}

impl<S: ByteSource> Container<S> {
    /// The identity of the graph this file holds, as the provenance record of its
    /// out-adjacency gives it (spec § 6); [`GraphIdentity::of_no_graph`] for a file
    /// without one. Read once, on first use.
    ///
    /// # Errors
    ///
    /// [`ContainerError::NoIdentity`] when the record gives none; the errors of
    /// [`read_provenance`](Self::read_provenance).
    pub fn graph_identity(&self) -> Result<GraphIdentity, ContainerError> {
        if let Some(id) = self.identity.get() {
            return Ok(*id);
        }
        let id = recorded_identity(|n| self.get(n), |r| self.read_provenance(r))?;
        Ok(*self.identity.get_or_init(|| id))
    }

    /// The digest of the property column whose column section is `column`
    /// (`<scope>/arrow/<name>`), as its provenance record gives it (spec § 6); `None`
    /// when there is no such column or it has no digest (a column of the in-adjacency).
    ///
    /// # Errors
    ///
    /// The errors of [`read_provenance`](Self::read_provenance).
    pub fn column_digest(&self, column: &str) -> Result<Option<ColumnDigest>, ContainerError> {
        recorded_digest(self.get(column), column, |r| self.read_provenance(r))
    }

    /// The inputs of `record` that this file no longer holds as they were: see
    /// [`ListedResult::changed`].
    pub(crate) fn changed_inputs(
        &self,
        record: &Provenance,
    ) -> Result<Vec<String>, ContainerError> {
        changed_inputs(record, |n| self.get(n), |r| self.read_provenance(r))
    }

    /// The result stored under `key`; `None` when there is none, when `key` is of
    /// another graph than this file's (a result is served only for the graph it was
    /// computed on), or when an input it names has changed since: a property column it
    /// read, or a result it was computed from (spec § 6). Reads the provenance record
    /// (checked against its hash), the records of the columns it read, and the
    /// section's first 16 bytes, not the values: like every section, a result is checked
    /// against its hash by [`verify_result`](Self::verify_result) or
    /// [`verify`](Self::verify), not by reading it (spec § 12).
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] for a result section that breaks its layout;
    /// [`ContainerError::Read`] and the errors of [`provenance`](Self::provenance) and
    /// [`graph_identity`](Self::graph_identity).
    pub fn find_result(
        &self,
        key: &ResultKey,
    ) -> Result<Option<StoredResult<'_, S>>, ContainerError> {
        if key.graph != self.graph_identity()? {
            return Ok(None);
        }
        let name = key.section_name()?;
        if self.get(&name).is_none_or(|e| e.kind != Kind::RESULT) {
            return Ok(None);
        }
        let Some(provenance) = self.provenance(&name)? else {
            return Ok(None);
        };
        if !key.matches(&provenance) || !self.changed_inputs(&provenance)?.is_empty() {
            return Ok(None);
        }
        self.typed(name, provenance).map(Some)
    }

    /// The typed values of result section `name`, made as `provenance` says.
    fn typed(
        &self,
        name: String,
        provenance: Provenance,
    ) -> Result<StoredResult<'_, S>, ContainerError> {
        let section = self.section(&name)?;
        let mut head = [0u8; HEAD];
        section
            .read_at(0, &mut head)
            .map_err(|_| ContainerError::InvalidResult("shorter than its header"))?;
        if head[..8] != MAGIC {
            return Err(ContainerError::InvalidResult("no magic"));
        }
        let code = u32::from_le_bytes([head[8], head[9], head[10], head[11]]);
        let value_type = ValueType::from_code(code)
            .ok_or(ContainerError::InvalidResult("unknown value type"))?;
        let body = section.len() - HEAD as u64;
        let size = value_type.size() as u64;
        if !body.is_multiple_of(size) {
            return Err(ContainerError::InvalidResult(
                "not a whole number of values",
            ));
        }
        Ok(StoredResult {
            name,
            section,
            value_type,
            len: body / size,
            provenance,
        })
    }

    /// The section of part `part` of `result` (spec § 6, "Parts of a result"), named
    /// `<result>/<part>`; `None` when the file has none that refers to the result's
    /// record.
    #[must_use]
    pub fn result_part_entry(&self, result: &StoredResult<'_, S>, part: &str) -> Option<&Entry> {
        let record = self.get(&result.name)?.provenance.as_ref()?;
        self.get(&format!("{}/{part}", result.name))
            .filter(|e| e.provenance.as_ref() == Some(record))
    }

    /// Part `part` of `result` when it holds typed values (kind 10); `None` when there
    /// is no such part. Like [`find_result`](Self::find_result), reads 16 bytes.
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] for a part of another kind or one that breaks
    /// the layout of a result section; [`ContainerError::Read`].
    pub fn result_part(
        &self,
        result: &StoredResult<'_, S>,
        part: &str,
    ) -> Result<Option<StoredResult<'_, S>>, ContainerError> {
        let Some(entry) = self.result_part_entry(result, part) else {
            return Ok(None);
        };
        if entry.kind != Kind::RESULT {
            return Err(ContainerError::InvalidResult(
                "a part of a result that holds no typed values",
            ));
        }
        let name = entry.name.to_string();
        self.typed(name, result.provenance.clone()).map(Some)
    }
}

/// How a result is stored (spec § 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Its columns, under the descriptor of its key: [`Container::find_columns`].
    Columns,
    /// A section of typed values with parts (`docs/spec/eg-communities.md`):
    /// [`Container::find_result`].
    Parts,
    /// A section of typed values without parts and a key without a descriptor: the form
    /// a result had before its stored form. It is listed and never served.
    Values,
    /// Columns under a descriptor of a later version: a domain, a role or a parameter
    /// under `schema.` this reader does not know. It is listed and never served.
    Unknown,
    /// A result whose record cannot be read: damaged. Its provenance is empty.
    Damaged,
}

/// A result of the file, as [`Container::results`] lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedResult {
    /// Its name, `results/<operation>/<key>`.
    pub name: String,
    /// How it is stored.
    pub form: Form,
    /// Its length in bytes: its columns or parts with its section, and its record.
    pub bytes: u64,
    /// Its record: the operation, the key's parameters, the engine and the times.
    pub provenance: Provenance,
    /// Whether it was computed on the graph this file holds now (its `graph` parameter
    /// is this file's identity). A result of another graph is never served.
    pub of_this_graph: bool,
    /// The inputs it names that the file no longer holds as they were: a property
    /// column whose values changed or that is gone, a result it was computed from that
    /// was replaced or removed. A result with one is stale and is never served.
    pub changed: Vec<String>,
}

impl<S: ByteSource> Container<S> {
    /// Every result with its record, in name order, for listing (`everygraph info`): the
    /// records named `results/<operation>/<key>.provenance`, and the sections of typed
    /// values they describe. The columns or parts of a result are counted in its bytes,
    /// not listed. Reads each record and those of the columns it read, not the values. In
    /// a file that records no graph identity, or whose graph record cannot be read, no
    /// result is of this graph.
    ///
    /// A result whose record cannot be read is listed as [`Form::Damaged`]; one whose
    /// descriptor is of a later version as [`Form::Unknown`].
    ///
    /// # Errors
    ///
    /// [`ContainerError::Read`] when the source fails.
    pub fn results(&self) -> Result<Vec<ListedResult>, ContainerError> {
        // A graph record that cannot be read records no identity either.
        let identity = match self.graph_identity() {
            Ok(id) => Some(id.to_string()),
            Err(e @ ContainerError::Read(ReadError::Backend(_))) => return Err(e),
            Err(_) => None,
        };
        let all = self.entries();
        let bytes_under = |prefix: &str| {
            // Entries are in name order, so what lies under a name follows it.
            let from = all.partition_point(|p| *p.name < *prefix);
            all[from..]
                .iter()
                .take_while(|p| p.name.starts_with(prefix))
                .map(|p| p.len)
                .sum::<u64>()
        };
        let mut listed = Vec::new();
        for e in all {
            let name = match e.kind {
                Kind::RESULT if !is_part(&e.name) => e.name.to_string(),
                Kind::PROVENANCE => match e.name.strip_suffix(".provenance").filter(|n| {
                    n.starts_with(RESULTS) && n.split('/').count() == 3 && self.get(n).is_none()
                }) {
                    Some(name) => name.to_owned(),
                    None => continue,
                },
                _ => continue,
            };
            let root = (e.kind == Kind::RESULT).then_some(e.len);
            let read = if root.is_some() {
                self.provenance(&e.name).and_then(|p| {
                    p.ok_or(ContainerError::InvalidResult("a result without its record"))
                })
            } else {
                self.read_provenance(&e.name)
            };
            let under = bytes_under(&format!("{name}/"));
            let record = self.get(&format!("{name}.provenance")).map_or(0, |r| r.len);
            let bytes = root.unwrap_or(0) + under + record;
            let provenance = match read {
                Ok(p) => p,
                Err(e @ ContainerError::Read(ReadError::Backend(_))) => return Err(e),
                Err(_) => {
                    listed.push(ListedResult {
                        name,
                        form: Form::Damaged,
                        bytes,
                        provenance: Provenance::default(),
                        of_this_graph: false,
                        changed: Vec::new(),
                    });
                    continue;
                }
            };
            let form = match root {
                None if !provenance.parameters.contains_key(DOMAIN) => continue,
                None if Descriptor::is_known(&provenance.parameters) => Form::Columns,
                None => Form::Unknown,
                Some(_) if under > 0 => Form::Parts,
                Some(_) => Form::Values,
            };
            listed.push(ListedResult {
                bytes,
                form,
                of_this_graph: identity.is_some()
                    && provenance.parameters.get(GRAPH) == identity.as_ref(),
                changed: self.changed_inputs(&provenance)?,
                name,
                provenance,
            });
        }
        listed.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(listed)
    }

    /// The values of a result that [`results`](Self::results) listed, for a check of
    /// every stored result (`everygraph verify`); a result is served for a request only
    /// by [`find_result`](Self::find_result).
    ///
    /// # Errors
    ///
    /// As [`result_part`](Self::result_part).
    pub fn listed_result(
        &self,
        listed: &ListedResult,
    ) -> Result<StoredResult<'_, S>, ContainerError> {
        self.typed(listed.name.clone(), listed.provenance.clone())
    }

    /// Checks a result found by [`find_result`](Self::find_result) against its hash,
    /// reading all of it.
    ///
    /// # Errors
    ///
    /// As [`verify`](Self::verify): [`ContainerError::Damaged`] when the bytes do not
    /// match.
    pub fn verify_result(&self, result: &StoredResult<'_, S>) -> Result<(), ContainerError> {
        self.verify(&result.name)
    }
}

impl<S: ByteSink> Writer<S> {
    /// The identity of the graph the next commit holds (spec § 6): see
    /// [`Container::graph_identity`].
    ///
    /// # Errors
    ///
    /// As [`Container::graph_identity`].
    pub fn graph_identity(&self) -> Result<GraphIdentity, ContainerError> {
        recorded_identity(|n| self.get(n), |r| self.record(r))
    }

    /// The digest of column section `column` in the next commit: see
    /// [`Container::column_digest`].
    ///
    /// # Errors
    ///
    /// As [`Container::column_digest`].
    pub fn column_digest(&self, column: &str) -> Result<Option<ColumnDigest>, ContainerError> {
        recorded_digest(self.get(column), column, |r| self.record(r))
    }

    /// Decodes the provenance record `name` of the next commit.
    fn record(&self, name: &str) -> Result<Provenance, ContainerError> {
        let entry = self
            .get(name)
            .ok_or_else(|| ContainerError::NoSuchSection(name.to_owned()))?;
        read_record(self.sink(), entry)
    }

    /// Appends `values` as the section of a result with parts (spec § 6, "Parts of a
    /// result"), with a provenance record of its own; a result already stored under
    /// `key` is replaced, with its parts. `about` gives the engine, the times, the inputs
    /// and the facts of the record; the operation and the key's parameters come from the
    /// key. Nothing is a stored result until [`commit`](Self::commit).
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] when `key` is of another graph than the one
    /// the next commit holds, when an input of `about` (a column it read, a result it
    /// was computed from) is not the one the next commit holds, or when `about` names
    /// an operation or a parameter that is not a fact (`run.`); the errors of
    /// [`graph_identity`](Self::graph_identity),
    /// [`add_provenance`](Self::add_provenance) and
    /// [`SectionWriter::write`](super::SectionWriter::write).
    pub fn add_result<T: Value>(
        &mut self,
        key: &ResultKey,
        about: &Provenance,
        values: &[T],
    ) -> Result<Entry, ContainerError> {
        let (name, record) = self.replace_result(key, about)?;
        let section = self.begin_section(&name, Kind::RESULT, Some(&record))?;
        write_values(section, values.iter().copied())
    }

    /// Removes the result of `key`, in either form, and adds its new record: the key's
    /// operation and parameters with `about`'s engine, times, inputs and facts. Returns
    /// the result's name and its record's.
    pub(crate) fn replace_result(
        &mut self,
        key: &ResultKey,
        about: &Provenance,
    ) -> Result<(String, String), ContainerError> {
        if key.graph != self.graph_identity()? {
            return Err(ContainerError::InvalidResult(
                "the key is of another graph than this file's",
            ));
        }
        if !changed_inputs(about, |n| self.get(n), |r| self.record(r))?.is_empty() {
            return Err(ContainerError::InvalidResult(
                "an input of the result is not the one this file holds",
            ));
        }
        if !about.operation.is_empty() || about.parameters.keys().any(|k| !k.starts_with(FACTS)) {
            return Err(ContainerError::InvalidResult(
                "the operation and parameters of a result come from its key; its record adds \
                 only facts",
            ));
        }
        let name = key.section_name()?;
        let record = format!("{name}.provenance");
        let parts = format!("{name}/");
        let old: Vec<String> = self
            .entries()
            .filter(|e| e.name.starts_with(&parts))
            .map(|e| e.name.to_string())
            .collect();
        // The sections first: they refer to the record.
        for old in old.iter().chain([&name, &record]) {
            if self.get(old).is_some() {
                self.remove(old)?;
            }
        }
        let mut parameters = key.parameters.clone();
        parameters.extend(about.parameters.clone());
        let provenance = Provenance {
            operation: key.operation.clone(),
            parameters,
            ..about.clone()
        };
        self.add_provenance(&record, &provenance)?;
        Ok((name, record))
    }

    /// Starts part `part` of the result of `key`, added before by
    /// [`add_result`](Self::add_result): a section named `<result>/<part>` of kind
    /// `kind`, with the result's record (spec § 6, "Parts of a result").
    ///
    /// # Errors
    ///
    /// [`ContainerError::InvalidResult`] when the result is not in the next commit, or
    /// `part` is empty; then as [`begin_section`](Self::begin_section).
    pub fn begin_result_part(
        &mut self,
        key: &ResultKey,
        part: &str,
        kind: Kind,
    ) -> Result<super::SectionWriter<'_, S>, ContainerError> {
        let name = key.section_name()?;
        if self.get(&name).is_none_or(|e| e.kind != Kind::RESULT) {
            return Err(ContainerError::InvalidResult(
                "a part is added after its result",
            ));
        }
        if part.is_empty() {
            return Err(ContainerError::InvalidResult("an empty part name"));
        }
        self.begin_section(
            &format!("{name}/{part}"),
            kind,
            Some(&format!("{name}.provenance")),
        )
    }

    /// Appends `values` as part `part` of the result of `key`, a section of typed
    /// values (kind 10); see [`begin_result_part`](Self::begin_result_part). The values
    /// are encoded as they come.
    ///
    /// # Errors
    ///
    /// As [`begin_result_part`](Self::begin_result_part) and
    /// [`SectionWriter::write`](super::SectionWriter::write).
    pub fn add_result_part<T: Value>(
        &mut self,
        key: &ResultKey,
        part: &str,
        values: impl IntoIterator<Item = T>,
    ) -> Result<Entry, ContainerError> {
        let section = self.begin_result_part(key, part, Kind::RESULT)?;
        write_values(section, values)
    }
}

/// Whether a result section's name is that of a part: `results/<operation>/<key>/…`.
fn is_part(name: &str) -> bool {
    name.split('/').count() > 3
}

/// Writes the header and `values` into a result section, and finishes it.
fn write_values<S: ByteSink, T: Value>(
    mut section: super::SectionWriter<'_, S>,
    values: impl IntoIterator<Item = T>,
) -> Result<Entry, ContainerError> {
    let mut head = [0u8; HEAD];
    head[..8].copy_from_slice(&MAGIC);
    head[8..12].copy_from_slice(&T::TYPE.code().to_le_bytes());
    section.write(&head)?;
    let size = T::TYPE.size();
    let mut buf = [0u8; CHUNK];
    let mut at = 0;
    for value in values {
        value.to_le(&mut buf[at..at + size]);
        at += size;
        if at == CHUNK {
            section.write(&buf)?;
            at = 0;
        }
    }
    section.write(&buf[..at])?;
    section.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_are_written_canonically() {
        let mut b = [0u8; 8];
        (-0.0_f64).to_le(&mut b);
        assert_eq!(b, 0.0_f64.to_le_bytes());
        f64::from_bits(0xFFF8_0000_0000_0001).to_le(&mut b);
        assert_eq!(u64::from_le_bytes(b), 0x7FF8_0000_0000_0000);
        let mut b = [0u8; 4];
        (-0.0_f32).to_le(&mut b);
        assert_eq!(b, [0; 4]);
        f32::from_bits(0xFFC0_0001).to_le(&mut b);
        assert_eq!(u32::from_le_bytes(b), 0x7FC0_0000);
        1.5_f32.to_le(&mut b);
        assert_eq!(f32::from_le(&b), 1.5);
    }

    #[test]
    fn digests_are_written_as_64_lowercase_digits_and_read_back() {
        let id = GraphIdentity([0xAB; 32]);
        assert_eq!(id.to_string(), "ab".repeat(32));
        let bytes: [u8; 32] = std::array::from_fn(|i| u8::try_from(i * 7).unwrap());
        let d = ColumnDigest(bytes);
        assert_eq!(ColumnDigest::parse(&d.to_string()), Some(d));
        for bad in [
            "AB".repeat(32),
            "ab".repeat(31),
            "ag".repeat(32),
            "ab".repeat(33),
        ] {
            assert_eq!(ColumnDigest::parse(&bad), None, "{bad}");
        }
    }
}
