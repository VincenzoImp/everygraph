# Everygraph — Strategic Handoff: Towards a More General Graph Computing, Cartography and Visualization Infrastructure

## 0. Instructions for the agent responsible for Everygraph

This document is a strategic handoff intended for the agent currently responsible for the architecture, planning, implementation and long-term development of Everygraph.

It is **not an instruction to interrupt ongoing development, immediately implement new features, or mechanically create issues for everything described below**.

Its purpose is to bring a set of architectural observations, potentially missing capabilities, generalization opportunities and long-term directions to your attention, so that you can independently evaluate them against:

- The current state of the repository.
- The complete existing roadmap.
- Open and closed issues.
- Open and merged pull requests.
- Architectural decision records.
- Format specifications.
- Existing research and experimental findings.
- Technical debt.
- Current implementation priorities.
- Dependencies between milestones.
- The original principles, constraints and non-goals of Everygraph.

You have substantially more direct knowledge of the current implementation and development trajectory than the author of this handoff. Consequently, treat the observations below as hypotheses and architectural proposals to investigate, not as authoritative statements about what is or is not supported.

Some capabilities discussed here may already be implemented, partially implemented, planned, considered in research, deliberately excluded, or superseded by more recent architectural decisions.

Verify everything against the actual repository before acting.

### Requested approach

Continue the current development work for as long as doing so remains technically and strategically appropriate.

Identify, at your discretion, a suitable future checkpoint at which it would make sense to stop implementation temporarily and undertake a broader architectural and roadmap review.

At that checkpoint:

1. Revisit this document.
2. Reconcile it with the actual state of Everygraph.
3. Identify genuine gaps rather than duplicate existing work.
4. Evaluate which generalizations would meaningfully increase the utility of Everygraph.
5. Determine whether any foundational architectural decisions should be reconsidered before they become expensive to change.
6. Assess which capabilities belong in the core, which belong in optional modules, which should be delegated to integrations, and which should remain outside the project's scope.
7. Update the roadmap, specifications, ADRs, research agenda and issues where justified.
8. Resume development according to the resulting dependency-aware plan.

You should decide independently what to adopt, reject, defer, investigate or redesign.

Do not interpret comprehensiveness as an obligation to implement everything.

The desired outcome is a better-directed Everygraph, not merely a larger backlog.

---

# 1. Context and origin of this investigation

This investigation originated from a discussion about whether it would be possible to create a complete, navigable atlas of the Bitcoin blockchain.

The original question was whether there exists something analogous to Google Maps for the entire Bitcoin transaction graph:

- A global representation of the blockchain.
- Continuous navigation and zoom.
- Exploration from the entire historical graph down to individual transactions.
- Access to the original attributes of nodes, edges and events.
- Navigation through the temporal evolution of the network.
- Multiple representations of the same underlying data.
- The possibility of following actual transaction dependencies and economic relationships.
- Stable references to individual elements across different representations.

Several existing blockchain visualization projects provide portions of this experience, but the discussion did not identify a public implementation that conclusively combines complete historical coverage, full transaction topology, multiscale cartography, rich attributes and multiple synchronized representations.

Everygraph appeared particularly relevant because its documented architectural direction already combines:

- Large-scale graph storage.
- Graph analytics.
- Attributed and temporal graph semantics.
- Hierarchical community detection.
- Graph transformations.
- Multiscale cartography.
- Spatial indexing and tiling.
- Interactive visualization.
- Out-of-core computation.
- Static and live exploration.

The Bitcoin example subsequently revealed a more general architectural question:

**To what extent can Everygraph become independent not only of graph size and application domain, but also of graph semantics, analytical operations, transformations, spatial layouts and visualization techniques?**

Bitcoin is therefore only a motivating use case.

This handoff is not a proposal to specialize Everygraph for Bitcoin or blockchain analytics.

The actual objective is to investigate whether the project could generalize its architecture further, becoming more useful across a substantially broader range of graph-oriented scientific, industrial and exploratory workloads.

---

# 2. Scope and evidence limitations

The observations in this document originate from an architectural discussion informed by a previously supplied repository snapshot, its documented roadmap, specifications, research findings and selected issue and pull request discussions.

They do not constitute a newly executed exhaustive audit of the latest repository state.

In particular:

- The current implementation has not been independently compiled or benchmarked for this handoff.
- Not every historical issue and PR discussion has been exhaustively reviewed.
- Planned features must not be confused with implemented features.
- Research tasks must not be confused with commitments to implement their investigated capabilities.
- Suggested extensions must not be mistaken for established architectural decisions.
- Previously observed limitations may have been addressed since the repository snapshot.

The intended comparison baseline is **Everygraph hypothetically completed according to its entire existing roadmap**, not merely Everygraph as currently implemented.

This distinction is essential.

The task is to discover what would remain missing even if all currently planned development were successfully completed.

---

# 3. The strategic opportunity

Everygraph appears to have the potential to become an unusually comprehensive graph infrastructure.

Its long-term differentiation could emerge from the combination of several traditionally separate categories of software:

- Graph storage and interchange.
- Graph computational engines.
- Graph analytics libraries.
- Graph transformation systems.
- Network science environments.
- Graph layout engines.
- Multiscale spatial cartography systems.
- Interactive graph exploration.
- Data visualization frameworks.

These categories are usually addressed by different tools, each with its own data model, limitations, interfaces and scaling assumptions.

Everygraph already has architectural ambitions that cross several of these boundaries.

The opportunity is to determine whether additional generalization could allow these components to work together systematically, without introducing unnecessary duplication, fragmentation or domain-specific complexity.

A useful framing would be:

> Everygraph as a reusable infrastructure for representing, computing over, transforming, spatializing and interactively exploring relational structures.

This does not require making Everygraph a universal database, a machine learning framework or a replacement for every existing graph tool.

Universality within a deliberately chosen domain is different from unlimited scope.

The project should remain coherent, technically rigorous and aligned with its foundational design principles.

---

# 4. Dimensions of generality

The generality of Everygraph should be evaluated independently across several dimensions.

| Dimension | Fundamental question |
|---|---|
| Graph model | What mathematical and semantic structures can be represented? |
| Storage | Can their information be preserved without unintended loss? |
| Computation | What operations and algorithms can be executed? |
| Transformation | Can alternative graph structures be derived from existing data? |
| Temporal semantics | Can evolution, event order and historical states be represented and analyzed? |
| Layout | Can different spatial arrangements be generated? |
| Cartography | Can those arrangements become navigable multiscale maps? |
| Visualization | Can different visual representations be produced? |
| Interaction | Can users explore, query and coordinate those representations? |
| Extensibility | Can additional capabilities be introduced without redesigning the entire system? |
| Interoperability | Can external ecosystems consume and produce Everygraph-compatible data? |
| Scalability | Can the preceding capabilities operate within explicit resource constraints? |

A system may be highly general in one dimension while remaining specialized in another.

For example, a format may support arbitrary attributed directed graphs while its visualizer supports only one spatial layout.

Likewise, a graph may be representable in storage without its mathematical semantics being understood by the computational engine.

The architectural review should avoid conflating these dimensions.

---

# 5. Fundamental distinction: representation, semantics and computation

One of the most important questions is what Everygraph means by supporting a graph type.

There are at least four levels of support.

### Level 1 — Encodable

The structure can be represented indirectly using ordinary nodes, edges and properties.

### Level 2 — Semantically recognized

Everygraph understands the relevant mathematical or application-independent semantics.

### Level 3 — Computationally supported

Algorithms and transformations preserve and exploit those semantics.

### Level 4 — End-to-end supported

Storage, computation, transformation, visualization, interaction, persistence and interoperability all support the structure coherently.

For example, a hypergraph can be encoded as an incidence graph.

However, that does not automatically mean that:

- Hyperedges are first-class objects.
- Hypergraph-specific degree semantics are supported.
- Hypergraph clustering algorithms are available.
- Hypergraph transformations preserve incidence semantics.
- The visualizer can represent hyperedges directly.
- Users can query interactions involving more than two entities.

The architectural review should explicitly distinguish these levels.

It should also determine where indirect encoding is sufficient and where native semantics would provide meaningful benefits.

Native support should not be introduced merely for theoretical completeness.

---

# 6. Generalizing the graph model

Based on the previously examined architecture, Everygraph appears to have a broadly applicable foundation centered on nodes, pairs, edges or events, attributes and analytical artifacts.

The existing direction already addresses many common graph families.

The following table is a review checklist, not a definitive statement of current support.

| Graph family | Question to investigate |
|---|---|
| Simple graphs | Are semantics and invariants explicit? |
| Directed graphs | Are direction-sensitive algorithms and transformations complete? |
| Undirected graphs | Are symmetry and multiplicity handled consistently? |
| Weighted graphs | Can different weight properties and interpretations be selected? |
| Multigraphs | Are individual events accessible throughout the system? |
| Mixed graphs | Can directed and undirected relationships coexist natively? |
| Bipartite graphs | Can partitions be represented and exploited? |
| Multipartite graphs | Can arbitrary partition structures be expressed? |
| Directed acyclic graphs | Are DAG-specific operations and layouts available? |
| Trees and forests | Can hierarchical semantics be exploited directly? |
| Heterogeneous graphs | Are node and relationship types first-class or merely attributes? |
| Temporal graphs | Are events, intervals and ordering represented precisely? |
| Dynamic graphs | Are insertions, deletions and modifications supported? |
| Spatial graphs | Can coordinates and geometries be represented and queried? |
| Multilayer graphs | Are layers and inter-layer relationships understood? |
| Hypergraphs | Is incidence-based encoding sufficient or is native support useful? |
| Signed graphs | Are positive and negative relationships semantically distinguished? |
| Probabilistic graphs | Can uncertainty be propagated through computations? |
| Knowledge graphs | What semantic capabilities should be native versus integrated? |
| Higher-order structures | Are simplicial or cellular complexes relevant to the project? |
| Implicit graphs | Can adjacency be generated without fully materializing the topology? |

## 6.1 Heterogeneous graph semantics

A potentially high-value extension is systematic support for heterogeneous graphs.

Examples of heterogeneous networks include:

- Users, products, purchases and reviews.
- Papers, authors, institutions and citations.
- Genes, proteins, diseases and biological interactions.
- Blocks, transactions, transaction outputs and scripts.
- Airports, cities, routes and transportation services.
- Software packages, versions, vulnerabilities and dependencies.

The question is whether node and relationship types should remain ordinary properties or become recognized schema-level concepts.

Potential capabilities include:

- Named node types.
- Named relationship types.
- Type-specific property schemas.
- Allowed source and destination types.
- Type-aware validation.
- Type-aware adjacency.
- Type-aware traversal.
- Typed graph projections.
- Algorithms operating on selected relationship types.
- Meta-path queries.
- Automatic visualization encodings based on types.

The goal would be to preserve generic graph infrastructure while avoiding unnecessary semantic flattening.

A heterogeneous graph system should not necessarily become a full transactional property graph database.

That is a separate architectural decision.

## 6.2 Multigraph and event-level semantics

Investigate the distinction between adjacency pairs and individual events.

A pair-level representation is efficient for many classical algorithms, but some workloads require individual relationships to remain computationally accessible.

Examples include:

- Repeated payments between two addresses.
- Communications occurring at different times.
- Multiple flights between two airports.
- Different biological interactions between the same proteins.
- Multiple dependency relationships with distinct semantics.

Potential areas to investigate:

- Event-level traversal.
- Event-level filtering.
- Event-specific identifiers.
- Event-level weighting.
- Algorithms respecting event order.
- Selection of aggregation semantics.
- Preservation of individual events during export.
- Visual inspection of individual relationships.
- Provenance between aggregate edges and original events.

Aggregating events must be an explicit semantic operation, not an irreversible consequence of unrelated processing.

## 6.3 Multilayer and multiplex graphs

Consider whether Everygraph could represent multiple networks sharing some or all of their entities.

For example:

- Multiple types of relationships within a social network.
- Economic, ownership and contractual networks.
- Transportation networks with multiple transport modes.
- Brain connectivity across different measurement modalities.
- Scientific interaction networks across different biological layers.

A multilayer graph is not merely a graph with colored edges if computations depend on the distinction between layers.

Potential extensions include:

- Explicit layer identifiers.
- Layer-specific topology.
- Inter-layer connections.
- Layer selection and projection.
- Cross-layer centrality.
- Multilayer community detection.
- Layer-aware visualizations.
- Comparisons across layers.

Investigate whether these capabilities require a new model or can be implemented cleanly over existing abstractions.

## 6.4 Hypergraphs and higher-order structures

Ordinary graph edges connect pairs of nodes.

Many systems contain relationships involving arbitrary numbers of entities.

Examples include:

- Groups of authors collaborating on a paper.
- Participants in an event.
- Multi-party transactions.
- Chemical reactions.
- Biological complexes.
- Group communications.

An incidence graph can encode these structures without requiring immediate changes to the fundamental storage model.

A useful research question is whether Everygraph should provide an explicit hypergraph abstraction backed by an incidence representation.

Potential benefits:

- Reusable higher-order algorithms.
- Clearer mathematical semantics.
- Lossless transformations.
- Dedicated aggregation.
- Native inspection of hyperedges.
- Specialized visualization.

Higher-order topological structures, including simplicial complexes, may be considered later if they align with the project's intended scientific audience.

They should remain lower priority unless a compelling general infrastructure benefit is identified.

---

# 7. A common source of truth for multiple graph representations

The Bitcoin discussion highlighted an important distinction between:

1. Different representations of the same topology.
2. Different topologies derived from the same underlying system.

Everygraph could benefit from a coherent architecture for both.

Consider a canonical graph containing entities and relationships representing a complex domain.

From that canonical graph, users may wish to derive:

- Filtered subgraphs.
- Homogeneous projections.
- Bipartite projections.
- Aggregated graphs.
- Community quotient graphs.
- Temporal snapshots.
- Event graphs.
- Relationship graphs.
- Entity graphs.
- Alternative weightings.
- Different graph orientations.

These derived structures should retain traceable relationships to the original data wherever meaningful.

A single source graph does not necessarily mean that every derived topology must physically coexist in one `.eg` file.

Possible architectures include:

- Independent derived `.eg` files.
- Lazy graph views.
- Materialized graph views.
- Shared immutable data structures.
- References to external attribute storage.
- Graph collections or manifests.
- Shared identity registries.
- Explicit derivation metadata.
- Composable transformation pipelines.

Investigate which approach best matches Everygraph's persistence model, execution engine, memory constraints and artifact lifecycle.

Do not introduce a multi-graph container merely because it sounds more general.

The important requirement is that multiple representations can be derived, reproduced, related and explored without unnecessary duplication or loss of meaning.

---

# 8. Graph transformation algebra

One of the most significant opportunities may be to elevate graph transformations into a coherent, public and composable abstraction.

Everygraph already appears to include plans for filtering, views, projections and graph reshaping.

The review should establish what remains missing for a more systematic transformation layer.

## 8.1 Candidate operations

| Operation | Purpose |
|---|---|
| Filter nodes | Select entities according to properties or predicates |
| Filter edges | Select relationships or events |
| Induced subgraph | Preserve relationships between selected nodes |
| Union | Combine graph structures |
| Intersection | Identify shared structure |
| Difference | Identify structural changes |
| Join | Combine graphs through identities or properties |
| Reverse | Reverse relationship direction |
| Symmetrize | Derive undirected representations |
| Contract | Collapse selected nodes or groups |
| Quotient | Construct a graph of partitions or communities |
| Aggregate | Combine relationships according to defined semantics |
| Project | Derive alternative graph topologies |
| Bipartite projection | Derive relationships within one partition |
| Pivot | Promote properties to entities or relationships |
| Line graph | Transform edges into nodes |
| Event graph | Represent events as entities with relationships |
| Transitive closure | Derive reachability relationships |
| Transitive reduction | Remove redundant dependencies where appropriate |
| Temporal slice | Select graph states or event intervals |
| Graph rewrite | Transform matching structures according to rules |

Some of these operations may already exist or be planned.

The proposal is not necessarily to implement every operation, but to investigate a shared architectural contract.

## 8.2 Composability

A user should ideally be able to express transformations as pipelines.

Conceptually:

```python
# Illustrative pseudocode, not an existing API.

source = eg.open("system.eg")

derived = (
    source
    .select_node_types("transaction", "output")
    .select_edge_types("creates", "spends")
    .filter_time(start, end)
    .project(...)
    .aggregate(...)
)
```

The engine could determine which operations are:

- Lazy.
- Materialized.
- Streamable.
- Parallelizable.
- Incrementally maintainable.
- Compatible with existing indexes.
- Executable under the available memory budget.

Where appropriate, investigate optimization of transformation pipelines, including predicate pushdown, elimination of redundant work and reuse of existing artifacts.

The objective is a coherent graph manipulation infrastructure, potentially analogous in spirit to composable dataframe systems, while respecting the fundamentally different computational characteristics of graphs.

## 8.3 Transformation correctness and provenance

Every transformation should make important semantic decisions explicit.

Examples:

- How are parallel edges aggregated?
- How are self-loops handled?
- Which weights are preserved?
- Which attributes are combined?
- Are timestamps retained or summarized?
- Are isolated nodes preserved?
- How are identifiers mapped?
- Can original events be recovered?
- Is the operation deterministic?
- Is the transformation exact or approximate?

Consider making transformation provenance a reusable artifact.

This becomes particularly valuable when users interact with multiple graphs derived from a common source.

---

# 9. Generalizing graph computation

Everygraph's existing analytical roadmap appears extensive.

The review should first consolidate and validate the actual planned algorithm catalog before proposing additional algorithms.

The most useful question is not simply which algorithms are missing.

It is whether the architecture allows entire new families of algorithms to be introduced consistently.

## 9.1 Classical graph analytics

Review coverage and variants of:

- Traversal.
- Reachability.
- Connectivity.
- Centrality.
- Shortest paths.
- Community detection.
- Clustering.
- Structural decomposition.
- Cycle detection.
- DAG analysis.
- Matching.
- Flow.
- Cuts.
- Coloring.
- Spanning structures.
- Similarity.
- Statistical graph analysis.

Many of these families are already substantially covered by the existing roadmap.

Avoid duplicating them unnecessarily.

## 9.2 Additional analytical families worth investigating

### Spectral graph analytics

- Graph Laplacians.
- Eigenvalue and eigenvector calculations.
- Spectral clustering.
- Spectral embeddings.
- Algebraic connectivity.
- Graph Fourier analysis.
- Diffusion-related spectral methods.

### Alternative community detection

- Infomap.
- Stochastic block models.
- Overlapping communities.
- Hierarchical probabilistic community models.
- Dynamic community detection.
- Community comparison and stability analysis.

### Temporal graph analytics

- Time-respecting paths.
- Temporal reachability.
- Earliest-arrival paths.
- Fastest temporal paths.
- Temporal centrality.
- Temporal motifs.
- Temporal connectedness.
- Community evolution.
- Temporal graph similarity.

### Structural pattern analysis

- Motif detection.
- Graphlet analysis.
- Subgraph pattern matching.
- Isomorphism-related operations.
- Structural equivalence.
- Role discovery.
- Higher-order connectivity.

### Robustness and dynamics

- Network resilience.
- Percolation.
- Failure simulations.
- Influence propagation.
- Diffusion.
- Contagion models.
- Random walks.
- Network dismantling analysis.

### Optimization and flows

- Minimum-cost flow.
- Multi-source and multi-sink variants.
- Assignment problems.
- Capacity-constrained optimization.
- Selected graph-based optimal transport methods.
- Domain-independent network optimization primitives.

### Embeddings and similarity

- Structural embeddings.
- Random-walk embeddings.
- Spectral embeddings.
- Neighborhood similarity.
- Link prediction.
- Graph alignment.
- Graph comparison.
- Anomaly detection.

### Specialized semantic algorithms

- Type-aware algorithms.
- Multilayer algorithms.
- Hypergraph algorithms.
- Signed graph algorithms.
- Spatial graph algorithms.
- Uncertainty-aware algorithms.

These are candidate families, not a mandatory implementation list.

Several could be better served by interoperability with existing scientific libraries.

The architectural review should distinguish high-value native capabilities from functionality that would unnecessarily turn Everygraph into a general-purpose numerical computing or machine learning framework.

## 9.3 Reusable computational primitives

Rather than independently implementing every analytical algorithm, consider whether additional reusable primitives could substantially expand the algorithmic expressiveness of the engine.

Potential examples:

- Frontier-based computation.
- Neighborhood aggregation.
- Sparse matrix operations.
- Semiring-based graph computation.
- Vertex-centric computation.
- Edge-centric computation.
- Event-centric computation.
- Iterative fixed-point operations.
- Random-walk primitives.
- Partition-aware execution.
- Generalized reductions.
- Scatter/gather operations.

Investigate existing approaches such as GraphBLAS where relevant, without assuming that their execution model automatically fits Everygraph's resource and determinism requirements.

A sufficiently expressive primitive layer might make new algorithms cheaper to develop, test and integrate.

## 9.4 Algorithm extensibility

Review the existing operation registry and its intended role.

Determine whether it could evolve toward a stable public extension mechanism.

An algorithm extension contract could declare:

- Supported graph semantics.
- Required properties.
- Required indexes.
- Whether individual events are needed.
- Memory requirements.
- Temporary storage requirements.
- Streaming compatibility.
- Determinism guarantees.
- Exactness or approximation guarantees.
- Parallel execution capabilities.
- Incremental update capabilities.
- Output schemas.
- Artifact compatibility.

A public registry is not automatically equivalent to a safe or efficient plugin execution framework.

The implementation mechanism should be selected only after evaluating language boundaries, ABI stability, resource accounting, failure isolation and maintainability.

---

# 10. Temporal and dynamic graph generalization

Temporal support is particularly important because many real-world networks evolve.

A graph with timestamps is not necessarily a complete temporal graph system.

Investigate distinctions between:

- Timestamped events.
- Relationships valid during intervals.
- Node creation and removal.
- Relationship creation and removal.
- Attribute changes.
- Historical graph snapshots.
- Continuous graph evolution.
- Processing time.
- Domain event time.
- Version history.

## 10.1 Temporal query semantics

Potential capabilities:

- Graph as of a given time.
- Graph valid during an interval.
- Events occurring within an interval.
- Relationships active throughout an interval.
- Historical values of node properties.
- Historical values of edge properties.
- Comparisons between two graph states.
- Sliding-window analytics.
- Cumulative historical analytics.

The semantics should be explicit, especially when event ordering and relationship validity differ.

## 10.2 Dynamic updates

Review the long-term treatment of:

- Insertions.
- Deletions.
- Retractions.
- Corrections.
- Attribute modifications.
- Late-arriving events.
- Out-of-order events.
- Rollback.
- Versioning.
- Snapshot consistency.
- Compaction.
- Invalidation of derived artifacts.

The earlier repository snapshot suggested that append-oriented evolution was more developed in the roadmap than fully general deletion and retraction semantics.

Verify whether this remains true.

Fully dynamic support may significantly expand the usefulness of Everygraph across scientific data correction, evolving infrastructure networks, software dependencies and live economic graphs.

However, this does not imply that Everygraph must become a transactional database.

An immutable, versioned or snapshot-oriented architecture might provide much of the required capability while preserving the original design philosophy.

## 10.3 Incremental maintenance

Consider whether the existing incremental architecture can be generalized to maintain:

- Analytical results.
- Graph projections.
- Community hierarchies.
- Layout coordinates.
- Spatial indexes.
- Cartographic aggregates.
- Tiles.
- Visualization statistics.

Every derived artifact should have clear validity semantics.

A user should not inadvertently visualize an updated graph using analytical or cartographic artifacts derived from an incompatible historical state.

---

# 11. Universal layout infrastructure

This appears to be one of the most strategically important areas to investigate.

The previously examined cartographic direction centered on a hierarchical community-based spatial layout, involving nested regions or discs.

That is a valuable default for very large graph exploration.

However, no single layout is universally optimal for all graph structures and analytical questions.

The opportunity is to determine whether Everygraph's spatial infrastructure can become more independent of the particular algorithm used to position graph elements.

## 11.1 Candidate layout families

| Layout family | Representative applications |
|---|---|
| Hierarchical community containment | Large network exploration |
| Force-directed | General relational structure |
| Multilevel force-directed | Larger relational networks |
| Layered DAG | Dependencies, transactions, citations |
| Temporal | Historical event networks |
| Geographic | Transportation and infrastructure |
| Radial | Hierarchies and ego networks |
| Circular | Ordered and cyclic relationships |
| Tree | Explicit hierarchical structures |
| Treemap | Nested quantitative hierarchies |
| Hyperbolic | Deep hierarchical structures |
| Spectral | Structural similarity |
| Embedding-based | Similarity and dimensionality reduction |
| Attribute-driven | Custom scientific or economic coordinates |
| Constraint-based | Domain-specific arrangement requirements |
| Three-dimensional | Specialized spatial exploration |
| User-supplied coordinates | External layouts and existing geometries |

These families should not be treated as interchangeable in their meaning.

Each layout optimizes or preserves different properties.

For example:

- A geographic layout preserves location.
- A temporal layout preserves chronological position.
- A DAG layout emphasizes direction and dependency.
- A force-directed layout emphasizes selected relational constraints.
- A hierarchical containment layout emphasizes community membership.
- An embedding layout emphasizes a particular similarity metric.

Everygraph should ideally allow users to select an appropriate representation for their actual analytical question.

## 11.2 Layout as a separate abstraction

Investigate a contract where layout generation is conceptually independent of:

- Graph storage.
- Graph analytics.
- Spatial indexing.
- Tile construction.
- Rendering.
- Interaction.

A layout artifact might contain:

- Graph identity.
- Graph version.
- Node identifiers.
- Coordinate system.
- Number of dimensions.
- Coordinate precision.
- Node positions.
- Optional region geometry.
- Optional hierarchy.
- Optional edge routing information.
- Optional constraints.
- Layout algorithm metadata.
- Input property references.
- Parameters.
- Random seed where applicable.
- Quality metrics.
- Provenance.

This would make it possible to generate multiple layouts from the same graph without duplicating its entire topology.

It could also allow externally generated layouts to be imported.

## 11.3 Layout quality and semantics

A layout engine should not merely produce coordinates.

Where appropriate, it should expose what those coordinates mean and what properties they preserve.

Possible quality measures:

- Edge crossings.
- Stress.
- Node overlap.
- Community separation.
- Preservation of neighborhood structure.
- Preservation of graph distances.
- Stability across updates.
- Temporal ordering violations.
- Geographic distortion.
- Visual density.
- Readability at different scales.

Not every metric applies to every layout.

The important point is to avoid presenting a layout as a faithful representation of a graph property that it does not actually preserve.

## 11.4 Custom coordinate layouts

A particularly useful early generalization could be accepting arbitrary external coordinates.

This would permit:

- Geographic visualization.
- Time-versus-attribute plots.
- External dimensionality reduction.
- Scientific coordinate systems.
- Imported graph layouts.
- Domain-specific arrangements.

Everygraph would not need to implement every layout algorithm itself before users could benefit from its cartographic infrastructure.

This capability may offer unusually high leverage relative to implementation cost, subject to the actual assumptions embedded in `.egmap`, tile generation and viewer architecture.

---

# 12. Generic multiscale cartography

Generalizing layouts alone would be insufficient if the cartographic system remained fundamentally coupled to one specific geometry or hierarchy.

The review should investigate the separation between:

1. Semantic graph hierarchy.
2. Spatial layout.
3. Spatial partitioning.
4. Levels of detail.
5. Aggregation.
6. Tile encoding.
7. Rendering.

A graph community hierarchy and a spatial subdivision are not necessarily the same structure.

For example, a geographic map might partition space using a quadtree while aggregating relationships by administrative region, community membership or node type.

A temporal map might partition by time intervals and spatial bands.

A force-directed layout might use spatial density aggregation that differs from community boundaries.

## 12.1 General architecture

```text
Graph / Graph View
        |
        v
Layout or External Coordinates
        |
        v
Spatial and Semantic Indexing
        |
        v
Level-of-Detail Construction
        |
        v
Aggregation and Edge Representation
        |
        v
Tile Encoding
        |
        v
Static or Live Map Service
        |
        v
Interactive Viewer
```

This is a conceptual target, not a requirement to replace the existing pipeline.

The preferred path would be to preserve existing working components and identify the smallest useful abstractions that permit additional map families.

## 12.2 Levels of detail

Potential level-of-detail strategies:

- Hierarchical communities.
- Spatial grids.
- Quadtrees.
- Density-based aggregation.
- Attribute-based grouping.
- Temporal aggregation.
- Semantic partitions.
- Hybrid strategies.

The appropriate strategy may depend on the graph, layout and intended analytical task.

A generalized system could allow different aggregation schemes without requiring a separate cartographic implementation for each visualization.

## 12.3 Edge representation across scales

Large graph maps face distinctive problems involving edges.

A graph is not a purely spatial collection of independent objects.

Edges can connect regions separated by arbitrary distances, crossing many spatial partitions.

Investigate generalized support for:

- Inter-region edge aggregation.
- Directional flow aggregates.
- Weighted connections.
- Edge bundling.
- Edge density representations.
- Cross-tile edge references.
- On-demand edge retrieval.
- Local neighborhood expansion.
- Exact relationship inspection.
- Sampling with explicit guarantees.
- Hidden-edge accounting.

A map should distinguish between:

- Relationships absent from the source graph.
- Relationships intentionally omitted from the current rendering.
- Relationships aggregated into a higher-level representation.
- Relationships excluded by filters.
- Relationships not loaded yet.

The ability to display every element simultaneously is not a realistic requirement.

The ability to discover and retrieve every relevant element should be a more meaningful goal.

## 12.4 Completeness and visual fidelity

Investigate whether cartographic artifacts can provide explicit completeness metadata.

For example:

- Total node count.
- Visible node count.
- Aggregated node count.
- Total edge or event count.
- Represented edge count.
- Aggregated edge count.
- Omitted edge count.
- Represented weight.
- Omitted weight.
- Approximation strategy.
- Filter state.
- Source graph version.

This would substantially improve the scientific reliability of graph maps.

A visually appealing representation must not silently imply that omitted or aggregated structures do not exist.

## 12.5 `.egmap` generalization

Review the current format specifications and associated ADRs to determine which assumptions are fundamental and which are incidental consequences of the first supported layout.

Potential questions:

- Does the format require a particular containment hierarchy?
- Are regions required to be discs?
- Can arbitrary coordinate systems be supported?
- Can layouts exist without semantic regions?
- Can multiple maps reference the same graph?
- Can multiple layers coexist?
- Are custom geometry types possible?
- Can alternative aggregation strategies be encoded?
- How are graph identities and versions recorded?
- Can old readers safely reject or ignore new capabilities?
- Can multiple levels of coordinate precision be supported?

Do not redesign the format preemptively.

If a generalized architecture requires incompatible changes, evaluate the migration cost and identify the most appropriate development checkpoint.

This is especially worth considering before the format becomes widely relied upon.

## 12.6 Two-dimensional versus three-dimensional cartography

Three-dimensional visualization is a potential extension, but it should not be assumed to fit a two-dimensional tile architecture trivially.

It may require:

- Different spatial indexing.
- Octrees or alternative structures.
- Different level-of-detail strategies.
- Camera and depth semantics.
- Occlusion handling.
- Three-dimensional coordinate precision.
- Different edge representation.
- Alternative rendering infrastructure.

Consider 3D only after evaluating its actual analytical value and architectural costs.

A clean 2D abstraction with external renderer integration may be more valuable than prematurely attempting a universal 3D system.

---

# 13. Multiple maps derived from one graph

An important use case would be generating several spatial representations of the same graph.

Conceptually:

```text
                       Graph .eg
                           |
          +----------------+----------------+
          |                |                |
          v                v                v
   Community Layout   Temporal Layout    External Layout
          |                |                |
          v                v                v
      Map A             Map B             Map C
```

Each map would preserve references to the original graph identities.

This could allow a user to:

- Find a node in one map.
- Locate the same node in another map.
- Compare community position with temporal position.
- Switch between structural and geographic views.
- Apply consistent filters.
- Share graph-element references independently of map coordinates.

Potential architectural requirements:

- Stable graph identity.
- Stable element identity.
- Layout identity.
- Map identity.
- Graph version compatibility.
- Mapping between derived graph identities.
- Selection synchronization.
- Independent spatial coordinates.
- Reusable attribute access.
- Reusable analytical artifacts.

An element identifier should not be unnecessarily coupled to one particular layout.

Similarly, map coordinates should not be mistaken for the identity of the underlying graph element.

---

# 14. Visualization beyond cartography

Graph cartography is one form of graph visualization.

Many analytical tasks are better addressed using representations that are not maps.

A generalized visualization architecture could allow Everygraph to complement its cartographic capabilities with additional views.

Some of the following views appear to be planned or partially explored already. Reconcile them with the current Interfaces roadmap before proposing new work.

## 14.1 Candidate visualization families

| Visualization | Primary analytical purpose |
|---|---|
| Global node-link map | Overall topology |
| Local ego network | Neighborhood exploration |
| Adjacency matrix | Dense connectivity patterns |
| Community matrix | Relationships between communities |
| Temporal adjacency matrix | Connectivity evolution |
| Timeline | Event and activity history |
| Layered DAG | Dependency and directional structure |
| Sankey diagram | Quantitative flows |
| Alluvial diagram | Changes between partitions or states |
| Chord diagram | Relationships among groups |
| Arc diagram | Ordered relationships |
| Treemap | Quantitative hierarchy |
| Icicle plot | Hierarchical structure |
| Sunburst | Radial hierarchical exploration |
| Density map | Spatial or structural concentration |
| Scatterplot | Attribute and embedding analysis |
| Histogram | Property distributions |
| Ranking | Comparative analytical metrics |
| Parallel coordinates | Multivariate attribute analysis |
| Small multiples | Comparative historical states |
| Geographic map | Real-world spatial relationships |
| Multilayer view | Layer-dependent relationships |
| Hypergraph view | Higher-order relationships |
| Three-dimensional view | Specialized spatial exploration |
| Tabular view | Exact values and attribute inspection |

These representations answer different questions.

A single node-link map cannot replace them all.

## 14.2 Global versus local visualization

Distinguish between visualizations intended to cover an entire graph and those intended to summarize or inspect selected portions.

For example:

- A full adjacency matrix of a graph containing billions of nodes cannot be directly rendered as individual cells.
- A Sankey diagram containing billions of independent flows would not be useful.
- A node-link diagram may become unreadable at relatively modest densities.

The appropriate architecture is therefore based on selection, aggregation, progressive disclosure and explicit analytical scope.

Do not impose the requirement that every visualization must support the entire graph at full detail simultaneously.

## 14.3 Linked multiple views

One of the highest-value possibilities is coordinated visualization.

For example:

- Selecting a community on a map highlights corresponding entries in a matrix.
- Selecting a time interval filters related graph events.
- Selecting nodes in a histogram highlights them spatially.
- Selecting a relationship in a flow diagram reveals the original events.
- Selecting a transaction highlights the same transaction across alternative layouts.
- Selecting a node in a ranking opens its neighborhood.
- Selecting a subset in one representation updates statistical summaries elsewhere.

Potential shared abstractions:

- Selection sets.
- Filter expressions.
- Graph-element references.
- Time windows.
- Active projections.
- Shared visual encodings.
- View-specific aggregation.
- Cross-view highlighting.
- Derived identity mappings.

The key is a coherent interaction model, rather than a collection of unrelated visualization widgets.

---

# 15. Declarative graph visualization

Instead of manually implementing every combination of visual attributes and graph representations, investigate whether Everygraph could expose a declarative visualization specification.

Existing visualization systems such as Vega and Vega-Lite provide useful conceptual precedents, although their abstractions do not automatically solve large-scale graph visualization.

A graph-oriented specification could define:

- Source graph.
- Graph projection.
- Selection.
- Layout.
- Visualization type.
- Visual encodings.
- Aggregation.
- Interaction.
- Time semantics.
- Level-of-detail strategy.

## 15.1 Candidate visual encodings

| Visual property | Possible data source |
|---|---|
| X coordinate | Time, longitude, attribute, layout |
| Y coordinate | Latitude, metric, community, layout |
| Z coordinate | Layer, metric, spatial coordinate |
| Node color | Type, community, category, metric |
| Node size | Weight, centrality, volume, count |
| Node shape | Entity type or classification |
| Node opacity | Relevance, uncertainty, filter state |
| Edge color | Relationship type or metric |
| Edge width | Weight, capacity, frequency |
| Edge direction | Graph orientation |
| Edge opacity | Importance or confidence |
| Region color | Aggregate metric |
| Region size | Population or aggregate value |
| Animation | Time or state transition |

An encoding should specify how data is transformed into visual values.

For example:

- Linear scaling.
- Logarithmic scaling.
- Quantile scaling.
- Categorical mapping.
- Normalization.
- Clamping.
- Missing-value handling.
- Aggregate computation.

## 15.2 Illustrative API

```python
# Conceptual API only.

g = eg.open("network.eg")

g.visualize(
    representation="node_link",
    layout="temporal",
    x="timestamp",
    y="community",
    color="node_type",
    size="activity",
    edge_width="weight",
    aggregation="multiscale",
)
```

Another example:

```python
g.visualize(
    representation="geographic_map",
    x="longitude",
    y="latitude",
    color="category",
    edge_width="traffic",
)
```

Or:

```python
g.visualize(
    representation="matrix",
    group_by="community",
    value="edge_weight",
    aggregate="sum",
)
```

These examples are intentionally illustrative.

The actual API should be designed according to Everygraph's established interfaces and execution model.

## 15.3 Architectural advantage

A declarative approach could allow different interfaces to share a common visualization specification.

Possible consumers:

- Python.
- CLI.
- Browser viewer.
- Notebook integrations.
- Desktop applications.
- External renderers.
- Automated report generators.
- AI-assisted analysis interfaces.

This would reduce dependence on a single viewer implementation.

Consider whether visualization specifications could become persistent, reproducible artifacts associated with graphs or maps.

---

# 16. User-defined and external visualizations

Everygraph does not need to implement every visualization natively to make its data broadly visualizable.

A strong interoperability layer could allow external visualization systems to consume Everygraph data and analytical results.

Investigate existing and planned integrations involving:

- Apache Arrow.
- Parquet.
- NumPy.
- SciPy.
- NetworkX.
- igraph.
- DuckDB.
- Polars.
- GraphML.
- GEXF.
- CSV.
- Matrix Market.
- Browser-compatible APIs.

Potential external visualization ecosystems include:

- D3.
- Sigma.js.
- Cytoscape.js.
- deck.gl.
- Three.js.
- Plotly.
- Scientific visualization environments.
- Specialized geographic information systems.

The relevant question is not merely whether data can be exported.

It is whether external consumers can access the necessary information efficiently and without unintended semantic loss.

## 16.1 Export semantics

Exports should clearly define:

- Whether edges are aggregated.
- Whether individual events are preserved.
- Whether graph direction is preserved.
- Whether parallel relationships are preserved.
- Whether attributes retain their types.
- Whether identifiers remain stable.
- Whether null values are preserved.
- Whether temporal semantics are retained.
- Whether derived analytical artifacts are included.

Some external formats cannot represent every Everygraph capability directly.

Where conversion is lossy, the loss should be explicit.

## 16.2 Scalable external access

For large graphs, exporting the entire dataset to another framework may be impractical.

Consider interfaces for:

- Streaming nodes.
- Streaming edges or events.
- Batched property access.
- Neighborhood queries.
- Filtered exports.
- Aggregated exports.
- View-specific queries.
- Spatial window queries.
- Tile retrieval.
- Progressive transfer.

This could make Everygraph a reusable backend for third-party visualization applications, not merely a producer of static graph files.

---

# 17. Identity, provenance and artifact management

Multiple graph projections, analytical results, layouts and visualizations create an important infrastructure problem: identity and compatibility.

Consider distinguishing:

- Dataset identity.
- Graph identity.
- Graph version.
- Node identity.
- Relationship identity.
- Event identity.
- Projection identity.
- Analytical artifact identity.
- Layout identity.
- Map identity.
- Visualization specification identity.

These identities need not all be globally assigned identifiers.

The design should use whatever combination of stable external identifiers, internal identifiers, fingerprints and version metadata best fits Everygraph.

The important properties are:

- Reproducibility.
- Compatibility checks.
- Stable references.
- Traceable transformations.
- Correct invalidation.
- Avoidance of accidental mixing of incompatible artifacts.

## 17.1 Provenance of derived graph elements

A derived node might represent:

- A community.
- A group of addresses.
- A set of original entities.
- A contracted component.
- A temporal aggregate.
- A projected relationship.

A derived edge might represent:

- Several original edges.
- A path.
- A collection of events.
- An aggregate weight.
- A relationship inferred through a transformation.

Where practical, users should be able to trace derived elements back to the original information.

This is particularly valuable for scientific auditability and coordinated exploration.

## 17.2 Artifact validity

Investigate systematic validity rules for:

- Cached analytics.
- Community hierarchies.
- Graph projections.
- Layout coordinates.
- Cartographic tiles.
- Statistical aggregates.
- Visualization specifications.

Potential invalidation dependencies include:

- Topology changes.
- Attribute changes.
- Temporal filter changes.
- Weight interpretation changes.
- Algorithm parameter changes.
- Graph projection changes.
- Layout changes.

Avoid unnecessary recomputation where possible, but prioritize semantic correctness.

---

# 18. Extensibility as a mechanism for generality

Everygraph cannot realistically implement every graph algorithm, graph model, layout and visualization technique.

Even if it could, such an approach would create an enormous maintenance burden.

A better long-term mechanism may be to make the architecture extensible at well-defined boundaries.

Review the existing operation registry and determine whether related principles could apply to additional components.

Potential extension points:

| Extension point | Purpose |
|---|---|
| Algorithm extensions | New computations |
| Transformation extensions | New graph derivations |
| Layout extensions | New spatial arrangements |
| Aggregation extensions | New multiscale summaries |
| Visualization extensions | New visual representations |
| Data source extensions | New import mechanisms |
| Export extensions | External ecosystem compatibility |
| Semantic adapters | Alternative graph interpretations |

This does not imply that each category requires an independent plugin framework.

The review should investigate whether common contracts and registries can support several categories without excessive abstraction.

## 18.1 Extension contracts

Extensions may need to declare:

- Input requirements.
- Supported graph semantics.
- Output schemas.
- Resource requirements.
- Determinism properties.
- Approximation properties.
- Compatibility with graph versions.
- Persistence semantics.
- Incremental capabilities.
- Failure behavior.

A poorly controlled extension system could undermine Everygraph's core guarantees.

Therefore, evaluate extensibility against the same standards used for native operations.

## 18.2 Avoid premature plugin architecture

A public extension SDK may be valuable eventually.

However, it should not be introduced before the relevant internal interfaces are sufficiently understood.

A reasonable path may be:

1. Identify multiple genuine implementations of an abstraction.
2. Refactor their shared contracts.
3. Validate those contracts against representative workloads.
4. Stabilize the internal extension boundary.
5. Expose a public interface when justified.

The objective is meaningful extensibility, not abstraction for its own sake.

---

# 19. Bitcoin as a reference workload

Bitcoin should be considered as a potential validation workload, not as a core product specialization.

It is useful because it exercises several capabilities simultaneously:

- Directed graphs.
- Acyclic transaction dependencies.
- Multiple events between entities.
- Exact integer-valued economic attributes.
- Temporal evolution.
- Heterogeneous entity types.
- Alternative graph projections.
- Very large scale.
- Continuous updates.
- Rich original metadata.
- Different analytical and visualization requirements.

## 19.1 Canonical source representation

A canonical source could contain:

### Blocks

- Block identity.
- Block height.
- Header timestamp.
- Relevant header properties.
- Relationships to included transactions.

### Transactions

- Transaction identity.
- Version.
- Locktime.
- Block position.
- Weight and size.
- Commission-related information.
- Input and output relationships.

### Outputs

- Output identity.
- Value in satoshis.
- Output index.
- Locking script.
- Creation transaction.
- Spending transaction, if any.

### Inputs

- Referenced previous output.
- Input position.
- Sequence.
- Relevant script and witness information.

### Scripts and derived entities

- Script identities.
- Script classifications.
- Addresses where applicable.
- Optional externally supplied classifications.
- Optional inferred entities.

Not every raw binary field must necessarily be embedded directly in `.eg`.

Some could remain in a canonical external archive, provided their identity and accessibility are preserved.

## 19.2 Alternative graph projections

From the same source information, several graph models can be derived.

### A. Transaction dependency graph

Nodes represent transactions.

Directed relationships represent the spending of outputs created by previous transactions.

This representation is suitable for:

- Dependency analysis.
- Reachability.
- Historical flow exploration.
- DAG algorithms.
- Structural visualization.

### B. Transaction-output incidence graph

Transactions and outputs are represented separately.

This preserves the structure of created and spent outputs more explicitly and permits the representation of outputs that have not yet been spent.

### C. Script or address graph

Nodes represent scripts or addresses according to explicit conventions.

Relationships are derived from transaction structure.

The transformation must not silently assume that every input maps to a particular output.

Bitcoin's transaction semantics do not provide a unique attribution of individual input value to individual output value.

### D. Inferred entity graph

Nodes represent inferred wallets, organizations or economic entities.

This requires external labels or explicitly documented clustering heuristics.

Inferred entities must not be presented as confirmed identities.

### E. Temporal graph views

These may represent:

- Events in selected periods.
- The historical graph as of a block height.
- Cumulative transaction dependencies.
- Historical UTXO states.
- Activity over time.

These are related to the preceding representations, but temporal filtering and alternative topology derivation are different operations.

## 19.3 Alternative visualizations

The same transaction graph could support:

- A community-based atlas.
- A chronological layout.
- A DAG layout.
- An economic attribute-driven layout.
- A matrix representation.
- Local transaction flow diagrams.
- Historical activity visualizations.
- Synchronized inspection of original attributes.

This distinction is important:

**The five graph models above are not merely five layouts of the same topology.**

Some require transformations.

Conversely, many visual representations can be generated without changing the underlying graph topology.

## 19.4 Live updates

A live Bitcoin atlas would also exercise:

- Incremental ingestion.
- Stable identities.
- Updating derived projections.
- Updating analytical artifacts.
- Updating cartographic tiles.
- Layout stability.
- Historical consistency.
- Retraction or invalidation after blockchain reorganizations.

Reorganizations illustrate why append-only semantics may not be sufficient for every live workload.

## 19.5 Possible validation progression

If Bitcoin is considered a useful benchmark, start with increasing subsets:

1. Small historical dataset.
2. Complete early historical period.
3. Larger fixed-height snapshot.
4. Full historical transaction graph.
5. Rich heterogeneous source graph.
6. Alternative projections.
7. Alternative layouts.
8. Coordinated visualization.
9. Incremental updates.

Do not assume that completing the general Everygraph roadmap automatically guarantees feasibility of the full workload.

Validate actual graph dimensions, memory usage, disk usage, runtime, artifact size and visualization fidelity.

---

# 20. Additional reference workloads

To prevent the architecture from becoming biased toward Bitcoin, evaluate proposed generalizations against substantially different graph families.

| Workload | Capabilities exercised |
|---|---|
| Web graph | Very large directed topology |
| Social network | Communities and dense connectivity |
| Citation network | DAG and temporal structure |
| Software dependency graph | Typed dependencies and versions |
| Scientific knowledge graph | Heterogeneous semantics |
| Transportation network | Geographic coordinates and routing |
| Infrastructure network | Spatial structure, capacity and resilience |
| Financial network | Weighted temporal flows |
| Biological interaction network | Typed and multilayer relationships |
| Collaboration network | Higher-order relationships |
| Communication network | Repeated events and temporal ordering |
| Brain connectivity network | Multilayer and spatial representation |
| Organizational hierarchy | Trees, containment and cross-links |
| Supply chain | Directed flows and heterogeneous entities |
| Scientific similarity network | Embeddings and attribute-driven layouts |

A proposed abstraction is especially promising if it improves several unrelated workloads without embedding domain-specific assumptions into the core.

---

# 21. Cross-cutting scalability requirements

Although this handoff primarily investigates generality independently of size, Everygraph's distinguishing resource-management principles must remain central.

New functionality should not casually bypass those principles.

For each proposed capability, investigate:

- In-memory execution.
- Out-of-core execution.
- Streaming compatibility.
- Memory budget enforcement.
- Temporary disk requirements.
- Intermediate artifact size.
- Parallelization.
- Cancellation.
- Progress reporting.
- Failure recovery.
- Determinism.
- Numerical reproducibility.
- Exact versus approximate execution.
- Incremental maintenance.

Not every algorithm can offer all guarantees.

Some graph problems have intrinsic computational complexity that prevents exact execution on very large graphs within practical limits.

The system should communicate such limitations explicitly.

A universal graph engine cannot guarantee that every operation is efficient for every graph.

It can, however, make capabilities, costs, semantics and approximations understandable.

## 21.1 Capability-aware execution

Consider whether operations should declare their applicable scale and resource model.

For example:

- Exact computation.
- Approximate computation.
- Local-only computation.
- Sample-based computation.
- Aggregate-only computation.
- Full-graph computation.
- Experimental out-of-core computation.
- Proven out-of-core computation.

This could prevent the architecture from promising general scalability merely because an operation exists.

## 21.2 Visualization scalability

Different visualizations may require different strategies.

Examples:

- Spatial tiling for maps.
- Hierarchical matrix aggregation.
- Event-window aggregation for timelines.
- Grouped flows for Sankey diagrams.
- Local subgraph extraction for detailed node-link diagrams.
- Sampling for dense statistical representations.

The goal is not to force every visualization through exactly the same pipeline.

The goal is to reuse the parts of the infrastructure that genuinely generalize.

---

# 22. Potential architectural direction

The following conceptual architecture summarizes the generalization opportunity.

It is not a proposed rewrite.

```text
                         DATA SOURCES
                              |
                              v
                  Import / Semantic Adapters
                              |
                              v
                     GRAPH INFRASTRUCTURE
                 Storage / Identity / Properties
                  Topology / Events / Versions
                              |
             +----------------+----------------+
             |                |                |
             v                v                v
         Analytics      Transformations       Queries
             |                |                |
             +----------------+----------------+
                              |
                              v
                      Graphs and Views
                              |
             +----------------+----------------+
             |                                 |
             v                                 v
      Spatial Layouts                  Non-spatial Views
             |                                 |
             v                                 |
   Multiscale Cartography                      |
             |                                 |
             +----------------+----------------+
                              |
                              v
                 Visualization Specifications
                              |
                              v
                   Coordinated Interaction
                              |
             +----------------+----------------+
             |                |                |
             v                v                v
        Native Viewer     External APIs     Custom Renderers
```

Cross-cutting concerns:

- Resource management.
- Correctness.
- Determinism.
- Provenance.
- Stable identities.
- Artifact compatibility.
- Interoperability.
- Extensibility.
- Incremental processing.
- Testing and benchmarking.

The most important architectural property would be independence between components wherever that independence is justified.

For example:

- Graph storage should not depend on a particular visualization.
- Graph projections should not depend on a particular renderer.
- Analytics should not unnecessarily depend on spatial coordinates.
- Layouts should not necessarily require one semantic hierarchy.
- Cartography should reuse compatible layouts.
- Viewers should not require unnecessary duplication of source graphs.

---

# 23. Architectural anti-goals and cautions

Expanding Everygraph's generality should not compromise its coherence.

Avoid:

- Turning Everygraph into an unrestricted collection of unrelated features.
- Reimplementing entire mature numerical computing ecosystems.
- Reimplementing every graph algorithm without demonstrated demand.
- Treating every encodable mathematical structure as requiring native support.
- Introducing abstract interfaces before understanding concrete implementations.
- Changing formats without a justified compatibility and migration strategy.
- Duplicating graph topology unnecessarily.
- Promising universal scalability.
- Concealing lossy transformations.
- Mixing analytical semantics with visual presentation.
- Building domain-specific logic into generic graph infrastructure.
- Developing specialized visualizations that can be adequately served through interoperability.
- Sacrificing deterministic or resource-bounded execution for superficial extensibility.
- Interrupting ongoing foundational development without compelling reasons.

Previously documented project non-goals, including areas such as distributed computing, transactional databases or machine learning frameworks, should remain respected unless a deliberate architectural review concludes otherwise.

The project should expand primarily along dimensions that reinforce its original purpose.

---

# 24. Potential roadmap initiatives

The following candidate initiatives are provided as a planning vocabulary.

They are not ready-to-create issues.

Their actual scope, dependencies, necessity and priority must be determined through repository review.

## 24.1 Foundational generalization initiatives

### A. Graph Transformation Algebra

Investigate a coherent system for deriving and composing graph representations.

Potential deliverables:

- Shared transformation contracts.
- Graph views.
- Materialization semantics.
- Identity mappings.
- Transformation provenance.
- Resource-aware execution.

### B. Generic Layout Infrastructure

Investigate separation of layout generation from graph storage and cartographic encoding.

Potential deliverables:

- Layout artifact contract.
- External coordinate import.
- Multiple layout identities.
- Layout compatibility metadata.
- Additional representative layouts.

### C. Generic Multiscale Cartography

Investigate separation of spatial indexing, semantic hierarchy, aggregation and tile generation.

Potential deliverables:

- Layout-independent spatial indexing.
- Alternative level-of-detail strategies.
- Generalized aggregation.
- Explicit completeness metadata.
- Multiple maps per source graph.

### D. Coordinated Multi-view Visualization

Investigate a common interaction model across multiple representations.

Potential deliverables:

- Stable element references.
- Shared selections.
- Linked filters.
- Cross-view highlighting.
- Graph projection mappings.

### E. Artifact Identity and Provenance

Investigate consistent derivation and compatibility semantics for graphs, analytics, layouts and maps.

Potential deliverables:

- Source identity.
- Version compatibility.
- Derivation metadata.
- Invalidation contracts.
- Reproducible artifacts.

## 24.2 Capability expansion initiatives

### F. Declarative Visualization Specifications

A portable representation of visualization choices, data encodings, aggregations and interactions.

### G. Heterogeneous Graph Semantics

Type-aware representation, validation, queries, projections and algorithms.

### H. Advanced Temporal Graph Analytics

Algorithms and operations that treat time as a fundamental part of graph semantics.

### I. Fully Dynamic Graph Evolution

Retractions, corrections, versioning and maintenance of derived artifacts where justified.

### J. Analytical Primitive Expansion

Reusable computational primitives that reduce the cost of implementing additional algorithm families.

### K. Additional Layout Families

Representative layouts selected according to actual workload value.

Strong candidates for investigation:

- Arbitrary external coordinates.
- Temporal layouts.
- Layered DAG layouts.
- Global multilevel force-directed layouts.
- Geographic layouts.

### L. Advanced Visualization Families

Additional views chosen to complement existing cartography rather than duplicate it.

Candidates:

- Generalized adjacency matrices.
- Flow diagrams.
- Temporal views.
- Multivariate property visualization.
- Comparative graph views.

## 24.3 Longer-term or research-oriented initiatives

### M. Public Extension Interfaces

Stable extension boundaries for algorithms, transformations, layouts and visualizations.

### N. Multilayer Graph Support

Explicit layer semantics and associated computational operations.

### O. Hypergraph Support

Higher-order relationship abstractions, potentially backed by incidence graphs.

### P. Spectral and Embedding Analytics

Native capabilities or integration strategies selected according to demonstrated value.

### Q. Specialized Graph Models

Signed, probabilistic, higher-order or other specialized structures.

### R. Three-dimensional Cartography

Investigate only if its analytical utility justifies its architectural requirements.

---

# 25. Suggested prioritization principles

The agent should determine the actual priority order.

The following criteria may help.

## 25.1 Architectural leverage

Prefer changes that make multiple future capabilities easier.

For example, external coordinate support may enable geographic, temporal, scientific and externally computed layouts through one abstraction.

## 25.2 Dependency timing

Determine whether a change becomes substantially more expensive after particular formats or APIs stabilize.

Potential examples include:

- `.egmap` assumptions.
- Identity contracts.
- Layout artifact semantics.
- Transformation APIs.
- Viewer state models.

A feature may not need immediate implementation, while its architectural implications deserve earlier consideration.

## 25.3 Existing development momentum

Do not derail ongoing work that is necessary regardless of future generalizations.

Examples may include:

- Correctness.
- Memory management.
- Storage reliability.
- Existing algorithm implementation.
- Large-scale validation.
- Format validation.
- Testing infrastructure.

A robust specialized implementation may provide essential evidence before generalization.

## 25.4 Demonstrated workload value

Prioritize capabilities that solve real problems across several domains.

Avoid prioritizing obscure mathematical completeness over broadly useful infrastructure.

## 25.5 Compatibility cost

Evaluate:

- Format compatibility.
- API stability.
- Migration requirements.
- Backward compatibility.
- Reuse of existing implementations.
- Impact on existing artifacts.

## 25.6 Maintenance cost

A general abstraction should ideally reduce duplicated implementation and maintenance work.

If it instead introduces substantial complexity without corresponding reuse, it may not be justified.

## 25.7 Scientific correctness

Prefer capabilities that improve:

- Explicit semantics.
- Reproducibility.
- Traceability.
- Completeness accounting.
- Validity of analytical representations.

---

# 26. Suggested checkpoint strategy

The most important operational instruction of this handoff is to identify the right moment for architectural reconsideration.

There is no requirement to perform that reconsideration immediately.

## Phase A — Record the strategic context

Preserve this handoff in an appropriate location or tracking mechanism.

Identify whether any observations reveal potentially irreversible architectural decisions that require earlier attention.

Do not automatically convert the document into a development backlog.

## Phase B — Continue justified existing development

Continue implementing the current roadmap where the work:

- Is clearly required.
- Remains compatible with plausible future directions.
- Establishes foundational correctness.
- Reduces uncertainty.
- Produces useful experimental evidence.
- Avoids premature architectural commitment.

## Phase C — Select a review checkpoint

Possible review triggers include:

- Completion of a foundational milestone.
- Stabilization of the storage format.
- Completion of the initial cartographic pipeline.
- Upcoming stabilization of `.egmap`.
- Completion of the first production-quality viewer.
- Completion of the transformation infrastructure.
- Sufficient benchmark evidence.
- Discovery of a costly architectural coupling.

The agent should select the checkpoint according to actual repository dependencies.

A checkpoint should not be chosen simply because it corresponds to an arbitrary version number.

## Phase D — Conduct an architectural review

At the selected checkpoint, inspect:

- Existing implementation.
- Complete roadmap.
- Research findings.
- Open design questions.
- Format assumptions.
- API assumptions.
- Resource-management contracts.
- Viewer architecture.
- User-facing capabilities.
- Representative workloads.

Determine which opportunities from this document remain relevant.

## Phase E — Replan selectively

Where justified:

- Update project principles.
- Revise architectural boundaries.
- Add research tasks.
- Introduce or revise ADRs.
- Update specifications.
- Restructure milestones.
- Create dependency-aware issues.
- Remove redundant plans.
- Clarify non-goals.

Prefer coherent architectural changes over a long list of isolated features.

## Phase F — Resume implementation

Resume development according to the updated plan.

Use representative workloads and benchmarks to validate the revised direction.

Repeat the review process at later checkpoints only when new evidence justifies doing so.

---

# 27. Requested review deliverables

When the appropriate strategic review occurs, consider producing the following artifacts.

## 27.1 Capability matrix

A matrix evaluating Everygraph against:

- Supported graph families.
- Storage semantics.
- Computational semantics.
- Transformations.
- Temporal operations.
- Layout families.
- Cartographic strategies.
- Visualization families.
- Interaction capabilities.
- Interoperability.
- Extension mechanisms.

For every capability, distinguish:

- Implemented.
- Partially implemented.
- Explicitly planned.
- Research only.
- Representable through conventions.
- Supported externally.
- Missing.
- Deliberately excluded.

## 27.2 Gap analysis

For each genuine gap, document:

- The missing capability.
- Existing related work.
- Representative use cases.
- Architectural relevance.
- Dependencies.
- Potential implementation strategies.
- Compatibility implications.
- Resource implications.
- Testing requirements.
- Whether the capability belongs in the core.
- Recommended priority.

## 27.3 Architecture decision assessment

Identify current decisions that:

- Are already sufficiently general.
- Can be generalized later without disruption.
- Might require near-term preparation.
- Should remain intentionally specialized.
- Need experimental evidence before reconsideration.

## 27.4 Strategic decision register

For major proposals in this document, record one of:

- Adopt.
- Adapt.
- Investigate.
- Defer.
- Delegate to integration.
- Reject.

Include the reasoning behind consequential decisions.

Rejected proposals are useful outcomes if their rejection clarifies the project's boundaries.

## 27.5 Revised dependency graph

If roadmap changes are justified, explicitly identify:

- Foundational prerequisites.
- Shared abstractions.
- Experimental prerequisites.
- Format dependencies.
- API dependencies.
- Implementation order.
- Validation milestones.
- Opportunities for independent development.

## 27.6 Representative end-to-end workloads

Validate the resulting architecture across several distinct graph families.

An end-to-end validation should ideally exercise combinations of:

- Import.
- Storage.
- Analytics.
- Transformation.
- Layout.
- Cartography.
- Visualization.
- Interaction.
- Export.
- Updates.

Do not rely exclusively on a single large social or web graph benchmark when evaluating semantic and visualization generality.

---

# 28. Questions that deserve particular attention

The following questions summarize the most significant architectural uncertainties exposed by the investigation.

1. Can Everygraph preserve a sufficiently rich source graph from which many alternative graph topologies can be derived?

2. Can transformations become a coherent, composable part of the public computational model?

3. Can multiple layouts reference the same graph without duplicating unnecessary data?

4. Can a layout be supplied externally?

5. Can the cartographic pipeline operate independently of hierarchical community-based placement?

6. Can semantic hierarchy and spatial hierarchy be separated when appropriate?

7. Can different level-of-detail strategies be supported?

8. Can `.egmap` evolve beyond its initial geometric assumptions without unnecessary incompatibility?

9. Can the viewer consume multiple maps of the same graph?

10. Can selections and filters remain consistent across different maps and visualization families?

11. Can visualizations be expressed declaratively rather than through entirely separate implementations?

12. Can the engine preserve individual relationship events throughout computation, transformation and export where required?

13. Can additional mathematical graph semantics be supported without disrupting the efficient ordinary graph model?

14. Can temporal algorithms operate on event order rather than exclusively on aggregated snapshots?

15. Can dynamic updates invalidate or maintain derived artifacts correctly?

16. Can graph-element identity remain stable across projections, layouts and visualization artifacts?

17. Can users trace derived elements back to their original source information?

18. Can additional algorithms and layouts be introduced through reusable contracts?

19. Can external renderers consume graph data progressively rather than requiring full materialization?

20. Which of these capabilities genuinely belong in Everygraph?

21. Which are better provided through optional modules or external integrations?

22. Which architectural decisions, if deferred too long, could unnecessarily constrain future development?

The review should prioritize answering these questions over simply accumulating new features.

---

# 29. Summary of the highest-leverage opportunities

If the investigation had to be reduced to a small number of strategic themes, the following would deserve particular consideration.

## 29.1 Generalize graph derivation

Make it systematically possible to derive different graph structures from a common source, while retaining identity and provenance.

This would increase the usefulness of Everygraph across domains where the same underlying system admits multiple graph interpretations.

## 29.2 Generalize spatial layout

Decouple the graph from any single spatial arrangement.

Allow multiple layouts, externally supplied coordinates and additional layout families where justified.

## 29.3 Generalize cartography

Determine whether spatial indexing, aggregation, tiling and progressive navigation can become reusable across different layouts.

This may be one of the most distinctive opportunities for Everygraph.

Many tools can calculate graph layouts.

Far fewer provide scalable, persistent, interactive cartographic infrastructure across extremely large graphs.

## 29.4 Generalize visualization and interaction

Support multiple complementary representations of the same graph, coordinated through shared identities, filters and selections.

Explore declarative specifications and external rendering interfaces.

## 29.5 Generalize extensibility

Provide reusable computational and visualization contracts so that new capabilities do not require independent infrastructure every time.

Do not attempt to implement the entire graph computing and visualization ecosystem within the project.

Instead, investigate how Everygraph can become a sufficiently capable infrastructure for that ecosystem.

---

# 30. Final strategic perspective

The Bitcoin discussion began with the desire to build something analogous to Google Maps for an entire graph.

It subsequently revealed that even a successful implementation of such a map would represent only one possible way to understand a complex relational system.

A graph can be:

- Stored.
- Queried.
- Filtered.
- Transformed.
- Aggregated.
- Analyzed.
- Projected.
- Spatialized.
- Visualized.
- Compared.
- Explored through time.
- Reinterpreted through different mathematical models.

Everygraph's architectural opportunity is to determine how many of these operations can become coherent parts of a shared infrastructure.

The project should not necessarily attempt to maximize the number of supported graph types, algorithms or visualization modes.

A more meaningful objective would be to maximize the number of useful graph workloads that can be supported through a relatively small number of well-designed, composable and extensible abstractions.

The strongest potential direction is not simply:

> A graph engine capable of producing very large graph maps.

It may instead be:

> A resource-aware graph computing and exploration infrastructure in which graph semantics, analytical operations, transformations, spatial layouts, cartographic representations and visual interfaces can evolve independently while remaining interoperable.

Whether this direction is appropriate, and how far it should be pursued, must be determined by the agent responsible for Everygraph after reviewing the actual architecture, evidence and development constraints.

**Do not interrupt ongoing development solely because this handoff proposes additional possibilities.**

Continue all work that remains strategically justified.

Preserve these considerations, identify the appropriate moment for reflection, and use that moment to reconsider the project's trajectory where doing so would create genuine long-term value.

The objective is not to make Everygraph larger for its own sake.

The objective is to make Everygraph more general where generality is useful, more extensible where extensibility reduces future costs, more scientifically reliable where representations may otherwise be misleading, and more capable of serving applications that have not yet been anticipated.

Ultimately, the decision about what to implement, when to implement it, and how to integrate it into the architecture remains yours.
