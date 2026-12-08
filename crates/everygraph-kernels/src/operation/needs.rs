// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What an operation reads.

use super::Literal;

/// A representation of a graph that a call reads besides its out-lists. The engine
/// provides it from the file, from what the session keeps, or by building it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Representation {
    /// A raw copy of the out-lists, decoded into the budget (ADR 0004).
    Raw,
    /// The in-lists of a directed graph.
    InLists,
    /// The undirected projection of a directed graph, in place of both lists: the
    /// kernel reads it as the lists of an undirected graph.
    Projection,
    /// Each node's degree in the undirected projection of a directed graph, counted from
    /// both lists without merging them. The engine adds it to the result as the column
    /// [`Representation::DEGREE`].
    Degrees,
    /// The events of each entry, when a pair repeats: [`KernelInput::weights`].
    ///
    /// [`KernelInput::weights`]: super::KernelInput::weights
    Events,
    /// The values of the edge property that the call's [`Type::Property`] parameter
    /// names: [`KernelInput::weights`].
    ///
    /// [`Type::Property`]: super::Type::Property
    /// [`KernelInput::weights`]: super::KernelInput::weights
    Property,
}

impl Representation {
    /// Every representation.
    pub const ALL: [Self; 6] = [
        Self::Raw,
        Self::InLists,
        Self::Projection,
        Self::Degrees,
        Self::Events,
        Self::Property,
    ];

    /// The column of [`Representation::Degrees`] (`docs/spec/graph-semantics.md` § 9:
    /// `degree` of a directed graph).
    pub const DEGREE: &'static str = "degree";
}

/// How a call uses a representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    /// It never reads it.
    Never,
    /// It reads it when the file or the session has it, and gives the same result
    /// without.
    Helps,
    /// It reads it when the file has it, and gives more with it.
    Reads,
    /// It reads it; the engine provides it.
    Needs,
}

/// Why a call cannot run on a graph, and the way forward its entry declares: the same
/// call with `instead` set, which runs (`docs/ux-contract.md` T-5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unsupported {
    /// Why, as a clause.
    pub reason: &'static str,
    /// The parameters, or the flag, to set instead, by name.
    pub instead: &'static [(&'static str, Literal)],
    /// What the call with them gives.
    pub gives: &'static str,
}

/// What a call reads of a graph besides its out-lists: how it uses each [`Representation`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Needs([Usage; Representation::ALL.len()]);

impl Needs {
    /// The out-lists alone.
    pub const OUT: Self = Self([Usage::Never; Representation::ALL.len()]);

    /// The same, using `rep` as `how` says.
    #[must_use]
    pub const fn with(self, rep: Representation, how: Usage) -> Self {
        let mut uses = self.0;
        uses[rep as usize] = how;
        Self(uses)
    }

    /// How it uses `rep`.
    #[must_use]
    pub const fn get(&self, rep: Representation) -> Usage {
        self.0[rep as usize]
    }

    /// Whether it reads `rep` at all.
    #[must_use]
    pub const fn reads(&self, rep: Representation) -> bool {
        !matches!(self.get(rep), Usage::Never)
    }

    /// Whether a run on a directed graph reads its in-lists, or the projection made with
    /// them, when the graph has them.
    #[must_use]
    pub fn reads_in(&self) -> bool {
        self.reads(Representation::Projection)
            || matches!(
                self.get(Representation::InLists),
                Usage::Reads | Usage::Needs
            )
    }

    /// Whether a run on a directed graph cannot do without its in-lists.
    #[must_use]
    pub fn requires_in(&self) -> bool {
        self.reads(Representation::Projection) || self.get(Representation::InLists) == Usage::Needs
    }
}
