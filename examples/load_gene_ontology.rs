//! Load the real Gene Ontology and explore it.
//!
//! Prerequisites:
//! Download the GO basic OBO file into data/:
//! curl -L -o data/go-basic.obo http://purl.obolibrary.org/obo/go/go-basic.obo
//!
//! Run with:
//! cargo run --example load_gene_ontology

use bio_kg::prelude::*;
use std::fs::File;
use std::io::BufReader;
use std::time::Instant;

fn main() {
 println!("═══════════════════════════════════════════════════════════════");
 println!(" bio-kg: Loading the Real Gene Ontology");
 println!("═══════════════════════════════════════════════════════════════\n");

 let path = "data/go-basic.obo";

 let file = match File::open(path) {
 Ok(f) => f,
 Err(_) => {
 eprintln!(" File not found: {path}");
 eprintln!(" Download it first:");
 eprintln!(" curl -L -o data/go-basic.obo http://purl.obolibrary.org/obo/go/go-basic.obo");
 std::process::exit(1);
 }
 };

 // ── Load ─────────────────────────────────────────────────────────
 println!(" Loading {path}...");
 let start = Instant::now();
 let mut graph = BioGraph::new();
 let count = graph.load_obo(BufReader::new(file)).unwrap();
 let elapsed = start.elapsed();

 println!(" Loaded {count} terms in {elapsed:.2?}");
 println!(" Nodes: {}", graph.node_count());
 println!(" Edges: {}", graph.edge_count());

 // ── Statistics ───────────────────────────────────────────────────
 let roots = graph.root_terms();
 println!("\n Root terms ({}):", roots.len());
 for root in &roots {
 println!(" • {} — {}", root.entity.id(), get_name(&root.entity));
 }

 let leaves = graph.leaf_terms();
 println!("\n Leaf terms: {}", leaves.len());

 // ── Explore: apoptotic process ──────────────────────────────────
 let term_id = "GO:0006915"; // apoptotic process
 println!("\n Exploring '{term_id}' (apoptotic process):");

 if let Some(entity) = graph.get_entity(term_id) {
 println!(" Name: {}", get_name(&entity.entity));
 }

 let depth = graph.term_depth(term_id);
 println!(" Depth: {depth}");

 let parents = graph.direct_parents(term_id);
 println!(" Direct parents ({}):", parents.len());
 for p in &parents {
 println!(" └─ {} — {}", p.entity.id(), get_name(&p.entity));
 }

 let ancestors = graph.ancestors(term_id);
 println!(" All ancestors ({}):", ancestors.len());
 for a in &ancestors {
 println!(" └─ {} — {}", a.entity.id(), get_name(&a.entity));
 }

 let descendants = graph.descendants(term_id);
 println!(" Descendants: {}", descendants.len());
 if !descendants.is_empty() {
 println!(" (first 5):");
 for d in descendants.iter().take(5) {
 println!(" └─ {} — {}", d.entity.id(), get_name(&d.entity));
 }
 }

 // ── Semantic similarity ─────────────────────────────────────────
 println!("\n Semantic Similarity:");
 let pairs = [
 ("GO:0006915", "GO:0012501"), // apoptotic process vs programmed cell death
 ("GO:0006915", "GO:0006914"), // apoptotic process vs autophagy
 ("GO:0006915", "GO:0005634"), // apoptotic process vs nucleus (unrelated)
 ];
 for (a, b) in &pairs {
 let sim = graph.semantic_similarity(a, b);
 let name_a = graph
 .get_entity(a)
 .map(|e| get_name(&e.entity))
 .unwrap_or("???");
 let name_b = graph
 .get_entity(b)
 .map(|e| get_name(&e.entity))
 .unwrap_or("???");
 println!(" sim({name_a}, {name_b}) = {sim:.4}");
 }

 // ── Descendant check ────────────────────────────────────────────
 println!("\n Ontology reasoning:");
 let checks = [
 ("GO:0006915", "GO:0008150"), // apoptotic process → biological_process
 ("GO:0005634", "GO:0005575"), // nucleus → cellular_component
 ("GO:0006915", "GO:0005575"), // apoptotic process → cellular_component (false)
 ];
 for (child, ancestor) in &checks {
 let result = graph.is_descendant_of(child, ancestor);
 let child_name = graph
 .get_entity(child)
 .map(|e| get_name(&e.entity))
 .unwrap_or("???");
 let anc_name = graph
 .get_entity(ancestor)
 .map(|e| get_name(&e.entity))
 .unwrap_or("???");
 println!(" {child_name} is_a {anc_name}? {result}");
 }

 println!("\n Done! The Gene Ontology is loaded and queryable.");
}

fn get_name(entity: &BioEntity) -> &str {
 match entity {
 BioEntity::OntologyTerm(o) => &o.name,
 BioEntity::Gene(g) => g.symbol.as_deref().unwrap_or(&g.id),
 _ => entity.id(),
 }
}
