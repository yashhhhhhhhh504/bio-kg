//! Ontology hierarchy traversal and reasoning.
//!
//! Provides utilities for working with ontological hierarchies
//! (is_a, part_of) loaded from OBO or RDF sources.

use std::collections::HashSet;

use crate::composite::CompositeEntity;
use crate::entity::EntityType;
use crate::graph::BioGraph;
use crate::relation::BioRelation;

/// Ontology-specific operations on a BioGraph.
///
/// These methods assume the graph contains ontology terms loaded
/// via [`BioGraph::load_obo`] or manually added with `IsA`/`PartOf` edges.
impl BioGraph {
 /// Get the direct parent terms (via `is_a`).
 pub fn direct_parents(&self, id: &str) -> Vec<&CompositeEntity> {
 self.neighbors(id, Some(&BioRelation::IsA))
 .into_iter()
 .map(|(entity, _)| entity)
 .collect()
 }

 /// Check if `child_id` is a descendant of `ancestor_id` via `is_a` chains.
 pub fn is_descendant_of(&self, child_id: &str, ancestor_id: &str) -> bool {
 if child_id == ancestor_id {
 return true;
 }
 let ancestors = self.ancestors(child_id);
 ancestors.iter().any(|a| a.entity.id() == ancestor_id)
 }

 /// Find the Lowest Common Ancestor (LCA) of two terms.
 ///
 /// Returns the most specific term that is an ancestor of both `id_a`
 /// and `id_b`. Returns `None` if no common ancestor exists.
 pub fn lowest_common_ancestor(&self, id_a: &str, id_b: &str) -> Option<&CompositeEntity> {
 // Build full ancestor set for A, including A itself
 let mut ancestors_a: HashSet<String> = self
 .ancestors(id_a)
 .iter()
 .map(|e| e.entity.id().to_string())
 .collect();
 ancestors_a.insert(id_a.to_string());

 // Walk ancestors of B (including B itself) sorted by depth (deepest first)
 // The first one found in A's ancestors is the LCA
 let mut candidates: Vec<(&CompositeEntity, usize)> = Vec::new();

 // Check B itself
 if ancestors_a.contains(id_b) {
 if let Some(e) = self.get_entity(id_b) {
 return Some(e);
 }
 }

 for ancestor in self.ancestors(id_b) {
 if ancestors_a.contains(ancestor.entity.id()) {
 let depth = self.term_depth(ancestor.entity.id());
 candidates.push((ancestor, depth));
 }
 }

 // Return the deepest (most specific) common ancestor
 candidates.sort_by(|a, b| b.1.cmp(&a.1));
 candidates.into_iter().map(|(e, _)| e).next()
 }

 /// Compute the depth of a term in the ontology hierarchy.
 ///
 /// Root terms (those with no `is_a` parents) have depth 0.
 pub fn term_depth(&self, id: &str) -> usize {
 let parents = self.direct_parents(id);
 if parents.is_empty() {
 return 0;
 }
 1 + parents
 .iter()
 .map(|p| self.term_depth(p.entity.id()))
 .min()
 .unwrap_or(0)
 }

 /// Get all root terms (terms with no `is_a` parents).
 pub fn root_terms(&self) -> Vec<&CompositeEntity> {
 self.entities_of_type(EntityType::OntologyTerm)
 .into_iter()
 .filter(|e| self.direct_parents(e.entity.id()).is_empty())
 .collect()
 }

 /// Get all leaf terms (terms with no children via `is_a`).
 pub fn leaf_terms(&self) -> Vec<&CompositeEntity> {
 self.entities_of_type(EntityType::OntologyTerm)
 .into_iter()
 .filter(|e| self.descendants(e.entity.id()).is_empty())
 .collect()
 }

 /// Simple semantic similarity based on shared ancestry depth.
 ///
 /// Uses the Resnik-like measure: `2 * depth(LCA) / (depth(a) + depth(b))`.
 /// Returns a value in `[0.0, 1.0]` where 1.0 means identical terms.
 pub fn semantic_similarity(&self, id_a: &str, id_b: &str) -> f64 {
 if id_a == id_b {
 return 1.0;
 }

 let depth_a = self.term_depth(id_a) as f64;
 let depth_b = self.term_depth(id_b) as f64;

 if depth_a + depth_b == 0.0 {
 return 0.0;
 }

 if let Some(lca) = self.lowest_common_ancestor(id_a, id_b) {
 let depth_lca = self.term_depth(lca.entity.id()) as f64;
 2.0 * depth_lca / (depth_a + depth_b)
 } else {
 0.0
 }
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use std::io::BufReader;

 fn build_test_ontology() -> BioGraph {
 let obo = r#"format-version: 1.4
ontology: test

[Term]
id: ROOT
name: root

[Term]
id: A
name: term A
is_a: ROOT

[Term]
id: B
name: term B
is_a: ROOT

[Term]
id: C
name: term C
is_a: A

[Term]
id: D
name: term D
is_a: A
is_a: B

[Term]
id: E
name: term E
is_a: C
"#;
 let mut g = BioGraph::new();
 g.load_obo(BufReader::new(obo.as_bytes())).unwrap();
 g
 }

 #[test]
 fn test_direct_parents() {
 let g = build_test_ontology();
 let parents = g.direct_parents("D");
 assert_eq!(parents.len(), 2);
 }

 #[test]
 fn test_is_descendant_of() {
 let g = build_test_ontology();
 assert!(g.is_descendant_of("E", "ROOT"));
 assert!(g.is_descendant_of("E", "A"));
 assert!(g.is_descendant_of("E", "C"));
 assert!(!g.is_descendant_of("E", "B"));
 assert!(g.is_descendant_of("A", "A")); // reflexive
 }

 #[test]
 fn test_term_depth() {
 let g = build_test_ontology();
 assert_eq!(g.term_depth("ROOT"), 0);
 assert_eq!(g.term_depth("A"), 1);
 assert_eq!(g.term_depth("C"), 2);
 assert_eq!(g.term_depth("E"), 3);
 }

 #[test]
 fn test_root_and_leaf_terms() {
 let g = build_test_ontology();
 let roots = g.root_terms();
 assert_eq!(roots.len(), 1);
 assert_eq!(roots[0].entity.id(), "ROOT");

 let leaves = g.leaf_terms();
 let leaf_ids: HashSet<&str> = leaves.iter().map(|e| e.entity.id()).collect();
 assert!(leaf_ids.contains("E"));
 assert!(leaf_ids.contains("D"));
 }

 #[test]
 fn test_semantic_similarity() {
 let g = build_test_ontology();
 // Identical terms have similarity 1.0
 assert_eq!(g.semantic_similarity("A", "A"), 1.0);
 // C→A→ROOT, D→A→ROOT — LCA is A (depth 1)
 // similarity = 2*1 / (2 + 1) = 0.667
 assert!(g.semantic_similarity("C", "D") > 0.0);
 // C→A→ROOT, B→ROOT — LCA is ROOT (depth 0)
 // similarity = 2*0 / (2 + 1) = 0.0
 assert_eq!(g.semantic_similarity("C", "B"), 0.0);
 }
}
