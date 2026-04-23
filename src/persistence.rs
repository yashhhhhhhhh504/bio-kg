//! Optional disk persistence using sled embedded database.
//!
//! Enabled via the `persistence` cargo feature:
//!
//! ```toml
//! [dependencies]
//! bio-kg = { version = "0.1", features = ["persistence"] }
//! ```

#[cfg(feature = "persistence")]
use std::path::Path;

#[cfg(feature = "persistence")]
use crate::composite::CompositeTriplet;
#[cfg(feature = "persistence")]
use crate::error::{BioKgError, Result};
#[cfg(feature = "persistence")]
use crate::graph::BioGraph;

#[cfg(feature = "persistence")]
impl BioGraph {
 /// Save the graph's triplets to disk using sled.
 ///
 /// The triplets are serialized to JSON and stored in a sled database.
 /// Entity index is rebuilt from triplets on load.
 ///
 /// # Examples
 ///
 /// ```no_run
 /// use bio_kg::graph::BioGraph;
 /// use std::path::Path;
 ///
 /// let mut g = BioGraph::new();
 /// // ... add entities and relations ...
 /// g.save(Path::new("./my_graph.db")).unwrap();
 /// ```
 pub fn save(&self, path: &Path) -> Result<()> {
 let db = sled::open(path)?;

 // Store triplets
 let triplets_json = serde_json::to_vec(self.triplets())?;
 db.insert("triplets", triplets_json)
 .map_err(|e| BioKgError::PersistenceError(e.to_string()))?;

 // Store metadata
 let metadata = serde_json::json!({
 "version": env!("CARGO_PKG_VERSION"),
 "node_count": self.node_count(),
 "edge_count": self.edge_count(),
 "triplet_count": self.triplet_count(),
 });
 db.insert("metadata", serde_json::to_vec(&metadata)?)
 .map_err(|e| BioKgError::PersistenceError(e.to_string()))?;

 db.flush()
 .map_err(|e| BioKgError::PersistenceError(e.to_string()))?;

 Ok(())
 }

 /// Load a graph from a sled database on disk.
 ///
 /// Rebuilds the in-memory graph from stored triplets.
 ///
 /// # Examples
 ///
 /// ```no_run
 /// use bio_kg::graph::BioGraph;
 /// use std::path::Path;
 ///
 /// let g = BioGraph::load(Path::new("./my_graph.db")).unwrap();
 /// println!("Loaded {} nodes", g.node_count());
 /// ```
 pub fn load(path: &Path) -> Result<Self> {
 let db = sled::open(path)?;

 let triplets_bytes = db
 .get("triplets")
 .map_err(|e| BioKgError::PersistenceError(e.to_string()))?
 .ok_or_else(|| {
 BioKgError::PersistenceError("No triplets found in database".to_string())
 })?;

 let triplets: Vec<CompositeTriplet> = serde_json::from_slice(&triplets_bytes)?;

 let mut graph = Self::with_capacity(triplets.len() * 2, triplets.len());
 for triplet in triplets {
 graph.add_composite_triplet(triplet)?;
 }

 Ok(graph)
 }
}

// Stub module for when persistence is not enabled — ensures the module
// file always exists and compiles.
#[cfg(not(feature = "persistence"))]
mod _no_persistence {}

#[cfg(all(test, feature = "persistence"))]
mod tests {
 use super::*;
 use crate::composite::*;
 use crate::entity::*;
 use crate::relation::BioRelation;

 #[test]
 fn test_save_and_load() {
 let dir = tempfile::tempdir().unwrap();
 let db_path = dir.path().join("test.db");

 // Build and save
 let mut g = BioGraph::new();
 g.add_composite_triplet(
 CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Gene(GeneData::new("TP53").with_symbol("TP53"))),
 CompositeRelation::new(BioRelation::AssociatedWith)
 .with_condition(Condition::tissue("liver")),
 CompositeEntity::new(BioEntity::Disease(
 DiseaseData::new("cancer").with_name("Cancer"),
 )),
 )
 .with_provenance(Provenance::new("PMID:12345", 0.95, "test")),
 )
 .unwrap();

 g.save(&db_path).unwrap();

 // Load and verify
 let g2 = BioGraph::load(&db_path).unwrap();
 assert_eq!(g2.node_count(), 2);
 assert_eq!(g2.triplet_count(), 1);
 assert!(g2.contains_entity("TP53"));
 assert!(g2.contains_entity("cancer"));

 let triplets = g2.triplets();
 assert_eq!(triplets[0].subject.entity.id(), "TP53");
 assert!(triplets[0].has_conditions());
 assert!(triplets[0].provenance.as_ref().unwrap().confidence > 0.9);
 }
}
