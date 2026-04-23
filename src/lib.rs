//! # bio-kg — Biological Knowledge Graph Primitive Library
//!
//! A Rust-native crate implementing context-aware composite triplets
//! for biomedical knowledge graphs, following the **AutoBioKG** paper
//! (*"Automating Biomedical Knowledge Graph Construction For Context-aware
//! Scientific Inference"*, Zheng et al., 2026).
//!
//! ## Core Innovation: Composite Triplets
//!
//! Traditional knowledge graphs use flat triplets: `(Head, Relation, Tail)`.
//! **bio-kg** implements the AutoBioKG paper's **Composite Triplet** model:
//!
//! ```text
//! (Subject: [Attribute], Relation: [Condition], Object: [Attribute])
//! ```
//!
//! This preserves critical biological context — mutations, cell lines,
//! experimental conditions — that would be lost in a flat representation.
//!
//! ## Quick Start
//!
//! ```rust
//! use bio_kg::prelude::*;
//!
//! // Build a context-aware knowledge graph
//! let mut graph = BioGraph::new();
//!
//! // Paper example: "Under hypoxic conditions, PTPMeg2 dephosphorylates
//! // STAT3 at Tyr705"
//! graph.add_composite_triplet(CompositeTriplet::new(
//! CompositeEntity::new(BioEntity::Protein(
//! ProteinData::new("PTPMeg2").with_name("PTPMeg2"),
//! )),
//! CompositeRelation::new(BioRelation::Dephosphorylates)
//! .with_condition(Condition::environmental("hypoxic conditions")),
//! CompositeEntity::new(BioEntity::Protein(
//! ProteinData::new("STAT3").with_name("STAT3"),
//! ))
//! .with_attribute(Attribute::site("Tyr705")),
//! )).unwrap();
//!
//! // Query by experimental context
//! let hypoxia_results = bio_query!(graph,
//! condition_type: Environmental,
//! condition_value: "hypoxic"
//! );
//!
//! assert_eq!(hypoxia_results.count(), 1);
//! ```
//!
//! ## Features
//!
//! | Feature | Description |
//! |---------|-------------|
//! | **Composite Triplets** | Context-aware `(Subject:[Attr], Relation:[Cond], Object:[Attr])` |
//! | **Typed Entities** | Gene, Protein, Drug, Disease, Chemical, Variant, etc. |
//! | **Knowledge Fusion** | Entity normalization + relation alignment (paper §3) |
//! | **OBO Parser** | Load Gene Ontology, HPO, DO from OBO flat files |
//! | **RDF Support** | N-Triples parsing/writing, namespace management |
//! | **Query DSL** | `bio_query!` macro for declarative graph queries |
//! | **Ontology Reasoning** | Ancestor/descendant traversal, LCA, semantic similarity |
//! | **Persistence** | Optional sled-backed disk storage (`persistence` feature) |
//!
//! ## Cargo Features
//!
//! ```toml
//! [dependencies]
//! bio-kg = "0.1" # Core features
//! bio-kg = { version = "0.1", features = ["persistence"] } # + disk storage
//! bio-kg = { version = "0.1", features = ["full"] } # All features
//! ```

// Public modules
pub mod composite;
pub mod entity;
pub mod error;
pub mod export;
pub mod fusion;
pub mod graph;
pub mod macros;
pub mod obo;
pub mod ontology;
pub mod persistence;
pub mod query;
pub mod rdf;
pub mod relation;

/// Convenience re-exports for common usage.
///
/// ```
/// use bio_kg::prelude::*;
/// ```
pub mod prelude {
 pub use crate::composite::{
 Attribute, CompositeEntity, CompositeRelation, CompositeTriplet, Condition, ConditionType,
 Provenance,
 };
 pub use crate::entity::*;
 pub use crate::error::{BioKgError, Result};
 pub use crate::graph::BioGraph;
 pub use crate::relation::BioRelation;

 // Re-export the macro
 pub use crate::bio_query;
}

/// Crate-level result type alias.
pub type Result<T> = error::Result<T>;
