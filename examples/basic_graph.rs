//! Basic gene-protein-disease network example.
//!
//! Run with: cargo run --example basic_graph

use bio_kg::prelude::*;

fn main() {
 println!(" bio-kg: Basic Graph Example\n");

 let mut graph = BioGraph::new();

 // Add genes
 let tp53 = graph
 .add_entity(BioEntity::Gene(
 GeneData::new("TP53")
 .with_symbol("TP53")
 .with_organism("Homo sapiens"),
 ))
 .unwrap();

 let brca1 = graph
 .add_entity(BioEntity::Gene(
 GeneData::new("BRCA1")
 .with_symbol("BRCA1")
 .with_organism("Homo sapiens"),
 ))
 .unwrap();

 // Add proteins
 let p53 = graph
 .add_entity(BioEntity::Protein(
 ProteinData::new("P04637").with_name("Cellular tumor antigen p53"),
 ))
 .unwrap();

 // Add diseases
 let cancer = graph
 .add_entity(BioEntity::Disease(
 DiseaseData::new("DOID:1612").with_name("Breast cancer"),
 ))
 .unwrap();

 let lfs = graph
 .add_entity(BioEntity::Disease(
 DiseaseData::new("DOID:3012").with_name("Li-Fraumeni syndrome"),
 ))
 .unwrap();

 // Add relationships
 use bio_kg::composite::CompositeRelation;

 graph
 .add_relation(tp53, p53, CompositeRelation::new(BioRelation::Encodes))
 .unwrap();
 graph
 .add_relation(
 tp53,
 cancer,
 CompositeRelation::new(BioRelation::AssociatedWith),
 )
 .unwrap();
 graph
 .add_relation(tp53, lfs, CompositeRelation::new(BioRelation::CausativeFor))
 .unwrap();
 graph
 .add_relation(
 brca1,
 cancer,
 CompositeRelation::new(BioRelation::RiskFactorFor),
 )
 .unwrap();

 // Print statistics
 println!(" Graph Statistics:");
 println!(" Nodes: {}", graph.node_count());
 println!(" Edges: {}", graph.edge_count());
 println!();

 // Entity type counts
 let counts = graph.entity_type_counts();
 println!(" Entity Types:");
 for (et, count) in &counts {
 println!(" {et}: {count}");
 }
 println!();

 // Query neighbors
 println!(" TP53 neighbors:");
 for (entity, rel) in graph.neighbors("TP53", None) {
 println!(" --[{}]--> {}", rel.relation, entity.entity);
 }
 println!();

 println!(" Cancer-associated genes (incoming):");
 let cancer_genes = graph.neighbors("TP53", Some(&BioRelation::AssociatedWith));
 for (entity, _) in &cancer_genes {
 println!(" {}", entity.entity);
 }

 println!("\n Basic graph constructed successfully!");
}
