//! Generate DOT (Graphviz) diagrams from bio-kg graphs.
//!
//! Prerequisites:
//!   Download GO: curl -L -o data/go-basic.obo http://purl.obolibrary.org/obo/go/go-basic.obo
//!   Install Graphviz: brew install graphviz  (macOS)
//!
//! Run with:
//!   cargo run --example generate_diagrams
//!
//! Then render the DOT files:
//!   dot -Tpng output/pubmed_graph.dot -o output/pubmed_graph.png
//!   dot -Tsvg output/ontology_subgraph.dot -o output/ontology_subgraph.svg
//!   dot -Tpng output/drug_interactions.dot -o output/drug_interactions.png

use bio_kg::composite::*;
use bio_kg::entity::*;
use bio_kg::export::DotExporter;
use bio_kg::graph::BioGraph;
use bio_kg::relation::BioRelation;
use std::fs;
use std::io::BufReader;

fn main() {
    println!("=============================================================");
    println!("  bio-kg: Diagram Generation Demo");
    println!("=============================================================\n");

    fs::create_dir_all("output").unwrap();

    generate_pubmed_graph();
    generate_ontology_subgraph();
    generate_drug_interactions();

    println!("\n--- All diagrams generated in output/ ---");
    println!("Render them with Graphviz:");
    println!("  dot -Tpng output/pubmed_graph.dot -o output/pubmed_graph.png");
    println!("  dot -Tsvg output/ontology_subgraph.dot -o output/ontology_subgraph.svg");
    println!("  dot -Tpng output/drug_interactions.dot -o output/drug_interactions.png");
    println!("\nOr paste the .dot file contents into: https://dreampuf.github.io/GraphvizOnline/");
}

fn generate_pubmed_graph() {
    println!("[1/3] Generating PubMed-extracted knowledge graph diagram...");

    let mut graph = BioGraph::new();

    // Simulate a small PubMed-extracted knowledge graph
    let triplets = vec![
        // Cancer signaling pathway
        CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Gene(GeneData::new("EGFR").with_symbol("EGFR")))
                .with_attribute(Attribute::mutation("L858R")),
            CompositeRelation::new(BioRelation::Activates)
                .with_condition(Condition::tissue("NSCLC")),
            CompositeEntity::new(BioEntity::Gene(GeneData::new("KRAS").with_symbol("KRAS"))),
        ),
        CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Gene(GeneData::new("KRAS").with_symbol("KRAS"))),
            CompositeRelation::new(BioRelation::Activates),
            CompositeEntity::new(BioEntity::Pathway(
                PathwayData::new("MAPK").with_name("MAPK Pathway"),
            )),
        ),
        CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Gene(GeneData::new("TP53").with_symbol("TP53"))),
            CompositeRelation::new(BioRelation::AssociatedWith),
            CompositeEntity::new(BioEntity::Disease(
                DiseaseData::new("DOID:1612").with_name("Breast Cancer"),
            )),
        ),
        CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Gene(GeneData::new("BRCA1").with_symbol("BRCA1"))),
            CompositeRelation::new(BioRelation::PositiveCorrelation),
            CompositeEntity::new(BioEntity::Disease(
                DiseaseData::new("DOID:1612").with_name("Breast Cancer"),
            )),
        ),
        // Drug treatment
        CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Drug(
                DrugData::new("DB00530").with_name("Erlotinib"),
            )),
            CompositeRelation::new(BioRelation::Inhibitor),
            CompositeEntity::new(BioEntity::Gene(GeneData::new("EGFR").with_symbol("EGFR"))),
        ),
        CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Drug(
                DrugData::new("DB00530").with_name("Erlotinib"),
            )),
            CompositeRelation::new(BioRelation::TreatedBy),
            CompositeEntity::new(BioEntity::Disease(
                DiseaseData::new("DOID:3908").with_name("Lung Adenocarcinoma"),
            )),
        ),
        // Protein interaction with context
        CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Protein(
                ProteinData::new("PTPMeg2").with_name("PTPMeg2"),
            )),
            CompositeRelation::new(BioRelation::Dephosphorylates)
                .with_condition(Condition::environmental("hypoxia")),
            CompositeEntity::new(BioEntity::Protein(
                ProteinData::new("STAT3").with_name("STAT3"),
            ))
            .with_attribute(Attribute::site("Tyr705")),
        ),
    ];

    for t in triplets {
        let _ = graph.add_composite_triplet(t);
    }

    let dot = DotExporter::new(&graph)
        .with_title("BioKG - PubMed Extracted Relations")
        .with_conditions(true)
        .with_legend(true)
        .to_dot();

    fs::write("output/pubmed_graph.dot", &dot).unwrap();
    println!("  -> output/pubmed_graph.dot ({} bytes)", dot.len());
}

fn generate_ontology_subgraph() {
    println!("[2/3] Generating ontology hierarchy diagram...");

    let obo = r#"format-version: 1.4
ontology: go_subset

[Term]
id: GO:0008150
name: biological_process

[Term]
id: GO:0009987
name: cellular process
is_a: GO:0008150

[Term]
id: GO:0008219
name: cell death
is_a: GO:0009987

[Term]
id: GO:0012501
name: programmed cell death
is_a: GO:0008219

[Term]
id: GO:0006915
name: apoptotic process
is_a: GO:0012501

[Term]
id: GO:0006914
name: autophagy
is_a: GO:0009987

[Term]
id: GO:0016236
name: macroautophagy
is_a: GO:0006914

[Term]
id: GO:0000422
name: autophagy of mitochondrion
is_a: GO:0006914

[Term]
id: GO:0005575
name: cellular_component

[Term]
id: GO:0005634
name: nucleus
is_a: GO:0005575

[Term]
id: GO:0005737
name: cytoplasm
is_a: GO:0005575
"#;

    let mut graph = BioGraph::new();
    graph.load_obo(BufReader::new(obo.as_bytes())).unwrap();

    let dot = DotExporter::new(&graph)
        .with_title("Gene Ontology Hierarchy (Subset)")
        .with_conditions(false)
        .with_legend(true)
        .to_dot();

    fs::write("output/ontology_subgraph.dot", &dot).unwrap();
    println!("  -> output/ontology_subgraph.dot ({} bytes)", dot.len());
}

fn generate_drug_interactions() {
    println!("[3/3] Generating drug-drug interaction diagram...");

    let mut graph = BioGraph::new();

    let ddi_data = vec![
        ("Aspirin", "DB00945", "Warfarin", "DB00682", BioRelation::Increases, "high dose"),
        ("Aspirin", "DB00945", "Methotrexate", "DB00563", BioRelation::Increases, "concurrent"),
        ("Warfarin", "DB00682", "Ibuprofen", "DB01050", BioRelation::DrugInteraction, ""),
        ("Metformin", "DB00331", "Insulin", "DB00030", BioRelation::Cotreatment, "T2D"),
        ("Omeprazole", "DB00338", "Clopidogrel", "DB00758", BioRelation::Decreases, "CYP2C19"),
        ("Simvastatin", "DB00641", "Amiodarone", "DB01118", BioRelation::DrugInteraction, "rhabdomyolysis risk"),
    ];

    for (name_a, id_a, name_b, id_b, rel, cond) in &ddi_data {
        let mut cr = CompositeRelation::new(rel.clone());
        if !cond.is_empty() {
            cr = cr.with_condition(Condition::experimental(*cond));
        }

        let _ = graph.add_composite_triplet(CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Drug(DrugData::new(*id_a).with_name(*name_a))),
            cr,
            CompositeEntity::new(BioEntity::Drug(DrugData::new(*id_b).with_name(*name_b))),
        ));
    }

    let dot = DotExporter::new(&graph)
        .with_title("Drug-Drug Interactions")
        .with_conditions(true)
        .with_legend(false)
        .to_dot();

    fs::write("output/drug_interactions.dot", &dot).unwrap();
    println!("  -> output/drug_interactions.dot ({} bytes)", dot.len());
}
