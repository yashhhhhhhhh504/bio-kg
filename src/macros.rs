//! SPARQL-lite query DSL macros.
//!
//! Provides the [`bio_query!`] macro for declarative graph queries
//! using a SQL/SPARQL-inspired syntax.
//!
//! # Examples
//!
//! ```
//! use bio_kg::prelude::*;
//!
//! let mut g = BioGraph::new();
//! // ... populate graph ...
//!
//! // Find all genes associated with diseases
//! let results = bio_query!(g,
//! subject_type: Gene,
//! relation: AssociatedWith,
//! object_type: Disease
//! );
//! ```

/// SPARQL-lite query DSL macro.
///
/// Builds a [`QueryBuilder`](crate::query::QueryBuilder) from a
/// declarative specification and executes it.
///
/// # Syntax
///
/// ```text
/// bio_query!(graph,
/// subject_type: <EntityType>,
/// object_type: <EntityType>,
/// relation: <BioRelation>,
/// condition_type: <ConditionType>,
/// condition_value: "<string>",
/// attribute: ("<key>", "<value>"),
/// min_confidence: <f64>,
/// source: "<string>",
/// limit: <usize>
/// )
/// ```
///
/// All clauses are optional. Only specified clauses are applied as filters.
///
/// # Examples
///
/// ```
/// use bio_kg::prelude::*;
///
/// let mut g = BioGraph::new();
///
/// // Query with condition filter
/// let results = bio_query!(g,
/// relation: Dephosphorylates,
/// condition_type: Environmental
/// );
///
/// // Query with confidence threshold
/// let results = bio_query!(g,
/// subject_type: Gene,
/// min_confidence: 0.9
/// );
/// ```
#[macro_export]
macro_rules! bio_query {
 ($graph:expr, $( $key:ident : $value:tt ),* $(,)? ) => {{
 let mut qb = $crate::query::QueryBuilder::new(&$graph);
 $(
 qb = $crate::_bio_query_clause!(qb, $key : $value);
 )*
 qb.execute()
 }};
}

/// Internal macro for processing individual query clauses.
/// Not intended for direct use.
#[macro_export]
#[doc(hidden)]
macro_rules! _bio_query_clause {
 ($qb:expr, subject_type : $t:ident) => {
 $qb.subject_type($crate::entity::EntityType::$t)
 };
 ($qb:expr, object_type : $t:ident) => {
 $qb.object_type($crate::entity::EntityType::$t)
 };
 ($qb:expr, relation : $r:ident) => {
 $qb.relation($crate::relation::BioRelation::$r)
 };
 ($qb:expr, condition_type : $ct:ident) => {
 $qb.condition_type($crate::composite::ConditionType::$ct)
 };
 ($qb:expr, condition_value : $v:expr) => {
 $qb.condition_value($v)
 };
 ($qb:expr, attribute : ($key:expr, $val:expr)) => {
 $qb.attribute($key, $val)
 };
 ($qb:expr, min_confidence : $c:expr) => {
 $qb.min_confidence($c)
 };
 ($qb:expr, source : $s:expr) => {
 $qb.source($s)
 };
 ($qb:expr, limit : $n:expr) => {
 $qb.limit($n)
 };
}

#[cfg(test)]
mod tests {
 use crate::composite::*;
 use crate::entity::*;
 use crate::graph::BioGraph;
 use crate::relation::BioRelation;

 #[test]
 fn test_bio_query_macro_basic() {
 let mut g = BioGraph::new();
 g.add_composite_triplet(
 CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Gene(GeneData::new("TP53"))),
 CompositeRelation::new(BioRelation::AssociatedWith),
 CompositeEntity::new(BioEntity::Disease(DiseaseData::new("cancer"))),
 )
 .with_provenance(Provenance::new("PMID:123", 0.95, "test")),
 )
 .unwrap();

 let results = bio_query!(g,
 subject_type: Gene,
 relation: AssociatedWith,
 object_type: Disease
 );

 assert_eq!(results.count(), 1);
 }

 #[test]
 fn test_bio_query_macro_with_conditions() {
 let mut g = BioGraph::new();
 g.add_composite_triplet(CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("A"))),
 CompositeRelation::new(BioRelation::Activates)
 .with_condition(Condition::environmental("hypoxia")),
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("B"))),
 ))
 .unwrap();

 let results = bio_query!(g,
 condition_type: Environmental,
 condition_value: "hypoxia"
 );

 assert_eq!(results.count(), 1);
 }

 #[test]
 fn test_bio_query_macro_with_limit() {
 let mut g = BioGraph::new();
 for i in 0..5 {
 g.add_composite_triplet(CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Gene(GeneData::new(format!("G{i}")))),
 CompositeRelation::new(BioRelation::AssociatedWith),
 CompositeEntity::new(BioEntity::Disease(DiseaseData::new(format!("D{i}")))),
 ))
 .unwrap();
 }

 let results = bio_query!(g, limit: 3);
 assert_eq!(results.count(), 3);
 }
}
