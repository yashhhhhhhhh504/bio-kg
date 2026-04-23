//! Programmatic query engine for the biological knowledge graph.
//!
//! Provides a builder-pattern API for constructing graph queries.
//! This is the backing engine for the [`bio_query!`](crate::bio_query)
//! macro DSL.

use crate::composite::{CompositeTriplet, ConditionType};
use crate::entity::{BioEntity, EntityType};
use crate::graph::BioGraph;
use crate::relation::BioRelation;

// ---------------------------------------------------------------------------
// Query Builder
// ---------------------------------------------------------------------------

/// A builder for constructing queries against a [`BioGraph`].
///
/// # Examples
///
/// ```
/// use bio_kg::prelude::*;
/// use bio_kg::query::QueryBuilder;
///
/// let mut g = BioGraph::new();
/// // ... populate graph ...
///
/// let results = QueryBuilder::new(&g)
/// .subject_type(EntityType::Gene)
/// .relation(BioRelation::AssociatedWith)
/// .object_type(EntityType::Disease)
/// .execute();
/// ```
pub struct QueryBuilder<'a> {
 graph: &'a BioGraph,
 subject_type_filter: Option<EntityType>,
 object_type_filter: Option<EntityType>,
 relation_filter: Option<BioRelation>,
 condition_type_filter: Option<ConditionType>,
 condition_value_filter: Option<String>,
 attribute_filter: Option<(String, String)>,
 min_confidence: Option<f64>,
 source_filter: Option<String>,
 limit: Option<usize>,
}

impl<'a> QueryBuilder<'a> {
 /// Create a new query builder for the given graph.
 pub fn new(graph: &'a BioGraph) -> Self {
 Self {
 graph,
 subject_type_filter: None,
 object_type_filter: None,
 relation_filter: None,
 condition_type_filter: None,
 condition_value_filter: None,
 attribute_filter: None,
 min_confidence: None,
 source_filter: None,
 limit: None,
 }
 }

 /// Filter by subject entity type.
 pub fn subject_type(mut self, t: EntityType) -> Self {
 self.subject_type_filter = Some(t);
 self
 }

 /// Filter by object entity type.
 pub fn object_type(mut self, t: EntityType) -> Self {
 self.object_type_filter = Some(t);
 self
 }

 /// Filter by relation type.
 pub fn relation(mut self, r: BioRelation) -> Self {
 self.relation_filter = Some(r);
 self
 }

 /// Filter by condition type on the relation.
 pub fn condition_type(mut self, ct: ConditionType) -> Self {
 self.condition_type_filter = Some(ct);
 self
 }

 /// Filter by condition value (substring match).
 pub fn condition_value(mut self, value: impl Into<String>) -> Self {
 self.condition_value_filter = Some(value.into());
 self
 }

 /// Filter by entity attribute (key-value match on subject or object).
 pub fn attribute(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
 self.attribute_filter = Some((key.into(), value.into()));
 self
 }

 /// Filter by minimum confidence score.
 pub fn min_confidence(mut self, confidence: f64) -> Self {
 self.min_confidence = Some(confidence);
 self
 }

 /// Filter by provenance source (substring match).
 pub fn source(mut self, source: impl Into<String>) -> Self {
 self.source_filter = Some(source.into());
 self
 }

 /// Limit the number of results.
 pub fn limit(mut self, n: usize) -> Self {
 self.limit = Some(n);
 self
 }

 /// Execute the query and return matching triplets.
 pub fn execute(&self) -> QueryResults<'a> {
 let mut results: Vec<&CompositeTriplet> = self
 .graph
 .triplets()
 .iter()
 .filter(|t| self.matches(t))
 .collect();

 if let Some(limit) = self.limit {
 results.truncate(limit);
 }

 QueryResults { triplets: results }
 }

 fn matches(&self, triplet: &CompositeTriplet) -> bool {
 // Subject type filter
 if let Some(ref st) = self.subject_type_filter {
 if triplet.subject.entity.entity_type() != *st {
 return false;
 }
 }

 // Object type filter
 if let Some(ref ot) = self.object_type_filter {
 if triplet.object.entity.entity_type() != *ot {
 return false;
 }
 }

 // Relation filter
 if let Some(ref r) = self.relation_filter {
 if triplet.relation.relation != *r {
 return false;
 }
 }

 // Condition type filter
 if let Some(ref ct) = self.condition_type_filter {
 if !triplet.has_condition_type(ct) {
 return false;
 }
 }

 // Condition value filter
 if let Some(ref cv) = self.condition_value_filter {
 let lower = cv.to_lowercase();
 if !triplet
 .relation
 .conditions
 .iter()
 .any(|c| c.value.to_lowercase().contains(&lower))
 {
 return false;
 }
 }

 // Attribute filter
 if let Some((ref key, ref value)) = self.attribute_filter {
 let has_attr = triplet.subject.get_attribute(key) == Some(value.as_str())
 || triplet.object.get_attribute(key) == Some(value.as_str());
 if !has_attr {
 return false;
 }
 }

 // Confidence filter
 if let Some(min_conf) = self.min_confidence {
 match &triplet.provenance {
 Some(p) if p.confidence >= min_conf => {}
 Some(_) => return false,
 None => return false,
 }
 }

 // Source filter
 if let Some(ref src) = self.source_filter {
 match &triplet.provenance {
 Some(p) if p.source.contains(src.as_str()) => {}
 _ => return false,
 }
 }

 true
 }
}

// ---------------------------------------------------------------------------
// Query Results
// ---------------------------------------------------------------------------

/// The result of a graph query — a collection of matching triplets.
pub struct QueryResults<'a> {
 triplets: Vec<&'a CompositeTriplet>,
}

impl<'a> QueryResults<'a> {
 /// Number of matching triplets.
 pub fn count(&self) -> usize {
 self.triplets.len()
 }

 /// Whether the query returned no results.
 pub fn is_empty(&self) -> bool {
 self.triplets.is_empty()
 }

 /// Get all matching triplets.
 pub fn triplets(&self) -> &[&'a CompositeTriplet] {
 &self.triplets
 }

 /// Get unique subject entities from the results.
 pub fn subjects(&self) -> Vec<&'a BioEntity> {
 let mut seen = std::collections::HashSet::new();
 self.triplets
 .iter()
 .filter_map(|t| {
 let id = t.subject.entity.id();
 if seen.insert(id) {
 Some(&t.subject.entity)
 } else {
 None
 }
 })
 .collect()
 }

 /// Get unique object entities from the results.
 pub fn objects(&self) -> Vec<&'a BioEntity> {
 let mut seen = std::collections::HashSet::new();
 self.triplets
 .iter()
 .filter_map(|t| {
 let id = t.object.entity.id();
 if seen.insert(id) {
 Some(&t.object.entity)
 } else {
 None
 }
 })
 .collect()
 }

 /// Get all unique relations from the results.
 pub fn relations(&self) -> Vec<&'a BioRelation> {
 let mut seen = std::collections::HashSet::new();
 self.triplets
 .iter()
 .filter_map(|t| {
 if seen.insert(&t.relation.relation) {
 Some(&t.relation.relation)
 } else {
 None
 }
 })
 .collect()
 }

 /// Iterate over (subject, relation, object) tuples.
 pub fn iter_flat(&self) -> impl Iterator<Item = (&BioEntity, &BioRelation, &BioEntity)> + '_ {
 self.triplets.iter().map(|t| t.to_flat())
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use crate::composite::*;
 use crate::entity::*;

 fn build_test_graph() -> BioGraph {
 let mut g = BioGraph::new();

 // Gene-disease association
 g.add_composite_triplet(
 CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Gene(GeneData::new("TP53").with_symbol("TP53"))),
 CompositeRelation::new(BioRelation::AssociatedWith),
 CompositeEntity::new(BioEntity::Disease(
 DiseaseData::new("cancer").with_name("Cancer"),
 )),
 )
 .with_provenance(Provenance::new("PMID:12345", 0.95, "autobiokg")),
 )
 .unwrap();

 // Protein interaction under hypoxia
 g.add_composite_triplet(
 CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(
 ProteinData::new("PTPMeg2").with_name("PTPMeg2"),
 )),
 CompositeRelation::new(BioRelation::Dephosphorylates)
 .with_condition(Condition::environmental("hypoxic conditions")),
 CompositeEntity::new(BioEntity::Protein(
 ProteinData::new("STAT3").with_name("STAT3"),
 ))
 .with_attribute(Attribute::site("Tyr705")),
 )
 .with_provenance(Provenance::new("PMID:67890", 0.88, "nlp")),
 )
 .unwrap();

 // Drug interactions
 g.add_composite_triplet(CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Drug(
 DrugData::new("Aspirin").with_name("Aspirin"),
 )),
 CompositeRelation::new(BioRelation::Increases)
 .with_condition(Condition::dosage("high dose")),
 CompositeEntity::new(BioEntity::Drug(
 DrugData::new("Warfarin").with_name("Warfarin"),
 )),
 ))
 .unwrap();

 g
 }

 #[test]
 fn test_query_by_entity_types() {
 let g = build_test_graph();
 let results = QueryBuilder::new(&g)
 .subject_type(EntityType::Gene)
 .object_type(EntityType::Disease)
 .execute();

 assert_eq!(results.count(), 1);
 assert_eq!(results.triplets()[0].subject.entity.id(), "TP53");
 }

 #[test]
 fn test_query_by_condition() {
 let g = build_test_graph();
 let results = QueryBuilder::new(&g)
 .condition_type(ConditionType::Environmental)
 .execute();

 assert_eq!(results.count(), 1);
 assert_eq!(results.triplets()[0].subject.entity.id(), "PTPMeg2");
 }

 #[test]
 fn test_query_by_confidence() {
 let g = build_test_graph();
 let results = QueryBuilder::new(&g).min_confidence(0.90).execute();

 assert_eq!(results.count(), 1);
 assert_eq!(results.triplets()[0].subject.entity.id(), "TP53");
 }

 #[test]
 fn test_query_with_limit() {
 let g = build_test_graph();
 let results = QueryBuilder::new(&g).limit(2).execute();
 assert_eq!(results.count(), 2);
 }

 #[test]
 fn test_query_subjects_objects() {
 let g = build_test_graph();
 let results = QueryBuilder::new(&g)
 .relation(BioRelation::Dephosphorylates)
 .execute();

 let subjects = results.subjects();
 assert_eq!(subjects.len(), 1);
 assert_eq!(subjects[0].id(), "PTPMeg2");

 let objects = results.objects();
 assert_eq!(objects.len(), 1);
 assert_eq!(objects[0].id(), "STAT3");
 }

 #[test]
 fn test_query_by_attribute() {
 let g = build_test_graph();
 let results = QueryBuilder::new(&g).attribute("site", "Tyr705").execute();

 assert_eq!(results.count(), 1);
 }
}
