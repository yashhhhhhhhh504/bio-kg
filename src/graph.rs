//! Core in-memory biological knowledge graph.
//!
//! Built on [`petgraph::StableGraph`] with a biology-aware typed API.
//! Stores [`CompositeEntity`] nodes and [`CompositeRelation`] edges,
//! following the AutoBioKG paper's context-aware data model.

use std::collections::HashMap;

use petgraph::Direction;
use petgraph::graph::NodeIndex;
use petgraph::stable_graph::{EdgeIndex, StableGraph};
use petgraph::visit::{EdgeRef, IntoEdgeReferences};

use crate::composite::{
 CompositeEntity, CompositeRelation, CompositeTriplet, Condition, ConditionType,
};
use crate::entity::{BioEntity, EntityType};
use crate::error::{BioKgError, Result};
use crate::relation::BioRelation;

/// A context-aware biological knowledge graph.
///
/// `BioGraph` wraps a [`petgraph::StableGraph`] and provides
/// biology-specific operations: entity lookup by ID, composite triplet
/// insertion, condition-based querying, ontology traversal, and more.
///
/// # Examples
///
/// ```
/// use bio_kg::prelude::*;
///
/// let mut g = BioGraph::new();
///
/// let tp53 = g.add_entity(BioEntity::Gene(
/// GeneData::new("TP53").with_symbol("TP53"),
/// )).unwrap();
///
/// let cancer = g.add_entity(BioEntity::Disease(
/// DiseaseData::new("DOID:1612").with_name("Breast cancer"),
/// )).unwrap();
///
/// g.add_relation(tp53, cancer, CompositeRelation::new(BioRelation::AssociatedWith)).unwrap();
///
/// assert_eq!(g.node_count(), 2);
/// assert_eq!(g.edge_count(), 1);
/// ```
#[derive(Debug)]
pub struct BioGraph {
 /// The underlying stable graph.
 inner: StableGraph<CompositeEntity, CompositeRelation>,
 /// ID → NodeIndex lookup for O(1) entity retrieval.
 entity_index: HashMap<String, NodeIndex>,
 /// All composite triplets with full provenance.
 triplets: Vec<CompositeTriplet>,
}

impl Default for BioGraph {
 fn default() -> Self {
 Self::new()
 }
}

impl BioGraph {
 // ── Construction ─────────────────────────────────────────────────

 /// Create a new, empty graph.
 pub fn new() -> Self {
 Self {
 inner: StableGraph::new(),
 entity_index: HashMap::new(),
 triplets: Vec::new(),
 }
 }

 /// Create a graph with pre-allocated capacity.
 pub fn with_capacity(nodes: usize, edges: usize) -> Self {
 Self {
 inner: StableGraph::with_capacity(nodes, edges),
 entity_index: HashMap::with_capacity(nodes),
 triplets: Vec::with_capacity(edges),
 }
 }

 // ── Entity operations ────────────────────────────────────────────

 /// Add an entity to the graph. Returns the node index.
 ///
 /// If an entity with the same ID already exists, returns
 /// [`BioKgError::DuplicateEntity`].
 pub fn add_entity(&mut self, entity: BioEntity) -> Result<NodeIndex> {
 let id = entity.id().to_string();
 if self.entity_index.contains_key(&id) {
 return Err(BioKgError::DuplicateEntity(id));
 }
 let composite = CompositeEntity::new(entity);
 let idx = self.inner.add_node(composite);
 self.entity_index.insert(id, idx);
 Ok(idx)
 }

 /// Add a composite entity (with attributes) to the graph.
 pub fn add_composite_entity(&mut self, entity: CompositeEntity) -> Result<NodeIndex> {
 let id = entity.entity.id().to_string();
 if self.entity_index.contains_key(&id) {
 return Err(BioKgError::DuplicateEntity(id));
 }
 let idx = self.inner.add_node(entity);
 self.entity_index.insert(id, idx);
 Ok(idx)
 }

 /// Get an entity by its biological ID.
 pub fn get_entity(&self, id: &str) -> Option<&CompositeEntity> {
 self.entity_index
 .get(id)
 .and_then(|&idx| self.inner.node_weight(idx))
 }

 /// Get a mutable reference to an entity by ID.
 pub fn get_entity_mut(&mut self, id: &str) -> Option<&mut CompositeEntity> {
 self.entity_index
 .get(id)
 .copied()
 .and_then(|idx| self.inner.node_weight_mut(idx))
 }

 /// Get the node index for an entity ID.
 pub fn get_node_index(&self, id: &str) -> Option<NodeIndex> {
 self.entity_index.get(id).copied()
 }

 /// Remove an entity and all its edges from the graph.
 pub fn remove_entity(&mut self, id: &str) -> Result<CompositeEntity> {
 let idx = self
 .entity_index
 .remove(id)
 .ok_or_else(|| BioKgError::EntityNotFound(id.to_string()))?;
 self.inner
 .remove_node(idx)
 .ok_or_else(|| BioKgError::EntityNotFound(id.to_string()))
 }

 /// Check if an entity exists in the graph.
 pub fn contains_entity(&self, id: &str) -> bool {
 self.entity_index.contains_key(id)
 }

 // ── Relation / edge operations ───────────────────────────────────

 /// Add a relation (edge) between two existing entities.
 pub fn add_relation(
 &mut self,
 from: NodeIndex,
 to: NodeIndex,
 relation: CompositeRelation,
 ) -> Result<EdgeIndex> {
 if self.inner.node_weight(from).is_none() {
 return Err(BioKgError::EntityNotFound(format!("NodeIndex({from:?})")));
 }
 if self.inner.node_weight(to).is_none() {
 return Err(BioKgError::EntityNotFound(format!("NodeIndex({to:?})")));
 }
 Ok(self.inner.add_edge(from, to, relation))
 }

 /// Add a relation between two entities specified by their IDs.
 pub fn add_relation_by_id(
 &mut self,
 from_id: &str,
 to_id: &str,
 relation: CompositeRelation,
 ) -> Result<EdgeIndex> {
 let from = self
 .entity_index
 .get(from_id)
 .copied()
 .ok_or_else(|| BioKgError::EntityNotFound(from_id.to_string()))?;
 let to = self
 .entity_index
 .get(to_id)
 .copied()
 .ok_or_else(|| BioKgError::EntityNotFound(to_id.to_string()))?;
 Ok(self.inner.add_edge(from, to, relation))
 }

 // ── Composite Triplet operations (Paper core) ────────────────────

 /// Add a full composite triplet to the graph.
 ///
 /// This inserts both entities (if not already present) and the
 /// relation edge, then stores the full triplet for provenance.
 pub fn add_composite_triplet(
 &mut self,
 triplet: CompositeTriplet,
 ) -> Result<(NodeIndex, EdgeIndex, NodeIndex)> {
 let subj_id = triplet.subject.entity.id().to_string();
 let obj_id = triplet.object.entity.id().to_string();

 // Insert or look up subject
 let subj_idx = if let Some(&idx) = self.entity_index.get(&subj_id) {
 idx
 } else {
 let idx = self.inner.add_node(triplet.subject.clone());
 self.entity_index.insert(subj_id, idx);
 idx
 };

 // Insert or look up object
 let obj_idx = if let Some(&idx) = self.entity_index.get(&obj_id) {
 idx
 } else {
 let idx = self.inner.add_node(triplet.object.clone());
 self.entity_index.insert(obj_id, idx);
 idx
 };

 // Add edge
 let edge_idx = self
 .inner
 .add_edge(subj_idx, obj_idx, triplet.relation.clone());

 // Store full triplet for provenance
 self.triplets.push(triplet);

 Ok((subj_idx, edge_idx, obj_idx))
 }

 /// Get all stored composite triplets.
 pub fn triplets(&self) -> &[CompositeTriplet] {
 &self.triplets
 }

 // ── Query operations ─────────────────────────────────────────────

 /// Find all neighbors of an entity, optionally filtered by relation type.
 pub fn neighbors(
 &self,
 id: &str,
 rel_filter: Option<&BioRelation>,
 ) -> Vec<(&CompositeEntity, &CompositeRelation)> {
 let Some(&idx) = self.entity_index.get(id) else {
 return Vec::new();
 };

 self.inner
 .edges_directed(idx, Direction::Outgoing)
 .filter(|edge| {
 rel_filter
 .map(|r| &edge.weight().relation == r)
 .unwrap_or(true)
 })
 .filter_map(|edge| {
 self.inner
 .node_weight(edge.target())
 .map(|n| (n, edge.weight()))
 })
 .collect()
 }

 /// Find all entities of a specific type.
 pub fn entities_of_type(&self, entity_type: EntityType) -> Vec<&CompositeEntity> {
 self.inner
 .node_weights()
 .filter(|e| e.entity.entity_type() == entity_type)
 .collect()
 }

 /// Query triplets by condition type.
 ///
 /// Returns all composite triplets whose relation has a condition of
 /// the specified type. This is a key AutoBioKG feature — querying
 /// by experimental context.
 pub fn query_by_condition_type(&self, ct: &ConditionType) -> Vec<&CompositeTriplet> {
 self.triplets
 .iter()
 .filter(|t| t.has_condition_type(ct))
 .collect()
 }

 /// Query triplets by condition value (substring match).
 pub fn query_by_condition_value(&self, value: &str) -> Vec<&CompositeTriplet> {
 let lower = value.to_lowercase();
 self.triplets
 .iter()
 .filter(|t| {
 t.relation
 .conditions
 .iter()
 .any(|c| c.value.to_lowercase().contains(&lower))
 })
 .collect()
 }

 /// Query triplets by entity attribute.
 pub fn query_by_entity_attribute(
 &self,
 attr_key: &str,
 attr_value: &str,
 ) -> Vec<&CompositeTriplet> {
 self.triplets
 .iter()
 .filter(|t| {
 t.subject.get_attribute(attr_key) == Some(attr_value)
 || t.object.get_attribute(attr_key) == Some(attr_value)
 })
 .collect()
 }

 /// Query triplets by minimum confidence score.
 pub fn query_by_confidence(&self, min_confidence: f64) -> Vec<&CompositeTriplet> {
 self.triplets
 .iter()
 .filter(|t| {
 t.provenance
 .as_ref()
 .map(|p| p.confidence >= min_confidence)
 .unwrap_or(false)
 })
 .collect()
 }

 /// Extract a subgraph containing only triplets matching the given conditions.
 pub fn context_subgraph(&self, conditions: &[Condition]) -> BioGraph {
 let mut sub = BioGraph::new();
 for triplet in &self.triplets {
 let matches = conditions.iter().all(|c| {
 triplet
 .relation
 .conditions
 .iter()
 .any(|tc| tc.condition_type == c.condition_type && tc.value == c.value)
 });
 if matches {
 let _ = sub.add_composite_triplet(triplet.clone());
 }
 }
 sub
 }

 // ── Ontology traversal ───────────────────────────────────────────

 /// Find all ancestors of an entity via `IsA` relations.
 pub fn ancestors(&self, id: &str) -> Vec<&CompositeEntity> {
 let mut result = Vec::new();
 let mut visited = std::collections::HashSet::new();
 self.ancestors_recursive(id, &mut result, &mut visited);
 result
 }

 fn ancestors_recursive<'a>(
 &'a self,
 id: &str,
 result: &mut Vec<&'a CompositeEntity>,
 visited: &mut std::collections::HashSet<String>,
 ) {
 if !visited.insert(id.to_string()) {
 return;
 }
 for (entity, _rel) in self.neighbors(id, Some(&BioRelation::IsA)) {
 result.push(entity);
 self.ancestors_recursive(entity.entity.id(), result, visited);
 }
 }

 /// Find all descendants of an entity via incoming `IsA` relations.
 pub fn descendants(&self, id: &str) -> Vec<&CompositeEntity> {
 let Some(&idx) = self.entity_index.get(id) else {
 return Vec::new();
 };

 let mut result = Vec::new();
 let mut visited = std::collections::HashSet::new();
 self.descendants_recursive(idx, &mut result, &mut visited);
 result
 }

 fn descendants_recursive<'a>(
 &'a self,
 idx: NodeIndex,
 result: &mut Vec<&'a CompositeEntity>,
 visited: &mut std::collections::HashSet<NodeIndex>,
 ) {
 if !visited.insert(idx) {
 return;
 }
 for edge in self.inner.edges_directed(idx, Direction::Incoming) {
 if edge.weight().relation == BioRelation::IsA {
 if let Some(entity) = self.inner.node_weight(edge.source()) {
 result.push(entity);
 self.descendants_recursive(edge.source(), result, visited);
 }
 }
 }
 }

 // ── Graph merge ──────────────────────────────────────────────────

 /// Merge another graph into this one.
 ///
 /// Entities with the same ID are deduplicated (existing entity kept).
 /// All edges from the other graph are added.
 pub fn merge(&mut self, other: &BioGraph) -> Result<()> {
 // Map old NodeIndex → new NodeIndex
 let mut index_map: HashMap<NodeIndex, NodeIndex> = HashMap::new();

 for idx in other.inner.node_indices() {
 if let Some(entity) = other.inner.node_weight(idx) {
 let id = entity.entity.id().to_string();
 let new_idx = if let Some(&existing) = self.entity_index.get(&id) {
 existing
 } else {
 let new_idx = self.inner.add_node(entity.clone());
 self.entity_index.insert(id, new_idx);
 new_idx
 };
 index_map.insert(idx, new_idx);
 }
 }

 for edge in other.inner.edge_references() {
 if let (Some(&from), Some(&to)) =
 (index_map.get(&edge.source()), index_map.get(&edge.target()))
 {
 self.inner.add_edge(from, to, edge.weight().clone());
 }
 }

 // Merge triplets
 self.triplets.extend(other.triplets.iter().cloned());

 Ok(())
 }

 // ── Statistics ────────────────────────────────────────────────────

 /// Number of entities (nodes) in the graph.
 pub fn node_count(&self) -> usize {
 self.inner.node_count()
 }

 /// Number of relations (edges) in the graph.
 pub fn edge_count(&self) -> usize {
 self.inner.edge_count()
 }

 /// Number of stored composite triplets.
 pub fn triplet_count(&self) -> usize {
 self.triplets.len()
 }

 /// Count entities by type.
 pub fn entity_type_counts(&self) -> HashMap<EntityType, usize> {
 let mut counts = HashMap::new();
 for entity in self.inner.node_weights() {
 *counts.entry(entity.entity.entity_type()).or_insert(0) += 1;
 }
 counts
 }

 /// Count of context-aware triplets (those with conditions or attributes).
 pub fn context_aware_count(&self) -> usize {
 self.triplets
 .iter()
 .filter(|t| t.is_context_aware())
 .count()
 }

 /// All entity IDs in the graph.
 pub fn entity_ids(&self) -> Vec<&str> {
 self.entity_index.keys().map(|s| s.as_str()).collect()
 }

 // ── Serialization ────────────────────────────────────────────────

 /// Serialize the graph's triplets to JSON.
 pub fn to_json(&self) -> Result<String> {
 serde_json::to_string_pretty(&self.triplets).map_err(|e| e.into())
 }

 /// Deserialize triplets from JSON and rebuild the graph.
 pub fn from_json(json: &str) -> Result<Self> {
 let triplets: Vec<CompositeTriplet> = serde_json::from_str(json)?;
 let mut graph = Self::with_capacity(triplets.len() * 2, triplets.len());
 for triplet in triplets {
 graph.add_composite_triplet(triplet)?;
 }
 Ok(graph)
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use crate::entity::*;

 #[test]
 fn test_add_and_retrieve_entities() {
 let mut g = BioGraph::new();
 let idx = g
 .add_entity(BioEntity::Gene(GeneData::new("TP53").with_symbol("TP53")))
 .unwrap();

 assert_eq!(g.node_count(), 1);
 assert!(g.contains_entity("TP53"));

 let entity = g.get_entity("TP53").unwrap();
 assert_eq!(entity.entity.id(), "TP53");
 }

 #[test]
 fn test_duplicate_entity_rejected() {
 let mut g = BioGraph::new();
 g.add_entity(BioEntity::Gene(GeneData::new("TP53")))
 .unwrap();
 let res = g.add_entity(BioEntity::Gene(GeneData::new("TP53")));
 assert!(res.is_err());
 }

 #[test]
 fn test_composite_triplet_insertion() {
 let mut g = BioGraph::new();

 let triplet = CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("EGFR"))),
 CompositeRelation::new(BioRelation::Activates)
 .with_condition(Condition::cell_line("HeLa")),
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("STAT3"))),
 );

 let (s, e, o) = g.add_composite_triplet(triplet).unwrap();
 assert_eq!(g.node_count(), 2);
 assert_eq!(g.edge_count(), 1);
 assert_eq!(g.triplet_count(), 1);
 }

 #[test]
 fn test_query_by_condition() {
 let mut g = BioGraph::new();

 g.add_composite_triplet(CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("A"))),
 CompositeRelation::new(BioRelation::Activates)
 .with_condition(Condition::environmental("hypoxia")),
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("B"))),
 ))
 .unwrap();

 g.add_composite_triplet(CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("C"))),
 CompositeRelation::new(BioRelation::Inhibits),
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("D"))),
 ))
 .unwrap();

 let hypoxia = g.query_by_condition_type(&ConditionType::Environmental);
 assert_eq!(hypoxia.len(), 1);
 assert_eq!(hypoxia[0].subject.entity.id(), "A");
 }

 #[test]
 fn test_neighbors() {
 let mut g = BioGraph::new();
 let a = g.add_entity(BioEntity::Gene(GeneData::new("A"))).unwrap();
 let b = g
 .add_entity(BioEntity::Protein(ProteinData::new("B")))
 .unwrap();
 let c = g
 .add_entity(BioEntity::Disease(DiseaseData::new("C")))
 .unwrap();

 g.add_relation(a, b, CompositeRelation::new(BioRelation::Encodes))
 .unwrap();
 g.add_relation(a, c, CompositeRelation::new(BioRelation::AssociatedWith))
 .unwrap();

 let all = g.neighbors("A", None);
 assert_eq!(all.len(), 2);

 let encodes = g.neighbors("A", Some(&BioRelation::Encodes));
 assert_eq!(encodes.len(), 1);
 assert_eq!(encodes[0].0.entity.id(), "B");
 }

 #[test]
 fn test_json_roundtrip() {
 let mut g = BioGraph::new();
 g.add_composite_triplet(CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Gene(GeneData::new("TP53"))),
 CompositeRelation::new(BioRelation::AssociatedWith),
 CompositeEntity::new(BioEntity::Disease(DiseaseData::new("cancer"))),
 ))
 .unwrap();

 let json = g.to_json().unwrap();
 let g2 = BioGraph::from_json(&json).unwrap();
 assert_eq!(g2.node_count(), 2);
 assert_eq!(g2.triplet_count(), 1);
 }
}
