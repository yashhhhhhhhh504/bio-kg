//! Demonstrates the paper's canonical example:
//! "Under hypoxic conditions, PTPMeg2 dephosphorylates STAT3 at Tyr705"
//!
//! Run with: cargo run --example composite_triplets

use bio_kg::prelude::*;

fn main() {
 println!(" bio-kg: AutoBioKG Composite Triplet Example\n");

 let mut graph = BioGraph::new();

 // ── Paper Example ────────────────────────────────────────
 // "Under hypoxic conditions, PTPMeg2 dephosphorylates its
 // downstream target STAT3 at the Tyr705 site."

 let triplet = CompositeTriplet::new(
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
 .with_provenance(Provenance::new(
 "PMID:12345678",
 0.95,
 "autobiokg",
 ).with_source_text(
 "Under hypoxic conditions, PTPMeg2 dephosphorylates its downstream target STAT3 at the Tyr705 site."
 ));

 graph.add_composite_triplet(triplet).unwrap();

 // ── EGFR mutation example ────────────────────────────────
 // "EGFR L858R activates downstream MAPK pathway in NSCLC"

 let egfr_triplet = CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(
 ProteinData::new("EGFR").with_name("EGFR"),
 ))
 .with_attribute(Attribute::mutation("L858R")),
 CompositeRelation::new(BioRelation::Activates).with_condition(Condition::tissue("NSCLC")),
 CompositeEntity::new(BioEntity::Pathway(
 PathwayData::new("MAPK").with_name("MAPK pathway"),
 )),
 )
 .with_provenance(Provenance::new("PMID:87654321", 0.88, "nlp"));

 graph.add_composite_triplet(egfr_triplet).unwrap();

 // ── Drug-Drug Interaction ────────────────────────────────
 // "High-dose Aspirin increases the anticoagulant effect of Warfarin"

 let ddi_triplet = CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Drug(
 DrugData::new("DB00945").with_name("Aspirin"),
 )),
 CompositeRelation::new(BioRelation::Increases)
 .with_condition(Condition::dosage("high dose")),
 CompositeEntity::new(BioEntity::Drug(
 DrugData::new("DB00682").with_name("Warfarin"),
 )),
 );

 graph.add_composite_triplet(ddi_triplet).unwrap();

 // ── Statistics ────────────────────────────────────────────
 println!(" Graph Statistics:");
 println!(" Entities: {}", graph.node_count());
 println!(" Relations: {}", graph.edge_count());
 println!(" Triplets: {}", graph.triplet_count());
 println!(" Context-aware: {}", graph.context_aware_count());
 println!();

 // ── Query by condition ───────────────────────────────────
 println!(" Query: All interactions under Environmental conditions:");
 let env_results = bio_query!(graph,
 condition_type: Environmental
 );
 for t in env_results.triplets() {
 println!(" {t}");
 }
 println!();

 // ── Query by attribute ───────────────────────────────────
 println!(" Query: Entities with 'mutation' attribute:");
 let mutation_results = bio_query!(graph,
 attribute: ("mutation", "L858R")
 );
 for t in mutation_results.triplets() {
 println!(" {t}");
 }
 println!();

 // ── Serialize to JSON ────────────────────────────────────
 let json = graph.to_json().unwrap();
 println!(" JSON export ({} bytes):", json.len());
 println!("{}", &json[..json.len().min(200)]);
 println!(" ...\n");

 println!(" All composite triplets preserve biological context!");
}
