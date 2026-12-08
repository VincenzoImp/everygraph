// SPDX-License-Identifier: Apache-2.0 OR MIT

//! How an operation runs.

use std::fmt;

use everygraph_core::{InsufficientBudget, Memory, NodeArray};

use super::{Args, Output};
use crate::edge_map::{Compressed, EdgeMap, Error, Raw, Settings, Source, View};

/// The lists a kernel reads, by plans of one brand: the out-lists, and the in-lists of a
/// directed graph when the call reads them; with one weight per entry of each, when the
/// call reads [`Representation::Events`] or [`Representation::Property`]; the settings the
/// plans were made with; and the checkpoint of the run.
///
/// [`Representation::Events`]: super::Representation::Events
/// [`Representation::Property`]: super::Representation::Property
#[derive(Clone, Copy, Debug)]
pub struct KernelInput<'p, 's, 'g, S: Source> {
    /// The out-lists; the lists of an undirected graph.
    pub out: &'p EdgeMap<'s, 'g, S>,
    /// The in-lists of a directed graph.
    pub inn: Option<&'p EdgeMap<'s, 'g, S>>,
    /// Whether the graph is directed.
    pub directed: bool,
    /// The weight of each entry of `out` and of `inn`: its events, or its value of the
    /// edge property the call names.
    pub weights: [Option<&'p NodeArray<f64>>; 2],
    /// How the plans cut and read, for a kernel that makes plans of its own.
    pub settings: Settings,
    /// Where a kernel whose entry declares a checkpoint says what it counted.
    pub checkpoint: &'p dyn Checkpoint,
}

/// The checkpoint of a run (ADR 0031, step 1; `docs/ux-contract.md` P-22): the point
/// where a kernel has counted what its holders will hold, and holds only its exact
/// holders. A kernel whose entry declares one ([`Entry::checkpoint`]) calls
/// [`reached`](Self::reached) there, once, before it reserves a holder that is not exact.
///
/// [`Entry::checkpoint`]: super::Entry::checkpoint
pub trait Checkpoint: Sync + fmt::Debug {
    /// Says what the kernel `counted`. The engine plans the run again with it.
    ///
    /// # Errors
    ///
    /// [`InsufficientBudget`] when the run does not fit its budget with these holders:
    /// the kernel returns it, having reserved nothing more.
    fn reached(&self, counted: Counted<'_>) -> Result<(), InsufficientBudget>;
}

/// What a kernel counted at its [`Checkpoint`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counted<'a> {
    /// The bytes each holder named here holds from here on.
    pub holders: &'a [(&'static str, u64)],
    /// The lists it counted, which its entry names ([`Entry::checkpoint`]): a refusal
    /// there says them as the reason for what the run needs.
    ///
    /// [`Entry::checkpoint`]: super::Entry::checkpoint
    pub lists: ListCounts,
}

/// Lists a kernel counted: of how many nodes, holding how many entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListCounts {
    /// The nodes whose lists they are.
    pub nodes: u64,
    /// The entries the lists hold.
    pub entries: u64,
}

/// The checkpoint of a run that nothing plans: every count passes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Unplanned;

impl Checkpoint for Unplanned {
    fn reached(&self, _: Counted<'_>) -> Result<(), InsufficientBudget> {
        Ok(())
    }
}

impl<'p, 's, 'g, S: Source> KernelInput<'p, 's, 'g, S> {
    /// The out-lists `out` of a graph that is `directed` or not, alone, made with the
    /// default settings.
    #[must_use]
    pub fn out(out: &'p EdgeMap<'s, 'g, S>, directed: bool) -> Self {
        Self {
            out,
            inn: None,
            directed,
            weights: [None; 2],
            settings: Settings::default(),
            checkpoint: &Unplanned,
        }
    }

    /// The same, with `weights`.
    #[must_use]
    pub fn weighted(self, weights: [Option<&'p NodeArray<f64>>; 2]) -> Self {
        Self { weights, ..self }
    }

    /// The same, made with `settings`.
    #[must_use]
    pub fn with_settings(self, settings: Settings) -> Self {
        Self { settings, ..self }
    }

    /// The same, in a run whose checkpoint is `checkpoint`.
    #[must_use]
    pub fn with_checkpoint(self, checkpoint: &'p dyn Checkpoint) -> Self {
        Self { checkpoint, ..self }
    }
}

/// The call into a kernel, on any source.
pub trait Kernel: Sync {
    /// Runs the kernel with `args` on `lanes` within `memory`. The engine has checked
    /// the call against its [`Needs`]: a directed graph's lanes hold the in-lists when
    /// it needs them, and a call that reads the projection gets it as the lists of an
    /// undirected graph.
    ///
    /// # Errors
    ///
    /// The kernel's.
    ///
    /// [`Needs`]: super::Needs
    fn run<S: Source>(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

/// A [`Kernel`] for each source the engine reads, so that an entry holds its kernel as a
/// value. Every kernel has it.
pub trait KernelRunner: Sync {
    /// [`Kernel::run`] on raw arrays.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn raw(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Raw<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error>;

    /// [`Kernel::run`] on the compressed lists.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn compressed(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Compressed<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error>;

    /// [`Kernel::run`] on a view of raw arrays.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn raw_view(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, View<'_, Raw<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error>;

    /// [`Kernel::run`] on a view of the compressed lists.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn compressed_view(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, View<'_, Compressed<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

impl<K: Kernel> KernelRunner for K {
    fn raw(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Raw<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn compressed(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Compressed<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn raw_view(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, View<'_, Raw<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn compressed_view(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, View<'_, Compressed<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }
}

mod sealed {
    #[expect(
        unnameable_types,
        reason = "it seals `Lists`: no other crate implements it"
    )]
    pub trait Sealed {}
}

/// A source an entry's kernel runs on: one of the methods of [`KernelRunner`].
pub trait KernelSource: Source + Sized + sealed::Sealed {
    /// `kernel` on `lanes`.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

impl sealed::Sealed for Raw<'_> {}
impl sealed::Sealed for Compressed<'_> {}
impl sealed::Sealed for View<'_, Raw<'_>> {}
impl sealed::Sealed for View<'_, Compressed<'_>> {}

impl KernelSource for Raw<'_> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.raw(args, lanes, memory)
    }
}

impl KernelSource for Compressed<'_> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.compressed(args, lanes, memory)
    }
}

impl KernelSource for View<'_, Raw<'_>> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.raw_view(args, lanes, memory)
    }
}

impl KernelSource for View<'_, Compressed<'_>> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.compressed_view(args, lanes, memory)
    }
}
