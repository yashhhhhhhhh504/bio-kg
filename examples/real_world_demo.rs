//! Real-world dataset demo — shows how to load various biomedical data formats.
//!
//! This example demonstrates loading data from:
//! 1. OBO ontology files (Gene Ontology, Disease Ontology)
//! 2. TSV/CSV drug-drug interaction datasets (like DrugBank, LitCoin)
//! 3. N-Triples RDF files
//! 4. PubMed-extracted relations (the BioKG paper format)
//!
//! Run with: cargo run --example real_world_demo

use bio_kg::prelude::*;
use bio_kg::composite::{CompositeEntity, CompositeRelation, CompositeTriplet, Condition, Provenance};
use bio_kg::fusion::{SynonymAligner, RelationAligner, DictionaryNormalizer, EntityNormalizer};
use bio_kg::relation::BioRelation;
use std::io::BufReader;

fn main() {
 println!("═══════════════════════════════════════════════════════════════");
 println!(" bio-kg: Real-World Dataset Demo");
 println!("═══════════════════════════════════════════════════════════════\n");

 demo_1_obo_ontology();
 demo_2_tsv_relations();
 demo_3_pubmed_extraction();
 demo_4_ntriples_rdf();
 demo_5_query_and_reasoning();

 println!("\n All demos completed successfully!");
}

// ─────────────────────────────────────────────────────────────────────────────
// DEMO 1: Loading OBO ontology files
// ─────────────────────────────────────────────────────────────────────────────

fn demo_1_obo_ontology() {
 println!("━━━ Demo 1: OBO Ontology Loading ━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
 println!(" Format: OBO 1.4 flat file (Gene Ontology, Disease Ontology, HPO)");
 println!(" Source: http://purl.obolibrary.org/obo/go-basic.obo\n");

 // Simulated Gene Ontology subset
 let go_obo = r#"format-version: 1.4
ontology: go
default-namespace: gene_ontology

[Term]
id: GO:0008150
name: biological_process
namespace: biological_process
def: "A biological process represents a specific objective that the organism is genetically programmed to achieve." [GOC:pppb]

[Term]
id: GO:0009987
name: cellular process
namespace: biological_process
def: "Any process that is carried out at the cellular level." [GOC:go_curators]
is_a: GO:0008150

[Term]
id: GO:0006915
name: apoptotic process
namespace: biological_process
def: "A programmed cell death process." [GOC:go_curators]
is_a: GO:0009987
synonym: "apoptosis" EXACT []
synonym: "programmed cell death" RELATED []

[Term]
id: GO:0012501
name: programmed cell death
namespace: biological_process
is_a: GO:0009987

[Term]
id: GO:0070059
name: intrinsic apoptotic signaling pathway in response to endoplasmic reticulum stress
namespace: biological_process
is_a: GO:0006915

[Term]
id: GO:0005575
name: cellular_component
namespace: cellular_component

[Term]
id: GO:0005634
name: nucleus
namespace: cellular_component
is_a: GO:0005575

[Term]
id: GO:0005737
name: cytoplasm
namespace: cellular_component
is_a: GO:0005575
"#;

 let mut graph = BioGraph::new();
 let count = graph.load_obo(BufReader::new(go_obo.as_bytes())).unwrap();

 println!(" Loaded {count} ontology terms");
 println!(" Root terms: {}", graph.root_terms().len());
 println!(" Leaf terms: {}", graph.leaf_terms().len());

 // Ontology traversal
 let ancestors = graph.ancestors("GO:0006915");
 println!(" Ancestors of 'apoptotic process':");
 for a in &ancestors {
 println!(" └─ {} ({})", a.entity.id(), entity_name(&a.entity));
 }

 // Semantic similarity
 let sim = graph.semantic_similarity("GO:0006915", "GO:0012501");
 println!(" Similarity(apoptotic process, programmed cell death) = {sim:.3}");

 println!(" OBO loading works!\n");
}

// ─────────────────────────────────────────────────────────────────────────────
// DEMO 2: Loading TSV/CSV relation data (like DrugBank, LitCoin exports)
// ─────────────────────────────────────────────────────────────────────────────

fn demo_2_tsv_relations() {
 println!("━━━ Demo 2: TSV Relation Data (DrugBank/LitCoin style) ━━━━━━");
 println!(" Format: TSV with columns: subject_id, subject_type, relation, object_id, object_type");
 println!(" Source: DrugBank, CTD, LitCoin NLP exports\n");

 // Simulated TSV data — this is how real datasets look after extraction
 let tsv_data = "\
subject_id\tsubject_type\trelation\tobject_id\tobject_type\tpmid\tconfidence
DB00945\tdrug\tincreases\tDB00682\tdrug\tPMID:15001603\t0.92
DB00945\tdrug\tdrug interaction\tDB00682\tdrug\tPMID:15001603\t0.88
DB00563\tdrug\tnegative correlation\tDB01050\tdrug\tPMID:21298347\t0.85
CID:2244\tchemical\tinhibits\tP23219\tprotein\tPMID:8876194\t0.95
TP53\tgene\tpositive correlation\tDOID:1612\tdisease\tPMID:25416956\t0.91
BRCA1\tgene\tassociated with\tDOID:1612\tdisease\tPMID:24120142\t0.89
EGFR\tgene\tactivates\tMAPK1\tgene\tPMID:20929862\t0.94
rs1042522\tvariant\tassociation\tDOID:1612\tdisease\tPMID:18990748\t0.78
IL6\tgene\tcotreatment\tTNF\tgene\tPMID:23160470\t0.82
VEGFA\tgene\tbinding\tKDR\tgene\tPMID:16912199\t0.96";

 let mut graph = BioGraph::new();
 let aligner = SynonymAligner::with_defaults();
 let mut loaded = 0;

 for line in tsv_data.lines().skip(1) {
 // skip header
 let cols: Vec<&str> = line.split('\t').collect();
 if cols.len() < 7 {
 continue;
 }

 let (subj_id, subj_type, rel_str, obj_id, obj_type, pmid, conf) = (
 cols[0], cols[1], cols[2], cols[3], cols[4], cols[5],
 cols[6].parse::<f64>().unwrap_or(0.0),
 );

 // Map entity types to BioEntity variants
 let subject = make_entity(subj_id, subj_type);
 let object = make_entity(obj_id, obj_type);

 // Align relation string using the fusion pipeline
 let relation = match aligner.align(rel_str) {
 Some(aligned) => aligned.relation,
 None => BioRelation::Custom(rel_str.to_string()),
 };

 let triplet = CompositeTriplet::new(
 CompositeEntity::new(subject),
 CompositeRelation::new(relation),
 CompositeEntity::new(object),
 )
 .with_provenance(Provenance::new(pmid, conf, "tsv_import"));

 graph.add_composite_triplet(triplet).unwrap();
 loaded += 1;
 }

 println!(" Loaded {loaded} relations from TSV");
 println!(" Entities: {}, Relations: {}", graph.node_count(), graph.edge_count());

 // Show entity type distribution
 let counts = graph.entity_type_counts();
 println!(" Entity type distribution:");
 for (et, count) in &counts {
 println!(" {et}: {count}");
 }

 // Query: find all drug-drug interactions
 let ddi_results = bio_query!(graph,
 subject_type: Drug,
 object_type: Drug
 );
 println!(" Drug-Drug interactions: {}", ddi_results.count());

 // Query: high confidence relations
 let high_conf = bio_query!(graph, min_confidence: 0.90);
 println!(" High-confidence (≥0.90) relations: {}", high_conf.count());

 println!(" TSV loading works!\n");
}

// ─────────────────────────────────────────────────────────────────────────────
// DEMO 3: PubMed-extracted BioKG relations (paper's core use case)
// ─────────────────────────────────────────────────────────────────────────────

fn demo_3_pubmed_extraction() {
 println!("━━━ Demo 3: PubMed NLP-Extracted Relations (BioKG Paper) ━━━━");
 println!(" Format: Composite triplets with conditions + provenance");
 println!(" Source: PubMed abstract NLP pipeline (LitCoin challenge winner)\n");

 let mut graph = BioGraph::new();

 // These mimic what the BioKG paper's NLP pipeline extracts from PubMed
 let pubmed_relations = vec![
 // "Aspirin inhibits COX-2 (cyclooxygenase-2)"
 (
 ("CID:2244", "chemical", "Aspirin"),
 "inhibits",
 ("P35354", "protein", "COX-2"),
 "PMID:8876194", 0.95, None, None,
 ),
 // "Under hypoxic conditions, HIF1A activates VEGFA in tumor cells"
 (
 ("HIF1A", "gene", "HIF1A"),
 "activates",
 ("VEGFA", "gene", "VEGFA"),
 "PMID:11015442", 0.91,
 Some(("environmental", "hypoxic conditions")),
 Some(("cell_line", "tumor cells")),
 ),
 // "Metformin (500mg/day) reduces risk of type 2 diabetes"
 (
 ("DB00331", "drug", "Metformin"),
 "negative correlation",
 ("DOID:9352", "disease", "Type 2 diabetes"),
 "PMID:15616024", 0.88,
 Some(("dosage", "500mg/day")),
 None,
 ),
 // "In hepatocytes, CYP3A4 metabolizes midazolam"
 (
 ("CYP3A4", "gene", "CYP3A4"),
 "conversion",
 ("DB00683", "drug", "Midazolam"),
 "PMID:10333488", 0.93,
 Some(("cell_line", "hepatocytes")),
 None,
 ),
 // "TNF-alpha and dexamethasone cotreatment in RAW264.7 macrophages"
 (
 ("TNF", "gene", "TNF-alpha"),
 "cotreatment",
 ("DB01234", "drug", "Dexamethasone"),
 "PMID:23160470", 0.87,
 Some(("cell_line", "RAW264.7 macrophages")),
 None,
 ),
 // "KRAS G12D mutation is positively correlated with pancreatic cancer"
 (
 ("rs121913529", "variant", "KRAS G12D"),
 "positive correlation",
 ("DOID:1793", "disease", "Pancreatic cancer"),
 "PMID:22422941", 0.90,
 None, None,
 ),
 ];

 let aligner = SynonymAligner::with_defaults();

 for (subj, rel_str, obj, pmid, conf, cond1, cond2) in &pubmed_relations {
 let subject_entity = make_named_entity(subj.0, subj.1, subj.2);
 let object_entity = make_named_entity(obj.0, obj.1, obj.2);

 let relation_type = aligner
 .align(rel_str)
 .map(|a| a.relation)
 .unwrap_or_else(|| BioRelation::Custom(rel_str.to_string()));

 let mut composite_rel = CompositeRelation::new(relation_type);

 if let Some((ctype, cvalue)) = cond1 {
 composite_rel = composite_rel.with_condition(make_condition(ctype, cvalue));
 }
 if let Some((ctype, cvalue)) = cond2 {
 composite_rel = composite_rel.with_condition(make_condition(ctype, cvalue));
 }

 let triplet = CompositeTriplet::new(
 CompositeEntity::new(subject_entity),
 composite_rel,
 CompositeEntity::new(object_entity),
 )
 .with_provenance(
 Provenance::new(*pmid, *conf, "pubmed_nlp")
 .with_source_text(&format!("Extracted from {pmid}")),
 );

 graph.add_composite_triplet(triplet).unwrap();
 }

 println!(" Loaded {} PubMed-extracted relations", graph.triplet_count());
 println!(" Context-aware triplets: {}", graph.context_aware_count());

 // Query: what happens under hypoxia?
 let hypoxia = bio_query!(graph,
 condition_type: Environmental
 );
 println!("\n Under environmental conditions:");
 for t in hypoxia.triplets() {
 println!(" {t}");
 }

 // Query: what happens in specific cell lines?
 let cell_line = bio_query!(graph,
 condition_type: CellLine
 );
 println!("\n In specific cell lines:");
 for t in cell_line.triplets() {
 println!(" {t}");
 }

 // Query: causal relations only
 let causal: Vec<_> = graph.triplets().iter()
 .filter(|t| t.relation.relation.is_causal())
 .collect();
 println!("\n ⚡ Causal relations: {}", causal.len());
 for t in &causal {
 println!(" {t}");
 }

 // Serialize to JSON for downstream use
 let json = graph.to_json().unwrap();
 println!("\n JSON export: {} bytes", json.len());

 println!(" PubMed extraction demo works!\n");
}

// ─────────────────────────────────────────────────────────────────────────────
// DEMO 4: N-Triples RDF loading
// ─────────────────────────────────────────────────────────────────────────────

fn demo_4_ntriples_rdf() {
 println!("━━━ Demo 4: N-Triples RDF Loading ━━━━━━━━━━━━━━━━━━━━━━━━━━");
 println!(" Format: N-Triples (.nt)");
 println!(" Source: UniProt RDF, OBO in RDF, Bio2RDF\n");

 let ntriples = r#"<http://purl.uniprot.org/uniprot/P04637> <http://www.w3.org/2000/01/rdf-schema#label> "Cellular tumor antigen p53" .
<http://purl.uniprot.org/uniprot/P04637> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://purl.uniprot.org/core/Protein> .
<http://purl.uniprot.org/uniprot/P04637> <http://purl.uniprot.org/core/encodedBy> <http://purl.uniprot.org/gene/TP53> .
<http://purl.uniprot.org/uniprot/P38398> <http://www.w3.org/2000/01/rdf-schema#label> "BRCA1" .
<http://purl.uniprot.org/uniprot/P38398> <http://purl.uniprot.org/core/encodedBy> <http://purl.uniprot.org/gene/BRCA1> .
"#;

 let mut graph = BioGraph::new();
 let count = graph
 .load_ntriples(BufReader::new(ntriples.as_bytes()))
 .unwrap();

 println!(" Loaded {count} RDF triples");
 println!(" Graph nodes: {}, edges: {}", graph.node_count(), graph.edge_count());

 println!(" N-Triples loading works!\n");
}

// ─────────────────────────────────────────────────────────────────────────────
// DEMO 5: Cross-dataset querying and reasoning
// ─────────────────────────────────────────────────────────────────────────────

fn demo_5_query_and_reasoning() {
 println!("━━━ Demo 5: Query DSL & Cross-Dataset Reasoning ━━━━━━━━━━━━");
 println!(" Combining ontology + extracted relations for inference\n");

 let mut graph = BioGraph::new();

 // Load a small ontology
 #[allow(unused_variables)]
 let obo = r#"format-version: 1.4
ontology: test

[Term]
id: DISEASE_ROOT
name: disease

[Term]
id: DOID:162
name: cancer
is_a: DISEASE_ROOT

[Term]
id: DOID:1612
name: breast cancer
is_a: DOID:162

[Term]
id: DOID:3571
name: liver cancer
is_a: DOID:162
"#;
 graph.load_obo(BufReader::new(obo.as_bytes())).unwrap();

 // Add gene-disease relations on top of the ontology
 let _tp53 = graph
 .add_entity(BioEntity::Gene(
 GeneData::new("TP53").with_symbol("TP53").with_organism("Homo sapiens"),
 ))
 .unwrap();

 graph
 .add_composite_triplet(
 CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Gene(GeneData::new("BRCA1").with_symbol("BRCA1"))),
 CompositeRelation::new(BioRelation::PositiveCorrelation),
 CompositeEntity::new(BioEntity::Gene(GeneData::new("TP53_dup").with_symbol("TP53"))),
 )
 .with_provenance(Provenance::new("PMID:99999", 0.85, "demo")),
 )
 .unwrap();

 // Add TP53-cancer association
 graph
 .add_relation_by_id(
 "TP53",
 "DOID:1612",
 CompositeRelation::new(BioRelation::AssociatedWith),
 )
 .unwrap();

 // Ontology-based reasoning: is breast cancer a type of cancer?
 let is_cancer = graph.is_descendant_of("DOID:1612", "DOID:162");
 println!(" Is breast cancer a type of cancer? {is_cancer}");

 // Get all cancer subtypes
 let cancer_subtypes = graph.descendants("DOID:162");
 println!(" Cancer subtypes:");
 for sub in &cancer_subtypes {
 println!(" └─ {} ({})", sub.entity.id(), entity_name(&sub.entity));
 }

 // Entity normalization demo
 println!("\n Entity Normalization:");
 let mut normalizer = DictionaryNormalizer::new();
 normalizer.add_synonym("p53", "TP53", "HGNC:11998", "HGNC");
 normalizer.add_synonym("tumor protein p53", "TP53", "HGNC:11998", "HGNC");
 normalizer.add_synonym("breast carcinoma", "Breast cancer", "DOID:1612", "DOID");
 normalizer.add_synonym("aspirin", "Acetylsalicylic acid", "CID:2244", "PubChem");

 for mention in &["p53", "tumor protein p53", "breast carcinoma", "aspirin", "unknown_xyz"] {
 match normalizer.normalize(mention, None) {
 Some(result) => {
 println!(
 " '{mention}' → {} ({}, conf={:.2})",
 result.canonical_name, result.canonical_id, result.confidence
 );
 }
 None => println!(" '{mention}' → not found"),
 }
 }

 // LitCoin relation classification
 println!("\n LitCoin relation type checking:");
 let litcoin_rels = vec![
 BioRelation::Association,
 BioRelation::Binding,
 BioRelation::PositiveCorrelation,
 BioRelation::Activates,
 BioRelation::IsA,
 ];
 for rel in &litcoin_rels {
 println!(
 " {rel:?}: litcoin={}, causal={}, directed={}",
 rel.is_litcoin_relation(),
 rel.is_causal(),
 rel.is_directed()
 );
 }

 println!("\n Reasoning demo works!\n");
}

// ─────────────────────────────────────────────────────────────────────────────
// Helper functions
// ─────────────────────────────────────────────────────────────────────────────

fn make_entity(id: &str, entity_type: &str) -> BioEntity {
 match entity_type {
 "gene" => BioEntity::Gene(GeneData::new(id).with_symbol(id)),
 "protein" => BioEntity::Protein(ProteinData::new(id).with_name(id)),
 "drug" => BioEntity::Drug(DrugData::new(id)),
 "disease" => BioEntity::Disease(DiseaseData::new(id)),
 "chemical" => BioEntity::Chemical(ChemicalData::new(id)),
 "variant" => BioEntity::Variant(VariantData::new(id, id)),
 "species" | "organism" => BioEntity::Organism(OrganismData::new(id)),
 "cell_line" | "cellline" => BioEntity::CellType(CellTypeData::new(id)),
 _ => BioEntity::Custom(CustomEntity::new(id, entity_type)),
 }
}

fn make_named_entity(id: &str, entity_type: &str, name: &str) -> BioEntity {
 match entity_type {
 "gene" => BioEntity::Gene(GeneData::new(id).with_symbol(name)),
 "protein" => BioEntity::Protein(ProteinData::new(id).with_name(name)),
 "drug" => BioEntity::Drug(DrugData::new(id).with_name(name)),
 "disease" => BioEntity::Disease(DiseaseData::new(id).with_name(name)),
 "chemical" => BioEntity::Chemical(ChemicalData::new(id).with_name(name)),
 "variant" => BioEntity::Variant(VariantData::new(id, id)),
 _ => BioEntity::Custom(CustomEntity::new(id, entity_type)),
 }
}

fn make_condition(ctype: &str, value: &str) -> Condition {
 match ctype {
 "environmental" => Condition::environmental(value),
 "cell_line" => Condition::cell_line(value),
 "tissue" => Condition::tissue(value),
 "temporal" => Condition::temporal(value),
 "dosage" => Condition::dosage(value),
 "experimental" => Condition::experimental(value),
 _ => Condition::experimental(value),
 }
}

fn entity_name(entity: &BioEntity) -> &str {
 match entity {
 BioEntity::Gene(g) => g.symbol.as_deref().unwrap_or(&g.id),
 BioEntity::Protein(p) => p.name.as_deref().unwrap_or(&p.id),
 BioEntity::Disease(d) => d.name.as_deref().unwrap_or(&d.id),
 BioEntity::Drug(d) => d.name.as_deref().unwrap_or(&d.id),
 BioEntity::OntologyTerm(o) => &o.name,
 _ => entity.id(),
 }
}
